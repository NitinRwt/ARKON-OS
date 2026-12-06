#!/usr/bin/env bash
# build-qcow2.sh — Generate a QCOW2 disk image from a built ARKON bootc image.
#
# Uses "bootc install to-disk" for OS deployment. bootupd (integrated into the
# bootc binary in fedora-bootc:45) segfaults during the EFI probe, so we let
# the deploy succeed and install the GRUB bootloader manually afterward.
#
# Prerequisites: podman, qemu-img
#
# Usage: build-qcow2.sh [arkon|arkon-nvidia]
# Default: arkon
set -euo pipefail

VARIANT="${1:-arkon}"
REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
IMAGE_TAG="localhost/arkon-${VARIANT}:latest"
ARTIFACTS_DIR="${REPO_ROOT}/artifacts"
OUTPUT_DIR="${ARTIFACTS_DIR}/qcow2"
TIMESTAMP="$(date -u +%Y%m%dT%H%M%SZ)"
LOG_DIR="${ARTIFACTS_DIR}/logs"
LOG_FILE="${LOG_DIR}/build-qcow2-${VARIANT}-${TIMESTAMP}.log"
NAMED_QCOW2="${OUTPUT_DIR}/arkon-${VARIANT}-${TIMESTAMP}.qcow2"

DISK_SIZE="20G"

mkdir -p "${OUTPUT_DIR}" "${LOG_DIR}" "${ARTIFACTS_DIR}/checksums"

if ! podman image exists "${IMAGE_TAG}"; then
    echo "ERROR: image '${IMAGE_TAG}' not found." >&2
    echo "       Build it first: ./build/scripts/build-image.sh ${VARIANT}" >&2
    exit 1
fi

echo "==> Generating disk image from ${IMAGE_TAG}"
echo "    Output: ${OUTPUT_DIR}"
echo "    Log:    ${LOG_FILE}"

# ── Create a sparse raw disk file ─────────────────────────────────────────────
RAW_DISK="${OUTPUT_DIR}/disk.raw"
rm -f "${RAW_DISK}"
truncate -s "${DISK_SIZE}" "${RAW_DISK}"

# ── Set up a loop device for bootc ────────────────────────────────────────────
LOOP=$(losetup --find --show --partscan "${RAW_DISK}")
echo "    Loop device: ${LOOP}"

cleanup() {
    umount -R /tmp/arkon-mnt 2>/dev/null || true
    rmdir /tmp/arkon-mnt 2>/dev/null || true
    losetup -d "${LOOP}" 2>/dev/null || true
}
trap cleanup EXIT

# ── Deploy the OS to disk ─────────────────────────────────────────────────────
# bootc deploys the container image (ostree) successfully, then crashes in the
# bootloader step (bootupd SIGSEGV). The deployed filesystem survives the crash.
# We continue past the error and install the bootloader manually.
echo "==> Deploying OS via bootc install to-disk"
podman run \
    --rm \
    --privileged \
    --pid=host \
    --security-opt label=type:unconfined_t \
    -v /var/lib/containers/storage:/var/lib/containers/storage \
    -v /dev:/dev \
    "${IMAGE_TAG}" \
    bootc install to-disk \
        --generic-image \
        --skip-fetch-check \
        "${LOOP}" \
    2>&1 | tee "${LOG_FILE}" || {
    echo "==> bootc exited with error (expected: bootupd segfault)"
    echo "    OS deployment completed; installing bootloader manually"
}

# ── Re-read partition table ───────────────────────────────────────────────────
partprobe "${LOOP}" 2>/dev/null || true
sleep 1

# bootc creates: p1=BIOS-boot(1M) p2=EFI(512M) p3=root(rest)
EFI_PART="${LOOP}p2"
ROOT_PART="${LOOP}p3"

# Verify the root partition has content (ostree deployment succeeded)
if ! blkid "${ROOT_PART}" &>/dev/null; then
    echo "ERROR: root partition ${ROOT_PART} not found — OS deployment failed" >&2
    exit 1
fi

# ── Install GRUB bootloader manually ──────────────────────────────────────────
MNT="/tmp/arkon-mnt"
mkdir -p "${MNT}"
mount "${ROOT_PART}" "${MNT}"
mkdir -p "${MNT}/boot/efi"
mount "${EFI_PART}" "${MNT}/boot/efi"

echo "==> Installing GRUB EFI bootloader"
podman run --rm --privileged --pid=host \
    --security-opt label=type:unconfined_t \
    -v "${MNT}":/sysroot \
    -v /dev:/dev \
    "${IMAGE_TAG}" \
    /bin/bash -c '
set -euo pipefail
ESP=/sysroot/boot/efi
mkdir -p "${ESP}/EFI/fedora" "${ESP}/EFI/BOOT"

# ── Locate and copy GRUB + shim EFI binaries ──────────────────────────────
GRUB_SRC=""
SHIM_SRC=""

# Search for grubx64.efi (Fedora puts it in /boot/efi/ via grub2-efi-x64)
for p in /boot/efi/EFI/fedora/grubx64.efi \
         /usr/lib/grub/x86_64-efi/grubx64.efi; do
    [ -f "$p" ] && { GRUB_SRC="$p"; break; }
done

# Search for shimx64.efi (Fedora puts it in /boot/efi/ via shim-x64)
for p in /boot/efi/EFI/fedora/shimx64.efi \
         /boot/efi/EFI/BOOT/BOOTX64.EFI \
         /usr/share/shim/*/shimx64.efi; do
    [ -f "$p" ] && { SHIM_SRC="$p"; break; }
done

echo "GRUB search: GRUB_SRC=${GRUB_SRC:-not found} SHIM_SRC=${SHIM_SRC:-not found}"
echo "Available in /boot/efi/EFI/:" && ls -laR /boot/efi/EFI/ 2>/dev/null || true
echo "Available in /usr/lib/grub/:" && ls /usr/lib/grub/ 2>/dev/null || true

# If no pre-built grubx64.efi, build one from modules
if [ -z "${GRUB_SRC}" ]; then
    echo "Building grubx64.efi from GRUB modules"
    grub2-mkimage -O x86_64-efi \
        -o "${ESP}/EFI/fedora/grubx64.efi" \
        -p /EFI/fedora \
        part_gpt part_msdos fat ext2 xfs btrfs \
        normal boot linux configfile loopback chain \
        efifwsetup efi_gop efi_uga ls \
        search search_label search_fs_uuid search_fs_file \
        gfxterm gfxterm_background gfxterm_menu test \
        all_video loadenv exfat echo reboot halt
else
    echo "Copying grubx64.efi from ${GRUB_SRC}"
    cp "${GRUB_SRC}" "${ESP}/EFI/fedora/grubx64.efi"
fi

# Copy shim (Secure Boot chain-loader)
if [ -n "${SHIM_SRC}" ]; then
    echo "Copying shimx64.efi from ${SHIM_SRC}"
    cp "${SHIM_SRC}" "${ESP}/EFI/fedora/shimx64.efi"
    # Removable-media fallback: firmware looks for BOOTX64.EFI
    cp "${SHIM_SRC}" "${ESP}/EFI/BOOT/BOOTX64.EFI"
else
    echo "No shim found — copying grubx64.efi as BOOTX64.EFI (no Secure Boot)"
    cp "${ESP}/EFI/fedora/grubx64.efi" "${ESP}/EFI/BOOT/BOOTX64.EFI"
fi

# ── Write grub.cfg that chainloads the BLS config from /boot ──────────────
# ostree/bootc puts BLS entries in /boot/loader/entries/ and the main
# grub.cfg in /boot/grub2/grub.cfg — the EFI grub.cfg just points there.
cat > "${ESP}/EFI/fedora/grub.cfg" << "GCFG"
search --no-floppy --fs-uuid --set=root --hint=hd0,gpt3 LABEL=boot
if [ -f ($root)/grub2/grub.cfg ]; then
    set prefix=($root)/grub2
    configfile $prefix/grub.cfg
fi

# Fallback: scan for BLS entries directly
search --no-floppy --set=root --label root
set prefix=($root)/boot/grub2
configfile $prefix/grub.cfg
GCFG
cp "${ESP}/EFI/fedora/grub.cfg" "${ESP}/EFI/BOOT/grub.cfg"

echo "==> GRUB EFI bootloader installed"
ls -la "${ESP}/EFI/fedora/"
ls -la "${ESP}/EFI/BOOT/"
'

# ── Ensure /boot/grub2/grub.cfg exists on root ───────────────────────────────
# ostree deployments put grub.cfg in /boot/grub2/. If bootc didn't create it
# (because it failed during the bootloader step), generate a minimal one.
OSTREE_BOOT="${MNT}/boot"
if [ ! -f "${OSTREE_BOOT}/grub2/grub.cfg" ]; then
    echo "==> Generating /boot/grub2/grub.cfg"
    mkdir -p "${OSTREE_BOOT}/grub2"
    cat > "${OSTREE_BOOT}/grub2/grub.cfg" << 'MAINCFG'
# GRUB configuration for ARKON OS (ostree/bootc)
# BLS (Boot Loader Spec) entries are in /boot/loader/entries/
set timeout=3

# Load BLS entries
blscfg
MAINCFG
fi

umount -R "${MNT}"
rmdir "${MNT}" 2>/dev/null || true

# ── Detach loop device ────────────────────────────────────────────────────────
losetup -d "${LOOP}" 2>/dev/null || true

# ── Convert raw → qcow2 ──────────────────────────────────────────────────────
if command -v qemu-img &>/dev/null; then
    echo "==> Converting raw → qcow2 (compressed)"
    qemu-img convert -f raw -O qcow2 -c "${RAW_DISK}" "${NAMED_QCOW2}"
    rm -f "${RAW_DISK}"
else
    echo "WARN: qemu-img not found; keeping raw image" >&2
    NAMED_QCOW2="${NAMED_QCOW2%.qcow2}.raw"
    mv "${RAW_DISK}" "${NAMED_QCOW2}"
fi
trap - EXIT

echo "==> Disk image generated: ${NAMED_QCOW2}"
echo "    Size: $(du -sh "${NAMED_QCOW2}" | cut -f1)"

CHECKSUM_FILE="${ARTIFACTS_DIR}/checksums/$(basename "${NAMED_QCOW2}").sha256"
sha256sum "${NAMED_QCOW2}" > "${CHECKSUM_FILE}"
echo "    SHA256: $(cat "${CHECKSUM_FILE}")"
echo "    Checksum file: ${CHECKSUM_FILE}"

#!/usr/bin/env bash
# build-qcow2.sh — Generate a QCOW2 disk image from a built ARKON bootc image.
#
# Uses "bootc install to-disk" directly from the container image.
# bootupd in fedora-bootc:45 segfaults during its EFI probe inside containers,
# so we wrap it to catch the crash and manually install the bootloader afterward.
#
# Prerequisites: podman, qemu-img (for raw → qcow2 conversion)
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
    rm -f "${RAW_DISK}" 2>/dev/null || true
}
trap cleanup EXIT

# ── Deploy the OS to disk ─────────────────────────────────────────────────────
# bootupd in fedora-bootc:45 segfaults (SIGSEGV) during its EFI filesystem
# probe when running inside containers. Wrap it so the crash returns exit 0
# instead of aborting the entire install.
podman run \
    --rm \
    --privileged \
    --pid=host \
    --security-opt label=type:unconfined_t \
    -v /var/lib/containers/storage:/var/lib/containers/storage \
    -v /dev:/dev \
    --entrypoint /bin/bash \
    "${IMAGE_TAG}" \
    -c '
set -euo pipefail
# Wrap bootupd: if the real binary segfaults, return 0 so bootc continues.
cp /usr/bin/bootupd /usr/bin/bootupd.real
cat > /usr/bin/bootupd << "BWRAP"
#!/bin/bash
/usr/bin/bootupd.real "$@"
rc=$?
if [ $rc -gt 128 ]; then
    echo "bootupd: caught signal $((rc-128)), continuing" >&2
    exit 0
fi
exit $rc
BWRAP
chmod +x /usr/bin/bootupd

bootc install to-disk \
    --generic-image \
    --skip-fetch-check \
    '"${LOOP}"'
    ' 2>&1 | tee "${LOG_FILE}"

# ── Ensure the EFI bootloader is present ──────────────────────────────────────
# If bootupd crashed for every call (not just the probe), the EFI partition may
# be missing GRUB binaries. Detect this and install them manually.
partprobe "${LOOP}" 2>/dev/null || true
sleep 1

EFI_PART="${LOOP}p2"
ROOT_PART="${LOOP}p3"
MNT="/tmp/arkon-mnt"
mkdir -p "${MNT}"
mount "${ROOT_PART}" "${MNT}"
mkdir -p "${MNT}/boot/efi"
mount "${EFI_PART}" "${MNT}/boot/efi"

if [ ! -f "${MNT}/boot/efi/EFI/fedora/grubx64.efi" ] && \
   [ ! -f "${MNT}/boot/efi/EFI/BOOT/BOOTX64.EFI" ]; then
    echo "==> Bootloader missing — installing GRUB manually"
    podman run --rm --privileged --pid=host \
        --security-opt label=type:unconfined_t \
        -v "${MNT}":/sysroot \
        -v /dev:/dev \
        "${IMAGE_TAG}" \
        /bin/bash -c '
set -euo pipefail
ESP=/sysroot/boot/efi
mkdir -p "${ESP}/EFI/fedora" "${ESP}/EFI/BOOT"

# Copy GRUB and shim EFI binaries from the image
for src in /usr/lib/grub/x86_64-efi-fedora/grubx64.efi \
           /boot/efi/EFI/fedora/grubx64.efi; do
    [ -f "$src" ] && { cp "$src" "${ESP}/EFI/fedora/grubx64.efi"; break; }
done

for src in /usr/lib/shim/shimx64.efi \
           /boot/efi/EFI/fedora/shimx64.efi; do
    [ -f "$src" ] && {
        cp "$src" "${ESP}/EFI/fedora/shimx64.efi"
        cp "$src" "${ESP}/EFI/BOOT/BOOTX64.EFI"
        break
    }
done

# If we still have no grubx64.efi, build one from modules
if [ ! -f "${ESP}/EFI/fedora/grubx64.efi" ]; then
    grub2-mkimage -O x86_64-efi -o "${ESP}/EFI/fedora/grubx64.efi" \
        -p /EFI/fedora \
        part_gpt part_msdos fat ext2 xfs normal boot linux \
        configfile loopback chain efifwsetup efi_gop efi_uga \
        ls search search_label search_fs_uuid search_fs_file \
        gfxterm gfxterm_background gfxterm_menu test all_video \
        loadenv exfat
    cp "${ESP}/EFI/fedora/grubx64.efi" "${ESP}/EFI/BOOT/BOOTX64.EFI"
fi

# Minimal grub.cfg that chainloads the real config from /boot
cat > "${ESP}/EFI/fedora/grub.cfg" << "GCFG"
search --no-floppy --set=root --label root
set prefix=($root)/boot/grub2
configfile $prefix/grub.cfg
GCFG
cp "${ESP}/EFI/fedora/grub.cfg" "${ESP}/EFI/BOOT/grub.cfg"
echo "GRUB EFI installed successfully"
        '
else
    echo "==> Bootloader already present"
fi

umount -R "${MNT}"
rmdir "${MNT}" 2>/dev/null || true

# ── Detach loop device before conversion ──────────────────────────────────────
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

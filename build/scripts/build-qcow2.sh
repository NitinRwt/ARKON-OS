#!/usr/bin/env bash
# build-qcow2.sh — Generate a QCOW2 disk image from a built ARKON bootc image.
#
# Uses "bootc install to-disk" directly from the container image instead of
# bootc-image-builder. This avoids the osbuild sandbox where bootupd segfaults
# during its EFI filesystem probe on certain hosts (WSL2, Podman Machine).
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
    losetup -d "${LOOP}" 2>/dev/null || true
    rm -f "${RAW_DISK}" 2>/dev/null || true
}
trap cleanup EXIT

# ── Install the container image directly to the disk ──────────────────────────
# bootc install to-disk handles partitioning (GPT: EFI + boot + root),
# bootloader installation, and ostree deployment in one step.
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
        --root-fs-type xfs \
        "${LOOP}" \
    2>&1 | tee "${LOG_FILE}"

# ── Detach loop device before conversion ──────────────────────────────────────
losetup -d "${LOOP}" 2>/dev/null || true

# ── Convert raw → qcow2 ──────────────────────────────────────────────────────
if command -v qemu-img &>/dev/null; then
    echo "==> Converting raw → qcow2 (compressed)"
    qemu-img convert -f raw -O qcow2 -c "${RAW_DISK}" "${NAMED_QCOW2}"
    rm -f "${RAW_DISK}"
else
    echo "WARN: qemu-img not found; renaming raw image (install qemu-img for qcow2)" >&2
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

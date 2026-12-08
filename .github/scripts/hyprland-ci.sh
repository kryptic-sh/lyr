#!/usr/bin/env bash
# CI's Hyprland e2e entrypoint: runs as root inside an `archlinux:latest`
# container after `ci.yml`'s `hyprland-e2e` job loads `vkms` on the runner.
#
# Packages come from the Arch Linux Archive at `HYPRLAND_ARCHIVE_DATE`, so
# every run installs the same Hyprland, aquamarine and Mesa versions until the
# date is moved deliberately. Hyprland runs on `vkms` with Mesa's software
# renderer (`LIBGL_ALWAYS_SOFTWARE=1`) and `seatd`, while `lyr` renders on
# lavapipe (`VK_DRIVER_FILES`). After setup, this script drops privileges to
# `runner` (matching the host UID/HOME whose cargo and rustup directories are
# mounted) and runs `run-hyprland-e2e.sh`.

set -euo pipefail

# The Arch Linux Archive snapshot the packages are installed from.
HYPRLAND_ARCHIVE_DATE="2026/11/27"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

: "${CI_USER_UID:?the uid that owns the mounted workspace}"
: "${CI_USER_HOME:?the runner home the toolchain is mounted in}"

echo "Server = https://archive.archlinux.org/repos/${HYPRLAND_ARCHIVE_DATE}/\$repo/os/\$arch" \
    >/etc/pacman.d/mirrorlist

# `-Syyuu` aligns already-installed image packages with the snapshot date too,
# and `--disable-download-timeout` prevents pacman from aborting mid-file on
# the Archive; the job timeout bounds the overall step instead.
pacman -Syyuu --noconfirm --needed --disable-download-timeout \
    hyprland seatd mesa vulkan-swrast vulkan-icd-loader grim jq dbus \
    ttf-liberation python gcc >/tmp/pacman.log 2>&1 || {
    tail -n 40 /tmp/pacman.log >&2
    echo "lyr e2e: installing Hyprland from the ${HYPRLAND_ARCHIVE_DATE} archive failed" >&2
    exit 1
}
pacman -Q hyprland aquamarine mesa vulkan-swrast
touch /var/cache/pacman/pkg/.pacman-ok

# Discover the vkms DRM card (7.0+ kernels list it under the faux bus).
DRM_DEVICE=""
for card in /sys/class/drm/card[0-9]*; do
    if grep -qE '^DRIVER=(vkms|faux_driver)$' "${card}/device/uevent" 2>/dev/null; then
        DRM_DEVICE="/dev/dri/${card##*/}"
        break
    fi
done
if [ -z "$DRM_DEVICE" ]; then
    echo "lyr e2e: no vkms card in /dev/dri; was the module loaded on the runner?" >&2
    exit 1
fi
echo "lyr e2e: Hyprland gets ${DRM_DEVICE}"

# Discover the lavapipe Vulkan ICD JSON for lyr's software renderer.
LVP_ICD=""
for icd in /usr/share/vulkan/icd.d/lvp_icd*.json; do
    if [ -f "$icd" ]; then
        LVP_ICD="$icd"
        break
    fi
done
if [ -z "$LVP_ICD" ]; then
    echo "lyr e2e: no lavapipe ICD JSON found in /usr/share/vulkan/icd.d" >&2
    exit 1
fi
echo "lyr e2e: lyr gets Vulkan ICD ${LVP_ICD}"

# Mesa's software path opens the DRM card beside seatd's fd, so `runner` joins
# the host GID that owns the card device.
DRM_GID="$(stat -c %g "$DRM_DEVICE")"
getent group "$DRM_GID" >/dev/null || groupadd --gid "$DRM_GID" hostdrm
useradd --no-create-home --home-dir "$CI_USER_HOME" --uid "$CI_USER_UID" \
    --groups "$DRM_GID" runner
chown runner "$CI_USER_HOME"
install -d -o runner "${CI_USER_HOME}/.cache"
RUNTIME_DIR="/run/user/${CI_USER_UID}"
install -d -m 700 -o runner "$RUNTIME_DIR"

seatd -u runner -l error &
SEATD_PID=$!
trap 'kill "$SEATD_PID" 2>/dev/null || true' EXIT

seatd_deadline=$(( $(date +%s) + 10 ))
until [ -S /run/seatd.sock ]; do
    if ! kill -0 "$SEATD_PID" 2>/dev/null; then
        echo "lyr e2e: seatd exited before creating /run/seatd.sock" >&2
        exit 1
    fi
    if [ "$(date +%s)" -ge "$seatd_deadline" ]; then
        echo "lyr e2e: /run/seatd.sock did not appear within 10s" >&2
        exit 1
    fi
    sleep 0.1
done

su runner -s /bin/bash -c "$(printf '%q ' env \
    HOME="$CI_USER_HOME" \
    PATH="${CI_USER_HOME}/.cargo/bin:/usr/bin" \
    XDG_RUNTIME_DIR="$RUNTIME_DIR" \
    LIBSEAT_BACKEND=seatd \
    AQ_DRM_DEVICES="$DRM_DEVICE" \
    LIBGL_ALWAYS_SOFTWARE=1 \
    VK_DRIVER_FILES="$LVP_ICD" \
    CARGO_TERM_COLOR=always \
    RUSTFLAGS="${RUSTFLAGS:-}" \
    "${SCRIPT_DIR}/run-hyprland-e2e.sh" "$@")"

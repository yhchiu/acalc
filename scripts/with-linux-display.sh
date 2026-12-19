#!/usr/bin/env bash
# Run a command with its own X11 or native Wayland display.
set -euo pipefail

export ACALC_TEST_DESKTOP=${1:?expected x11 or wayland followed by a command}
shift
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET SWAYSOCK
if [[ "$ACALC_TEST_DESKTOP" == x11 ]]; then
    screen=1280x900
    if [[ "${ACALC_TEST_SMALL_SCREEN:-}" == 1 ]]; then screen=512x384; fi
    exec xvfb-run -a -s "-noreset -screen 0 ${screen}x24" "$@"
elif [[ "$ACALC_TEST_DESKTOP" != wayland ]]; then
    echo "expected x11 or wayland" >&2
    exit 2
fi

runtime=$(mktemp -d)
export XDG_RUNTIME_DIR="$runtime"
# shellcheck disable=SC2317  # Invoked by the EXIT trap.
cleanup() {
    if [[ -n "${keyboard:-}" ]]; then
        kill "$keyboard" 2>/dev/null || true
        wait "$keyboard" || true
    fi
    kill "$compositor" 2>/dev/null || true
    wait "$compositor" || true
    rm -rf -- "$runtime"
}
# Floating windows honor acalc's resize requests when switching modes.
cat > "$runtime/sway.conf" <<'EOF'
xwayland disable
default_border none
for_window [title="^Calculator$"] floating enable
seat seat0 fallback true
EOF
WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    sway -c "$runtime/sway.conf" &
compositor=$!
trap cleanup EXIT

for _ in {1..100}; do
    kill -0 "$compositor"
    for socket in "$runtime"/sway-ipc.*.sock; do
        if [[ -S "$socket" ]]; then export SWAYSOCK="$socket"; fi
    done
    for socket in "$runtime"/wayland-*; do
        if [[ -S "$socket" ]]; then export WAYLAND_DISPLAY="${socket##*/}"; fi
    done
    if [[ -n "${WAYLAND_DISPLAY:-}" && -n "${SWAYSOCK:-}" ]]; then break; fi
    sleep 0.05
done
: "${WAYLAND_DISPLAY:?no Wayland display}" "${SWAYSOCK:?no Sway IPC socket}"

# A headless seat loses its clipboard when the last virtual keyboard detaches.
wtype -s 600000 &
keyboard=$!
for _ in {1..100}; do
    if swaymsg -rt get_inputs | grep -q '"keyboard"'; then
        "$@"
        exit 0
    fi
    sleep 0.05
done
echo "Sway did not detect the virtual keyboard" >&2
exit 1

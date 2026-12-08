#!/usr/bin/env bash
# End-to-end test runner against Hyprland, executed as `runner` inside the CI
# Arch container by `hyprland-ci.sh`.
#
# Runs three passes against real Hyprland instances on `vkms` + headless
# outputs (with `lyr` rendering on lavapipe):
#   1. `lyr-wm`'s Hyprland IPC test (workspace switching + `hl.dsp.exit()`).
#   2. `lyr` as a side bar across reloads to every edge (`left`, `right`,
#      `top`, `bottom`, `left`), verifying reserved area and rendered pixels.
#   3. Logout and re-login regression tests in the same `XDG_RUNTIME_DIR`,
#      covering both a visible bar and a toggled-hidden bar.

set -euo pipefail

: "${XDG_RUNTIME_DIR:?XDG_RUNTIME_DIR must be set}"

work="$(mktemp -d -t lyr-e2e-hypr.XXXXXX)"
chmod 700 "$work"

lyr="$PWD/target/debug/lyr"
session=""
hypr_session=""
hypr_pid=""
lyr_pid=""
HYPR_SIG=""
HYPR_WL=""
HYPR_PID=""
last_hypr_sig=""

cleanup() {
    if [ -n "${lyr_pid:-}" ]; then
        "$lyr" quit 2>/dev/null || true
        kill "$lyr_pid" 2>/dev/null || true
    fi
    if [ -n "${hypr_pid:-}" ]; then
        if [ -n "${HYPR_SIG:-}" ]; then
            HYPRLAND_INSTANCE_SIGNATURE="$HYPR_SIG" \
                hyprctl dispatch 'hl.dsp.exit()' >/dev/null 2>&1 || true
        fi
        kill "$hypr_pid" 2>/dev/null || true
    fi
    if [ -n "${work:-}" ] && [ -d "$work" ]; then
        rm -rf "$work"
    fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Build both targets once up front so each compositor session only pays test
# execution time.
cargo test --locked -p lyr-wm --lib --no-run
cargo build --locked -p lyr-bin

# Linux keeps exited children as zombies until `wait`, and `kill -0` still
# succeeds on a zombie.
is_alive() {
    local pid="$1"
    kill -0 "$pid" 2>/dev/null || return 1
    if [ -r "/proc/$pid/status" ] && grep -q '^State:[[:space:]]*Z' "/proc/$pid/status"; then
        return 1
    fi
    return 0
}

# Lists running Hyprland instances as `instance wl_socket pid` lines.
hyprland_instances() {
    local out
    out="$(env -u HYPRLAND_INSTANCE_SIGNATURE hyprctl instances -j 2>/dev/null || true)"
    printf '%s' "$out" | python3 -I -c 'import json, sys
text = sys.stdin.read()
instances = json.loads(text) if text.lstrip().startswith("[") else []
for i in instances:
    if i.get("instance") and i.get("wl_socket"):
        print(i["instance"], i["wl_socket"], i.get("pid", ""))'
}

dump_hypr_logs() {
    local s="${1:-$session}"
    if [ -f "$work/lyr-${s}.log" ]; then
        echo "=== lyr-${s}.log ===" >&2
        cat "$work/lyr-${s}.log" >&2
    fi
    if [ -f "$work/hypr-${s}.log" ]; then
        echo "=== hypr-${s}.log ===" >&2
        tail -n 80 "$work/hypr-${s}.log" >&2
    elif [ -n "${hypr_session:-}" ] && [ -f "$work/hypr-${hypr_session}.log" ]; then
        echo "=== hypr-${hypr_session}.log ===" >&2
        tail -n 80 "$work/hypr-${hypr_session}.log" >&2
    fi
    local sig="${HYPR_SIG:-$last_hypr_sig}"
    if [ -n "$sig" ] && [ -f "${XDG_RUNTIME_DIR}/hypr/${sig}/hyprland.log" ]; then
        echo "=== hyprland.log (${sig}) ===" >&2
        tail -n 120 "${XDG_RUNTIME_DIR}/hypr/${sig}/hyprland.log" >&2
    else
        local log
        for log in "${XDG_RUNTIME_DIR}"/hypr/*/hyprland.log; do
            if [ -f "$log" ]; then
                echo "=== ${log} ===" >&2
                tail -n 120 "$log" >&2
            fi
        done
    fi
    local cache_dir report
    for cache_dir in "${XDG_CACHE_HOME:-$HOME/.cache}" "$HOME/.cache"; do
        for report in "${cache_dir}"/hyprland/hyprlandCrashReport*.txt; do
            if [ -f "$report" ]; then
                echo "=== ${report} ===" >&2
                head -n 90 "$report" >&2
            fi
        done
        [ "$cache_dir" = "$HOME/.cache" ] && break
    done
}

hyprland_eval() {
    local reply
    reply="$(HYPRLAND_INSTANCE_SIGNATURE="$HYPR_SIG" hyprctl eval "$1" 2>&1 || true)"
    if [ "$reply" != "ok" ]; then
        echo "[$session] Hyprland refused '$1': $reply" >&2
        dump_hypr_logs "$session"
        exit 1
    fi
}

hyprland_create_headless() {
    local name="$1" reply
    reply="$(HYPRLAND_INSTANCE_SIGNATURE="$HYPR_SIG" hyprctl output create headless "$name" 2>&1 || true)"
    if [ "$reply" != "ok" ]; then
        echo "[$session] Hyprland refused creating headless output '$name': $reply" >&2
        dump_hypr_logs "$session"
        exit 1
    fi
}

start_hyprland() {
    local s="$1" outputs_count="$2"
    session="$s"
    hypr_session="$s"
    unset WAYLAND_DISPLAY DISPLAY HYPRLAND_INSTANCE_SIGNATURE
    HYPR_SIG=""
    HYPR_WL=""
    HYPR_PID=""

    local conf="$work/hypr-${s}.lua"
    cat >"$conf" <<'LUA'
hl.monitor({ output = "", mode = "1920x1080", position = "auto", scale = 1 })
hl.config({
  misc = { disable_hyprland_logo = true, force_default_wallpaper = 0, disable_splash_rendering = true, mouse_move_focuses_monitor = false },
  animations = { enabled = false },
  general = { gaps_in = 0, gaps_out = 0, border_size = 0 },
  input = { follow_mouse = 2 },
})
LUA

    local before
    before="$(hyprland_instances | cut -d' ' -f1)"

    Hyprland -c "$conf" >"$work/hypr-${s}.log" 2>&1 &
    hypr_pid=$!

    local deadline=$(( $(date +%s) + 30 )) line=""
    while [ -z "$line" ]; do
        if [ -n "$before" ]; then
            line="$(hyprland_instances | grep -vF "$before" | head -n 1 || true)"
        else
            line="$(hyprland_instances | head -n 1 || true)"
        fi
        if [ -z "$line" ] && ! is_alive "$hypr_pid"; then
            echo "[$s] Hyprland exited before its instance appeared" >&2
            dump_hypr_logs "$s"
            exit 1
        fi
        if [ -z "$line" ] && [ "$(date +%s)" -ge "$deadline" ]; then
            echo "[$s] no Hyprland instance appeared after 30s" >&2
            dump_hypr_logs "$s"
            exit 1
        fi
        [ -n "$line" ] || sleep 0.2
    done
    read -r HYPR_SIG HYPR_WL HYPR_PID <<< "$line"
    last_hypr_sig="$HYPR_SIG"

    local own_output="" mon_deadline=$(( $(date +%s) + 10 ))
    while [ -z "$own_output" ]; do
        own_output="$(HYPRLAND_INSTANCE_SIGNATURE="$HYPR_SIG" hyprctl monitors -j 2>/dev/null \
            | jq -r '.[0].name // empty' 2>/dev/null || true)"
        if [ -z "$own_output" ]; then
            if ! is_alive "$hypr_pid" || [ "$(date +%s)" -ge "$mon_deadline" ]; then
                echo "[$s] Hyprland reported no initial monitor" >&2
                dump_hypr_logs "$s"
                exit 1
            fi
            sleep 0.1
        fi
    done

    hyprland_create_headless HEADLESS-1
    hyprland_eval 'hl.monitor({ output = "HEADLESS-1", mode = "1280x720@60", position = "0x0", scale = 1 })'
    if [ "$outputs_count" -ge 2 ]; then
        hyprland_create_headless HEADLESS-2
        hyprland_eval 'hl.monitor({ output = "HEADLESS-2", mode = "1280x720@60", position = "1280x0", scale = 1 })'
    fi
    hyprland_eval "hl.monitor({ output = \"${own_output}\", disabled = true })"
    hyprland_eval 'hl.dispatch(hl.dsp.focus({ monitor = "HEADLESS-1" }))'

    export HYPRLAND_INSTANCE_SIGNATURE="$HYPR_SIG"
    export WAYLAND_DISPLAY="$HYPR_WL"
    echo "[$s] Hyprland up at \$XDG_RUNTIME_DIR/$HYPR_WL (sig $HYPR_SIG, pid $HYPR_PID)"
}

stop_hyprland() {
    local s="${1:-$session}"
    if [ -z "${hypr_pid:-}" ]; then
        return 0
    fi
    if [ -n "${HYPR_SIG:-}" ]; then
        HYPRLAND_INSTANCE_SIGNATURE="$HYPR_SIG" \
            hyprctl dispatch 'hl.dsp.exit()' >/dev/null 2>&1 || true
    fi
    local deadline=$(( $(date +%s) + 15 ))
    while is_alive "$hypr_pid"; do
        if [ "$(date +%s)" -ge "$deadline" ]; then
            echo "[$s] Hyprland (pid $hypr_pid) did not exit within 15s, sending SIGTERM" >&2
            kill "$hypr_pid" 2>/dev/null || true
            local kill_deadline=$(( $(date +%s) + 5 ))
            while is_alive "$hypr_pid" && [ "$(date +%s)" -lt "$kill_deadline" ]; do
                sleep 0.1
            done
            if is_alive "$hypr_pid"; then
                kill -9 "$hypr_pid" 2>/dev/null || true
            fi
            break
        fi
        sleep 0.1
    done
    wait "$hypr_pid" 2>/dev/null || true
    hypr_pid=""
    HYPR_SIG=""
    HYPR_WL=""
    HYPR_PID=""
}

# Waits for a Hyprland that was already asked to log out (e.g. by the test
# itself) to exit and release DRM master on vkms.
wait_hypr_exit() {
    local s="${1:-$session}"
    if [ -z "${hypr_pid:-}" ]; then
        return 0
    fi
    local deadline=$(( $(date +%s) + 15 ))
    while is_alive "$hypr_pid"; do
        if [ "$(date +%s)" -ge "$deadline" ]; then
            echo "[$s] Hyprland (pid $hypr_pid) did not exit within 15s" >&2
            dump_hypr_logs "$s"
            stop_hyprland "$s"
            exit 1
        fi
        sleep 0.1
    done
    local hypr_status=0
    wait "$hypr_pid" || hypr_status=$?
    if [ "$hypr_status" -ne 0 ]; then
        echo "[$s] note: Hyprland exited with status $hypr_status during teardown" >&2
    fi
    hypr_pid=""
    HYPR_SIG=""
    HYPR_WL=""
    HYPR_PID=""
}

wait_pid_exit() {
    local pid="$1" label="$2" deadline=$(( $(date +%s) + 10 ))
    while is_alive "$pid"; do
        if [ "$(date +%s)" -ge "$deadline" ]; then
            echo "[$session] $label (pid $pid) did not exit within 10s" >&2
            dump_hypr_logs "$session"
            exit 1
        fi
        sleep 0.1
    done
    local status=0
    wait "$pid" || status=$?
    if [ "$status" -ne 0 ]; then
        echo "[$session] $label exited with status $status" >&2
        dump_hypr_logs "$session"
        exit 1
    fi
}

assert_no_lyr_sock() {
    local context="$1"
    if [ -e "$XDG_RUNTIME_DIR/lyr.sock" ]; then
        echo "[$session] control socket was not removed on $context" >&2
        dump_hypr_logs "$session"
        exit 1
    fi
}

reserved() {
    hyprctl monitors -j | jq -r '.[] | select(.name == "HEADLESS-1") | .reserved | join(" ")'
}

pixel() {
    grim -g "$1,$2 1x1" -t ppm - | tail -c 3 | od -An -tx1 | tr -d ' \n'
}

expect_bar() {
    local want_reserved="$1" at="$2" want_colour="$3" label="$4"
    local px="" py=""
    if [ -n "$at" ]; then
        read -r px py <<< "$at"
    fi
    local deadline=$(( $(date +%s) + 30 ))
    until [ "$(reserved 2>/dev/null || true)" = "$want_reserved" ] \
        && { [ -z "$at" ] || [ "$(pixel "$px" "$py" 2>/dev/null || true)" = "$want_colour" ]; }; do
        local hypr_dead=0 lyr_dead=0 timed_out=0
        if [ -z "$hypr_pid" ] || ! is_alive "$hypr_pid"; then
            hypr_dead=1
        fi
        if [ -n "$lyr_pid" ] && ! is_alive "$lyr_pid"; then
            lyr_dead=1
        fi
        if [ "$(date +%s)" -ge "$deadline" ]; then
            timed_out=1
        fi
        if [ "$hypr_dead" -ne 0 ] || [ "$lyr_dead" -ne 0 ] || [ "$timed_out" -ne 0 ]; then
            if [ "$hypr_dead" -ne 0 ]; then
                if [ -n "$hypr_pid" ]; then
                    local hypr_rc=0
                    wait "$hypr_pid" || hypr_rc=$?
                    echo "[$session] $label: Hyprland exited with status $hypr_rc" >&2
                    hypr_pid=""
                else
                    echo "[$session] $label: Hyprland is not running" >&2
                fi
            fi
            if [ "$lyr_dead" -ne 0 ]; then
                local rc=0
                wait "$lyr_pid" || rc=$?
                echo "[$session] $label: lyr exited with status $rc" >&2
                lyr_pid=""
            fi
            if [ "$hypr_dead" -eq 0 ] && [ "$lyr_dead" -eq 0 ] && [ "$timed_out" -ne 0 ]; then
                echo "[$session] $label: timed out after 30s" >&2
            fi
            echo "[$session] $label: expected reserved '$want_reserved' and colour '$want_colour' at '$at', got reserved '$(reserved 2>/dev/null || echo unavailable)'" >&2
            if [ -n "$at" ]; then
                echo "[$session] $label: pixel at ($px,$py) is '$(pixel "$px" "$py" 2>/dev/null || echo unavailable)'" >&2
            fi
            dump_hypr_logs "$session"
            exit 1
        fi
        sleep 0.2
    done
    echo "[$session] $label: $want_reserved"
}

# Disable Mesa's implicit device-select layer (which probes Wayland/DRM even
# when VK_DRIVER_FILES pins lavapipe) and enable loader warnings + backtraces.
start_lyr() {
    local cfg="$1"
    NODEVICE_SELECT=1 \
        VK_LOADER_DEBUG=error,warn \
        RUST_BACKTRACE=1 \
        dbus-run-session -- "$lyr" -c "$cfg" >"$work/lyr-${session}.log" 2>&1 &
    lyr_pid=$!
}

# =============================================================================
# Pass 1: lyr-wm Hyprland IPC test
# =============================================================================
echo "=== Pass 1: lyr-wm Hyprland IPC test ==="
start_hyprland wm 2
status=0
LYR_E2E_HYPRLAND="$HYPRLAND_INSTANCE_SIGNATURE" \
    cargo test --locked -p lyr-wm --lib -- --ignored --exact \
    hyprland::ipc::tests::a_real_hyprland_switches_and_logs_out || status=$?
if [ "$status" -ne 0 ]; then
    echo "[wm] lyr-wm Hyprland IPC test failed (status $status)" >&2
    dump_hypr_logs wm
    stop_hyprland wm
    exit "$status"
fi
wait_hypr_exit wm

# =============================================================================
# Pass 2: lyr side bar & edge reloads on Hyprland
# =============================================================================
echo "=== Pass 2: lyr side bar & edge reloads on Hyprland ==="
start_hyprland bar 1

mkdir -p "$work/xdg/config" "$work/xdg/data" "$work/xdg/state" "$work/xdg/cache"
export XDG_CONFIG_HOME="$work/xdg/config"
export XDG_DATA_HOME="$work/xdg/data"
export XDG_STATE_HOME="$work/xdg/state"
export XDG_CACHE_HOME="$work/xdg/cache"

cfg="$work/lyr.toml"
printf '[bar]\nposition = "left"\nwidth = 40\nheight = 30\n[layout]\nleft = ["workspaces"]\ncenter = ["clock"]\nright = []\n[theme]\nbar_background = "#ff00ff"\n' >"$cfg"

expect_bar '0 0 0 0' '' '' 'no bar'
start_lyr "$cfg"
expect_bar '40 0 0 0' '2 600' ff00ff left
for edge in \
    'right:0 0 40 0:1277 600:00ffff' \
    'top:0 30 0 0:1100 2:ffff00' \
    'bottom:0 0 0 30:1100 717:00ff00' \
    'left:40 0 0 0:2 600:ff00ff'; do
    IFS=: read -r name want at colour <<< "$edge"
    sed -i -e "s/^position = .*/position = \"$name\"/" \
        -e "s/^bar_background = .*/bar_background = \"#$colour\"/" "$cfg"
    "$lyr" reload
    expect_bar "$want" "$at" "$colour" "$name"
done
"$lyr" quit
wait_pid_exit "$lyr_pid" "lyr"
lyr_pid=""
assert_no_lyr_sock "lyr quit"

# =============================================================================
# Pass 3: Logout & re-login regression test on Hyprland
# =============================================================================
echo "=== Pass 3: Logout & re-login regression test on Hyprland ==="
printf '[bar]\nposition = "top"\nheight = 30\n[layout]\nleft = ["workspaces"]\ncenter = ["clock"]\nright = []\n[theme]\nbar_background = "#ff00ff"\n' >"$cfg"

# 1. Visible bar on the running `bar` Hyprland: logout -> lyr exits cleanly.
session="s1"
expect_bar '0 0 0 0' '' '' 's1 no bar'
start_lyr "$cfg"
expect_bar '0 30 0 0' '1100 2' ff00ff 's1 visible bar'
stop_hyprland bar
wait_pid_exit "$lyr_pid" "lyr"
lyr_pid=""
assert_no_lyr_sock "compositor logout"
echo "[s1] lyr exited cleanly on compositor logout"

# 2. Re-login in the same XDG_RUNTIME_DIR, hide the bar via `lyr toggle`,
#    then log out -> lyr still exits cleanly with zero open windows.
start_hyprland s2 1
start_lyr "$cfg"
expect_bar '0 30 0 0' '1100 2' ff00ff 's2 re-login bar'
"$lyr" toggle
expect_bar '0 0 0 0' '' '' 's2 hidden bar'
stop_hyprland s2
wait_pid_exit "$lyr_pid" "lyr"
lyr_pid=""
assert_no_lyr_sock "hidden-bar compositor logout"
echo "[s2] lyr exited cleanly on compositor logout while hidden"

# 3. Re-login after hidden-bar logout, confirm bar opens and quits cleanly.
start_hyprland s3 1
start_lyr "$cfg"
expect_bar '0 30 0 0' '1100 2' ff00ff 's3 re-login after hidden logout'
"$lyr" quit
wait_pid_exit "$lyr_pid" "lyr"
lyr_pid=""
assert_no_lyr_sock "lyr quit"
stop_hyprland s3
echo "[s3] lyr opened and quit cleanly after hidden-bar logout"

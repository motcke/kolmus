#!/bin/bash
# Runs a program, such as the live test, on a desktop without a screen:
#   tests/desktops.sh x11|gnome|sway|kde program [arguments]
# For: x11: xvfb openbox imagemagick xterm; gnome: gnome-shell ibus; sway: sway foot grim wtype; kde: kwin-wayland
# kwin-wayland-backend-virtual; and for all: dbus xwayland at-spi2-core libgl1-mesa-dri. Not as root.
set -uo pipefail
D=$1; shift
if [ -z "${INSIDE:-}" ]; then
  export INSIDE=1 XDG_RUNTIME_DIR; XDG_RUNTIME_DIR=$(mktemp -d)
  export XDG_CONFIG_HOME=$XDG_RUNTIME_DIR/config XDG_DATA_HOME=$XDG_RUNTIME_DIR/data LIBGL_ALWAYS_SOFTWARE=1 LC_ALL=C.UTF-8
  mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME"
  unset WAYLAND_DISPLAY DISPLAY XAUTHORITY XDG_SESSION_TYPE
  dbus-run-session -- "$0" "$D" "$@"; R=$?
  rm -rf "$XDG_RUNTIME_DIR" 2> /dev/null
  exit $R
fi
LOG=$XDG_RUNTIME_DIR/desktop.log
wait_for() { for _ in $(seq 150); do eval "$1" && return 0; sleep 0.2; done; echo "no $1"; tail -30 "$LOG"; exit 1; }
case $D in
  x11)
    export XDG_CURRENT_DESKTOP=Openbox DISPLAY=:77
    Xvfb :77 -screen 0 1280x800x24 > "$LOG" 2>&1 & P=$!
    wait_for 'xdpyinfo > /dev/null 2>&1'; openbox >> "$LOG" 2>&1 & ;;
  gnome)
    export XDG_CURRENT_DESKTOP=GNOME XDG_SESSION_TYPE=wayland
    # --unsafe-mode: a program may ask for a picture of the screen
    gnome-shell --headless --wayland --virtual-monitor 1280x800 --unsafe-mode > "$LOG" 2>&1 & P=$!
    wait_for '[ -S "$XDG_RUNTIME_DIR/wayland-0" ]'; export WAYLAND_DISPLAY=wayland-0
    wait_for 'grep -q "GNOME Shell started" "$LOG"'
    wait_for 'pgrep -u $(id -u) Xwayland > /dev/null'
    DISPLAY=$(ps -o args= -p "$(pgrep -n -u "$(id -u)" Xwayland)" | grep -oE ':[0-9]+' | head -1); export DISPLAY
    XAUTHORITY=$(echo "$XDG_RUNTIME_DIR"/.mutter-Xwaylandauth.*); export XAUTHORITY ;;
  sway)
    export XDG_CURRENT_DESKTOP=sway XDG_SESSION_TYPE=wayland WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1
    printf 'output HEADLESS-1 resolution 1280x800\nxwayland force\ndefault_border none\nexec env > %s/env\n' "$XDG_RUNTIME_DIR" > "$XDG_CONFIG_HOME/sway.conf"
    sway -c "$XDG_CONFIG_HOME/sway.conf" > "$LOG" 2>&1 & P=$!
    wait_for '[ -s "$XDG_RUNTIME_DIR/env" ]'; sleep 1
    eval "$(grep -E '^(WAYLAND_DISPLAY|DISPLAY|SWAYSOCK)=' "$XDG_RUNTIME_DIR/env" | sed 's/^/export /')" ;;
  kde)
    export XDG_CURRENT_DESKTOP=KDE XDG_SESSION_TYPE=wayland XDG_MENU_PREFIX=kf5- KWIN_COMPOSE=Q XWAYLAND_NO_GLAMOR=1 GSK_RENDERER=cairo
    # an installed Kolmus may press keys, as its .desktop file asks; for another, the question is left out
    [ "${KOLMUS:-}" = /usr/bin/kolmus ] || export KWIN_WAYLAND_NO_PERMISSION_CHECKS=1
    kbuildsycoca5 --noincremental > /dev/null 2>&1
    kwin_wayland --virtual --width 1280 --height 800 --xwayland --socket kolmus-kde > "$LOG" 2>&1 & P=$!
    wait_for '[ -S "$XDG_RUNTIME_DIR/kolmus-kde" ]'; export WAYLAND_DISPLAY=kolmus-kde; sleep 4
    DISPLAY=$(ps -o args= -p "$(pgrep -n -u "$(id -u)" Xwayland)" | grep -oE ':[0-9]+' | head -1); export DISPLAY
    XAUTHORITY=$(ls "$XDG_RUNTIME_DIR"/xauth_* 2> /dev/null | head -1); export XAUTHORITY ;;
esac
"$@"; R=$?
[ "$R" = 0 ] || tail -25 "$LOG"
kill "$P" 2> /dev/null
exit $R

#!/bin/sh
# Build scripts replace the empty value with the binary's name; empty means the folder name in lower case.
APP_BINARY=""

APP_DIR="$(cd "$(dirname "$0")" && pwd)"
[ -n "$APP_BINARY" ] || APP_BINARY="$(basename "$APP_DIR" | tr '[:upper:]' '[:lower:]')"
SDCARD="${SPROUTKIT_SDCARD:-/mnt/SDCARD}"

# shellcheck source=/dev/null
. "$SDCARD/spruce/scripts/helperFunctions.sh"

start_message_writer() {
    # PyUI runs the app itself when it hosts messages, and already listens.
    [ -n "$PYUI_HOSTS_MESSAGES" ] || start_pyui_message_writer 1
}

# Compares dotted versions field by field, so 4.10.0 is newer than 4.7.0.
is_older_than() {
    echo "$1" | awk -v need="$2" '{
        have_count = split($0, have, ".")
        need_count = split(need, want, ".")
        for (i = 1; i <= need_count; i++) {
            if (i > have_count) have[i] = 0
            if (have[i] + 0 < want[i] + 0) exit 0
            if (have[i] + 0 > want[i] + 0) exit 1
        }
        exit 1
    }'
}

if is_older_than "$(get_version)" 4.7.0; then
    start_message_writer
    display_image_and_text "$APP_DIR/icon.png" "This app needs spruce 4.7.0 or newer."
    sleep 5
    exit 1
fi

start_message_writer

export PYUI_MESSAGE_PORT EVENT_PATH_READ_INPUTS_SPRUCE B_START
SPROUTKIT_CONFIRM_KEYS="$(buttons_acting_as 1 | tr '\n' ';')"
SPROUTKIT_CANCEL_KEYS="$(buttons_acting_as 2 | tr '\n' ';')"
export SPROUTKIT_CONFIRM_KEYS SPROUTKIT_CANCEL_KEYS
# PyUI numbers the d-pad 7 to 10: up, down, left, right.
SPROUTKIT_UP_KEYS="$(buttons_acting_as 7 | tr '\n' ';')"
SPROUTKIT_DOWN_KEYS="$(buttons_acting_as 8 | tr '\n' ';')"
SPROUTKIT_LEFT_KEYS="$(buttons_acting_as 9 | tr '\n' ';')"
SPROUTKIT_RIGHT_KEYS="$(buttons_acting_as 10 | tr '\n' ';')"
export SPROUTKIT_UP_KEYS SPROUTKIT_DOWN_KEYS SPROUTKIT_LEFT_KEYS SPROUTKIT_RIGHT_KEYS

# exec keeps signals simple. It leaves the message writer started above running,
# and spruce's main loop stops it once the app exits.
# spruce drops stderr for apps started from the menu; keep the last run's errors.
exec "$APP_DIR/$APP_BINARY" "$@" 2>"$APP_DIR/$APP_BINARY.log"

#!/bin/sh
# Stands in for spruce's helperFunctions.sh. The tests steer it with STUB_* variables.

# Left unexported on purpose: the launcher must export them itself.
# shellcheck disable=SC2034
PYUI_MESSAGE_PORT=50980
# shellcheck disable=SC2034
EVENT_PATH_READ_INPUTS_SPRUCE="/dev/input/event4"
# shellcheck disable=SC2034
B_START="1 315"

get_version() {
    echo "$STUB_VERSION"
}

buttons_acting_as() {
    case "$1" in
        1) echo "1 305" ;;
        2) echo "1 304" ;;
    esac
}

start_pyui_message_writer() {
    echo "start_pyui_message_writer $*" >>"$STUB_LOG"
}

display_image_and_text() {
    echo "display_image_and_text $*" >>"$STUB_LOG"
}

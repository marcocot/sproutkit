#!/bin/sh
# Prints the spruce functions that build and send PyUI messages, cut from helperFunctions.sh.
# Usage: extract.sh <helperFunctions.sh>
set -eu

[ $# -eq 1 ] || { echo "usage: $0 <helperFunctions.sh>" >&2; exit 2; }

echo 'get_python_path() { echo python3; }'
echo 'log_message() { :; }'

for name in json_escape display_message display_text_with_percentage_bar display_image_and_text display_option_list; do
    awk -v name="$name" '
        $0 ~ "^" name "[ ]*\\(\\)[ ]*\\{" { printing = 1 }
        printing { print }
        printing && /^}/ { exit }
    ' "$1"
done

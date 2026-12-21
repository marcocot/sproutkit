#!/bin/sh
# Builds the Hello Sprout app folder and a zip of it. Usage: build-app.sh [target]
set -eu

TARGET="${1:-aarch64-unknown-linux-musl}"
BINARY=hello-sprout
APP=HelloSprout

cd "$(dirname "$0")/.."

for tool in cross zip; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "build-app.sh: '$tool' is not installed (see example-app/README.md)" >&2
        exit 1
    }
done

cross build --release -p "$BINARY" --target "$TARGET"

OUT="target/app/$APP"
rm -rf "$OUT"
mkdir -p "$OUT"
cp example-app/app/config.json example-app/app/icon.png "$OUT/"
sed "s/^APP_BINARY=\"\"\$/APP_BINARY=$BINARY/" launcher/launch.sh >"$OUT/launch.sh"
grep -q "^APP_BINARY=$BINARY\$" "$OUT/launch.sh" || {
    echo "build-app.sh: launcher/launch.sh has no empty APP_BINARY line to fill in" >&2
    exit 1
}
cp "target/$TARGET/release/$BINARY" "$OUT/$BINARY"
chmod +x "$OUT/launch.sh" "$OUT/$BINARY"

ZIP="$PWD/target/app/$APP-$TARGET.zip"
rm -f "$ZIP"
(cd target/app && zip -qr "$ZIP" "$APP")

echo "$PWD/$OUT"

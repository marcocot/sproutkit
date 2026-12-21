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
rm -rf "$OUT" "target/app/$APP-$TARGET.zip"
mkdir -p target/app
STAGE="$(mktemp -d target/app/.$APP.XXXXXX)"
trap 'rm -rf "$STAGE"' EXIT

cp example-app/app/config.json example-app/app/icon.png "$STAGE/"
sed "s/^APP_BINARY=\"\"\$/APP_BINARY=$BINARY/" launcher/launch.sh >"$STAGE/launch.sh"
grep -q "^APP_BINARY=$BINARY\$" "$STAGE/launch.sh" || {
    echo "build-app.sh: launcher/launch.sh has no empty APP_BINARY line to fill in" >&2
    exit 1
}
cp "target/$TARGET/release/$BINARY" "$STAGE/$BINARY"
chmod +x "$STAGE/launch.sh" "$STAGE/$BINARY"

chmod 755 "$STAGE"
mv "$STAGE" "$OUT"

ZIP="$PWD/target/app/$APP-$TARGET.zip"
rm -f "$ZIP"
(cd target/app && zip -qr "$ZIP" "$APP")

echo "$PWD/$OUT"

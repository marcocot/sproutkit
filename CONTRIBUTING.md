# Contributing

Bug reports, device reports and pull requests are welcome. By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Set up

You need Rust stable and the minimum supported version, 1.85, for `cargo check --lib`. The wire and environment code builds on macOS too, but the transport and input code is Linux-only, so run the full suite on Linux.

CI runs these, and a pull request needs them green:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked
shellcheck launcher/launch.sh example-app/build-app.sh tests/contract/*.sh
```

`cargo deny check` runs too, and `cross test --target aarch64-unknown-linux-musl` (also `armv7-unknown-linux-musleabihf`) runs the tests under qemu. You rarely need either locally.

Clippy is set to `pedantic`, and `unwrap` and `expect` are denied outside tests. Public items need rustdoc.

## The contract and uinput tests

Two test suites are skipped unless you ask for them.

The contract suite checks that the bytes sproutkit sends match the ones spruce's own shell functions send. It needs `busybox` and `python3` on `PATH` and a copy of spruce's `helperFunctions.sh`:

```sh
tests/contract/fetch-spruce.sh v4.7.0
SPROUTKIT_SPRUCE_HELPERS=target/spruce/v4.7.0/helperFunctions.sh \
  cargo test --test contract -- --include-ignored --nocapture
```

The uinput suite drives the button code with a virtual gamepad. It needs write access to `/dev/uinput`, and read access to the event node udev creates for the pad, which is root-only by default. CI installs a udev rule for that; do the same locally (or run the tests with `sudo`):

```sh
sudo modprobe uinput && sudo chmod 666 /dev/uinput
echo 'KERNEL=="event*", SUBSYSTEM=="input", MODE="0666"' | sudo tee /etc/udev/rules.d/99-sproutkit-uinput.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
SPROUTKIT_UINPUT=1 cargo test --test uinput -- --include-ignored --nocapture
```

The uinput suite has no d-pad test. The d-pad's hat axis is covered by `tests/event_device.rs`, which feeds the same kind of records through a named pipe and runs with the normal tests.

## Commits and pull requests

Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `test:`, `ci:`, `chore:`). release-plz reads them to pick the next version and write the changelog, so the type matters. Pull requests are squash-merged and the pull request title becomes the commit, so give it the same format. Do not edit `CHANGELOG.md` by hand.

## Releases

release-plz keeps a release pull request open on `main` with the next version and its changelog. Merging that pull request publishes the crate. A push to `main` publishes nothing by itself.

Release pull requests opened by the workflow run no CI. Close and reopen the pull request to start it.

## Testing on a device

A change to the screens, the buttons or the launcher should be tried on a real handheld. Use Hello Sprout, the example app:

1. Install `HelloSprout` as described in [`example-app/README.md`](example-app/README.md).
2. Check each screen: the list, the progress bar, the paged text, the number picker, the splash and its yes/no question, and the messages between them.
3. Press each button. In the list the d-pad moves, A opens an entry and B leaves the app. The paged text and the number picker follow the d-pad, A and B as `example-app/README.md` describes.
4. Remap A, B and the d-pad in the Button Remapper and repeat. The widgets should follow the new mapping.
5. Set spruce's idle shutdown to its shortest value, and make the count last longer than that with `HELLO_SPROUT_STEP_MS` (see [`example-app/README.md`](example-app/README.md#test-the-idle-shutdown)). Leave the device alone during the count. It must not power off before the count finishes.

Say in the pull request which device and spruce version you used.

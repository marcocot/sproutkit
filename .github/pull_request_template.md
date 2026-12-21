## What and why

<!-- A sentence or two. Link the issue if there is one. -->

## Testing

<!--
How you checked that it works. For a change to screens, buttons or the
launcher, say which device and spruce version you ran it on and which
screens you went through. "Not tried on a device" is a fine answer: just
say so, and someone with a device can pick it up.
-->

- Device and spruce version:
- What you tried:

## Checklist

- [ ] `cargo fmt --all --check` passes
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings` passes
- [ ] `cargo test --workspace --locked` passes
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked` passes
- [ ] `shellcheck launcher/launch.sh example-app/build-app.sh tests/contract/*.sh` passes
- [ ] The title is a Conventional Commit (`feat:`, `fix:`, `docs:` ...), because it becomes the squash commit

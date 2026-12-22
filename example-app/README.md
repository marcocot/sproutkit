# Hello Sprout

Hello Sprout is a small spruceOS app written with sproutkit. It opens on spruce's own list with four entries: a count to 20 on a progress bar, a long text you read a page at a time, a number picker, and a splash screen with a yes/no question. This guide takes you from the source to the app running on a handheld.

The steps were written for spruce 4.7.0 and a TrimUI Smart Pro S. For another device, only the build target changes.

## What you need

- Rust, installed with [rustup](https://rustup.rs).
- Docker or Podman. `cross` runs the build inside a container that has the right cross compiler.
- `cross`: `cargo install cross --locked`
- `zip`, from your package manager.
- A handheld running spruce 4.7.0 or newer. To check, open Settings, then "About this Device". The "Spruce version" line shows it. On an older version the launcher shows a message and exits.

## Build

From the root of this repository:

```sh
./example-app/build-app.sh
```

The default target is `aarch64-unknown-linux-musl`, which is right for the TrimUI Smart Pro S and other 64-bit devices. For the 32-bit Miyoo A30, pass its target:

```sh
./example-app/build-app.sh armv7-unknown-linux-musleabihf
```

The first run downloads the build container, which takes a few minutes. The script then prints the path of the finished folder, `target/app/HelloSprout`. It also writes `target/app/HelloSprout-<target>.zip` with the same content.

The folder holds `launch.sh`, `config.json`, `icon.png` and the `hello-sprout` binary. `launch.sh` is `launcher/launch.sh` with the binary's name filled in.

## Copy it to the card

spruce lists every folder in `App/` on the SD card. Put `HelloSprout` there.

### With a card reader

1. Switch the handheld off and take out the SD card that holds spruce.
2. Copy the `target/app/HelloSprout` folder into the `App/` folder at the root of the card. You can also unzip the zip there.
3. Eject the card, put it back and switch the handheld on.

### Over Wi-Fi

1. On the handheld, connect to Wi-Fi. Open Settings, press X to reach Network Settings, and turn on "Enable SSH". The description there shows the address to use.
2. Find the handheld's IP address, for example in your router's device list.
3. From this repository, run:

   ```sh
   scp -O -r target/app/HelloSprout spruce@<handheld-ip>:/mnt/SDCARD/App/
   ```

   The password is `happygaming`, the default for every spruce install. spruce's documentation gives no way to change it, so turn "Enable SSH" off again when you are done. Anyone on your network can use the default while it is on.

`scp -O` is needed because spruce's SSH server has no SFTP support, and recent `scp` versions use SFTP unless you ask for the old protocol.

## Run it

Open the Apps menu and pick "Hello Sprout". You should see:

1. A list with "Count to 20", "Read a long text", "Pick a number" and "Splash and question", in the same style as spruce's own menus. Each entry shows the sprout icon and a line of description while it is selected. Move with the d-pad, press A to open an entry, or B to leave the app.
2. "Count to 20": a progress bar that goes from 1/20 to 20/20 in ten seconds, then "Done counting!". The handheld stays awake while it counts. Press A to go back to the list.
3. "Read a long text": a text split into pages, with "page 1/3" (or so) at the bottom. Right, down and A turn the page, left and up go back. B closes it, and so does A on the last page.
4. "Pick a number": "Pick a number" over `<  50  >`. Left and down take 5 off, right and up add 5, between 0 and 100. A shows the number you picked, B shows "No number picked". Press A to go back to the list.
5. "Splash and question": the sprout icon with the text "Hello Sprout" for two seconds, then "Do you like sprouts?". A shows "Good to hear" and B shows "Maybe next time", each for two seconds, then the list comes back.
6. Back on the list, B shows "Goodbye" and returns to the menu.

## Test the idle shutdown

The count takes ten seconds, far less than spruce's idle shutdown. To check that the handheld stays awake through a long task, make each step longer with `HELLO_SPROUT_STEP_MS`, the pause between steps in milliseconds (500 by default). Add this line near the top of `App/HelloSprout/launch.sh`, under `APP_BINARY=...`:

```sh
export HELLO_SPROUT_STEP_MS=30000
```

The 20 steps then take ten minutes. Pick a value that makes the count longer than the idle shutdown setting, start the app from the menu, open "Count to 20" and leave the handheld alone. It must not power off before "Done counting!". Remove the line when you are done.

## When it doesn't start

spruce writes a log to `/mnt/SDCARD/Saves/spruce/spruce.log` on the card. Look at the end of the log. spruce writes a `Running:` line with the command when it starts the app, and the lines after it show what happened. If the app never appears in the menu, check that the folder is `App/HelloSprout` and that `config.json` is inside it.

Whatever the app prints on stderr goes to `hello-sprout.log` in the app folder, overwritten on every start, because spruce throws stderr away when it starts an app from the menu. Read it from the card or over SSH.

To run it live instead, turn on SSH as above, log in with `ssh spruce@<handheld-ip>`, and run the launcher by hand:

```sh
cd /mnt/SDCARD/App/HelloSprout
./launch.sh
```

The usual causes:

- Wrong architecture. A 64-bit binary does not run on a 32-bit device. The error is `Exec format error` or `not found`. Rebuild with the right target.
- The binary isn't executable, which gives `Permission denied` at the last line of `launch.sh`. On a FAT or exFAT card the mode of every file comes from the card's mount options, so `chmod +x` over SSH usually changes nothing. If you see `Permission denied`, check the card's mount options with `mount | grep SDCARD`.
- spruce older than 4.7.0. The launcher shows "This app needs spruce 4.7.0 or newer." and exits.

If you run `hello-sprout` over SSH without the launcher, it exits with status 2 and prints which environment variable is missing. The launcher sets those variables.

## Make your own app

1. Copy `example-app/` out of this repository, or start a new crate. In its `Cargo.toml`, replace `sproutkit = { path = ".." }` with the published crate, `sproutkit = "0.2"`.
2. Rename the crate in its `Cargo.toml`.
3. Change `BINARY` and `APP` in `build-app.sh`. The script writes the binary's name into `APP_BINARY` in `launch.sh`.
4. Replace `icon.png` and edit `label` and `description` in `config.json`.
5. Write your logic in `src/main.rs`. The other examples in `examples/` show each screen on its own.

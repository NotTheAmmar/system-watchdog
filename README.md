# system_watchdog

`system_watchdog` is a small Rust daemon for Linux that watches UPower battery state changes and sends desktop notifications when the charger is connected or disconnected.

## What it does

- Connects to the system D-Bus
- Subscribes to `org.freedesktop.UPower`
- Listens for `OnBattery` changes
- Calls `notify-send` with a battery icon when the state changes

## Requirements

- Linux with UPower available on the system bus
- `notify-send` from `libnotify`
- A desktop session that can display notifications

## Build

```bash
cargo build --release
```

## Run

```bash
cargo run --release
```

Or run the compiled binary directly:

```bash
./target/release/system_watchdog
```

## Behavior

- When the system switches to battery power, it sends a `Charger Disconnected` notification.
- When external power is restored, it sends a `Charger Connected` notification.

## Notes

- The program uses the system D-Bus, so it is intended to run on a local Linux desktop session.
- If notifications do not appear, confirm that `notify-send` works in your environment and that your desktop notification service is enabled.

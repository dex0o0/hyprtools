# HyprTools

**A collection of lightweight Linux desktop utilities written in Rust for Hyprland and Wayland workflows.**

HyprTools is a Cargo workspace containing small, independent utilities that replace common desktop shell scripts with Rust implementations.

## Tools

| Tool | Binary | Description |
| --- | --- | --- |
| Rofi Search | `rofi-search` | Search the web or open URLs and IP addresses through Rofi. |
| Brightness Control | `brightness-control` | Adjust display brightness gradually through Rofi. |
| Remind | `remind`, `remind-daemon` | Add, list, and remove reminders with desktop notifications. |

## Requirements

- Linux
- Rust and Cargo
- Rofi for the Rofi-based tools
- `brightnessctl` for brightness control
- `notify-send` for Remind notifications
- `systemd --user` for running the Remind daemon as a service

## Installation

### Build from Source

```bash
git clone https://github.com/dex0o0/hyprtools.git
cd hyprtools
cargo build --release --workspace
```

Built binaries are placed in `target/release/`:

```text
rofi-search
brightness-control
remind
remind-daemon
```

Copy the tools you need to a directory in your `PATH`:

```bash
mkdir -p ~/.local/bin
cp target/release/{rofi-search,brightness-control,remind,remind-daemon} ~/.local/bin/
```

Prebuilt Linux binaries are also available from [GitHub Releases](https://github.com/dex0o0/hyprtools/releases).

### Install Remind with systemd

The repository includes an installer that builds Remind, installs both binaries, and enables a user-level systemd service:

```bash
chmod +x remind_install.sh
./remind_install.sh
```

The daemon runs every five seconds and sends due reminders with `notify-send`.

To manage the service manually:

```bash
systemctl --user status remind.service
systemctl --user restart remind.service
systemctl --user stop remind.service
```

## Rofi Search

`rofi-search` uses Rofi as an input interface and can:

- Run a web search with the configured search engine.
- Open HTTP and HTTPS URLs directly.
- Recognize domain names and IPv4 addresses.
- Encode queries containing special characters or Unicode text.
- Ignore empty input and cancelled Rofi sessions.

### Configuration

Create or update:

```text
~/.config/hypr/UserConfigs/user-defaults.lua
```

Set `search_engine` to a URL containing `{}`:

```lua
search_engine = "https://www.google.com/search?q={}"
```

Example alternative:

```lua
search_engine = "https://duckduckgo.com/?q={}"
```

A matching Rofi theme is included at:

```text
rofi-themes/config-search.rasi
```

Install it with:

```bash
mkdir -p ~/.config/rofi
cp rofi-themes/config-search.rasi ~/.config/rofi/config-search.rasi
```

Run it with:

```bash
rofi-search
```

Example inputs:

| Input | Result |
| --- | --- |
| `rust programming` | Search with the configured engine |
| `github.com` | Open GitHub |
| `https://crates.io` | Open a full URL |
| `192.168.1.1` | Open an IPv4 address |

## Brightness Control

`brightness-control` opens Rofi and asks for a brightness percentage from `0` to `100`. It reads the current and maximum brightness through `brightnessctl` and gradually moves toward the requested level.

Install the included theme:

```bash
mkdir -p ~/.config/rofi
cp rofi-themes/config-brightness.rasi ~/.config/rofi/config-brightness.rasi
```

Run:

```bash
brightness-control
```

Example Rofi input:

```text
50
```

The tool does not accept the brightness percentage as a command-line argument.

## Remind

`remind` stores reminders as JSON in:

```text
~/.config/remind/reminders.json
```

It supports absolute and relative scheduling.

### Add a Reminder

At an absolute local date and time:

```bash
remind add "Submit the report" --at "2026-12-01 09:30"
```

Relative to the current time:

```bash
remind add "Stretch" --in 15m
remind add "Call home" --in 2h
remind add "Back up files" --in 1d
```

Supported relative units include seconds, minutes, hours, days, and weeks.

### List Reminders

```bash
remind ls
```

The list shows the reminder UUID, status, scheduled time, and message.

### Remove Reminders

Remove by UUID:

```bash
remind rm "<reminder-uuid>"
```

Or remove by exact message text:

```bash
remind rm "Stretch"
```

Reminder statuses are `Pending`, `Triggered`, and `Complete`.

## Project Structure

```text
hyprtools/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── remind_install.sh
├── crates/
│   ├── rofi-search/
│   │   ├── Cargo.toml
│   │   └── src/main.rs
│   ├── brightness-control/
│   │   ├── Cargo.toml
│   │   └── src/main.rs
│   └── remind/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── lib.rs
│           ├── reminder.rs
│           ├── scheduler.rs
│           ├── storage.rs
│           └── bin/remind-daemon.rs
├── rofi-themes/
│   ├── config-search.rasi
│   └── config-brightness.rasi
└── .github/workflows/
    └── release.yml
```

## Development

Build an individual tool:

```bash
cargo build --release -p rofi-search
cargo build --release -p brightness-control
cargo build --release -p remind --bins
```

Build the complete workspace:

```bash
cargo build --release --workspace
```

Run all tests:

```bash
cargo test --workspace
```

Check formatting:

```bash
cargo fmt --all -- --check
```

Run Clippy:

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

## CI and Releases

GitHub Actions runs formatting, Clippy, and workspace tests on pushes to `master` and pull requests targeting `master`.

Creating a `v*.*.*` tag triggers a release build. The workflow publishes:

- `rofi-search-linux-x86_64-gnu`
- `brightness-control-linux-x86_64-gnu`
- `remind-linux-x86_64-gnu`
- `remind-daemon-linux-x86_64-gnu`

Example:

```bash
git tag v0.2.0
git push origin master
git push origin v0.2.0
```

## Roadmap

- [ ] Add volume control.
- [ ] Improve search-engine configuration parsing.
- [ ] Support additional brightness backends.
- [ ] Add AArch64 Linux release builds.
- [ ] Improve Remind notification handling.
- [ ] Add additional Hyprland and Wayland utilities.

## Contributing

Bug reports, feature suggestions, and pull requests are welcome. Open an issue or submit a focused change through a pull request.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.

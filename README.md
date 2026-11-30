# HyprTools

**A collection of lightweight Linux desktop utilities written in Rust for Hyprland and Wayland workflows.**

HyprTools is a Cargo workspace containing small, independent utilities that replace common desktop shell scripts with Rust implementations.

## Tools

| Tool | Binary / Script | Description |
| --- | --- | --- |
| Rofi Search | `rofi-search` | Search the web or open URLs and IP addresses through Rofi. |
| Brightness Control | `brightness-control` | Adjust display brightness gradually through Rofi. |
| Remind | `remind`, `remind-daemon`, `remind-rofi.sh` | Add, list, and remove reminders with a Rofi interface and desktop notifications. |

## Requirements

- Linux
- Rust and Cargo (to build from source or use the Remind installer)
- Rofi for the Rofi-based tools
- `brightnessctl` for brightness control
- `jq` for the Remind Rofi interface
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

The repository includes an installer that builds Remind, installs its binaries, Rofi script and theme, and enables a user-level systemd service:

```bash
chmod +x remind_install.sh
./remind_install.sh
```

The installer places the script at `~/.config/hypr/scripts/remind-rofi.sh` and the theme at `~/.config/rofi/remind.rasi` (using `$XDG_CONFIG_HOME` if set). The daemon runs every five seconds and sends due reminders with `notify-send`.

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

It supports absolute and relative scheduling. The `remind-rofi.sh` script provides a graphical menu to add, list, and remove reminders.

### Use the Rofi interface

Run the script directly:

```bash
~/.config/hypr/scripts/remind-rofi.sh
```

The menu lets you add a reminder (after a duration or at a specific date and time), list reminders, or remove one. The installer copies the script and its Rofi theme into the locations above. If you installed the binaries manually, make sure `remind` is available at `~/.local/bin/remind`, and install the dependencies `rofi`, `jq`, and `notify-send`.

#### Add a Hyprland keyboard shortcut

The installer does **not** create a keybinding automatically. Add a bind to your Hyprland configuration (commonly `~/.config/hypr/hyprland.conf`) to launch the Rofi menu. For example, to open it with **Super + R**, add:

```ini
bind = $mainMod, R, exec, ~/.config/hypr/scripts/remind-rofi.sh
```

If your configuration does not define `$mainMod`, use `SUPER` directly:

```ini
bind = SUPER, R, exec, ~/.config/hypr/scripts/remind-rofi.sh
```

Choose a key combination that does not conflict with another bind in your config, then reload Hyprland or log out and back in for the change to take effect. Change `R` to another key if you prefer a different shortcut.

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
│       ├── assets/remind.rasi
│       ├── scripts/remind-rofi.sh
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

# rubycast

Linux desktop app for finding, pairing, and mirroring Android phones on your local network with **scrcpy**. Part of the rubyyard family.

[Türkçe README](README.tr.md)

## Features

- **Automatic local discovery**: browses mDNS (`_adb-tls-connect` / `_adb-tls-pairing`) alongside `adb devices -l` and merges Wi-Fi, USB, and recently used phones into one clean list.
- **Wireless pairing without the terminal**:
  - **QR code** (auto-renewed every 5 minutes; scan from Android's wireless debugging screen and rubycast pairs & connects automatically)
  - **6-digit pairing code** (detects the phone's pairing port over mDNS)
  - **Manual IP:port** (defaults to port `5555`)
- **Per-device scrcpy profiles**: resolution cap, frame rate, bitrate, codec (H.264 / H.265 / AV1), audio forwarding, screen-off, stay-awake, show touches, always-on-top, and video recording — saved immediately per device in `~/.config/rubycast/ayarlar.json`.
- **Live mirroring controls**: real-time FPS readout, automatic reconnect with backoff on dropped Wi-Fi, navigation & volume keys, one-click PNG screenshots (`~/Pictures/rubycast`), and file push to `/sdcard/Download` (drag-and-drop onto the window or send by path).
- **adb safety**: never runs `adb kill-server`, `adb reconnect`, `adb usb`, or `adb tcpip` (safe when your computer shares internet via USB tethering). Resolves a single `adb` binary and passes `ADB=<path>` to `scrcpy`.
- **Dark, light, and system themes** with `prefers-reduced-motion` support.

## Requirements

- **Linux desktop** (X11 or Wayland)
- **adb** (`android-tools`) — e.g. on Fedora: `sudo dnf install android-tools`
- **scrcpy** — provided by the Nix flake, or on Fedora: `sudo dnf install scrcpy`
- **Android 11+** for built-in Wireless debugging (QR / 6-digit code). Android 10 and older work over USB or manual IP.

## Development

The repository includes a Nix flake with Rust, Node 22, Tauri CLI, WebKitGTK libraries, and `scrcpy` (deliberately omitting `android-tools` so the system's single `/usr/bin/adb` is used):

```bash
npm install
nix develop -c npm run tauri dev
```

Type-checking and frontend build:

```bash
nix develop -c npm run check
nix develop -c npm run build
```

## License

AGPL-3.0-or-later.

## Credits

Colour palettes (shared with the RUBY launcher) follow the official colours of Everforest, Catppuccin, Gruvbox, Nord, Rosé Pine and Tokyo Night, all MIT licensed.

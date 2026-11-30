<p align="center">
  <img src="assets/phoenix_256.png" width="128" alt="Phoenix Logo" />
</p>

<h1 align="center">Phoenix</h1>

<p align="center">
  <strong>Local Web Development Environment Manager for Windows</strong><br/>
  Built in pure Rust (<code>egui</code> / <code>eframe</code>) — fast, lightweight, 1:1 Laragon-compatible workflow.
</p>

---

## Screenshot

<p align="center">
  <img src="assets/screenshot.png" width="720" alt="Phoenix UI Screenshot" />
</p>

## Features

- **Service Manager**: Start/stop **Apache**, **MySQL**, **Mailpit** (plus Nginx, PHP, Redis, Memcached) silently without terminal popups.
- **Auto Version Detection**: Automatically scans `C:\phoenix\bin\<service>\` to display installed binary versions.
- **Auto Virtual Hosts**: Generates `.conf` files and updates Windows `hosts` entries (`<project>.test`) on Start All.
- **Quick Actions**: One-click **Start All / Stop All**, **Web**, **Database** (phpMyAdmin), **Terminal**, and **Root**.
- **System Tray & Preferences**: Windows System Tray icon, port configuration, Quick App generator, and Path Variables manager.

## Installation (Windows)

1. Download `Phoenix-v1.0.0-win64.zip` from [Releases](../../releases).
2. Extract and run `install.bat` to install `phoenix.exe` to `C:\phoenix\` and create Desktop & Start Menu shortcuts.

## Build from Source

```powershell
cargo build --release
```

## License

This project is licensed under the [MIT License](LICENSE).

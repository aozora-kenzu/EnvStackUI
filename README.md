<div align="center">

<img src="src-tauri/icons/128x128.png" alt="EnvStackUI Logo" width="96" height="96" />

<h1>EnvStackUI (v1.2.0)</h1>

<p><strong>Portable Local Web Stack &amp; Multi-Runtime Manager for Windows</strong><br />
Built with <strong>Rust</strong> + <strong>Tauri v2</strong> + <strong>React</strong> &middot; Zero-install portable .exe &middot; IoskeleyMono &amp; Ubuntu Sans typography</p>

<p>
  <a href="https://github.com/aozora-kenzu/EnvStackUI/actions/workflows/ci.yml"><img src="https://badges.botsec.dev/github/actions/workflow/status/aozora-kenzu/EnvStackUI/ci.yml?logo=githubactions&amp;logoColor=white" alt="CI" /></a>
  <a href="https://github.com/aozora-kenzu/EnvStackUI/actions/workflows/release.yml"><img src="https://badges.botsec.dev/github/actions/workflow/status/aozora-kenzu/EnvStackUI/release.yml?logo=githubactions&amp;label=release&amp;logoColor=white" alt="Release build" /></a>
  <a href="https://github.com/aozora-kenzu/EnvStackUI/releases"><img src="https://badges.botsec.dev/github/v/release/aozora-kenzu/EnvStackUI?logo=github&amp;logoColor=white" alt="Release" /></a>
  <a href="https://github.com/aozora-kenzu/EnvStackUI/commits/main"><img src="https://badges.botsec.dev/github/last-commit/aozora-kenzu/EnvStackUI?logo=github&amp;logoColor=white" alt="Last commit" /></a>
</p>

<p>
  <a href="LICENSE"><img src="https://badges.botsec.dev/github/license/aozora-kenzu/EnvStackUI?logo=github&amp;logoColor=white" alt="License" /></a>
  <a href="https://github.com/aozora-kenzu/EnvStackUI/releases"><img src="https://badges.botsec.dev/github/downloads/aozora-kenzu/EnvStackUI/total?logo=github&amp;logoColor=white" alt="Total downloads" /></a>
  <img src="https://badges.botsec.dev/badge/Windows-10%2F11-0078D4" alt="Windows 10/11" />
  <img src="https://badges.botsec.dev/badge/Rust-DEA584?logo=rust&amp;logoColor=white" alt="Rust" />
  <img src="https://badges.botsec.dev/badge/Tauri-v2-24C8DB?logo=tauri&amp;logoColor=white" alt="Tauri v2" />
</p>

<p>
  <a href="https://t.me/AozoraKZ"><img src="https://badges.botsec.dev/badge/Telegram-2CA5E0?logo=telegram&amp;logoColor=white" alt="Telegram" /></a>
  <a href="mailto:aozora@botsec.dev"><img src="https://badges.botsec.dev/badge/Email-D14836?logo=gmail&amp;logoColor=white" alt="Email" /></a>
  <a href="https://botsec.dev"><img src="https://badges.botsec.dev/badge/Website-58a6ff?logo=googlechrome&amp;logoColor=white" alt="Website" /></a>
</p>

[**Download Portable `.exe` (Latest Release)**](https://github.com/aozora-kenzu/EnvStackUI/releases/latest)

</div>

---

## Overview

**EnvStackUI** is a fast, clean, zero-nag, 100% portable `.exe` — manage **Apache**, **Nginx**, **PHP**, **MariaDB / MySQL**, **PostgreSQL**, **Redis**, **Mailpit**, local HTTPS virtual hosts, and multi-runtime toolchains from one sleek desktop workspace.

---

## Highlights

- **100% Portable & Zero Nag** — Single standalone `.exe` (~18 MB) with zero startup white flash. No installer, no license popups, no background bloat, no OS pollution.
- **1-Click Self-Update** — Built-in **Update & Restart** replaces the executable in-place with automatic PE & SHA-256 checksum verification and rollback safety.
- **Active Stack Selector (`Choose Services`) & Unified Ports (`80 / 443`)** — Pick **Apache**, **Nginx**, or **None** as your active web server without port collisions, selectively enable optional services (**MariaDB / MySQL**, **PostgreSQL**, **Redis**, **Mailpit**), and let **PHP FastCGI** appear automatically whenever needed. Includes pre-start config syntax validation (`httpd -t` / `nginx -t`), stale-worker port cleanup, and **Create / Delete Database** modals.
- **Per-Project PHP Version Pinning** — Assign a dedicated PHP version per virtual host in **Sites** (persisted via `.envstackrc` + `envstack.json`), backed by isolated FastCGI worker ports and matching Portable Terminal `PATH`.
- **One-Click PHP Extensions & Xdebug** — Toggle PHP extensions (`gd`, `intl`, `zip`, `curl`, `xdebug`, etc.) inside `etc/php/php.ini` cleanly without manual editing.
- **Auto Virtual Hosts, Linked Projects & Local HTTPS (`*.test`)** — Watches `www/`, auto-seeds a built-in EnvStackUI landing page (`www/index.php`), lets you link external project folders outside `www/`, auto-detects `/public`, generates Nginx & Apache configs, issues trusted local TLS certificates via **EnvStackUI Local Dev CA**, and supports both Windows `hosts` sync and one-click **Wildcard DNS (`*.test` + subdomains via Windows NRPT)** with non-blocking On-Demand UAC.
- **Live Mailpit Email Popup & Automatic Log Tabs** — Native desktop popup notification when Mailpit receives local email (click to open in Web UI), plus an automatic **Live Log Viewer** that hides empty logs by default and reveals new tabs as services write output.
- **Online Package Manager (Including PortableGit + `.7z`)** — Browse and install official builds of **PHP**, **Node.js**, **Python**, **Nginx**, **Apache**, **MariaDB**, **PostgreSQL**, **Redis**, **Go**, **Git (PortableGit + Git Bash)** via native pure-Rust 7z-SFX extraction, **Mailpit**, **Composer**, and **Adminer** with live download speed, ETA, file sizes, smart filters, and uninstall support — or import any `.zip` / `.tar.gz` / `.7z` archive.
- **CLI (`envstack`) & Built-in MCP Server** — Manage sites, PHP version pins, logs, and databases from the terminal (`envstack status`, `envstack sites`, `envstack pin`, `envstack db`), or connect AI coding agents via `envstack-ui.exe mcp` over stdio JSON-RPC.
- **Multi-Runtime Portable Terminal, Isolated Git Bash & Per-Runtime `PATH`** — Launch Windows Terminal, PowerShell, Git Bash (always prioritizing EnvStackUI's portable Git even if omitted from Windows `PATH`), or CMD, and toggle individual runtimes directly into `HKCU` User `PATH` with per-runtime **`+ PATH` / `✓ PATH`** controls.
- **Auto-Hosted Modern Adminer** — One-click redesigned dark/light **Adminer** (`/__adminer`) synced with your chosen EnvStackUI fonts & scale, plus passwordless loopback (`127.0.0.1` / `::1`) local development login and external DB client launching (HeidiSQL / DBeaver / TablePlus).
- **Bilingual, Custom Typography & Dual Theme** — Switch cleanly between **English** / **Bahasa Indonesia**, **One Dark** / **One Light**, custom UI & monospace fonts (**Ubuntu Sans**, **IoskeleyMono**, etc.), `Ctrl+K` Command Palette, Custom Context Menu, Single-Instance protection, and built-in GitHub Update Checker.

---

## Screenshots

### Environment Overview
![EnvStackUI Overview](screenshots/overview.png)

### Active Stack Selector & Core Services
![EnvStackUI Core Services](screenshots/services.png)

### Virtual Hosts & Local SSL
![EnvStackUI Virtual Hosts and SSL](screenshots/sites.png)

### Multi-Runtime Switcher, Terminal Launcher & Per-Runtime PATH
![EnvStackUI Runtimes and PATH](screenshots/runtimes.png)

### Portable Package Manager (Including PortableGit + Git Bash)
![EnvStackUI Package Manager](screenshots/packages.png)

### Automatic Live Log Viewer
![EnvStackUI Logs](screenshots/logs.png)

### Typography, Theme & Settings
![EnvStackUI Settings](screenshots/settings.png)

### About & Auto Update Checker
![EnvStackUI About Modal](screenshots/about.png)

---

## Portable Setup & Directory Layout

1. Download **`EnvStackUI-v1.2.0-win-x64-portable.exe`** (or **`EnvStackUI-v1.2.0-win-x64-portable.zip`**) from [**GitHub Releases**](https://github.com/aozora-kenzu/EnvStackUI/releases/latest).
2. Place it in any portable folder (for example `D:\Apps\EnvStackUI\EnvStackUI.exe`) and run it — no installation required.
3. On first launch, EnvStackUI automatically creates its portable directory layout alongside the executable:

```text
EnvStackUI/
├── EnvStackUI.exe
├── envstack.json
├── bin/          # Portable binaries (nginx, apache, php, mysql, postgres, redis, mailpit, node, python, go, git, composer)
├── etc/          # Auto-generated Nginx, Apache, PHP, MySQL, Redis configs & local SSL certificates
├── www/          # Document root for auto virtual hosts (*.test)
├── data/         # Persistent MariaDB / MySQL, PostgreSQL, and Redis data files
├── logs/         # Application and service logs
├── tmp/          # Temporary archives, updates, and cached package lists
└── usr/          # Bundled utilities (Adminer)
```

4. Install runtimes from the **Packages** tab (or link an existing folder via **Services → Link Binary Folder**), select your active web server and services via **Choose Services**, then click **Start All**.

### Requirements

- **OS**: Windows 10 / Windows 11 (64-bit)
- **Runtime**: Microsoft Edge WebView2 Runtime (pre-installed on Windows 10/11)

---

## Build, Test & Publish from Source

### Prerequisites

- **OS**: Windows 10 / Windows 11 (64-bit)
- **Node.js**: 20+
- **Rust**: Stable toolchain with MSVC Build Tools (`x86_64-pc-windows-msvc`)
- **WebView2**: Microsoft Edge WebView2 Runtime

### Commands

```bash
git clone https://github.com/aozora-kenzu/EnvStackUI.git
cd EnvStackUI
npm install

# Run in development mode
npm run tauri dev

# Build standalone portable .exe
npm run build:portable

# Run Rust unit tests
cd src-tauri && cargo test
```

---

## Credits & Third-Party Sources

EnvStackUI bundles or connects to the following open-source projects, typography assets, and official package distributions:

- **Application Shell & UI**: [Tauri v2](https://v2.tauri.app/), [Rust](https://www.rust-lang.org/), [React](https://react.dev/), [Tailwind CSS](https://tailwindcss.com/), and [Lucide Icons](https://lucide.dev/).
- **Bundled Typography**:
  - [**IoskeleyMono**](https://github.com/ahatem/IoskeleyMono/) — Monospace & code font bundled for UI code views and Adminer.
  - [**Ubuntu Sans**](https://github.com/canonical/Ubuntu-Sans-fonts) via [**Fontsource**](https://fontsource.org/fonts/ubuntu-sans) (`@fontsource-variable/ubuntu-sans`) — Variable sans-serif UI font.
- **Official Package & Runtime Upstreams** (downloaded on-demand in **Packages**):
  - [PHP for Windows](https://windows.php.net/), [Apache Lounge](https://www.apachelounge.com/), [Nginx](https://nginx.org/), [MariaDB](https://mariadb.org/), [PostgreSQL Binaries](https://github.com/theseus-rs/postgresql-binaries), [Redis for Windows](https://github.com/redis-windows/redis-windows), [Node.js](https://nodejs.org/), [Python Standalone Builds](https://github.com/astral-sh/python-build-standalone), [Go](https://go.dev/), [Git for Windows (`PortableGit`)](https://github.com/git-for-windows/git), [Composer](https://getcomposer.org/), [Mailpit](https://github.com/axllent/mailpit), and [Adminer](https://github.com/vrana/adminer).

---

## Support & Links

- **Developer:** Aozora Kenzu
- **Organization:** AKZ Team
- **Email:** [aozora@botsec.dev](mailto:aozora@botsec.dev)
- **Website:** [https://botsec.dev](https://botsec.dev)
- **Telegram:** [@AozoraKZ](https://t.me/AozoraKZ)
- **Repository:** [aozora-kenzu/EnvStackUI](https://github.com/aozora-kenzu/EnvStackUI)

---

## License

EnvStackUI is open-source software licensed under the [MIT License](LICENSE).

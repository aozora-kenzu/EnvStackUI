# Changelog

All notable changes to **EnvStackUI** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.2.0] - 2026-12-02

### Highlights
- **Active Stack & Exclusive Web Server Selector (`Choose Services`)** — Pick **Apache**, **Nginx**, or **None** on unified `80 / 443` HTTP/HTTPS ports with zero port collisions, and toggle optional services (**MariaDB/MySQL**, **PostgreSQL**, **Redis**, **Mailpit**) cleanly while auto-showing PHP FastCGI only when needed.
- **Portable Git & Native 7z Extraction** — Browse and install **PortableGit + Git Bash** (`git-for-windows/git`) directly in **Packages** powered by a pure-Rust `.7z` / `.7z.exe` SFX extractor (`sevenz-rust2`), plus a **Git Bash** terminal launcher that always isolates and prioritizes EnvStackUI's portable Git.
- **Per-Runtime Windows User PATH Toggles** — Add or remove individual active runtimes (**PHP**, **Node.js**, **Composer**, **Git**, **Python**, **Go**) directly in **Runtimes & PATH** without touching other tools or overwriting manual entries.
- **Custom Typography & Redesigned Adminer Theme** — Switch UI fonts (**Ubuntu Sans**, **Inter**, **IoskeleyMono**, **System**) and monospace fonts (**IoskeleyMono**, **Cascadia**, **JetBrains Mono**, **Consolas**) with 3 scale presets in **Settings**, synced automatically with a modern dark/light **Adminer** UI and passwordless loopback local login.
- **Delete Database Modal & Automatic Logs Tabs** — Safely drop databases from **Services**, enjoy automatic non-empty log tabs (with an optional *Show empty logs* toggle), and launch instantly without a startup white flash.

### Added
- **Choose Services Panel**: Exclusive Web Server selector (`apache` | `nginx` | `none`) and multi-select checkboxes for optional stack services persisted in `envstack.json`, automatically stopping deselected servers and regenerating virtual hosts.
- **Delete Database Modal (`DeleteDbModal`)**: Accessible alongside **Create Database** on MariaDB/MySQL and PostgreSQL service rows, listing existing databases with interactive click-to-select, inline confirmation warning, and protection against system schemas.
- **Portable Git Package Installer & `.7z` Support**: Live release fetcher for `git-for-windows/git` (`PortableGit-*-64-bit.7z.exe`), pure-Rust 7z/SFX offset extraction with automatic cleanup on failure, and `.7z` / `.7z.exe` file support in Custom URL/Archive imports.
- **Per-Runtime PATH Controls**: Individual `+ PATH` / `✓ PATH` toggle buttons on every runtime card in **Runtimes & PATH** (`toggle_runtime_user_path`).
- **Custom Font & Typography Settings**: Bundled `IoskeleyMono` and `@fontsource-variable/ubuntu-sans`, font scale selector (`Compact 12px` / `Default 13px` / `Comfortable 14px`), and live preview synchronized into Adminer's generated `adminer.css` (`EnvStackUI-Adminer-Theme-v4`).
- **Passwordless Local Adminer Login Plugin**: Auto-generated `adminer-plugins.php` permitting empty-password local development logins strictly on loopback addresses (`127.0.0.1` / `::1`).
- **Automatic Non-Empty Logs Tabs**: Hides empty or uncreated log files by default, refreshes the tab list automatically as services write output, and adds a **Show empty logs** checkbox toggle.

### Improved
- **Unified Web Server Ports (`80 / 443`)**: Migrated legacy default `8080 / 8443` Nginx ports to unified `Web HTTP` and `Web HTTPS` port settings shared cleanly by Apache and Nginx.
- **Isolated Git Bash Launcher**: Prioritizes EnvStackUI-installed portable Git (`bin/git/`) ahead of system or manual `PATH` installations inside **Git Bash** sessions.
- **Sidebar & Startup Polish**: Hidden-until-ready dark main window eliminating startup white flash, vertical 3-row Quick Actions (`Start All` / `Restart All` / `Stop All`) with `Start All` disabled while services run, and smooth sidebar hover underline transitions.

### Fixed
- **Apache Windows Child-Worker & Restart Bug**: Fixed `stop_service` terminating the parent process before `taskkill /T /F`, eliminating orphaned `httpd.exe` workers holding `0.0.0.0:80` (`AH00072`), and ensured **Restart All** always includes the active web server stack.
- **Nginx Multi-Worker Port Conflict**: Switched Windows `nginx.conf` to `worker_processes 1`, added graceful `nginx -s stop`, cleaned all listening worker PIDs on port `80/443`, and ensured switching web servers stops inactive/errored server processes.
- **Apache `localhost` Virtual Host Routing**: Placed `localhost` `<VirtualHost>` entries before `IncludeOptional sites-enabled/*.conf` so `http://localhost/__adminer/` always serves EnvStackUI's built-in landing page and Adminer rather than the first virtual host alphabetically.
- **Adminer 6.3.1 Styling**: Fixed `#lang` dropdown overlapping the Adminer sidebar title, cleanly aligned the login card checkbox/button row, and themed the `Ctrl+K` quick-jump popup.

## [1.1.0] - 2026-11-28

### Added
- **Per-Project PHP Version Pinning**: Pin a specific PHP version per site in the **Sites** tab (persisted via `.envstackrc` + `envstack.json`), with isolated `php-cgi` FastCGI workers, per-version `.ini` configs, Apache `mod_proxy_fcgi` routing, and matching Portable Terminal `PATH`.
- **1-Click Create Database**: Dedicated **Create Database** modal accessible from **Services** and **Sites** for MariaDB/MySQL and PostgreSQL with strict identifier validation.
- **PostgreSQL & Redis Support**: Native portable lifecycle management, default port config (`5432` / `6379`), data/config initialization, graceful shutdown, log viewing (`postgres-error.log` / `redis.log`), and online package catalog installers.
- **Built-in `envstack` CLI Mode & MCP Server**: Manage sites, PHP pins, logs, and databases via CLI (`status`, `sites`, `link`, `unlink`, `pin`, `logs`, `db`), or connect AI coding agents via `envstack-ui.exe mcp` over stdio JSON-RPC.
- **Open-Source Infrastructure & CI/CD**: Added GitHub Actions CI & automated Windows portable Release workflows, `CONTRIBUTING.md`, issue/PR templates, `.gitattributes`, and `.editorconfig`.

### Changed
- Transitioned EnvStackUI to Open-Source under the **MIT License**.

## [1.0.2] - 2026-11-27

### Added
- **1-Click Self-Replacing Updater ("Update & Restart")**: Downloads release binaries directly beside `envstack-ui.exe` as `.update.tmp` instead of leaving files in `%TEMP%`.
- Automatic Windows PE (`MZ`/`PE`) header check and SHA-256 verification against `checksums.txt`.
- Atomic rename swap with `.old` backup and automatic rollback on swap/launch failure, plus startup cleanup of leftover `.old` / `.update.tmp` files.
- In-app update notification banner alongside the About modal updater.

## [1.0.1] - 2026-11-26

### Added
- Apache as default HTTP/HTTPS service (`80 / 443`) with `combined` `LogFormat`, `ProxyFCGISetEnvIf`, and **Restart All** button across Sidebar, Overview, Command Palette, Tray, and Context Menu.
- **One-Click PHP Extensions & Xdebug Manager** inside Services for toggling `etc/php/php.ini` extensions without manual edits.
- **Linked Projects** support to register external project folders outside `www/` without moving files.
- **Wildcard DNS (`*.test` + subdomains)** via Windows NRPT + built-in local DNS responder using Base64 UTF-16LE `-EncodedCommand` for reliable UAC elevation.
- Non-blocking async UAC/service operations, pre-start config syntax validation (`httpd -t` / `nginx -t`), and port-conflict holder diagnostics.

## [0.1.0] - 2026-11-26

### Added
- Initial public portable release of **EnvStackUI** (Windows 10/11 x64).
- Core service orchestration for Apache, Nginx, PHP FastCGI, MariaDB/MySQL, and Mailpit with live Mailpit email toast notifications.
- Auto-generated local virtual hosts (`*.test`), local Dev CA & per-site TLS certificates, and Windows `hosts` synchronization.
- Online Portable Package Manager (PHP, Node.js, Python, Nginx, Apache, MariaDB, Go, Mailpit, Composer, Adminer) and external toolchain linking.
- Bilingual UI (English / Bahasa Indonesia), One Dark / One Light themes, Command Palette (`Ctrl+K`), Portable Terminal launcher, and System Tray support.

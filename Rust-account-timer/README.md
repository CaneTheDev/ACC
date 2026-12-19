# New Account Timeout (Rust + Slint)

A lightweight, native Windows utility for managing multiple accounts with automatic reset timers, written in **Rust** with **Slint** (Fluent theme) and **bundled SQLite**.

## Key Differences from the C# Version
- **Single native `.exe`** with zero external runtime dependencies (.NET / WinAppSDK not required)
- **Statically bundled SQLite engine** (`rusqlite` with `bundled` feature)
- **Separate database**: `%LocalAppData%\AccountTimer\rust-accounts.db` (does not touch the C# `accounts.db`)
- **Tiny disk size & RAM usage** with instant cold launch

## Features
- Multiple account lists with a collapsible sidebar
- Countdown timers with auto-refreshing status (every minute)
- Global and per-account reset durations (1 week, 2 weeks, 1 month, or custom 1–365 days)
- Instant search that automatically clears and returns to the main list after any action
- Sort by Default, Name, Suspension, Availability, or Status (ascending / descending)
- Suspend / unsuspend, cancel, reset, copy email, bulk delete
- Light / dark Fluent theme following Windows
- Safe `PRAGMA user_version` SQLite migrations with automatic backup before upgrading

## Scripts
- `.\dev.ps1` — Build debug and launch
- `.\build.ps1` — Build debug only
- `.\bundle.ps1` — Build optimized release `.exe` and Inno Setup installer/updater (`dist\AccountTimer-Rust-Setup-<version>.exe`)

## Versioning & Upgrades
1. Bump `VERSION` (e.g. `0.1.0` → `0.2.0`).
2. Add any new table/column migration to `MIGRATIONS` in `src/db.rs`.
3. Run `.\bundle.ps1`.
4. Running the new installer automatically switches to **Update** mode and preserves `%LocalAppData%\AccountTimer\rust-accounts.db`.

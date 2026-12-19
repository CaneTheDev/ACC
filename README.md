# Account Timer

A lightweight Windows desktop utility for managing multiple accounts with automatic reset timers.

This repository contains two complete implementations side by side so you can compare them directly:

- **[`Csharp-accounts-timer/`](./Csharp-accounts-timer/)** — C# + .NET + WinUI 3 (legacy / reference version)
- **[`Rust-account-timer/`](./Rust-account-timer/)** — Rust + Slint (Fluent theme) + bundled SQLite (**recommended**)

## Screenshots

| Rust + Slint *(Recommended)* | C# + WinUI 3 |
| :---: | :---: |
| ![Rust + Slint UI](./images/Rust.png) | ![C# + WinUI 3 UI](./images/Csharp.png) |

## Why We Migrated to Rust

Account Timer is a **passive utility** — it sits on disk and runs in the background to track cooldowns. For a utility like this, we can't afford bloated storage footprints or heavy RAM usage.

Switching from **C# + WinUI 3** to **Rust + Slint** delivered massive real-world improvements with **zero external runtime dependencies** and a clean Fluent UI that closely matches Windows 11:

| Metric | C# + WinUI 3 *(self-contained + R2R)* | Rust + Slint *(static native)* | Improvement |
| :--- | ---: | ---: | ---: |
| **Installer (`dist\`)** | 54.83 MB | **6.50 MB** | **8.4× smaller** (-88%) |
| **Installed app size** | 222.57 MB | **10.95 MB** | **20.3× smaller** (-95%) |
| **SQLite database** | 20.0 KB (`accounts.db`) | **20.0 KB** (`rust-accounts.db`) | Same |
| **Total local footprint** | **222.59 MB** | **10.97 MB** | **20.3× smaller** |
| **Idle RAM (measured)** | ~55 MB | **~37 MB** | **-33%** |
| **Inno Setup compile** | 96.5 s | **6.4 s** | **15× faster** |
| **External dependencies** | None (bundled .NET + WinAppSDK) | **None (single native `.exe`)** | — |
| **UI look & feel** | Native WinUI 3 + Mica | Fluent theme (light/dark, matches Windows 11) | Comparable |

### Important Note About Rust Performance (Dev vs Release)
- **Development build (`.\dev.ps1`)**: Compiled without optimizations (`opt-level = 0`), so UI scrolling can feel noticeably laggy.
- **Release build (`.\release.ps1` / `.\bundle.ps1`)**: Compiled with full LTO optimizations into a single **10.95 MB** native `.exe` — startup is instant and scrolling is silky smooth.

An optional **FPS counter** is available inside **Settings → Show FPS counter** (disabled by default).

## Quick Start

### Rust + Slint (Recommended)
```powershell
cd Rust-account-timer
.\dev.ps1      # Quick debug build & launch (may feel laggy)
.\release.ps1  # Optimized 10.95 MB native release build & launch
.\bundle.ps1   # Build standalone Inno Setup installer/updater (6.50 MB)
```

Database location: `%LocalAppData%\AccountTimer\rust-accounts.db`

### C# + WinUI 3
```powershell
cd Csharp-accounts-timer
.\dev.ps1      # Debug build & launch
.\publish.ps1  # Publish Release build
.\bundle.ps1   # Build Inno Setup installer/updater
```

Database location: `%LocalAppData%\AccountTimer\accounts.db`

## Versioning & Safe Upgrades
Both apps use a single `VERSION` file as the source of truth and **Inno Setup** installers that:
- Detect existing installations and switch automatically to **Update** mode
- Preserve the user's SQLite database across installs, updates, and uninstalls
- Automatically back up the database and apply additive `PRAGMA user_version` migrations when new tables or columns are added

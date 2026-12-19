# Account Timer

A clean Windows 11 desktop application built with **WinUI 3** for managing multiple accounts with automatic reset timers.

## What It Does

Account Timer helps you track multiple accounts for any service or platform. Set a timer for each account to know exactly when it becomes available again after use.

Perfect for managing:
- Trial accounts with cooldown periods
- Rate-limited service accounts
- Rotating social media accounts
- Any accounts with time-based restrictions

## Features

- **Native Windows 11 UI** - Built with WinUI 3, Mica backdrop, custom title bar, and Segoe Fluent Icons
- **Multiple Account Lists** - Organize accounts into separate lists with a collapsible sidebar
- **Countdown Timers** - Track when each account becomes available
- **Flexible Duration** - Set global or per-account reset periods (1 week, 2 weeks, 1 month, or custom)
- **Suspend/Resume** - Pause or suspend accounts when needed
- **Status Tracking** - See at a glance which accounts are available, running, or suspended
- **Local SQLite Storage** - Persists lists and timers in `%LocalAppData%\AccountTimer\accounts.db`

## Requirements

- Windows 10 (1809+) or Windows 11
- .NET 8.0 Runtime

## Building from Source

```powershell
dotnet build -c Debug -p:Platform=x64 -r win-x64
```

Or use the included scripts:
- `.\dev.ps1` - Restore, build, and launch (logs to `logs\build.log` and `logs\error.log`)
- `.\build.ps1` - Fast incremental build
- `.\run.ps1` - Launch last build
- `.\publish.ps1` - Publish optimized self-contained + ReadyToRun Release build
- `.\bundle.ps1` - Publish and build the standalone Windows Installer/Updater (`dist\AccountTimer-Setup-<version>.exe`) using Inno Setup

## Versioning & Upgrades

1. Bump the version in `VERSION` (e.g. `0.1.0` → `0.2.0`).
2. If you add new SQLite tables or columns, append a new migration in `Data/DatabaseMigrator.cs`. Existing user databases are automatically backed up and upgraded in place without losing data.
3. Run `.\bundle.ps1`.
4. Running the new `AccountTimer-Setup-0.2.0.exe` on a machine with `0.1.0` installed automatically switches to **Update** mode and preserves `%LocalAppData%\AccountTimer\accounts.db`.

## License

MIT

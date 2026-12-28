# Pack Guardian — native Rust rebuild

This branch begins the migration from Electron to a native Rust desktop application.

## Architecture

- `apps/desktop`: native desktop UI built with eframe/egui (no Electron, Tauri, or embedded webview).
- `crates/policy-engine`: shared versioned policy model, domain validation, normalization, and tests.
- `extension/`: existing Chromium Manifest V3 extension remains JavaScript because Chromium extension service workers and browser APIs are JavaScript-based.
- `crates/enterprise-control`: tenant/member/device models, role-based permissions, scoped device-action authorization, and hash-chained audit events.
- Future Rust crates: authenticated local policy service, sync client, platform enforcement adapters, and signed updater.

## Current milestone

- Native Rust desktop shell and local policy editor.
- Reads and writes a version-1 `policy.json` compatible with the existing extension's domain/category field names.
- Domain inputs are normalized and validated; URL strings and wildcard patterns are rejected.
- Existing Electron files are intentionally retained during migration.
- No operating-system restrictions are installed or changed by this milestone.

## Build

Install Rust (stable) and the platform's native GUI build prerequisites, then run:

```sh
cargo test --workspace
cargo run -p pack-guardian-desktop
```

## Enterprise management foundation

See `ENTERPRISE_CONTROL.md` for roles, tenant boundaries, device lifecycle, the limited device-action allowlist, and audit design. These are domain models and authorization checks only; they are not yet connected to a login system, network API, remote agent, or production database.

## Important limitations

This is a migration foundation, not a complete protection product yet. The category toggles are policy settings only; they do not provide a category database. The desktop app does not yet enforce browser, DNS, or application restrictions. The extension is not yet synchronized to the new Rust app. Those require separately tested adapters and a secured local IPC protocol.

Existing organization-managed or school-managed controls must remain authoritative. Policy discovery remains read-only; Pack Guardian must not disable or bypass another administrator's controls.

## Target platforms

The first Rust build matrix will validate Linux x64 and Windows x64. Windows x86 (32-bit) remains a required compatibility investigation and will not be advertised until the complete GUI dependency chain and installer are built and tested on a real x86 target.

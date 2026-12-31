# MivaVa

A desktop personal vault and organizer. MivaVa keeps your profile, contacts, gift ideas, lists, linked accounts, and visual themes in a local database without requiring a cloud backend.

## Features

- **Profile Management**: Edit personal details (full name, display name/handle, email, phone, date of birth, location, bio), toggle compact mode and auto-lock preferences, and persist changes to SQLite.
- **Animated & Static Avatars**: Supports PNG, JPG, JPEG, WebP, and animated GIF profile avatars via a custom frame-by-frame `GifAvatarPlayer` backed by `image` and `slint::Timer`.
- **Detailed Contacts Directory**: Add, edit, search, and remove contacts inside a split view with a dedicated modal (`ContactModal`), storing per-contact `email`, `phone`, `birthday`, `note`, and `avatar_path`.
- **Gifts & Lists Tracking**: Manage gift ideas and custom vault lists with completion toggles and automatic counter/activity synchronization.
- **Accounts & JSON Snapshots**: Store GitHub handle, primary email, and sync mode (`Local only` or `Vault snapshot`) in `app_settings`, unlink GitHub, and export `snapshot.json` alongside the database.
- **Theme Presets**: Switch between five built-in themes (`Graphite`, `Slate Ice`, `Sand Light`, `Forest Night`, `Crimson Dusk`) with instant UI updates and persistence.

## Storage & Migrations

MivaVa stores its local SQLite database at:

* **Linux / macOS**: `~/.local/share/mivava/vault.db`
* **Windows**: `%APPDATA%\MivaVa\vault.db` (fallback: `./vault.db`)

Schema initialization in `Storage::migrate` creates `profile`, `contacts`, `gifts`, `list_items`, and `app_settings`, and runs `PRAGMA table_info` checks to safely add `email`, `phone`, `birthday`, `note`, and `avatar_path` columns to existing `contacts` tables. JSON exports are written to `snapshot.json` in the same directory as `vault.db`.

## Getting Started

### Prerequisites

* Rust toolchain (`cargo`, `rustc`)
* Native file dialog dependencies required by `rfd` on your OS

### Run

```bash
cargo run

```

### Build (Release)

```bash
cargo build --release
```

# Working on the Rust port

## Build on Windows

On the `rust-port` branch, open MSYS2 UCRT64 with Rust, GCC and windres installed. From the repository root, run

```sh
cargo build --release --locked --manifest-path Sources/Cargo.toml
```

The default output is `Sources/target/release/Quitter.exe`. Building it leaves your installed copy untouched. For tests and the WiX installer, follow the [Windows build and test instructions](Sources/BUILD.md) from the Sources directory. Installing the Rust MSI replaces the Qt version on that Windows account.

Compare against Quitter 2.13.1 on a separate test account with the same rules, app icons, delays and Windows display settings. Render the main window and settings in both languages and both themes at 100%, 125%, 150% and 200%. The automated test checks the presence of text at all four scales. The image export uses English at 200%.

Exercise the app picker, alert dialogs, keyboard shortcuts, drag and drop, reordering, per-app timers, pause and startup. Use disposable test windows for close requests. Test migration, cancellation and rollback with synthetic profiles before any upgrade. Never commit user settings or personal screenshots.

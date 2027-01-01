# Working on the Rust port

## Build on Windows

Follow the [Windows build and test instructions](Sources/BUILD.md) from the Sources directory. Keep the existing installation and profile untouched while comparing the two builds.

The reference images in [.github](.github) show Quitter 2.13.1 in English. Compare the same rules, app icons, delays and countdowns under matching Windows display settings. Render the main window and settings in both languages and both themes at 100%, 125%, 150% and 200%. The automated test checks the presence of text at all four scales. The image export uses English at 200%.

Exercise the app picker, alert dialogs, keyboard shortcuts, drag and drop, reordering, per-app timers, pause and startup. Use disposable test windows for close requests. Test migration, cancellation and rollback with synthetic profiles before any upgrade. Never commit user settings or personal screenshots.

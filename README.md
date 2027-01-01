# Quitter

Quitter minimizes or closes Windows apps after a period of inactivity. Set a timer for each app. Switch back to an app and its timer resets.

![Quitter 3 on Windows 11 with separate timers for each app. Chrome is minimized after 15 minutes, while Terminal is protected from closing.](.github/images/quitter-windows.png)

## Downloads for Windows 11

**The Rust installer replaces Quitter 2.13.1 on the same Windows account.** Use a separate test account if you want to keep your current installation.

- **[Download Quitter 3.0.0-alpha.1 for Windows](https://github.com/Spleeen/Quitter/releases/download/v3.0.0-alpha.1/Quitter-3.0.0-alpha.1.msi)** — Rust and native Windows controls. [Release notes and installation details](https://github.com/Spleeen/Quitter/releases/tag/v3.0.0-alpha.1)
- [Download Quitter 2.13.1](https://github.com/Spleeen/Quitter/releases/download/v2.13.1/Quitter.2.13.1.msi) — the previous version, built with Qt. [Release notes](https://github.com/Spleeen/Quitter/releases/tag/v2.13.1)

Tested on Windows 11 Insider Preview, build 26200.5622. The minimum Windows version hasn’t been confirmed.

## Add an app

Drag a shortcut onto the list or click **+** to pick an app. Set the **Delay**, then choose what happens when the timer runs out.

- **Minimize** leaves the app open on the taskbar. Some apps also support the notification area.
- **Close** asks the app to close its window. It can still prompt you to save your work.

Press **F2** to change the delay for the selected apps. Use **Pause all rules** to keep your windows in place during a presentation.

## Choose which apps to manage

By default, Quitter adds eligible apps that use at least 500 MB of RAM and minimizes them after 10 minutes of inactivity. Change either value under **Settings** → **New apps**.

To manage the list yourself, uncheck **Automatically add apps with high memory use**. Your existing rules stay in place.

**In development** — The [Qt Quick preview](https://github.com/Spleeen/Quitter/tree/qt-quick#qt-quick-preview) pairs the Rust engine with a new interface. Try it on Windows without changing your rules. The download above still ships alpha.1.

## Source code

The [rust-port branch](https://github.com/Spleeen/Quitter/tree/rust-port) contains the Rust version with Win32 controls. The `main` branch still contains the C++ and Qt sources for 2.13.1.

[Report an issue](https://github.com/Spleeen/Quitter/issues) | [Build Quitter in Rust](https://github.com/Spleeen/Quitter/blob/rust-port/CONTRIBUTING.md#build-on-windows) | [Build the Qt version](CONTRIBUTING.md#build-on-windows)

## License

Quitter source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Quitter may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD_PARTY.md).

# Quitter

> **Local Rust preview (3.0.0-alpha.1).** The download and reference screenshots below are for the existing C++/Qt release. The Rust port is under test. Keep using 2.13.1 on your main desktop until the visual and upgrade checks pass.

**Let Windows tidy up as you work.** Quitter minimizes or closes apps you’ve stopped using. Give each app its own timer and keep the windows you need within reach.

**[Download Quitter 2.13.1](https://github.com/Spleeen/Quitter/releases/download/v2.13.1/Quitter.2.13.1.msi)** for Windows x64 (unsigned preview) | [Release notes](https://github.com/Spleeen/Quitter/releases/tag/v2.13.1)

## Set a timer for each app

You’ve checked a receipt in Calculator and gone back to your expense report in Chrome. Five minutes later, Calculator closes. After ten minutes, File Explorer minimizes, ready for the next receipt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/quitter-dark-en.png">
  <img src=".github/quitter-light-en.png" alt="Chrome is active. Calculator will close in 2 minutes and 8 seconds, and File Explorer will minimize in 6 minutes and 42 seconds.">
</picture>

Drag a shortcut onto the list and choose a delay. Switching back to an app resets its timer.

- **Minimize** keeps your place on the taskbar. Some apps can also minimize to the notification area.
- **Close** lets apps ask you to save your changes.
- **Pause all rules** keeps everything in place during a presentation. Click the same button to resume.

## Let Quitter add new apps

Open **Settings** and look under **New apps**. With the settings below, Quitter adds eligible apps that use at least 500 MB of RAM and minimizes them after 10 minutes of inactivity.

Prefer to choose every app yourself? Uncheck **Automatically add apps with high memory use**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/settings-dark-en.png">
  <img src=".github/settings-light-en.png" width="520" alt="Quitter settings with automatic app detection enabled, a 500 MB memory threshold and a 10-minute delay.">
</picture>

## Set it up once

In **Settings**, choose whether Quitter opens when you sign in. The interface is available in English and French. Choose **Light**, **Dark** or **Follow system** to match your Windows theme.

[Report an issue](https://github.com/Spleeen/Quitter/issues) | [Build from source](CONTRIBUTING.md#build-on-windows)

## License

Quitter source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Quitter may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD_PARTY.md).

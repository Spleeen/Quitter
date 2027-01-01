# Quitter

**Quitter automatically minimizes or closes Windows apps you haven’t used in a while.** Drag an app shortcut onto the list, pick an action and set a timer. Switch back to the app and its timer starts over.

**[Download Quitter 2.13.1](https://github.com/Spleeen/Quitter/releases/download/v2.13.1/Quitter.2.13.1.msi)** for Windows x64 (unsigned preview) | [Release notes](https://github.com/Spleeen/Quitter/releases/tag/v2.13.1)

Say you’re filing an expense report in Chrome. You’ve found the receipt and checked the total. Five minutes later, Calculator closes on its own. After ten minutes, File Explorer minimizes, ready for the next receipt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/quitter-dark-en.png">
  <img src=".github/quitter-light-en.png" alt="Chrome is active. Calculator will close in 2 minutes and 8 seconds, and File Explorer will minimize in 6 minutes and 42 seconds.">
</picture>

Use **Minimize** for work you’ll come back to. **Close** sends a normal close request, so apps can still ask you to save changes.

## Let Quitter add new apps

Open **Settings** and look under **New apps**. With the settings below, Quitter adds eligible apps that use at least 500 MB of RAM and minimizes them after 10 minutes of inactivity.

Prefer to choose every app yourself? Uncheck **Automatically add apps with high memory use**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/settings-dark-en.png">
  <img src=".github/settings-light-en.png" width="520" alt="Quitter settings with automatic app detection enabled, a 500 MB memory threshold and a 10-minute delay.">
</picture>

[Report an issue](https://github.com/Spleeen/Quitter/issues) | [Build from source](CONTRIBUTING.md#build-on-windows)

## License

Quitter source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Quitter may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD_PARTY.md).

# Quitter

Quitter minimizes or closes Windows apps after a period of inactivity. You choose the delay for each app. Switch back to an app and its timer resets.

**[Download Quitter 2.13.1](https://github.com/Spleeen/Quitter/releases/download/v2.13.1/Quitter.2.13.1.msi)** for Windows x64 (unsigned preview) | [Release notes](https://github.com/Spleeen/Quitter/releases/tag/v2.13.1)

## Add an app

Drag a shortcut onto the list or click **+** to pick an app. Set the **Delay**, then choose what happens when the timer runs out.

- **Minimize** leaves the app open on the taskbar. Some apps also support the notification area.
- **Close** asks the app to close its window. It can still prompt you to save your work.

To keep your windows in place during a presentation, click **Pause all rules**. Click again to resume.

## Choose which apps Quitter adds automatically

By default, Quitter adds eligible apps that use at least 500 MB of RAM and minimizes them after 10 minutes of inactivity. You can change both values under **Settings** → **New apps**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/settings-dark-en.png">
  <img src=".github/settings-light-en.png" width="520" alt="Quitter settings showing the default memory threshold of 500 MB and a 10-minute delay for new apps.">
</picture>

To manage the list yourself, uncheck **Automatically add apps with high memory use**. Your existing rules stay in place.

[Report an issue](https://github.com/Spleeen/Quitter/issues) | [Build from source](CONTRIBUTING.md#build-on-windows)

## License

Quitter source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Quitter may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD_PARTY.md).

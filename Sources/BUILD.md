# Building Quitter for Windows x64

This Rust port is a test build. **Do not install the MSI until visual and functional parity with the existing Windows app has been verified.** Keep the installed version and your current rules in place.

## Compile and test

Open an MSYS2 UCRT64 shell in the directory containing `Cargo.toml`. Use the x64 GNU Rust toolchain, GCC and GNU `windres` from UCRT64. The resource compiler embeds the application icon and version. Check that `rustc -Vv` reports `x86_64-pc-windows-gnu`.

```bash
cargo fetch --locked
cargo test --release --offline --locked -- --test-threads=1
cargo build --release --offline --locked
```

The first command downloads the dependencies pinned in `Cargo.lock`. You can skip it when the cache is complete. The default executable path is `target/release/Quitter.exe`.

The tests use temporary rules and synthetic window samples to check migration, exclusions, timer resets, duplicate close requests, foreground protection, process ID changes, Chrome app identities and notification area settings. They also parse a sample Windows package manifest. The test suite never needs to close your applications.

## Inspect the interface

The `render_private` test uses a separate Windows desktop and sample data. It checks interaction targets, filtering, rule edits, pause and removal. To save the light and dark views at 192 DPI, give the test a new, empty directory. It refuses to overwrite an existing image.

```bash
shots=$(mktemp -d)
QUITTER_SHOTS="$(cygpath -w "$shots")" cargo test --release --offline --locked render_private -- --test-threads=1
printf '%s\n' "$shots"
```

Compare the images with the reference at the same scale and window size. Check text baselines, spacing, clipping, icons, controls and selection. Repeat on an isolated test machine in French and English at 100%, 125%, 150% and 200% scaling. Check real pointer and keyboard input, minimize and restore, and an unsaved document in a disposable application. A passing test run alone cannot establish pixel parity or validate live window handling.

## Build the test installer

Use Python 3.11 or later and WiX 4.0.6. Replace the sample path with the location of `wix.exe`.

```bash
python -IB package.py --wix "C:/path/to/wix.exe"
```

The script runs the tests, builds the release executable and packages it with the GNU GPL v3 license and third-party notices. It extracts the MSI to verify the two files and the upgrade code, then prints the SHA-256 digest. The unsigned installer is written to `target/package/` by default. Keep it for inspection only.

## Verify the compiled executable

Run `python -IB tests/verify_release.py` from an isolated Windows session 0 test shell after a default release build. It creates a private desktop and temporary local data directory with automatic app detection disabled. It checks the single-instance event, opens and cancels the settings and app picker, then checks clean shutdown and unchanged rules. It refuses to run on an interactive Windows session.

The main test suite also exercises timer behavior on an isolated Windows desktop with a separate child process. The test shortens the timer and observes the active GUI queue on that desktop. The helper is deliberately excluded from direct test discovery. Two other tests require an explicit opt-in and only read the existing profile. To check a known test profile, run:

```bash
QUITTER_VERIFY_CURRENT_RULES=1 cargo test --offline --locked read_only -- --ignored --test-threads=1
```

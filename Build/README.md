# Quitter for Windows

The [2.13.1 installation and rollback instructions](https://github.com/Spleeen/Quitter/blob/65fceeabb5e122eb94ae58479784b6d0039ed56b/Build/README.md) apply to the earlier Qt installer.

The Rust test installer is built in Sources/target/package. It shares the Windows Installer upgrade code used by 2.13.1. Installing it replaces the previous version on that account. Test it only on an isolated Windows profile with disposable rules until an upgrade and rollback are verified. See [the build guide](../Sources/BUILD.md).

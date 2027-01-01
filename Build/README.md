# Quitter for Windows x64

The [2.13.1 installation and rollback instructions](https://github.com/Spleeen/Quitter/blob/65fceeabb5e122eb94ae58479784b6d0039ed56b/Build/README.md) apply to the currently published MSI.

The Rust test installer is built in Sources/target/package. It shares the existing Windows Installer upgrade code. Installing it can remove the current version. Test it only on an isolated Windows profile with disposable rules until an upgrade and rollback are verified. See [the build guide](../Sources/BUILD.md).

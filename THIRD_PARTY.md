# Third-party notices

The optional Quick build uses [Qt Quick](https://doc.qt.io/qt-6/qtquick-index.html), [Qt Bridge for Rust](https://doc.qt.io/qtbridge-rust/) and png. The existing installer script only covers the Win32 build. Review the licenses and source distribution requirements for the Qt runtime and its plugins before distributing a Quick binary.

The Win32 preview calls Windows APIs directly. The exact Rust dependency versions and checksums are in [Cargo.lock](Sources/Cargo.lock). [The packaging script](Sources/package.py) includes the MIT license of each dependency and the additional Unicode license for unicode-ident in ThirdPartyNotices.txt, together with the GPL v3 text.

For the Qt libraries in the published 2.13.1 installer, see [its third-party notices](https://github.com/Spleeen/Quitter/blob/65fceeabb5e122eb94ae58479784b6d0039ed56b/THIRD_PARTY.md).

<h1 align="center">Koppu (கோப்பு)</h1>

<p align="center"><b>A fast, clean Windows file explorer built on top of Arke.</b><br>
GPU-rendered in Rust, designed with familiar Windows 11 ergonomics and an isolated customization layer.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-0078D4" alt="AGPL-3.0"></a>
</p>

## About Koppu

**Koppu** (from Tamil *கோப்பு*, meaning *file*) is a custom edition of [Arke](https://github.com/Koimsurai/Arke) built to keep Arke's fast, non-blocking Rust + GPUI core untouched while layering clean UX defaults and customizations separately in [`crates/koppu`](crates/koppu):

- **Non-blocking Rust + GPUI core:** Folder listing, sorting, thumbnails, search, and file operations run off the UI thread so large folders and offline network shares never freeze the window.
- **Fast file operations:** Parallel `CopyFile2` on local SSDs and Windows shares (with SMB compression), falling back safely to the Windows shell engine whenever conflicts or special paths require it.
- **OS Accent Color by Default:** Follows your Windows accent color automatically out of the box, with preset swatches and a `#RRGGBB` custom color picker in **Settings › Appearance**.
- **Familiar Windows-friendly Layout:** Tabs on top, clean navigation alongside the address bar, Quick Look previews on `Space`, split view, and customizable context menus.
- **Clean Upstream Separation:** Custom branding and defaults live in [`crates/koppu`](crates/koppu) with minimal hooks in `crates/app`, keeping upstream Arke updates easy to compare and rebase.

## Building from Source

Requires Windows 10 or 11, the MSVC build tools, and `rustup` (uses the toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml)).

```powershell
cargo run -p koppu
```

To run checks on the Koppu and app crates:

```powershell
cargo clippy -p koppu -p arke-app --all-targets -- -D warnings
cargo test -p arke-app accent
```

## Upstream & Credits

**Koppu** is built on **[Arke](https://github.com/Koimsurai/Arke)** by **[Koimsurai](https://github.com/Koimsurai)** (`Copyright © 2026 Koimsurai`), which is built on [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui).

- Modified and maintained as **Koppu** by **[ElvanParthasarathy](https://github.com/ElvanParthasarathy)**.
- Core filesystem, GPUI rendering, fast copy/move/recycle engines, and search indexing come from upstream Arke.

## License

[AGPL-3.0](LICENSE).

- Copyright notices and modification statement: [NOTICE](NOTICE)
- Third-party notices: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
- Dependency license texts: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)

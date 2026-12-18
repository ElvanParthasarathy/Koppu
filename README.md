<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Koppu logo"></p>

<h1 align="center">Koppu</h1>

<p align="center"><b>A file explorer for Windows that never freezes.</b><br>
GPU-rendered, written in Rust, built on Arke with familiar Windows 11 defaults.</p>

<p align="center">
  <a href="https://github.com/ElvanParthasarathy/Koppu/releases"><img src="https://img.shields.io/github/v/release/ElvanParthasarathy/Koppu?label=version&color=0078D4" alt="Latest release"></a>
  <a href="https://github.com/ElvanParthasarathy/Koppu/stargazers"><img src="https://img.shields.io/github/stars/ElvanParthasarathy/Koppu?style=flat&label=stars&color=0078D4" alt="GitHub stars"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-0078D4" alt="AGPL-3.0"></a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Koppu showing a folder with the preview pane and its context menu">
</picture>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>22 s</h3>to copy 20,000 small files<br><sub>File Explorer: 3½ min</sub></td>
    <td align="center" width="25%"><h3>0.2 s</h3>a folder of 20,000 files to the Recycle Bin<br><sub>File Explorer: 22 s</sub></td>
    <td align="center" width="25%"><h3>3 s</h3>to find a file anywhere on C:<br><sub>File Explorer: nothing after 90 s</sub></td>
    <td align="center" width="25%"><h3>0</h3>telemetry, accounts<br>or ads<br><sub>free and open source</sub></td>
  </tr>
</table>

## Why Koppu

- **It stays responsive.** Listing, sorting, thumbnails, search and file operations all run off the UI
  thread. An offline network share or a folder with 100,000 files doesn't stop you from scrolling,
  typing or switching tabs.
- **Familiar Windows 11 ergonomics out of the box.** Tabs sit at the top in the title bar, navigation
  controls sit beside the address bar, and the accent color follows your Windows OS theme color by
  default (with preset swatches and custom `#RRGGBB` colors in Settings).
- **It's quick with files too.** Copies run several files at once, and a whole folder goes to the
  Recycle Bin in one step, however many files it holds.
- **It finds anything, instantly.** Keeps a file name index of your local drives, current the moment
  you open it.
- **Cleanly separated customization layer.** Built on [Arke](https://github.com/Koimsurai/Arke)'s
  fast Rust + GPUI core with Koppu's branding and UX defaults isolated in
  [`crates/koppu`](crates/koppu), so upstream updates stay easy to compare and rebase.
- **It's safe with your system.** Nothing in Windows changes unless you ask for it ([what can change,
  and how it is undone](docs/system-changes.md)). Shell extensions from other programs run in a
  separate process, so a buggy one can't take Koppu down.

## Features

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="Dragging the Delete button from the toolbar into the layout editor's bin"></picture><br><b>Layout editor</b><br>Drag the toolbar's buttons and the sidebar's sections right on the window, and hide what you don't use.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="Scrolling through the Photos view, the months and years beside it"></picture><br><b>Photos view</b><br>Pictures at their own shapes, none cropped, with the months and years beside them.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="A tab split into two panes, details on the left and icons on the right"></picture><br><b>Split view</b><br>Two panes in a tab that browse in sync or compare their contents.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="Quick Look showing a Markdown file"></picture><br><b>Quick Look</b><br>Space previews images, camera raw files, PDF, Office, Markdown, code, archives, videos and audio.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Context menu"></picture><br><b>A fast context menu</b><br>Clean built-in menu with full Windows options one click away.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="Theme and accent color settings, light and dark"></picture><br><b>Your colors</b><br>Follows your Windows OS accent color by default, with light/dark themes, swatches, custom `#RRGGBB` colors, and background tints.</td>
  </tr>
</table>

- **Search**: as you type, in a folder or the whole computer, with filters for type, size and date, and
  inside files ([search syntax](docs/search.md)).
- **Views**: Details, List, icons, columns and Photos. Each folder remembers its view, sorting, grouping
  and columns.
- **Files**: jobs you can pause one by one, undo and redo, and batch rename.
- **Places**: network shares that fail fast when offline and take many small files at once, OneDrive
  status, phones, SFTP, WebDAV and FTP (experimental), and zip, 7z, tar and RAR archives.
- **Windows**: optionally opens folders instead of File Explorer, and scripts and launchers can talk to
  it ([integration](docs/integration.md)).
- **Keyboard and screen readers**: everything can be reached from the keyboard, every shortcut can be
  changed ([keyboard guide](docs/keyboard.md)), and it works with screen readers.

[All features](docs/features.md) · [Questions and known limitations](docs/faq.md) · [All documentation](docs/README.md) · [Changelog](CHANGELOG.md)

## Performance

<p align="center"><img src=".github/assets/responsive.gif" alt="Folder of 100,000 files: scrolling, reversing the sort and opening search while it lists them, then reporting an offline server while browsing goes on (real time)"></p>

Benchmarks from the underlying Arke 0.14 core engine (side by side on the same PC and files, timed from the key press):

<p align="center"><img src=".github/assets/copy-compare.gif" alt="Copying a folder of 20,011 files (154 MB) into another folder: 22.2 s vs File Explorer 208.1 s (8× speed; timers show real seconds)"><br><sub>Copying 20,011 files (154 MB) into another folder · 8× speed</sub></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="Sending a folder of 20,011 files to the Recycle Bin: 0.2 s vs File Explorer 22.0 s (2× speed; timers show real seconds)"><br><sub>Sending that folder to the Recycle Bin · 2× speed</sub></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Searching all of C: for mintty.exe outside Windows Search indexed folders: 3.4 s vs File Explorer no result after 90 s (6× speed)"><br><sub>Finding one file anywhere on C: · 6× speed</sub></p>

| | Core (0.14) | For comparison |
| --- | --- | --- |
| Copy 20,011 files (154 MB) into another folder | 22.2 s | File Explorer: 208.1 s |
| Send a folder of 20,011 files to the Recycle Bin | 0.2 s | File Explorer: 22.0 s |
| Delete a folder of 20,011 files permanently (Shift+Delete) | 9.1 s | File Explorer: 35.3 s |
| Move 20,000 files into another folder on the same drive | 33.6 s | File Explorer: 82.1 s |
| Extract 10,019 files from a ZIP | 7.7 s | File Explorer: 120.2 s |
| Copy 2,050 small files to a network share‡ | 21.8 s | File Explorer: 85.5 s |
| Copy a 1 GB text log to a network share‡ | 15.8 s | File Explorer: 46.0 s |
| Find one file anywhere on C:\* | 3.4 s | File Explorer: no result after 90 s |
| Open a folder with 1,000,000 files† | 2.5 s, 319 MB | File Pilot 0.8.5: 3.1 s, 667 MB · File Explorer: 5.7 s |
| Index a ReFS drive (1.3 million items) from scratch | 10.2 s | Everything 1.4.1: 118 s |

\* Outside the folders Windows Search indexes; inside them, File Explorer is much faster.<br>
† With Microsoft Defender alone the gaps are smaller: [numbers from another PC](docs/benchmarks.md#with-microsoft-defender-alone).<br>
‡ A Windows share on a laptop over Wi-Fi (about 20 MB/s), copying several files at once with SMB compression.<br>
[How this was measured](docs/benchmarks.md)

## Building from source

You need Windows 10 or 11, the MSVC build tools, and `rustup` (uses the toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml)).

```powershell
cargo run -p koppu                                     # build and run Koppu
cargo clippy -p koppu -p arke-app --all-targets -- -D warnings
cargo nextest run --workspace                          # tests (GPUI UI tests run headless)
```

[CONTRIBUTING.md](CONTRIBUTING.md) has the code conventions and [docs/architecture.md](docs/architecture.md) shows how the workspace is laid out.

## FAQ

<details>
<summary><b>Does AGPL affect me if I just use it, at home or at work?</b></summary>

No. The license only adds obligations when you distribute a modified version (or offer it over a network); using it, including inside a company, carries none.

</details>

<details>
<summary><b>What does it change on my system, and how do I remove it?</b></summary>

Nothing unless you ask. The optional search service and the optional "Open folders in Arke/Koppu" setting write to the registry, and each is undone when you turn it off. [What it changes on your system](docs/system-changes.md) lists every key and file.

</details>

<details>
<summary><b>Why does SmartScreen or my antivirus warn about unsigned builds?</b></summary>

Self-built and unsigned `.exe` binaries have no reputation with Windows SmartScreen yet. You can always inspect and build every line directly from source here.

</details>

## Privacy

Koppu doesn't collect or send any telemetry or data about you or your files. It connects only to the network locations you open yourself ([details](docs/system-changes.md#network-access)).

## Upstream & Acknowledgements

**Koppu** is built on **[Arke](https://github.com/Koimsurai/Arke)** by **[Koimsurai](https://github.com/Koimsurai)**, maintained here by **[ElvanParthasarathy](https://github.com/ElvanParthasarathy)**.

Arke itself is built on [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) (Zed's UI framework), with search syntax inspired by [Everything](https://www.voidtools.com/) and visual inspiration from [Files](https://files.community/) and Arc.

## The name

**Koppu** (*கோப்பு* in Tamil) means **file**.

## License

[AGPL-3.0](LICENSE). Third-party notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), and the dependencies' license texts are in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE)) — Modified in 2026 by ElvanParthasarathy (Koppu).

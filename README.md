<p align="center">
  <img src="crates/app/assets/brand/arke.svg" width="88" alt="Koppu logo">
</p>

<h1 align="center">Koppu</h1>

<p align="center">
  <b>A modern, clean and practical file manager for Windows.</b><br>
  Built in Rust with GPU-accelerated rendering and familiar Windows 11 ergonomics.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--only-0078D4" alt="AGPL-3.0-only"></a>
  <a href="https://github.com/ElvanParthasarathy/Koppu/issues"><img src="https://img.shields.io/github/issues/ElvanParthasarathy/Koppu?color=0078D4" alt="Issues"></a>
</p>

---

## 1. Introduction

**Koppu** (Tamil: *கோப்பு*, meaning *file*) is an independently maintained Windows file manager focused on everyday clarity, responsive navigation, and familiar Windows Explorer muscle memory.

Koppu keeps the fast Rust + GPUI file management core inherited from [Arke](https://github.com/Koimsurai/Arke) while presenting a locked, consistent Windows 11-style interface, isolated application profile (`%APPDATA%\Koppu` and `%LOCALAPPDATA%\Koppu`), native Windows shell icons, Microsoft Fluent UI System Icons, a dedicated **This PC** drives view, and expanded pure-Tamil localization.

## 2. Screenshots

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
    <img src=".github/assets/hero.webp" alt="Koppu browsing folders with preview pane">
  </picture>
</p>

> *Note: Preview screenshots in `.github/assets/` are retained from the upstream core to illustrate inherited browsing, split view, preview, and theme capabilities.*

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp">
        <img src=".github/assets/split-view.webp" alt="Split view">
      </picture><br>
      <b>Split view</b> — Two panes inside one tab with optional sync browsing and comparison.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp">
        <img src=".github/assets/quick-look.webp" alt="Quick Look preview">
      </picture><br>
      <b>Quick Look</b> — Press Space to preview images, PDFs, Office files, Markdown, code, archives, audio, and video.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp">
        <img src=".github/assets/photos.webp" alt="Photos view">
      </picture><br>
      <b>Photos view</b> — Uncropped media browsing organized by date.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp">
        <img src=".github/assets/themes.webp" alt="Themes and Windows materials">
      </picture><br>
      <b>Themes &amp; materials</b> — Light and Dark modes, Windows accent color support, Mica/Acrylic on Windows 11, and solid fallback on Windows 10.
    </td>
  </tr>
</table>

## 3. Main Features

### Koppu-Specific Changes
- **Locked Windows 11 layout:** Three-row top header with Chrome-style unibody tab strip, standard `46 px` flush Windows 11 caption buttons (`— □ ×`), address bar with breadcrumbs and Home icon, and fixed command bar (`+ New`, Cut, Copy, Paste, Rename, Share, Delete, Sort, View, `•••`, Details).
- **Single Settings sidebar:** Opening Settings replaces the file-tree sidebar with a single Settings navigation sidebar (`← Back` + categories) instead of nested sidebars.
- **Clean aligned sidebar:** Flat Favorites list without expand chevrons, no drive storage bars inside the sidebar, and no unintended collapse into a narrow icon rail.
- **This PC drives view:** Clicking **This PC** opens a dedicated drives and connected devices view with native shell icons and horizontal free-space bars; clicking the chevron toggles the sidebar list.
- **Native Windows shell icons & thumbnails:** Local folders, known folders, drives, phones, and non-thumbnailable file types load live icons from Windows (`IShellItemImageFactory` / registered type icons) so Windows 10 and Windows 11 match natively.
- **Microsoft Fluent UI System Icons (`MIT`):** Bundled `16×16` vector SVGs for crisp, consistent monochrome toolbar, navigation, and settings icons across both Windows 10 and Windows 11.
- **Windows OS accent default:** Defaults to the user's Windows accent color with custom preset and `#RRGGBB` overrides in Settings.
- **Pure Tamil (`ta` — தமிழ்) localization:** Complete Tamil UI localization alongside inherited languages.
- **Isolated identity & safe migration:** Uses `%APPDATA%\Koppu`, `%LOCALAPPDATA%\Koppu`, `%TEMP%\Koppu`, and taskbar ID `Elvan.Koppu`, with a one-time read-only copy migration from `%APPDATA%\Arke\settings.json` when no Koppu settings file exists yet.
- **Redesigned About page:** Dedicated Koppu hero card, **Open-source acknowledgements**, and **Legal notices & licences** with one-click access to `LICENSE`, `NOTICE`, and `THIRD_PARTY_LICENSES`.

### Inherited Core Capabilities
- Off-UI-thread directory listing, sorting, search, thumbnails, and file operations.
- Multi-threaded file copying and fast bulk Recycle Bin deletion.
- Local drive search index (`arke-indexd`).
- Tabs, dual-pane split view, sync browsing, folder comparison, and saved workspaces.
- Archives browsable as folders (`.zip`, `.7z`, `.tar`, `.rar` via Windows system `libarchive`).
- Out-of-process shell extension hosting for context menu stability.
- Quick Look previews and preview pane for documents, media, code, and images.

## 4. Design Philosophy

- **Familiar first:** Keep tab placement, navigation arrows, address bar, and command buttons where Windows users expect them.
- **Uncluttered surfaces:** Use a continuous unibody Mica/Solid frame, a contrasting Row 1 tab groove, flat aligned sidebar entries, and rounded controls without nested sidebars.
- **Native where it matters:** Delegate folder, drive, and file-type icons to Windows while using open-source Fluent UI vector icons for toolbar controls.
- **Consistent identity & safety:** Keep Koppu's settings, caches, and taskbar identity isolated from upstream installations while preserving existing user data safely during migration.

## 5. Installation

Pre-built binaries are not currently published via a package manager. Build Koppu directly from source using the instructions below.

Requirements:
- **Windows 10** (64-bit) or **Windows 11** (64-bit)
- **Rust** toolchain matching `rust-toolchain.toml`
- **Visual Studio Build Tools** (MSVC C++ linker and Windows SDK)

## 6. Usage

- **Launch:** Run `koppu.exe` after building.
- **Tabs:** Click `+` to open a new tab on Home (`Ctrl+T` opens the location palette). Middle-click or click `×` to close a tab.
- **This PC:** Click **This PC** in the sidebar to view drives and connected devices with storage bars. Click the `>` chevron beside **This PC** to expand or collapse drives in the sidebar.
- **Quick Look:** Select any file and press `Space` to preview it.
- **Language:** Switch languages anytime under **Settings → Appearance → Language** (supports English, **தமிழ்**, and additional locales).
- **Existing Arke settings:** On first launch without `%APPDATA%\Koppu\settings.json`, Koppu automatically copies your existing `%APPDATA%\Arke\settings.json` (plus workspaces, folder views, shelf, and trusted host keys) without modifying or deleting the original Arke directory.

## 7. Build Instructions

```powershell
git clone https://github.com/ElvanParthasarathy/Koppu.git
cd Koppu
cargo build -p koppu
```

For an optimized release binary:

```powershell
cargo build -p koppu --release
```

Run checks and relevant tests:

```powershell
cargo clippy -p koppu -p arke-app -p arke-ui -p arke-platform -p arke-lang --all-targets -- -D warnings
cargo test -p arke-lang
cargo test -p arke-ui
cargo test -p arke-app tests::source_checks::
```

> *Tip:* If your project drive has limited space, point `CARGO_TARGET_DIR` to a drive with more free space (e.g. `$env:CARGO_TARGET_DIR = "C:\cargo-targets\koppu"`).

## 8. Project Architecture

| Path | Responsibility |
| --- | --- |
| `crates/koppu/` | Koppu binary entry point, Windows resource metadata (`build.rs`), and branding configuration (`BrandConfig`). |
| `crates/app/` | Main desktop UI, explorer views, Settings pages, About redesign, locale files (`locales/*.yml`), and Windows 11 layout modules (`win11_bar.rs`, `win11_title.rs`, `this_pc_page.rs`). |
| `crates/ui/` | Reusable UI components, theme tokens, Mica/Acrylic/Solid rendering, and bundled Fluent UI System Icons (`assets/icons/`). |
| `crates/platform/` | OS integration (`paths.rs`, `windows/app_id.rs`, shell icons, drag images, jump lists, tray). |
| `crates/core/` | Core filesystem operations, search, archives, formatting, and caching. |
| `crates/formats/` | Document, image, and metadata preview decoders. |
| `crates/lang/` | Language registry and locale matching rules (including Tamil `ta`). |
| `crates/indexd/` | Local drive search indexing daemon. |
| `crates/remote/` | SFTP / FTP / WebDAV remote filesystem backends. |
| `crates/video/` & `crates/video-host/` | Video playback and out-of-process media host. |

## 9. Technology Stack

- **Language:** Rust (edition 2024)
- **UI & Rendering:** GPUI (`gpui-pre`, Direct3D 11 / wgpu)
- **Platform APIs:** `windows` crate (Shell items, `IShellItemImageFactory`, DWM Mica/Acrylic, AppUserModelID)
- **Icons:** Live Windows Shell icons + Microsoft [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) (MIT)
- **Localization:** `rust-i18n` with YAML locale files
- **Archives & Formats:** `zip`, `tar`, `flate2`, `sevenz-rust2`, `lopdf`, `image`, `quick-xml`, `roxmltree`

## 10. Open-Source Acknowledgements

Koppu is built upon **Arke**, originally created by **Koimsurai**. Koppu is independently maintained and further developed by **ElvanParthasarathy**.

Third-party libraries and assets (including GPUI, `nucleo`, Unicode CLDR pinyin data, Microsoft Fluent UI System Icons, and Rust dependencies) are documented in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

## 11. Licence

Koppu is a modified version of Arke.

- **Original Arke:** Copyright © 2026 Koimsurai.
- **Koppu modifications:** Copyright © 2026 ElvanParthasarathy.
- **Licence:** GNU Affero General Public License version 3 only (**AGPL-3.0-only**).

See [LICENSE](LICENSE) for the full licence text, [NOTICE](NOTICE) for modification notices, and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for third-party acknowledgements.

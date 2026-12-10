# Windows 10 Classic layout

Settings → Appearance → Theme and colours → Interface layout offers **Original RustyFiles** (the default) and
**Windows 10 Classic**. Changes apply immediately and are saved in the existing settings file.
Choose Light or Dark in Appearance for either Classic palette. Switching back restores the
original appearance preferences; Classic does not overwrite the selected custom theme, font,
material, icon pack or compactness preferences.

Classic uses opaque surfaces, Segoe UI, square controls, compact rows and tabs, Windows shell
file icons, Explorer selection colors and a grouped File / Home / Share / View ribbon.
The ribbon arrow or Ctrl+F1 collapses it. Clicking a tab expands it. The tab and collapsed
state persist. Settings → Tabs also offers hiding the tab strip when only one tab is open.

The address row has Back, Forward, Up, editable breadcrumbs, Refresh, address completion,
and a separate search field on the right. Right-click Back or Forward for navigation history.
Typing in search filters the folder; Enter uses the existing recursive search engine.
The native navigation tree, pins, resizable sidebar, virtualized file views, header menus,
preview pane, selection status, keyboard shortcuts and tab reordering remain shared.

## Ribbon commands

| Tab | Available operations |
| --- | --- |
| File | New window, new tab, settings, close window |
| Home | Paste, paste shortcut, cut, copy, copy path; destination picker for move/copy; delete, rename; new folder and the existing New item menu; properties, open, edit; select all/none/invert |
| Share | Native Windows Share through the existing integration; the existing compression menu including ZIP |
| View | Navigation/preview pane toggles; icon sizes, List, Details, Tiles and Content; existing layout/sort/group menus; column chooser/auto-fit; checkboxes, extensions, hidden items; options |

Selection-dependent commands are disabled without a selection; folder commands are disabled
at virtual locations. Shell operations still depend on the file type, permissions and installed
Windows handlers. Edit uses the existing Edit action and may be unavailable for a file type.

Email, Print, advanced Permissions, Easy access and a separate Details pane have disabled
controls with explanatory tooltips. Their existing context-menu alternatives remain available
when provided by Windows. Content uses RustyFiles' Cards view; Tiles uses its existing icon
grid. This is an Explorer-inspired presentation, not a pixel-identical clone of the Windows
ribbon. Native OS icons reflect the host Windows version. Contextual ribbon tabs, the full
Explorer File backstage menu, ribbon key tips, and native Win32 scrollbar chrome are not added.
Scrollbars use the existing renderer with its always-visible preference enabled in Classic.
Settings pages and auxiliary dialogs retain their existing component layouts.

## Architecture

`classic_ui.rs` is a child module of `workspace.rs` containing the ribbon and separate address
row. It dispatches the existing actions and opens existing menus. Only column helpers and
an asynchronous destination-folder picker bridge were added to `FolderView`; transfers still
use the existing status-center engine. There is no second filesystem engine or UI framework.

The settings store gains four backward-compatible keys: `windows10_classic` (false),
`classic_ribbon_collapsed` (false), `classic_ribbon_tab` (1 = Home), and
`classic_hide_single_tab` (false). Invalid ribbon tab indices are clamped when rendering.
Effective appearance flags and palette/radius helpers overlay the original settings. The
original command bar and omnibar are still rendered in Original mode. Windows corner
preferences use DWM's supported API, ignored on systems where unavailable.

There are no new dependencies, bundled proprietary icons, registry changes or shell replacement
changes. New interface labels are English in the source and English dictionary; Turkish and
other language wording needs the maintainer's translation workflow. Locale JSON files are
unchanged.

## Build and run

Follow `CONTRIBUTING.md`: stable Rust and Visual Studio C++ Build Tools with the Windows SDK
are required. GPUI also needs the SDK's `fxc.exe` shader compiler on PATH, or `GPUI_FXC_PATH`
pointing at it. Build from a Visual Studio developer PowerShell:

```powershell
cargo check -p rf-app --bin rustyfiles --locked
cargo test -p rf-app -p rf-win -p rf-core --locked
cargo clippy -p rf-app --bin rustyfiles --locked
cargo build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher
$env:RUSTYFILES_CONFIG_DIR = "$env:TEMP\rustyfiles-classic-test"
$env:RUSTYFILES_MULTI_INSTANCE = '1'
.\target\release\rustyfiles.exe 'C:\some\folder'
```

Do not format the whole repository: its contribution instructions deliberately preserve
existing formatting. `classic_ui.rs` can be checked alone with rustfmt; `git diff --check`
checks whitespace without rewriting existing files.

The appearance is inspired by Windows 10 22H2; it does not change upstream's supported OS
versions. Check the current upstream requirements before trying an older operating system.

# Installing and starting RustyFiles Classic

This is an unofficial modification of [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles),
distributed under its MIT license. It is not an official upstream or Microsoft build.

## Portable download

Download `RustyFiles-Classic-x64-preview.zip` from this fork's release page, verify its
`SHA256SUMS.txt`, and extract the whole folder to a permanent, user-writable location.
Do not run it inside the ZIP. Double-click **Start Classic.cmd**.

The launcher creates `data/settings.toml` from the bundled generic defaults only if it does
not exist. Settings and history remain under `data`; no personal profile is distributed.
The `.portable` marker and `current` folder use the existing upstream portable layout. Keep
the whole directory together. Subsequent launches preserve settings. Automatic updates start
off because upstream updates would replace the modification. Updates are manual.

The package has no installer and needs no administrator rights for the integrations below.
No driver, Windows security change or additional UI runtime is required. The binaries are
unsigned; do not change security settings to install or run them.

## Optional Windows integration

1. In **Settings → Appearance → Theme and colours → Interface layout**, choose Windows 10 Classic
   or Original RustyFiles. Light/Dark/System works with both layouts.
2. In **Settings → Dock and shell → Windows integration**, enable **Set as default file manager**
   for folders and Win+E. Keep the app in its permanent location after registering it.
3. In **Settings → Search**, enable **Windows key opens RustyFiles search**. Tap and release the
   Windows key, then type an app name such as `notepad`. Search indexing and web providers use
   the existing Search settings. A running Dock has priority over the standalone search panel.
4. On Home's Quick setup card, turn on **Keep running in the background** and **Start with Windows**.
   The same controls are available under the general/startup settings. At sign-in the app starts
   with `--background`, without opening a file window. It registers a normal per-user sign-in
   task and an HKCU Run fallback through the existing upstream settings action. Concurrent
   startup requests forward to the running instance rather than opening duplicate windows.

The native Windows desktop, taskbar, Start button and Windows Search service remain available.
Win+S continues to use Windows search. Do not enable Dock, shell replacement or Open/Save
integration merely to use Classic search. This package does not enable any of those features.

The isolated development-preview launcher, which sets `RUSTYFILES_MULTI_INSTANCE=1`, is a
different tool: its test mode deliberately disables live keyboard ownership. Use the portable
release launcher here, in normal single-instance mode, for Windows integration.

## Undo or remove

Turn off **Windows key opens RustyFiles search** to restore the native Windows-key tap.
Turn off **Set as default file manager** to restore Explorer folder/Win+E handling.
Turn off **Start with Windows** to remove this app's startup task and Run entry.
Quit from the app's tray menu before removing the portable folder. Preserve `data` if you
want to retain settings/history. Turn integrations off before moving the app to another path.

## Tags and Network

Right-click the Tags heading to create a tag, manage tags or hide the section. Right-click a tag
to rename, recolor or delete it (with confirmation). **Settings → Files → Tags → Show tags in sidebar**
restores a hidden section without changing files or assignments. The heading's **+** also adds tags.

Expand the chevron on the Network row for Windows-discovered computers/devices and expand a
computer for its shares. Right-click for **Connect** and the device's actual native Windows menu.
Shares offer **Map network drive…**, using Windows' mapping/credential dialog. The Network row
also offers Refresh and manual UNC address entry for an unlisted server. Availability depends
on what Windows discovers; the app does not change discovery, firewall or network-profile settings.
See [details and limitations](sidebar-tags-network.md).

## Validation and limits

- The initial preview used `1b083d36462862f7bb1907b927234735b994645c`. The sidebar update
  builds the matching source attached to its own release, based on upstream `aa60ac63`.
  The original layout remains available and new integration
  settings remain off by default in source. Classic is preselected only by the portable launcher.
- Sidebar update release-mode rf-app library tests: 1,569 passed, 12 existing ignored, no failures.
  This includes opt-in/persistence, ownership arbitration, popup geometry and the sidebar fixtures.
  Initial-preview backend results are historical and not a full test run of the newer upstream base.
- Release build and app-only Clippy (`--no-deps`) passed; Clippy reports existing warnings.
  Broader Clippy still has four pre-existing rf-dialog raw-pointer lints, reproduced upstream.
- The Classic and Original file windows were exercised with isolated profiles, including a
  20,000-file fixture. Layout switching, ribbon actions, navigation/search, tabs and selection
  received local GUI smoke checks. This is not proof of all file-operation combinations.
- On the installed app, the user physically confirmed Win+E opens Classic and a Windows-key
  tap followed by `notepad` opens Classic search and finds Notepad. Popup automation could
  not target the search window; no automated popup typing or web request is claimed.
- The installed app's normal per-user sign-in task was triggered manually: result 0, with the
  existing instance retained. A full sign-out/reboot test has not been performed.
- The release is unsigned. Defender custom scans found no threats in the rebuilt binaries;
  the final distribution ZIP is scanned separately before publication. Scan results are a
  point-in-time result and are not a Microsoft endorsement or an upstream signature.
- Email, Print, advanced Permissions, Easy access and a separate Details pane are disabled
  on the ribbon. Contextual tabs and ribbon key tips are absent. See [the feature matrix](windows10-classic.md).
- Settings and auxiliary dialogs retain upstream component layouts; this is Explorer-inspired,
  not pixel-identical. Some GPUI diagnostics occurred during move/resize/closure in local smoke
  tests; no critical crash or data loss was observed. New labels are English pending translation.
- Other PCs, ARM64 and Windows 11 were not tested. The Windows 10 appearance does not promise
  compatibility with every Windows version. Follow upstream's requirements. Small startup/memory
  comparisons predate the standalone search change; no final-version performance claim is made.

Build instructions and architecture are in [windows10-classic.md](windows10-classic.md).
No heavyweight framework, extra runtime dependency or separate filesystem backend was added.

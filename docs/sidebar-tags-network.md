# Sidebar tags and network devices

## Tags

Right-click the **Tags heading** for **New tag**, **Manage tags…** and **Hide Tags section**.
The **+** beside the heading also creates a custom tag, including when no tags remain.
Right-click an individual tag to rename it, choose a color or delete it. Deletion asks for
confirmation and removes that label from tagged items; it does not delete the files.

**Settings → Files → Tags → Show tags in sidebar** hides or restores the entire section without
deleting any tags. The existing Appearance sidebar-section switch controls the same saved
preference. The tag editor remains available when the sidebar section is hidden. Existing
tags and assignments are retained, and removing all default color tags does not recreate
them after a restart.

## Network

Click the chevron beside the **Network row** to expand the computers and devices returned
by Windows' Network shell folder. This choice persists and is also available as
**Settings → Appearance → Sidebar sections → Expand network devices**. The section heading's
chevron still collapses the entire section, including mapped drives and network shortcuts.

Click a computer/device to open it. Expand a computer to list its shares. Right-click a
computer or share for **Connect**, and for its actual Windows shell context menu. For a
share, **Map network drive…** opens Windows' mapping dialog with that share prefilled.
The Network row offers **Refresh**, **Connect to network address…** and **Map network drive…**.
Enter a UNC address such as `\\server` or `\\server\share` for a server absent from discovery.
Windows owns credential prompts and the drive letter/reconnect choice; RustyFiles does not
collect passwords. Canceling the mapping dialog is a normal outcome.

Printer/media/other device operations are provided by the installed Windows device handler.
They are not all file servers, so a generic Connect action is added only for browsable folders;
other devices retain their provider's supported menu and default action. A missing provider
menu falls back to the applicable RustyFiles connection actions.

The list shows what **Windows discovers**, not every IP address on the network. Discovery,
the network's configuration, device availability and Windows permissions determine what is
returned. Manual UNC entry remains available. This change does not enable discovery services,
change the firewall/network profile, scan ports or add SMB protocols.

## Implementation

`workspace/sidebar_custom.rs` exposes the existing tag editor and store through sidebar menus.
`workspace/sidebar_network.rs` holds each window's small discovery cache and expansion state.
Discovery starts only when requested and runs on a worker, using the existing shell-folder
enumerator. Results stream into the sidebar as Windows returns them. Windows provider calls
can take a long time: an in-flight branch is never enumerated twice, and the UI remains usable.
Closing the window signals cancellation; no continuous discovery polling is added.

Items are merged by case-insensitive parsing identity, so repeated batches do not duplicate
rows and devices with the same display name remain distinct. Explicit successful refreshes
remove disappeared items; errors keep the last known list and show an error. Discovery caches
are held in memory, not included in releases or uploaded to GitHub. The existing mapped-drive,
shortcut, directory tree, file-list and asynchronous file-operation paths remain shared.

The native menu uses the existing shell STA worker and `IContextMenu`. Share mapping adds the
supported [WNetConnectionDialog1W](https://learn.microsoft.com/en-us/windows/win32/api/winnetwk/nf-winnetwk-wnetconnectiondialog1w)
API with [CONNECTDLGSTRUCTW](https://learn.microsoft.com/en-us/windows/win32/api/winnetwk/ns-winnetwk-connectdlgstructw).
No new dependency was added by this feature. New labels are English in source and the English
dictionary pending the upstream translation workflow; locale JSON files are unchanged.

## Verification

Focused fixtures cover custom-tag creation/rename/recolor/removal, empty-tag-list persistence,
preserving the underlying file, hiding tags and saving network expansion, UNC validation and
mapping targets, duplicate names/identities, folder/device dispatch, slow-provider request
coalescing, successful refresh removal and failed-refresh cache retention.

Actual release build, test counts and live-device limits are recorded in the accompanying
GitHub release notes. An empty live Windows discovery result is not evidence that remote
connections or mapping succeeded; fixture and live results are reported separately.

The update passed 1,569 release-mode app tests (12 existing ignored), the focused UNC test,
app-only Clippy and full release compilation. Live GUI checks created and renamed a custom
tag, hid the sidebar section while all eight fixture tags remained saved, and opened/canceled
the deletion confirmation. The native computer context menu visibly included Connect.
Windows discovery returned six entries in a separate COM probe and five in the app's later
shell enumeration; complete parity for every provider was not established. The app's list
remained usable during discovery. No remote credentials were submitted or drives mapped.
The automation tool dismissed separate popup menus when attempting input, so popup command
execution and the mapping dialog were not fully automated. These limits are distinct from
the passing persistence, deletion/file-preservation, and UNC/mapping-target fixtures.

The initial sidebar verification used code commit `4c2c968d`. Live deployment then found a
Windows provider returning an empty device name; `6084afdc` adds a display-only **Network device**
fallback for that case. This follow-up passed compilation and is rebuilt for the release.
Exact binary source revisions, scan results and SHA-256 checksums are in the release notes.
Full app tests above preceded this display-only fallback; the final build receives compilation
and live smoke checks without claiming another full test run.

# 4uTools operator guide

## Install for evaluation

Use an isolated Windows 10/11 x64 test system with WebView2 and an ordinary user account. This branch builds unsigned evaluation packages. Do not distribute them or bypass an OS security warning. For local development, follow [the source build instructions](../README.md). A signed installer, publisher verification and an installer lifecycle test are required before production deployment. On Linux install Zenity for native confirmations and see [desktop prerequisites and Debian packaging](linux-development.md).

Open 4uTools. Choose English or العربية in the header and a system, light or dark theme under Settings. No account is needed. Stable displays the latest release reference and Preview the release list. Neither checks the network automatically. No release is currently approved here. The desktop stores operation status and preferences locally. For transfers without USB debugging, start with the system file manager.

## Connect a device

1. Unlock the phone and use a data-capable USB cable. Choose File transfer on Android for MTP. **Files → Check portable devices** reports a Windows Portable Devices count or Linux GVFS MTP mount count. A count does not establish read or write permission. **Open MTP in file manager** opens This PC or the desktop computer location. Select the phone there. The OS owns conflict decisions, cancellation and completion for those copies.
2. For in-app device functions install [Google Platform Tools](https://developer.android.com/tools/releases/platform-tools) separately. Enable Developer options and USB debugging yourself. Start the server from that installation with `adb start-server`. Accept the phone's RSA prompt only for a trusted computer. Discovery uses the local server on port 5037. The app does not intentionally start or kill a shared server.
3. In **Settings → Trusted tools**, choose Detect or Browse for adb. Compare the path and SHA-256 with a trusted installation. Review the signature result and companion digests. Approvals from earlier builds need to be renewed. On Windows check the publisher with Get-AuthenticodeSignature. Compare packaged downloads against official hashes before extraction. Approve only after checking the whole tool directory. The native prompt permits a version query. If the file changes, stop active work, re-check the distribution and approve again. Forget approval removes the stored choice without deleting files. Keep the prior verified installation for rollback.
4. Choose the active device in the header. Check its state and use Show identifier privately if necessary. A transport number can change on reconnect. A stale record means the current connection could not be established. It does not prove a cable was removed. Select the correct session again after a change. Facts can be refreshed separately from discovery.

Optional tools are [AAPT2](https://developer.android.com/tools/aapt2) from Android SDK Build Tools for APK inspection, [scrcpy](https://github.com/Genymobile/scrcpy) for mirroring and fastboot for version detection only. Use the same approval process. Use Verify to recheck approved files without running them. A failed digest check requires investigating the installation before approving a replacement. Do not install an executable suggested by a phone, log or support message.

## Shared files and activity

In **Files**, use Browse storage for authorized ADB. Open a directory by name. Check multiple files or folders for Copy to PC. The destination picker grants access to the selected folder. Paths are relative to /sdcard, so a selected Download/example.txt is copied under Download. For uploads, navigate to the destination and choose Send files or Send folder. Only user-selected host files are read.

Read the plan before starting. Check the phone, host root and every conflicting path. Select one policy for the whole preview. Skip preserves existing files, keep both uses the proposed sibling names, and replace changes the listed destinations. If you need a mixture, cancel and choose a smaller selection. A changed destination or occupied alternate requires a fresh preview. Replacement needs explicit consent for all listed conflicts and a native prompt. Files are staged and verified individually. A completed file is not rolled back if a later one fails. Activity shows the queue, recent outcomes and cancellation. Progress is per item or stage. A native picker must be dismissed separately. To retry, inspect both sides and select **Create a fresh preview**. Choose the local source or destination again and recheck conflicts. Never blindly replay a write.

Each preview is single-use and expires after five minutes. A newer preview replaces the previous one for that device. Review the native confirmation before writing. It shows up to six conflict paths and the total. There is a 4,096-entry limit, a depth limit of 48 components, portable filename restrictions and a 30-minute timeout per adb copy. Special files, symlinks, protected Android/data and Android/obb paths and unsupported commands can prevent a batch. Some phones lack the required find, stat, mv or sha256sum behavior. Use the desktop MTP workflow if supported.

## Selective backup and restore

Set a suggested backup folder in Settings if desired. Under **Backup & restore**, browse storage, choose accessible files or folders and create a backup at an explicit destination. Keep the newly created 4uTools directory intact. It contains a version 1 manifest, files, SHA256SUMS, format metadata and the final backup report. A missing report means the backup is incomplete. Inspect backups before deleting any original. They are unencrypted. Keep a second copy on protected storage.

Use **Check a local backup** even when disconnected. Choose the folder containing manifest.json. The file list appears after integrity checks. In Activity choose **Backups and restores only** to review recent results without retaining file names. About lists past tests separately from live devices.

For restore choose the destination on the phone first, then Inspect & restore and pick the backup directory containing manifest.json. Inspection verifies format, report, paths, checksums and files before preview. It does not authenticate the creator. Only restore trusted backups. Confirm replacements deliberately. If interrupted, inspect the destination for completed files and .4utools-*.part remnants. Preserve the source and retry with a new preview. Never rely on this for accounts, credentials, private apps or full-device recovery.

## Apps

Load packages, search by package ID, filter user/system and toggle name order. Select a package for version and details. Android often omits the label or installer. Changes are limited to user 0 and non-system packages. Install APKs accepts a single trusted APK or all matching splits together. For an update, select the existing app first. Review the parsed package and version in the native prompt. Signing, enterprise policy, missing splits, insufficient space or user consent can prevent installation. An uninstall can permanently erase user data. Disabling an app can disrupt other apps. Test changes only on a disposable device. On an uncertain outcome, reload the inventory before taking another action.

## Screen Studio

Select an authorized phone. Choose maximum dimensions, bitrate, frame rate and optional full screen, control, audio or MKV recording. Approve only what you intend to expose. Refresh device facts if the API level is missing. The verified recording path is shown after a normal exit and a basic header check. Audio requires API 30 or higher and may still be unavailable. OEM policy and secure windows can block capture or control. Choose a private output folder when recording. Close the scrcpy window normally to finalize. An unsuccessful capture is not published to the requested filename. A crash can leave private temporary data. Use the local recording check even while disconnected to inspect the header, size and digest. The runner checks exit status, a finite Matroska segment, track and cluster markers. Streaming or incomplete files and some unusual layouts can be rejected. Check playback yourself before relying on the recording. Mirroring occupies the operation queue.

## Wireless debugging

Use a trusted private network. On Android 11 or later open Developer options, Wireless debugging and Pair device with pairing code. Enter the displayed IP and pairing port and the six digits. After pairing, enter the separate connection IP and port from the main Wireless debugging screen. Select the authorized endpoint in the header. Disconnect the matching authorized IP session in Wireless. For mDNS-only entries or an offline connection, use Android's own controls to forget the host. Turn wireless debugging off afterward. No network scan is required. If a port expires, request a fresh code and recheck both addresses.

## Diagnostics and troubleshooting

Diagnostics can export a connection report while the phone is unavailable. The authorization field is omitted for stale observations. Capturing logs and screenshots requires an authorized device and an approved ADB installation. Review connection and device facts before collecting logs. Logcat reads up to 200 recent entries into memory. Some potentially sensitive lines are replaced by […] before preview. Edit out remaining names, tokens and message content. Logs and serial are excluded from the JSON by default. Editing or reloading logs clears the inclusion checkbox. Device specifications are also excluded unless you opt in to sharing build and hardware details. Inspect the final preview and explicitly export to a protected folder. Screenshot writes a separate PNG after confirmation and folder selection. Do not share either file without reviewing it. There is no automatic cloud upload or continuous log file.

- **No server or protocol mismatch**. Check your official adb installation and close competing SDK tools yourself. Coordinate with other users before restarting shared services.
- **Unauthorized or offline**. Unlock the phone, check the RSA prompt and try another data cable. Check the manufacturer's Windows driver or Linux group and udev permissions. Never run the whole desktop as root.
- **Changed executable**. Stop, check the publisher and reselect the verified installation. The app does not fetch replacements.
- **No access or missing details**. Check Android version, user profile, package restrictions, tool versions and available space. Unavailable values stay unknown.
- **Database fails to open**. Close other instances. Preserve metadata.sqlite3 and any sidecars in the application local-data folder for com.fourutools.desktop. Check free space and permissions. Do not delete the database to recover. Backups and exports are separate files at the locations you chose.

## Review build controls

- **Compare connected devices** reads facts sequentially for 2–8 authorized sessions. Select a result to switch. A reconnect invalidates its row. Cancelling a comparison job skips the rest.
- **Import one portable file** opens a native picker. Choose a file on the phone from This PC on Windows or an MTP mount under GVFS on Linux. Pick a trusted local folder and check the destination. Unsupported virtual providers and existing destinations are refused. Use Browse portable devices for folders and uploads on supported providers. OS transfers have separate progress and confirmation.
- Keep exactly one approved scrcpy-server or scrcpy-server.jar beside scrcpy. A timer or closing the viewer normally finalizes recording. Control disables automatic clipboard sync. Avoid manual clipboard actions or dropping files on the viewer unless you intend to transfer them. A container check alone cannot certify playback.
- Closing the main window during queued work requests cancellation. Dismiss any native picker, wait for the queue to settle and close again.

## Portable tree copies · experimental

Select **Files → Browse portable devices**, then the phone and storage, independently of ADB. On Linux use an existing GIO MTP mount with the GVfs FUSE bridge. No automatic mounting. On Windows unlock and allow the WPD connection. If no writable storage appears, refresh or use the OS file manager. Use one device if labels are ambiguous.

Select a file or folder to download to a new local destination. Select Keep both before copying to add a generated suffix on conflict. Otherwise conflicts stop the copy. Upload file or folder puts the selection inside a fresh 4uTools directory. Verify the endpoints in the native prompt. Byte progress resets per file and verification pass. Unsupported names, duplicate items, inaccessible objects or a provider unable to report a size, commit or readback may stop the operation. Inspect both sides after interruption, including incomplete folders. The app never automatically repeats a transfer or deletes unknown device objects.

If a portable transfer stops, check **Activity**. A partial result can include the number of files individually verified before interruption and the original error. This count cannot certify the whole folder. Dismiss any pending system picker. If a provider has not confirmed a stop, the queue and normal exit remain blocked until the native call returns. Avoid another copy or unmount while a write may still be active. Once released, inspect both sides, browse again and pick a new destination. An earlier interruption alert is retained as history. There is no automatic resume.

## Update and interrupted work

Close the app and confirm that all tool processes stopped. Back up the entire closed application data directory and personal backups independently. Use a matching installer family and verified publisher and checksums from [release notes](release.md). The channel preference never updates the program for you. After updating, check the language, Activity and tool versions. Reapprove changed tools only after checking the publisher and companion files again.

If interrupted, preserve the current directory and SQLite sidecars before reopening. Check for an interrupted operation. Compare destination content before a new preview. Never assume that cancelling reversed a completed upload or package change. Check for a hidden .4utools-*.part file, a partial portable folder or an incomplete backup. Remove only data you independently recognize as disposable. Use free space on both ends. Never restore an incomplete backup.

If migration fails, close the app and preserve both versions. RC2 and RC3 save pre-v3-*.sqlite3 snapshots next to the database for v1/v2 upgrades. Keep these private. Restore an independently verified matching old application and whole closed data directory in an isolated profile for rollback. Never combine sidecars from different snapshots, edit the version marker or overwrite the only copy.

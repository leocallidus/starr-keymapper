# Startup and missing apps

Open Starr settings and click **Check again**. Launch any app directly through DroidLoom. What to do next depends on what you see.

![Check the selected app and status in Starr.](MEDIA/apps.png)

## Android will not open
Run `systemctl --user status droidloom.service` in your desktop terminal. If the service is missing, verify [DroidLoom installation](../start/droidloom.md). For an inactive service use `systemctl --user start droidloom.service`. On failure check the [journal](diagnostics.md).

## Android works
- **Catalog unavailable.** Let Android finish booting and refresh the list. Run Starr as the same user.
- **App missing.** Search by package ID. Already added apps appear in the main list. The app needs a launchable activity.
- **Standard presenter.** Compare both [DroidLoom versions](../start/compatibility.md). If the versions match, run the compatibility check on that page to see which interface failed.
- **Previous presenter version.** Save work in Android and [restart after updating](../maintenance/update.md).

## The Starr button disappeared after updating DroidLoom

If the journal says `expected INPUT ABI 9, found 10`, [update Starr](../maintenance/update.md) to 0.5.5-4 or later. For AppImage, repeat `--connect` with the new file. Save your Android work, close its windows and restart the service as described in the update guide.

If Android stopped starting after updating DroidLoom to 0.1.0-75 and the journal shows the Composer connection refused, update Starr to 0.5.5-5 or later. Starr 0.5.5-4 rejects the new Composer identity, so the service runs without Android windows.

Open the app and press Ctrl+Shift+F9. If the panel opens but a tap fails, [check input](input.md).

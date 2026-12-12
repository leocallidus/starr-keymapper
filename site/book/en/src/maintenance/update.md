# Update Starr

Read the [changelog](SITE/changelog/) and compare the entire build number, including the revision after the hyphen. Check runtime and image in the [compatibility table](../start/compatibility.md).

![Find the same app in the catalog after updating.](MEDIA/apps.png)

## In order
1. [Make a backup](config.md). Keep your old installer and SHA256SUMS.
2. If changing DroidLoom, first install both halves of a supported pair. Check that Android starts.
3. Verify the new file and repeat installation in the same format via [pacman](../install/arch.md), [apt](../install/deb.md) or [dnf](../install/rpm.md). For [AppImage](../install/appimage.md), check the new file and run the connection step again.
4. **Restart closes Android windows. Save your work.** Run `systemctl --user daemon-reload` and `systemctl --user restart droidloom.service` in your desktop user's terminal.

Reopen Starr settings. Check the presenter status and try one tap. If an older process is reported, inspect the [journal](../help/diagnostics.md). [Roll back](rollback.md) if the new pair is unsupported.

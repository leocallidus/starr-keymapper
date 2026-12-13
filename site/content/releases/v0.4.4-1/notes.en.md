# Controls after a DroidLoom update

If the Starr button disappeared and shortcuts stopped working after you updated to DroidLoom 0.1.0-65 or 0.1.0-66, install Starr 0.4.4-1. You can keep your current DroidLoom installation and saved layouts.

## What changed

- **Startup checks.** Starr previously recognized only two specific DroidLoom builds. It now checks the window and input interfaces, so compatible DroidLoom updates work without rebuilding Starr.
- **Requirements.** Install matching versions of droidloom-runtime and droidloom-image, starting at 0.1.0-63. The droidloom-base version can differ.
- **Diagnostics.** Starr reports the installed DroidLoom version. If the interfaces are incompatible, standard controls remain available and the [service log](https://leocallidus.github.io/starr-keymapper/en/book/help/diagnostics.html) explains why.

## How to update

1. Download one package for your system and verify it against SHA256SUMS. [Update Starr](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) using the same installation method. For [AppImage](https://leocallidus.github.io/starr-keymapper/en/book/install/appimage.html), run `--connect` again with the new file.
2. Save your work and close all Android windows. As your desktop user, run `systemctl --user daemon-reload` followed by `systemctl --user restart droidloom.service`.
3. Open an Android app with a saved layout. Press Ctrl+Shift+F9 to check the editor or F8 to enable mapped controls.

## Test coverage

We verified DroidLoom packages from 0.1.0-63 through 0.1.0-66 on Arch Linux. With 0.1.0-66, we tested a keyboard tap and cancellation of a held mouse action in Android. On Debian 13 and Fedora 44 we verified the upgrade from 0.4.3-1, detection of the 0.1.0-66 pair, launching Settings and AppImage on KWin Wayland, rollback and removal. Full Android sessions on those two distributions remain untested.

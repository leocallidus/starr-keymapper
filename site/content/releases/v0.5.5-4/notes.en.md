# Controls for DroidLoom 0.1.0-69

F8, Ctrl+Shift+F9 and taps mapped to keyboard and mouse buttons work again after upgrading DroidLoom to 0.1.0-68 or 0.1.0-69.

## What changed

DroidLoom switched to input ABI 10. The previous Starr build supported only ABI 9, so Android started with standard controls after the update.

Starr 0.5.5-4 supports both protocols and selects the right one at startup. Your layouts and calibration stay in place. If the package versions or input protocols disagree, DroidLoom keeps its standard controls.

## How to update

- Check that `droidloom-runtime` and `droidloom-image` have matching versions. See [system requirements](https://leocallidus.github.io/starr-keymapper/en/book/start/compatibility.html).
- [Update Starr](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) using the same installation method. For AppImage, run `--connect` with the new file.
- Save your work and close all Android windows. As your desktop user, run `systemctl --user daemon-reload` followed by `systemctl --user restart droidloom.service`.

Open an app with a saved layout. Press `Ctrl+Shift+F9` to open the editor, close it with `Esc` and press `F8` to enable controls.

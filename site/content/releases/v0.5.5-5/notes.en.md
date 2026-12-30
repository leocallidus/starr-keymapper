# Controls for DroidLoom 0.1.0-75

F8, Ctrl+Shift+F9, the editor and mapped keyboard and mouse controls work again after updating DroidLoom to 0.1.0-75.

## What changed

DroidLoom 0.1.0-75 changed how Android Composer is identified when it connects to the presenter. Starr 0.5.5-4 rejected the Composer, so Android could not start and no app opened.

Starr 0.5.5-5 builds the ABI 10 presenter from DroidLoom 0.1.0-75 and keeps the ABI 9 presenter for older releases. The presenter accepts the Composer from the running cell. Your layouts and calibration stay in place.

## Verified

On Arch Linux we tested Android startup, opening apps and Settings, taps, simultaneous keyboard and mouse controls, switching windows, F8, the editor and saved layouts with DroidLoom 0.1.0-75. On Debian 13 and Fedora 44 we tested the packages, compatibility check and launching Settings. The AppImage opened on all three systems.

## How to update

- Check that `droidloom-runtime` and `droidloom-image` have matching versions. See [system requirements](https://leocallidus.github.io/starr-keymapper/en/book/start/compatibility.html).
- [Update Starr](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) using the same installation method. For AppImage, run `--connect` with the new file.
- Save your work and close all Android windows. As your desktop user, run `systemctl --user daemon-reload` followed by `systemctl --user restart droidloom.service`.

Open an app with a saved layout. Press `Ctrl+Shift+F9` to open the editor, close it with `Esc` and press `F8` to enable controls.

# Simultaneous controls while moving

You can now press another button while moving and holding attack. Existing layouts work as soon as you update.

## What changed

In [Smart](https://leocallidus.github.io/starr-keymapper/en/book/game/controls.html), hold S and D, keep Space down to attack and press Q, F or R. Movement and attack used to take both available touches, so Starr could miss the next command.

- Starr sends up to 16 simultaneous touches, including a normal mouse click. Diagonal movement uses one touch.
- A [Tap](https://leocallidus.github.io/starr-keymapper/en/book/editor/tap.html) starts immediately. A very short press lasts 35 ms. Press again sooner and Starr ends the first touch to start the next one immediately. Long presses still last until release.
- Left-clicking no longer cancels aim. When you cancel aim, Starr restores movement and held taps. Pausing with F8 or losing focus clears all touches.

Only one binding can use a shared stick at a time. In Smart, release Q before aiming with E, and release Space before aiming with the right mouse button. See [bindings, groups and conflicts](https://leocallidus.github.io/starr-keymapper/en/book/editor/bindings.html).

## Update and verification

[Update Starr](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) using the same installation method. For AppImage, run `--connect` again with the new file. Save your work, close all Android windows and run `systemctl --user daemon-reload` and `systemctl --user restart droidloom.service` as your normal user. Open the app and press F8.

We tested input in an Android test app on two Arch Linux computers running DroidLoom 0.1.0-66. With S and D held, each computer registered all 100 presses of Space, Q, E, F and R from a virtual keyboard. We also verified 16 simultaneous touches and cancellation on pause.

# Held taps and frame rate controls

Hold a key or mouse button to keep a touch down. Starr now lets you set an FPS limit and choose a counter format for each app from the desktop.

## Controls

- A [Tap](https://leocallidus.github.io/starr-keymapper/en/book/editor/tap.html) starts immediately and lasts until release. This works in existing layouts. Keyboard repeat adds no extra touches.
- With [Smart](https://leocallidus.github.io/starr-keymapper/en/book/game/controls.html), press Q to activate Draco’s Super. Hold Space to attack continuously while moving with WASD. Press F8 to pause and clear active touches.
- For a button that needs a short pulse, select “Mode · Until release” in the Tap inspector. “Single tap” releases after 35 ms. Tap / aim keeps its existing hold threshold.

## Limit and counter

Starr follows the display refresh rate by default. Choose an app in Desktop, set its [FPS limit](https://leocallidus.github.io/starr-keymapper/en/book/display/fps.html) and select Apply. If a game keeps the old rate, close and reopen it.

A reading of **120 / 60** means the app submitted 120 frames in one second and the display showed 60. Choose either rate with an FPS label, the app number alone, or hide the counter. Actual rates depend on the app and hardware.

## Update

1. Verify the download against SHA256SUMS and [update Starr](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) with the same installation method. For AppImage, run `--connect` again with the new file.
2. Save your work and close all Android windows. As your desktop user, run `systemctl --user daemon-reload` followed by `systemctl --user restart droidloom.service`.
3. Open an app and press F8. Use Ctrl+Shift+F9 to open the editor.

We tested held attacks, movement and pause with Draco in the training grounds on two Arch Linux computers running DroidLoom 0.1.0-66. After restarting the game on the laptop, we measured 120 / 60 in training. The menu may stay at 60 FPS.

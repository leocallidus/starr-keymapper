# Aiming in bushes and on open ground

The white aiming guide follows the pointer more closely when you aim an attack, Super or gadget.

## What changed

Starr could mistake grass or a visual effect for the ring under your brawler. The guide would briefly swing away from the pointer while Starr located your brawler again.

Starr can now recognise a dim arc on just one side of the ring. When part of the ring disappears, the green marker above your brawler helps locate the centre. If the detected position changes abruptly, Starr checks it against the next frame. When both clues disappear, an active aim keeps the last known position. Read more about [tracking your brawler](https://leocallidus.github.io/starr-keymapper/en/book/game/tracking.html).

## Cancelling a gadget

Move the pointer back into the ring under your brawler. The gadget stick returns to the centre. The gadget stays cancelled even if you move the pointer away while holding `F`. Release `F` and hold it again to aim. You can still change direction in the same gesture for attacks and Supers.

## Testing and updating

Starr v0.5.5-2 has been tested and works with **DroidLoom 0.1.0-67**. We checked native packages and AppImage on Arch Linux, Debian 13 and Fedora 44 with KWin Wayland. Install [matching versions](https://leocallidus.github.io/starr-keymapper/en/book/start/compatibility.html) of `droidloom-runtime` and `droidloom-image`.

We compared the tracked centre of the brawler between consecutive frames in two gameplay recordings. Before the fix, the centre jumped more than 15 pixels 35 times. We observed no such jumps when we replayed the same clips with the fix.

[Update Starr](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) using the same installation method. For AppImage, repeat `--connect` with the new file. Save your work in Android, close its windows and run `systemctl --user daemon-reload` followed by `systemctl --user restart droidloom.service`. You can keep your existing layout.

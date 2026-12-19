# Changing the direction of gadget aim on F

You can now switch from aiming up to aiming down in one motion while holding F.

## Aiming down

Hold `F` and drag through the ring under your brawler. The white aiming guide briefly disappears inside the ring. Keep dragging down. Once the pointer is clearly below the ring, the guide reappears below your brawler. Release `F` to use the gadget in the selected direction.

You can change direction several times in one hold, even while moving with WASD. A small overshoot past the ring won’t restart the aim.

## Cancelling

- Move the pointer back into the ring and release `F`.
- To cancel immediately, press `Tab` or move the pointer to the bottom edge of the Android picture. Release `F` and hold it again to start a new aim.

A short press still sends a tap. Learn more about [gadget controls](https://leocallidus.github.io/starr-keymapper/en/book/editor/tap-aim.html).

## Testing and updating

We tested Starr v0.5.5-3 with **DroidLoom 0.1.0-67**. We checked native package installation and upgrades, opened Settings and ran the AppImage on Arch Linux, Debian 13 and Fedora 44 with KWin Wayland. We ran 360 pointer simulations covering direction changes and cancellation at Full HD and QHD.

[Update Starr](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) using the same installation method. For AppImage, repeat `--connect` with the new file. Save your work in Android, close its windows and run `systemctl --user daemon-reload` followed by `systemctl --user restart droidloom.service`. You can keep your existing layout.

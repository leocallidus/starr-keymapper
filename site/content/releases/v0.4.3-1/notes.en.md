# Cancel aim without snapping back

In Brawl Stars, move the pointer into the ring under your brawler and release. A small overshoot below the centre no longer flips your aim in the opposite direction.

## What changed

- **Attack, Super and gadget.** Cancellation used to require hitting a narrow strip at the centre. Starr now follows the size and position of the ring and accounts for perspective. In Smart layouts this applies to the right mouse button, E and a held F.
- **Changing direction.** Keep holding and drag a little farther beyond the ring to resume aiming. A fresh press still lets you aim close to your brawler. An effect hiding the ring won’t restart a cancelled aim.
- **Movement.** Starr restores movement after cancelling if you’re still holding WASD. A short press of F still sends a tap.
- **Bottom edge.** In any app, drag to the bottom edge of the Android picture to cancel until the next press. To aim down, release slightly above the edge. Tab still cancels aim.

## Installation and updates

This is the first stable release with all four x86_64 formats. Pick one package for [Arch Linux](https://leocallidus.github.io/starr-keymapper/en/book/install/arch.html), [Debian 13](https://leocallidus.github.io/starr-keymapper/en/book/install/deb.html) or [Fedora 44](https://leocallidus.github.io/starr-keymapper/en/book/install/rpm.html). The [AppImage](https://leocallidus.github.io/starr-keymapper/en/book/install/appimage.html) needs compatible system libraries and a separate service connection.

Use matching DroidLoom runtime and image versions. Both at 0.1.0-64 work across the four formats. Check your file against SHA256SUMS, save your work in Android and close its windows before restarting the service. You can keep your existing layouts.

## Test coverage

We checked cancellation and re-aiming using pointer paths from a game recording and an Android test app on Arch Linux. Debian 13 and Fedora 44 checks covered package transactions and the settings window on KWin Wayland. Full Android sessions on those two distributions remain untested.

**Known issue with containers.** The settings window crashed in a Debian 13 container without a graphics device when connected to the host’s KWin session. The same DEB and AppImage both opened successfully with KWin running inside Debian.

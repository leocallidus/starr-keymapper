# Gadget aim on F

Cancelling returns the gadget to the centre. Hold F again to aim in a new direction straight away.

## Using the gadget

In the [Smart layout](https://leocallidus.github.io/starr-keymapper/en/book/game/controls.html), a short press of F still sends a tap. Hold F to aim. The default threshold is 120 ms.

- To use the gadget, release F while the aiming guide is visible.
- To cancel, press Tab or move the pointer to the bottom edge of the Android picture. Then release F.
- To keep your options open, move the pointer back into the ring under your brawler. Release F inside the ring to cancel, or keep holding it and move out to aim again.

Previously the guide could disappear while the gadget button stayed off centre and stopped responding. Starr now moves the touch back to the centre of the stick and gives the game time to register the movement before cancelling. This also applies when you pause with F8.

## Aiming range

In the built-in Smart layouts the gadget radius has increased from 4.5% to 10% of the shorter screen dimension, matching the Super. Near an edge, Starr shortens travel only in directions that would take the touch off screen. The game sets the range of the ability itself.

Personal layouts keep their settings. If travel still feels short, open [Tap / aim](https://leocallidus.github.io/starr-keymapper/en/book/editor/tap-aim.html) and match the radius and sensitivity to your Super aim.

## Updating and testing

[Update Starr](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) using the same installation method. For AppImage, repeat `--connect` with the new file. Save your work, close Android windows and run `systemctl --user daemon-reload` and `systemctl --user restart droidloom.service` as your regular user. Before rolling back, export your layout and reduce the radius of any Tap / aim control near an edge until the entire circle fits on screen.

In the Training Grounds with Colt, we cancelled nine times in a row, including while moving diagonally, then aimed again and hit the target. We also compared gadget and Super directions at 1,080 pointer positions in each of the Full HD and QHD layouts.

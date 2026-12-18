# Origin and tracking

In Brawl Stars, Starr accounts for perspective and tracks the ring under your brawler. In bushes, a visible arc can be enough. If an effect hides the ring, Starr checks the green marker above your brawler. A sudden shift needs confirmation from another frame so a similar patch on the ground won’t pull the white guide away from your pointer. Processing stays on your computer.

![Manual aim selected on a test canvas without tracking.](MEDIA/aim.png)

When both landmarks disappear, a new aim can use the last position for up to 450 ms. After that it uses the fallback. An active gesture keeps the last known point until tracking resumes or the gesture ends. The point can become stale during complete occlusion.

Choose **Manual aim → Set aim origin**, put the cross at the ring centre and save. The initial reference is (1280, 752) in 2K or (960, 564) in Full HD. In diagnostics `player` contains the detected centre or `null`.

![The cross on the 0.3.0 test screen shows the aim origin. Adjust it before saving.](MEDIA/origin.png)

## Cancelling at the ring

1. In Smart, hold the right mouse button for an attack, E for a Super or F to aim a gadget.
2. Move the pointer into the ring under your brawler. The guide disappears. You can stop anywhere inside the ring.
3. Release to cancel. If you’re still holding WASD, movement continues.

For an aimed gadget, entering the ring cancels the gesture. You can move the pointer away and release `F` without using the gadget. Hold `F` again to aim.

For attack and Super, a slight overshoot won’t bring the guide back. To switch direction in the same gesture, drag farther beyond the ring. A fresh press lets you aim close to your brawler again. See [Manual aim](../editor/aim.md) for other ways to cancel.

# A key does nothing

Pick a safe action with an obvious result. Try an ordinary click. If that fails too, start with [service status](startup.md).

![Enable labels to compare the binding position with the target.](MEDIA/hints.png)

## Check input
1. Click inside the intended window, exit text entry and close the editor. Press F8 once and check control status.
2. Check the package and make sure the active slot contains a layout. Inspect the label and key in the [editor](../editor/open.md).
3. After rotating or resizing, compare the [canvas](../editor/canvas.md) with the image boundaries. Move your test tap to the center of the target and save.
4. For a stuck touch, release all buttons, press Tab to cancel aim and pause controls with F8. Check wheel scrolling with controls off.

If the channel disconnected, save your work and reopen the app window. Enable controls and test a single press. If it happens again, include [diagnostics](diagnostics.md) with the steps.

## A key only works on its own

Hold `S` and `D` and try the key. Then add Space. If the third touch fails, [update Starr](../maintenance/update.md) to 0.5.1-1 or later and restart the service. Check that independent buttons use different [groups](../editor/bindings.md).

If just one combination fails, temporarily bind the action to another key or mouse button. Some keyboards cannot report certain combinations to the system. Include the order of presses and releases when reporting a problem.

## Gadget aim disappears when dragging down

[Update Starr](../maintenance/update.md) to 0.5.5-3 or later. Hold `F` and drag through the ring under your brawler. The guide disappears inside the ring. Drag clearly below the ring to [resume aiming](../editor/tap-aim.md). Stop above the bottom edge of the Android picture. If you reach that edge or press `Tab`, release `F` and hold it again to start a new aim.

## The gadget button stays displaced after cancelling

[Update Starr](../maintenance/update.md) to 0.5.5-2 or later and restart the service. Check that `F` is bound to [Tap / aim](../editor/tap-aim.md). Press `Tab` before releasing `F` to cancel. If the button turns dark and displays a countdown, wait for the gadget to recharge.

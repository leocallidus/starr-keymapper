# Tap one point

Choose **+ Tap** for a single button and click its centre in the app. If the marker exists already, select it by name. Give it a useful name in the inspector, for example “Pause”.

![Quick tap is selected and bound to Space.](MEDIA/tap.png)

Select the binding slot and press a key or a supported mouse button. If it is occupied, cancel the transfer and [review the conflict](bindings.md). Check that the control is enabled.

## Short presses and holds

In **Until release** mode, Starr touches the point immediately and holds it for as long as you press the key or mouse button. Press briefly for one tap or keep pressing for a sustained action. Keyboard repeat adds no extra touches. Existing layouts get this behaviour automatically.

If you release the button in under 35 ms, Starr keeps the touch active until 35 ms have elapsed since the press. Press again sooner and Starr ends the first touch immediately to start the next one. This also applies when switching to another control in the same [group](bindings.md).

If a control always needs a short pulse, select **Mode · Until release** to switch to **Mode · Single tap**. This releases the touch after 35 ms even when the key stays down. Select the row again to restore holds. Factory layouts leave Single tap off.

Save the layout, press `F8` and try both a short press and a hold. Pausing or losing focus clears active touches. To aim with the pointer, see [Tap / aim](tap-aim.md).

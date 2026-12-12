# Tap and hold

When one screen button accepts two gestures, choose **+ Tap / aim**. For an existing tap use **Add aim to tap**. Assign one button and check both centre and origin.

![The combined control with its hold threshold in the inspector.](MEDIA/hold.png)

The default threshold is **120 ms**. A short press sends a tap on release. Holding until the threshold switches to directional control. Releasing in the neutral zone after a hold keeps the action cancelled.

Compare a brief press with a deliberate hold. If normal taps often become holds, increase the threshold. The permitted range is 60 to 450 ms. Older Starr versions may not recognise this control. Export a copy before rolling back.

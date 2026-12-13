# FPS counter

## Set a limit for an app

Open **Starr Keymapper** on the desktop and select an app. Under **FPS limit**, keep **Match display** or choose a preset from 24 to 360 FPS. Select **Apply**. The setting covers every layout for this app and survives restarts.

![FPS limit and counter format in the Starr Keymapper window.](MEDIA/rates.png)

By default, Starr follows the refresh rate of the monitor showing the window. A manual selection requests a specific refresh rate from Android. The app and hardware determine the actual frame rate. If the rate stays low after you raise the limit, close the app completely and reopen it.

For Brawl Stars, try **120 FPS** and check the training grounds. The menu may stay at 60 FPS. A reading of **120 / 60** means the app submitted 120 frames in the last second and the display showed 60. Your monitor keeps its own refresh rate.

## Choose a format

Select **FPS counter** in the same window and choose **Apply**. Numbers in the menu are examples.

| Option | Example |
|---|---|
| App / display | **120 / 60**, the default |
| App | **120 FPS** |
| Display | **60 FPS** |
| Number only | **120** for the app, without the unit |
| Hidden | Hides the counter and keeps the selected limit |

Readings update once a second. A still screen can read zero. If app measurements are unavailable, the default shows only **FPS: 60** and the two app-only formats show a dash. Diagnostics report the two measurements as `submitted_fps` and `presented_fps`.

## Position and appearance

![Position, background and typeface controls for the counter.](MEDIA/fps.png)

In the editor, open **FPS** or the counter under **Layouts**. Pick a corner, a background colour in `#RRGGBB` or transparency, and a typeface. Check the preview and select **Apply**. You can also clear **Show FPS** to hide it in the app.

The counter starts in the bottom left. In the top left it sits below the visible Starr button. It passes clicks through and stays visible while controls are paused.

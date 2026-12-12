# FPS counter

The counter starts enabled in the bottom left. Once per second it counts new window frames acknowledged by Wayland. **FPS: 0** is expected on a still screen. The counter stays visible while paused and passes clicks through.

![Position, background and typeface controls for the counter.](MEDIA/fps.png)

Open **FPS** or the counter under **Layouts**. Pick one of four corners. Set the background to `#RRGGBB` or choose transparency. Preview Noto Sans, Bold, Mono or Serif.

Select **Apply**. In the top left the counter sits below the visible Starr button. To remove it, turn off **Show FPS** and apply. Diagnostics report the current reading in `presented_fps`.

# Game surface size

A 2560×1440 monitor may host a smaller game window. The KDE panel, title bar and session scale affect available space. Record the current window size so you can restore it later.

For a 2560×1440 display at 100% scale, set the size for Brawl Stars alone from your user terminal.

```sh
droidloomctl window-mode windowed --width 2560 --height 1440 --package com.supercell.brawlstars
```

In KWin window rules match the class `com.supercell.brawlstars` exactly. Select the intended monitor and apply full screen initially. Close the game when safe and open it again.

In [diagnostics](../help/diagnostics.md) compare `geometry.display` and `geometry.logical`. In this example both should be `[2560, 1440]`. To revert, disable your new rule and repeat the command with the previous dimensions.

![Smart markers on the 0.2.7 test canvas in Russian. Check the distance to the right edge.](MEDIA/smart.png)

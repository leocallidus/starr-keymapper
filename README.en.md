# Starr Keymapper

[Руководство на русском](README.md) · [Download](https://leocallidus.github.io/starr-keymapper/en/#download) · [Handbook](https://leocallidus.github.io/starr-keymapper/en/book/) · [Changelog](https://leocallidus.github.io/starr-keymapper/en/changelog/) · [Website sources](site/README.en.md)

Starr adds keyboard and mouse controls to Brawl Stars and other apps in DroidLoom on Arch Linux x86_64 with KDE Wayland. Version 0.4.1 supports the verified DroidLoom runtime and image pairs 0.1.0-64 and 0.1.0-63. The service uses standard DroidLoom controls if compatibility checks fail. [Test builds for Arch, Debian, Fedora and AppImage](https://github.com/leocallidus/starr-keymapper/releases/tag/v0.4.1-2-rc.1) are being verified separately.

## Installation

Install the package with `sudo pacman -U ./starr-keymapper-0.4.1-1-x86_64.pkg.tar.zst`. Close Android windows before running `systemctl --user daemon-reload` and `systemctl --user restart droidloom.service`. Open **Starr Keymapper** in the application menu and click **Open game**.

## DroidLoom apps

1. Select **Add app…** and search by name or package ID. The list shows launchable DroidLoom apps that you have yet to add. Multiple launchers for one package share a layout.
2. Click **Add**, then **Open app**. In the app, press **Ctrl+Shift+F9** to position the default WASD stick, Space tap and right mouse aim. Save your changes and press **F8**. Both portrait and landscape windows are supported.
3. Choose an app in the dropdown or focus an added Android window. Switching apps cancels active touches and pauses mapping. Text input also pauses mapping.
4. **Remove from Starr** disables mapping for the app. The Android app stays installed and its saved layouts are available when you add it again. Brawl Stars is always pinned.

Starr saves the app list in `applications.json` and individual layouts under `applications/<package>/profiles-v2.json` in the Starr configuration directory. Brawl Stars keeps the existing top-level `profiles-v2.json`. Player tracking and perspective correction are specific to Brawl Stars.

## Language and layouts

The **Language** menu offers **Automatic**, **English** and **Русский**. Automatic mode follows the Linux session language and falls back to English. A change applies to settings and the open editor. Keyboard legends follow the physical keyboard layout. Personal layout names are preserved.

For Brawl Stars, choose **Smart 2K** for a 2560×1440 game surface or **Smart FullHD** for 1920×1080 under **Local layouts**, then click **Select**. Both layouts ship with Starr. A new installation follows the initial game surface. An update keeps your existing selection. Changes to a factory layout are saved as a separate copy.

Layout selection leaves the game resolution unchanged. To set a default size for this game, use `droidloomctl window-mode windowed --width 2560 --height 1440 --package com.supercell.brawlstars` or substitute 1920 and 1080. Use a KWin fullscreen rule matching only the window class `com.supercell.brawlstars` to keep panels and decorations from reducing the available height. Check both `geometry.display` and `geometry.logical` in **Copy diagnostics** at 100% display scale.

## Playing

| Control | Action |
| --- | --- |
| F8 | Enable or pause controls in the focused game window |
| W, A, S, D | Move |
| Space | Quick attack |
| Hold the right mouse button | Aim at the cursor and release to attack |
| E or Q | Aim Super or use quick Super |
| F | Tap the gadget or hold to aim |
| R | Hypercharge |
| Tab | Cancel aiming |
| Ctrl+Shift+F9 | Open the editor |

Fast sweeps use the latest pointer position and a smaller vertical neutral zone. Pausing in the center or leaving the canvas cancels the current contact. Keep holding the button and move back into the aiming area to resume. Releasing in the center cancels the action. After Tab, a left click or a focus change, start a new hold.

With mapping enabled, Starr tracks the foot ring in Brawl Stars, including in grass. It measures the offset to the green marker above the player so it can follow that marker if the ring is obscured. Frames are processed locally without recording. On press and release Starr checks the latest completed frame. If both cues disappear, an active drag keeps its last origin until tracking resumes or the drag ends. New drags use the profile origin after 450 ms without either cue. Movement while both cues are hidden may go undetected. The default origin is (1280, 752) for Smart 2K and (960, 564) for Smart FullHD. The game controls the maximum reach, width and shape of the guide.

## Editing and backup

- In the game window click **Starr** or press **Ctrl+Shift+F9**. Open **Layouts** to select a profile, create a layout, or rename it. **Create Smart** makes an editable layout. **Add from Smart** fills gaps while preserving existing bindings.
- Select **Check canvas** and click two opposite corners of the game area, or choose **Full canvas**. Drag controls onto the matching game buttons. Select **Manual aim → Set aim origin** and click the center of the character's foot ring if you need to change the fallback point.
- Use **+ Stick**, **+ Tap**, **+ Aim** or **+ Tap / aim** and click the canvas. Click a binding and press the desired key. Esc cancels. Set the hold threshold for combined actions between 60 and 450 ms. Controls with unassigned keys stay disabled.
- Use Shift+click to select multiple controls, Ctrl+C and Ctrl+V to copy and paste, and Ctrl+Z to undo. Zoom with Ctrl+wheel and pan with the middle mouse button. Ctrl+0 resets the view.
- **Show key hints in game** displays bindings when controls are enabled. **FPS counter** lets you set the corner, font and background. Click **Save**, then press F8 to resume.
- Use **Import**, **Export** and **Export draft** in settings to transfer individual layouts. Back up `applications.json`, the `applications/` directory, `profiles-v2.json`, `profile.json`, `language.json`, `ui.json`, `fps.json` and `controls.json` if present under `$XDG_CONFIG_HOME/starr-keymapper` or `~/.config/starr-keymapper`.
- For troubleshooting use **Check again**, **Copy diagnostics** and `journalctl --user -u droidloom.service`. To uninstall run `sudo pacman -R starr-keymapper`, reload the user service definitions and restart DroidLoom.

Build with `makepkg` from `packaging/arch`. The package verifies the DroidLoom source archive and uses locked Rust dependencies. Starr is licensed under GPL-3.0-or-later.

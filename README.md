<p align="center">
  <strong>English</strong> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://leocallidus.github.io/starr-keymapper/en/"><img src="assets/icons/hicolor/scalable/apps/org.starrkeymapper.Settings.svg" width="92" height="92" alt="Starr Keymapper"></a>
</p>

<h1 align="center">Starr Keymapper</h1>

<p align="center">Map your keyboard and mouse to Android touch controls in DroidLoom on Linux.</p>

<p align="center">
  <a href="https://github.com/leocallidus/starr-keymapper/releases/latest"><img src="https://img.shields.io/github/v/release/leocallidus/starr-keymapper?label=release&amp;color=5534d9&amp;sort=date" alt="Latest stable release"></a>
  <a href="https://github.com/leocallidus/starr-keymapper/actions/workflows/packages.yml"><img src="https://img.shields.io/github/actions/workflow/status/leocallidus/starr-keymapper/packages.yml?branch=main&amp;label=packages&amp;logo=githubactions&amp;logoColor=white" alt="Linux package build status"></a>
  <a href="https://leocallidus.github.io/starr-keymapper/en/book/start/compatibility.html"><img src="https://img.shields.io/badge/Linux-x86__64-5534d9?logo=linux&amp;logoColor=white" alt="Linux x86_64"></a>
  <a href="https://leocallidus.github.io/starr-keymapper/en/book/start/compatibility.html"><img src="https://img.shields.io/badge/KDE_Plasma-Wayland-285ba0?logo=kde&amp;logoColor=white" alt="KDE Plasma · Wayland"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-315c54" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/en/#download">Download</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/en/book/">Handbook</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/en/changelog/">Changelog</a> ·
  <a href="https://github.com/leocallidus/starr-keymapper/issues">Issues</a>
</p>

<p align="center">
  <a href="https://leocallidus.github.io/starr-keymapper/en/#demo"><img src="site/media/en/preview.png" width="840" alt="The Space marker sits over Play in the Starr layout editor"></a>
</p>

<p align="center"><em>The native Starr editor over an illustrated player. <a href="https://leocallidus.github.io/starr-keymapper/en/#example">See how Space triggers a tap</a>.</em></p>

Put a marker on Play, bind it to <kbd>Space</kbd> and save. In a game you can use the same key for an attack, move with <kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> and aim with the mouse. Starr remembers each Android app’s layouts and pauses when you switch apps.

## Quick start

Try your first binding in **Android Settings**. You only need a row that opens a submenu. Leave switches and text fields alone for this test.

### 1. Check your desktop

The stable example below uses **Starr v0.5.5-5** on **Arch Linux x86_64**, KDE Plasma on Wayland, a systemd user session and GTK 4.18 or newer. [Set up DroidLoom first](https://leocallidus.github.io/starr-keymapper/en/book/start/droidloom.html) if Android is missing.

```sh
pacman -Q gtk4 droidloom-runtime droidloom-image
droidloomctl status
droidloomctl launch com.android.settings
```

Use **matching versions** of `droidloom-runtime` and `droidloom-image` starting at `0.1.0-63`. Starr checks compatibility at startup. **Starr 0.5.5-5 is compatible with DroidLoom 0.1.0-75** (ABI 10). See [test results](https://leocallidus.github.io/starr-keymapper/en/book/start/compatibility.html).

Check that you can open a submenu with the mouse. If the versions differ or the window won’t open, check [compatibility](https://leocallidus.github.io/starr-keymapper/en/book/start/compatibility.html) before installing Starr.

### 2. Verify and install

Download the [Arch package](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/starr-keymapper-0.5.5-5-x86_64.pkg.tar.zst) and [SHA256SUMS](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/SHA256SUMS) from the same release into an empty directory. Open a terminal there.

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Continue only if the **package filename** is marked `OK`. For a different release, use the matching file and [installation instructions](https://leocallidus.github.io/starr-keymapper/en/#download).

```sh
sudo pacman -U ./starr-keymapper-0.5.5-5-x86_64.pkg.tar.zst
```

> [!IMPORTANT]
> Restarting DroidLoom closes Android windows. Save your work and close your apps first. Run the next commands as your desktop user.

```sh
systemctl --user daemon-reload
systemctl --user restart droidloom.service
```

### 3. Make Space open a submenu

1. Launch **Starr Keymapper** from the desktop menu. Choose **Add app…**, find `com.android.settings`, select **Add**, then **Open app**.
2. In the Android window, press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>F9</kbd>. If prompted, use **Check canvas** to mark two opposite corners of the Android content. Exclude the title bar and empty margins.
3. Select **Quick tap**, confirm the Space binding and drag the marker centre over the row you chose.
4. Choose **Save**, press <kbd>F8</kbd> to resume controls and press <kbd>Space</kbd> once. The submenu should open. Press <kbd>F8</kbd> again to pause.

Starr taps a position on the canvas. Scrolling the list can move another row under that position. [Follow the illustrated walkthrough](https://leocallidus.github.io/starr-keymapper/en/book/start/first-tap.html) to check alignment.

<details>
<summary>See where to add an Android app</summary>

![Starr’s application catalog with Settings and its Android package ID](site/media/en/apps.png)

Search by app name or package ID. Launchers for the same package share layouts. **Remove from Starr** keeps the Android app installed and its saved layouts available when you add it again.

</details>

## Downloads and release channels

**On 30 December 2026 we verified [Starr v0.5.5-5](https://github.com/leocallidus/starr-keymapper/releases/tag/v0.5.5-5) with DroidLoom 0.1.0-75.** Starr 0.5.5-5 fixes Android startup after DroidLoom 0.1.0-75 changed how Android Composer is identified. The updated ABI 10 presenter works with the running cell and keeps your saved layouts.

On Arch Linux we tested Android startup, opening apps and Settings, taps, simultaneous keyboard and mouse controls, switching windows, F8, the editor and saved layouts. On Debian 13 and Fedora 44 we tested the packages, compatibility check and launching Settings. The AppImage opened on all three systems. [See the test details](https://leocallidus.github.io/starr-keymapper/en/book/start/compatibility.html).

| x86_64 system | Package | Installation |
| --- | --- | --- |
| Arch Linux | [`starr-keymapper-0.5.5-5-x86_64.pkg.tar.zst`](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/starr-keymapper-0.5.5-5-x86_64.pkg.tar.zst) | [Install with pacman](https://leocallidus.github.io/starr-keymapper/en/book/install/arch.html) |
| Debian 13 | [`starr-keymapper_0.5.5-5_amd64.deb`](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/starr-keymapper_0.5.5-5_amd64.deb) | [Install with APT](https://leocallidus.github.io/starr-keymapper/en/book/install/deb.html) |
| Fedora 44 | [`starr-keymapper-0.5.5-5.x86_64.rpm`](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/starr-keymapper-0.5.5-5.x86_64.rpm) | [Install with DNF](https://leocallidus.github.io/starr-keymapper/en/book/install/rpm.html) |
| AppImage | [`Starr-Keymapper-0.5.5-5-x86_64.AppImage`](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/Starr-Keymapper-0.5.5-5-x86_64.AppImage) | [Connect to DroidLoom](https://leocallidus.github.io/starr-keymapper/en/book/install/appimage.html) |

The [download page](https://leocallidus.github.io/starr-keymapper/en/#download) lists verified stable packages, checksums and source. On other operating systems, scroll past the Linux notice to download for another computer. Before trying the [AppImage](https://leocallidus.github.io/starr-keymapper/en/book/install/appimage.html), back up your layouts and remove any system Starr package. Disconnect with `--disconnect` before deleting the AppImage.

## Designing a layout

Open **Layouts** to create or rename a layout. Save separate layouts for portrait and landscape windows if the buttons move when the app rotates. Add a control, place it on the canvas and select its binding. Movement uses keyboard keys. Tap and aim also accept mouse buttons.

| If you want to… | Choose | Adjust |
| --- | --- | --- |
| Move in several directions | [Stick](https://leocallidus.github.io/starr-keymapper/en/book/editor/stick.html) | Place the centre over the virtual stick and set its radius. |
| Press or hold a button | [Tap](https://leocallidus.github.io/starr-keymapper/en/book/editor/tap.html) | Assign a key or mouse button. Touch lasts until release. Choose Single tap for a fixed pulse. |
| Drag towards the pointer | [Aim](https://leocallidus.github.io/starr-keymapper/en/book/editor/aim.html) | Set the aim origin, radius and sensitivity. |
| Tap or aim with the same button | [Tap / aim](https://leocallidus.github.io/starr-keymapper/en/book/editor/tap-aim.html) | Start at 120 ms. Raise the threshold if taps become holds. The range is 60–450 ms. |

When you paste a control, check its binding. If a key is already taken, the copy stays disabled until you assign a free key and enable it. Starr supports up to 16 simultaneous touches, including a normal mouse click. Only one control in a group can use the same stick at a time. [Bindings, groups and conflicts](https://leocallidus.github.io/starr-keymapper/en/book/editor/bindings.html)

### Keyboard and mouse reference

| Shortcut | In the app or editor |
| --- | --- |
| <kbd>F8</kbd> | Enable or pause mapping in the focused app |
| <kbd>Tab</kbd> | Cancel the current aim without releasing an action |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>F9</kbd> | Open the editor, also available via the Starr button |
| <kbd>Shift</kbd> + click | Extend the selection |
| <kbd>Ctrl</kbd> + <kbd>C</kbd> / <kbd>V</kbd> / <kbd>Z</kbd> | Copy, paste or undo |
| <kbd>Ctrl</kbd> + wheel / middle drag / <kbd>Ctrl</kbd> + <kbd>0</kbd> | Zoom, pan or restore the full view |
| <kbd>Esc</kbd> | Cancel key capture or leave the editor |

- [Show key hints in game](https://leocallidus.github.io/starr-keymapper/en/book/display/hints.html) displays active bindings while mapping is enabled.
- In Desktop, select the app, **FPS limit** and [counter format](https://leocallidus.github.io/starr-keymapper/en/book/display/fps.html). The default follows your display. In **120 / 60**, the first number counts frames from the app and the second counts frames shown. Restart the app if it keeps the old rate.
- In the [Language menu](https://leocallidus.github.io/starr-keymapper/en/book/display/language.html), **Automatic** follows the desktop language and falls back to English. You can select **English** or **Русский** at any time. Key legends follow your keyboard layout.

### Cancel an aim

**In Brawl Stars**, move the pointer into the ring under your brawler and release the button to cancel an attack, Super or gadget. A small overshoot won’t restart the aim. To change direction, keep holding the button and drag clearly beyond the ring. For example, hold `F` and drag down through the ring to switch gadget aim from up to down.

**In any app (0.4.2 and later)**, drag to the bottom edge of the Android picture while holding the aim button. You can then release anywhere. Press again to start a new aim.

To aim down, release slightly above the edge. The cancel strip is about 11 pixels high at 1080p and 14 at 1440p. A cropped layout uses the bottom of the selected canvas. You can also press <kbd>Tab</kbd> to cancel.

## Brawl Stars presets

Brawl Stars is pinned in Starr. Choose **Open game**, then **Local layouts → Smart FullHD** for a 1920×1080 canvas or **Smart 2K** for 2560×1440. Click **Select**. A fresh setup uses the initial surface size. Updates preserve your selection and editing a factory layout creates a personal copy.

| Binding | Default Smart action |
| --- | --- |
| W, A, S, D | Move |
| Space | Quick attack |
| Hold the right mouse button | Aim at the cursor and release to attack |
| E / Q | Directional Super / quick Super |
| F | Tap the gadget or hold to aim |
| R | Hypercharge |
| Tab | Cancel aiming |

<details>
<summary>Canvas size, Smart copies and tracking behaviour</summary>

A preset leaves the game resolution unchanged. To set a default window size for this game, close it and run the following command. Substitute `1920` and `1080` for FullHD.

```sh
droidloomctl window-mode windowed --width 2560 --height 1440 --package com.supercell.brawlstars
```

Reopen the game. At 100% desktop scale compare `geometry.display` and `geometry.logical` in **Copy diagnostics**. If panels reduce the available height, see the [KWin rule for this window](https://leocallidus.github.io/starr-keymapper/en/book/game/display.html). **Create Smart** starts a separate layout. **Add from Smart** fills gaps and preserves existing bindings.

With mapping enabled, Starr processes frames locally without recording them. It tracks the ring under the player and uses the green marker as a second reference. If both disappear, an active drag keeps its last origin until tracking resumes or the drag ends. After 450 ms, new drags use the saved origin, initially `(1280, 752)` for 2K or `(960, 564)` for FullHD. Set it with **Manual aim → Set aim origin**. [Player tracking and perspective correction](https://leocallidus.github.io/starr-keymapper/en/book/game/tracking.html) are specific to Brawl Stars.

Releasing in the neutral zone cancels the action. After leaving through the top or sides, move back beyond the neutral zone to resume. After Tab or a focus change, start a new hold.

</details>

## Troubleshooting

| Symptom | First check |
| --- | --- |
| The Starr button is missing | Select **Check again**. If the compatibility check fails, DroidLoom uses standard input. [Check service status](https://leocallidus.github.io/starr-keymapper/en/book/help/startup.html). |
| F8 seems to do nothing | Focus an added Android window, leave text input, release held keys and press F8. [Window focus](https://leocallidus.github.io/starr-keymapper/en/book/apps/windows.html). |
| Every tap lands off target | Recheck the [canvas edges](https://leocallidus.github.io/starr-keymapper/en/book/editor/canvas.html) after resizing or rotating. Choose **Full canvas** only when Android fills the surface. |
| One binding is missing | Check for an unassigned key or conflict in the [inspector](https://leocallidus.github.io/starr-keymapper/en/book/editor/bindings.html). |

For a [bug report](https://github.com/leocallidus/starr-keymapper/issues/new), include the Starr and DroidLoom versions, your desktop session and the shortest steps that reproduce the problem. Review **Copy diagnostics** and `journalctl --user -u droidloom.service` for personal paths and app names before sharing. [Diagnostics guide](https://leocallidus.github.io/starr-keymapper/en/book/help/diagnostics.html) · [Local data and privacy](https://leocallidus.github.io/starr-keymapper/en/book/reference/privacy.html)

## Backup, updates and removal

Use **Export…** for one saved layout or **Export draft…** while editing. To restore it, select the same app and choose **Import…**. For a full [backup](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/config.html), save changes, close the editor and settings, then copy the entire configuration directory.

```sh
dir="${XDG_CONFIG_HOME:-$HOME/.config}/starr-keymapper"
backup=$(mktemp -d "$HOME/starr-backup.XXXXXXXX") &&
  cp -a "$dir" "$backup/" && echo "$backup"
```

`applications.json` holds the app list. Each app has `applications/<package>/profiles-v2.json`. Brawl Stars uses the top-level `profiles-v2.json`. Keep the older `profile.json` for rollback and `language.json`, `ui.json`, `fps.json` and `controls.json` for preferences.

To [remove Starr on Arch](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/remove.html), save your Android work, run `sudo pacman -R starr-keymapper` and repeat the two user service commands from step 2. Open Settings and test a normal click. See [updates](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/update.html) and [rollback](https://leocallidus.github.io/starr-keymapper/en/book/maintenance/rollback.html) before changing versions.

## Build and contribute

Starting with build 0.5.5-4, Starr includes two DroidLoom presenters for input ABIs 9 and 10. At service startup, the launcher checks the installed package pair and the interfaces of the Wayland presenter, Android Composer and InputFlinger. It selects a presenter only when Composer and InputFlinger agree on a supported input ABI.

After installation, run `/usr/lib/starr-keymapper/check-droidloom` or use the AppImage with `--check`. Success prints the installed version. If the check fails, the service keeps standard controls and logs the reason in `journalctl --user -u droidloom.service`.

On Arch, install base-devel, Git, Rust, pkgconf, GTK 4.18+, libxkbcommon, Noto fonts and the compatible DroidLoom pair. From a checkout or a verified source archive, run as a regular user.

```sh
cargo test --workspace --locked
cd packaging/arch
makepkg
pacman -Qp ./starr-keymapper-*.pkg.tar.zst
```

The recipe verifies both pinned DroidLoom source archives and builds the patched presenters and the settings app with locked dependencies. See the [build guide](https://leocallidus.github.io/starr-keymapper/en/book/reference/build.html) for prerequisites and output checks.

| Area | Source |
| --- | --- |
| Bindings, profiles and input processing | [crates/core](https://github.com/leocallidus/starr-keymapper/tree/main/crates/core) |
| Desktop settings and app catalog | [crates/settings](https://github.com/leocallidus/starr-keymapper/tree/main/crates/settings) |
| DroidLoom presenter integration | [integration](https://github.com/leocallidus/starr-keymapper/tree/main/integration) |
| Linux packages and release tooling | [packaging](https://github.com/leocallidus/starr-keymapper/tree/main/packaging) |
| Astro site, Motion example and both mdBook editions | [Website contributor guide](https://github.com/leocallidus/starr-keymapper/blob/main/site/README.md) |

Include a reproducible example and test results with changes. For interface work, attach a screenshot with private data removed and check both languages. Reserve the `starr-probe` feature for the test rig.

Starr Keymapper is licensed under [GPL-3.0-or-later](LICENSE). See [third-party credits](https://leocallidus.github.io/starr-keymapper/licenses/credits.txt). Brawl Stars is a trademark of Supercell. Starr is an independent project.

# System requirements

Starr runs on x86_64 Linux. You’ll need Wayland, a systemd user session, GTK 4.18 or later and a working DroidLoom installation. Allow at least 20 GiB of free space when installing DroidLoom. We tested the desktop interface with KDE’s KWin compositor.

## Check the system

Run these commands in a terminal in your desktop session.

```sh
cat /etc/os-release
uname -m
echo "$XDG_SESSION_TYPE"
```

Look for `x86_64` and `wayland`. Use the command for your distribution to check the installed packages, including when you use the [AppImage](../install/appimage.md).

**Starr v0.5.5-4 is compatible with DroidLoom 0.1.0-73.** If you already have Starr 0.5.5-4, you can keep it installed. It selects input ABI 10 automatically. If F8 and Ctrl+Shift+F9 stopped working on an earlier version of Starr, [update Starr and restart the service](../maintenance/update.md). Your layouts and calibration stay in place.

Starr 0.5.5-4 requires **matching versions** of `droidloom-runtime` and `droidloom-image`, starting at `0.1.0-63`. The versions of `droidloom-base` and add-ons can differ. If Android is missing, [set up DroidLoom](droidloom.md) first.

| System | Check installed versions | Verified DroidLoom versions |
|---|---|---|
| [Arch Linux](../install/arch.md) | `pacman -Q gtk4 droidloom-runtime droidloom-image` | 0.1.0-63, 0.1.0-64, 0.1.0-65, 0.1.0-66, 0.1.0-67, 0.1.0-68, 0.1.0-69, 0.1.0-70, 0.1.0-71, 0.1.0-73 |
| [Debian 13](../install/deb.md) | `dpkg-query -W libgtk-4-1 droidloom-runtime droidloom-image` | 0.1.0-69, 0.1.0-71, 0.1.0-73 |
| [Fedora 44](../install/rpm.md) | `rpm -q gtk4 droidloom-runtime droidloom-image` | 0.1.0-69, 0.1.0-71, 0.1.0-73 |

The table lists the package pairs we tested for input protocol selection. On Arch Linux with DroidLoom 0.1.0-70, we checked protocol selection only.

## Tests on DroidLoom 0.1.0-73

On 25 December 2026 we tested the published Starr 0.5.5-4 packages under KWin Wayland.

- **Arch Linux.** In an Android test app we toggled controls with F8, opened the editor with Ctrl+Shift+F9 and closed it with Esc. Space sent taps to the expected position at 1280×720 and 960×540. Android received all eight rapid taps during movement. Scrolling kept both keyboard and mouse controls working.
- **Switching windows.** When we switched between two windows of the test app, Android cancelled both touches in the first window. The gesture stayed out of the second window. Controls worked again when we returned.
- **Settings.** On Arch Linux we exported, imported and switched layouts. The selected layout, tap coordinates and 30 FPS limit survived a service restart.
- **All three systems.** We tested installation, upgrading from 0.5.5-3, rollback, removal, opening Settings and running the AppImage. We used containers for Debian 13 and Fedora 44. We tested Android input on Arch Linux.

**If you run Starr in a Debian 13 container**, use Debian’s own KWin Wayland session. Settings and the AppImage opened with KWin 6.3.6 in our DroidLoom 0.1.0-71 test. When we connected the same container to an external KWin 6.8.4 session on Arch Linux, Starr and the standard GTK 4.18.6 apps (`gtk4-demo` and `gtk4-widget-factory`) crashed on startup.

## After a DroidLoom update

Starr checks window and input interfaces when the service starts. Build 0.5.5-4 automatically selects input ABI 9 or 10. After installing a system package, run this command to check the installed pair.

```sh
/usr/lib/starr-keymapper/check-droidloom
```

For [AppImage](../install/appimage.md), run the downloaded file with `--check`. Success prints the version. If the check fails, standard controls remain available. Compare both package versions and check the [service log](../help/diagnostics.md).

If you lost shortcuts after an update and still use Starr 0.4.3-1 or earlier, [update Starr](../maintenance/update.md). The [version table](../reference/glossary.md) lists the requirements for older releases.

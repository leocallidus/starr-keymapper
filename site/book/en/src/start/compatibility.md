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

**Starr v0.5.5-4 supports DroidLoom 0.1.0-69.** If F8 and Ctrl+Shift+F9 stopped working after upgrading to 0.1.0-68 or 0.1.0-69, [update Starr and restart the service](../maintenance/update.md). Your layouts and calibration stay in place.

Starr 0.5.5-4 requires **matching versions** of `droidloom-runtime` and `droidloom-image`, starting at `0.1.0-63`. The versions of `droidloom-base` and add-ons can differ. If Android is missing, [set up DroidLoom](droidloom.md) first.

| System | Check installed versions | Verified DroidLoom versions |
|---|---|---|
| [Arch Linux](../install/arch.md) | `pacman -Q gtk4 droidloom-runtime droidloom-image` | 0.1.0-63, 0.1.0-64, 0.1.0-65, 0.1.0-66, 0.1.0-67, 0.1.0-68, 0.1.0-69 |
| [Debian 13](../install/deb.md) | `dpkg-query -W libgtk-4-1 droidloom-runtime droidloom-image` | 0.1.0-69 |
| [Fedora 44](../install/rpm.md) | `rpm -q gtk4 droidloom-runtime droidloom-image` | 0.1.0-69 |

The table lists the package versions we tested for input protocol selection. On Arch Linux with DroidLoom 0.1.0-69, we also tested F8, opening the editor and sending a tap with Space in an Android test app. On all three systems with KWin Wayland, we checked installation, upgrades, Starr Settings and the AppImage.

On Debian 13, Settings opened in the native KWin Wayland 6.3.6 session. When we connected a Debian 13 container to an external KWin 6.8.4 session on Arch Linux, the settings window crashed.

## After a DroidLoom update

Starr checks window and input interfaces when the service starts. Build 0.5.5-4 automatically selects input ABI 9 or 10. After installing a system package, run this command to check the installed pair.

```sh
/usr/lib/starr-keymapper/check-droidloom
```

For [AppImage](../install/appimage.md), run the downloaded file with `--check`. Success prints the version. If the check fails, standard controls remain available. Compare both package versions and check the [service log](../help/diagnostics.md).

If you lost shortcuts after an update and still use Starr 0.4.3-1 or earlier, [update Starr](../maintenance/update.md). The [version table](../reference/glossary.md) lists the requirements for older releases.

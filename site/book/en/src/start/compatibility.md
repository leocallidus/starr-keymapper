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

Starr 0.4.4-1 requires **matching versions** of `droidloom-runtime` and `droidloom-image`, starting at `0.1.0-63`. The versions of `droidloom-base` and add-ons can differ. If Android is missing, [set up DroidLoom](droidloom.md) first.

| System | Check installed versions | Verified DroidLoom versions |
|---|---|---|
| [Arch Linux](../install/arch.md) | `pacman -Q gtk4 droidloom-runtime droidloom-image` | 0.1.0-63, 0.1.0-64, 0.1.0-65, 0.1.0-66 |
| [Debian 13](../install/deb.md) | `dpkg-query -W libgtk-4-1 droidloom-runtime droidloom-image` | 0.1.0-66 |
| [Fedora 44](../install/rpm.md) | `rpm -q gtk4 droidloom-runtime droidloom-image` | 0.1.0-66 |

The table lists the packages we verified. On Arch Linux with 0.1.0-66 we also tested input in Android. On Debian and Fedora we checked compatibility detection. Before mapping controls, open Android Settings and click a submenu.

## After a DroidLoom update

Starr checks window and input interfaces when the service starts. Newer versions with compatible interfaces work without rebuilding Starr. After installing a system package, run this command to check the installed pair.

```sh
/usr/lib/starr-keymapper/check-droidloom
```

For [AppImage](../install/appimage.md), run the downloaded file with `--check`. Success prints the version. If the check fails, standard controls remain available. Compare both package versions and check the [service log](../help/diagnostics.md).

If you lost shortcuts after an update and still use Starr 0.4.3-1 or earlier, [update Starr](../maintenance/update.md). The [version table](../reference/glossary.md) lists the requirements for older releases.

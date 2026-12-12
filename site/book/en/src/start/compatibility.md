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

| System | Check installed versions | Matching DroidLoom runtime and image |
|---|---|---|
| [Arch Linux](../install/arch.md) | `pacman -Q gtk4 droidloom-runtime droidloom-image` | 0.1.0-64 or 0.1.0-63 |
| [Debian 13](../install/deb.md) | `dpkg-query -W libgtk-4-1 droidloom-runtime droidloom-image` | 0.1.0-64 |
| [Fedora 44](../install/rpm.md) | `rpm -q gtk4 droidloom-runtime droidloom-image` | 0.1.0-64 |

Both components must have the same version. Starr also checks their files at startup. If DroidLoom is missing, [install it](droidloom.md). For another version keep standard input and check [releases](SITE/changelog/).

Android input was tested on Arch Linux. Debian and Fedora checks covered package management and opening the settings window in an isolated Wayland session. Before mapping controls, make sure Android Settings opens and responds to a click.

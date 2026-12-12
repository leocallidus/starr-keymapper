# System requirements

The verified setup is Arch Linux on x86_64, KDE Plasma on Wayland and a working systemd user session. Desktop requires GTK 4.18 or later. Allow at least 20 GiB free when installing DroidLoom.

Run these read-only commands in a terminal in your desktop session.

```sh
cat /etc/os-release
uname -m
echo "$XDG_SESSION_TYPE"
pacman -Q gtk4 droidloom-runtime droidloom-image
```

Look for `ID=arch`, `x86_64` and `wayland`. For Starr 0.4.1-1, runtime and image must **both** be `0.1.0-64` or **both** be `0.1.0-63`. Mixed versions will fail the check. Starr also verifies the installed files at startup.

If DroidLoom is missing, [install it](droidloom.md). For another version keep standard input and check [releases](SITE/changelog/). Avoid replacing only one component.

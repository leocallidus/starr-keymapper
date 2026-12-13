# Debian 13 and .deb

Package installation and removal have been checked in a Debian 13 (amd64) container. A graphical Android session still needs separate verification. See [release status](SITE/#pkg-deb).

## Check the system
Set up [DroidLoom](../start/droidloom.md), open Android Settings and check versions in a terminal.

```sh
dpkg-query -W droidloom-runtime droidloom-image libgtk-4-1
```

You need [compatible runtime and image versions](../start/compatibility.md), Wayland and GTK 4.18 or later. If a dependency cannot be resolved, check the distribution version and that the DroidLoom repository is available.

{{install-deb}}

Before changing package formats, [back up your profiles](../maintenance/config.md). Remove an installed package with `sudo apt remove starr-keymapper`, then [restore the standard service](../maintenance/remove.md).

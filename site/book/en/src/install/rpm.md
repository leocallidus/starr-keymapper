# Fedora 44 and .rpm

Package installation and removal have been checked in a Fedora 44 (x86_64) container. A graphical Android session still needs separate verification. See [release status](SITE/#pkg-rpm).

## Check the system
Set up [DroidLoom](../start/droidloom.md), open Android Settings and check versions in a terminal.

```sh
rpm -q droidloom-runtime droidloom-image gtk4
```

You need [compatible runtime and image versions](../start/compatibility.md), Wayland and GTK 4.18 or later. If a dependency cannot be resolved, check the distribution version and that the DroidLoom repository is available.

{{install-rpm}}

Before changing package formats, [back up your profiles](../maintenance/config.md). Remove an installed package with `sudo dnf remove starr-keymapper`, then [restore the standard service](../maintenance/remove.md).

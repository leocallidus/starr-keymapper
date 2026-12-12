# Run the AppImage

The `.AppImage` file carries the app and service component. The host still needs compatible DroidLoom packages, GTK 4.18, graphics libraries, Noto fonts, systemd and Wayland. Check [AppImage availability](SITE/#pkg-appimage).

## Before connecting
1. Save the file in a permanent user directory and verify its checksum.
2. If a system Starr package is installed, [back it up and remove it](../maintenance/remove.md) before connecting.
3. Check for an existing custom `78-starr-appimage.conf` in the `droidloom.service.d` drop-in directory. Starr refuses to replace an unrelated file.

{{install-appimage}}

## Files on disk
Connecting saves a copy of the program under `$HOME/.local/share/starr-keymapper/appimage/`. The drop-in lives in `$XDG_CONFIG_HOME/systemd/user/droidloom.service.d/`. The default configuration directory is `$HOME/.config`. The service uses the persistent copy.

Before deleting the download, disconnect with `--disconnect` and restart the service after saving your work. Moving the file alone leaves the integration connected.

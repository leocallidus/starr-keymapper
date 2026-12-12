# Remove Starr

Restore regular DroidLoom input. [Back up profiles](config.md), close the editor and save Android work. Restarting will close app windows.

## Remove integration
In a terminal use only the command for your installation. For AppImage open the file's directory and substitute its real name.

| Installation | Command |
|---|---|
| Arch | `sudo pacman -R starr-keymapper` |
| Debian | `sudo apt remove starr-keymapper` |
| Fedora | `sudo dnf remove starr-keymapper` |
| AppImage | `./Starr.AppImage --disconnect` |

Review the proposed removals. Cancel if they include DroidLoom. After a successful disconnect you can delete the AppImage. Personal settings stay on disk.

## Check the service
Run these from any directory as your desktop user.

```sh
systemctl --user daemon-reload
systemctl --user cat droidloom.service
```

Check that the effective `ExecStart` points to `/usr/bin/droidloom-wayland`. If other overrides remain, identify which installer added them. Once verified, run `systemctl --user restart droidloom.service` and click an item in Android Settings. To restore Starr, [install again](../install/choose.md).

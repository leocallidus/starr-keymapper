# Install on Arch Linux

Check [compatibility](../start/compatibility.md) and [the checksum](choose.md). Open a terminal in your download directory. For an update, [back up](../maintenance/config.md) your profiles first.

![Settings with language and layout selectors in version 0.3.0.](MEDIA/settings.png)

## Install the package
```sh
sudo pacman -U ./{{arch}}
pacman -Q starr-keymapper
```

Compare the reported version with {{version}}. If pacman cannot find DroidLoom, return to its installation instructions. Keep dependency checks enabled.

## Connect Starr
**Restarting closes Android windows. Save your work and close your apps first.** Run the following in a terminal as your desktop user.

```sh
systemctl --user daemon-reload
systemctl --user restart droidloom.service
```

The first command reloads service definitions. The second restarts the user service. Open Starr Keymapper from the app menu. If you see the standard presenter, check [startup status](../help/startup.md).

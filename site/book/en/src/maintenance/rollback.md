# Roll back

You need the verified previous installer and settings from that version. Record the current versions of Starr and both DroidLoom components. Keep [a separate backup](config.md) of newer data.

![Inspect the old slot before saving.](MEDIA/profiles.png)

## Restore a known setup
1. Close settings. Save Android work. Check whether the older build supports the installed DroidLoom pair.
2. From the saved package directory use `sudo pacman -U ./filename` on Arch, `sudo apt install ./filename` on Debian or `sudo dnf downgrade ./filename` on Fedora. Substitute the verified file name. Cancel if unrelated packages would change. For AppImage connect the previous file.
3. Restore a copy of the old directory. Version 0.2.0 cannot read Tap / aim and P0 reads `profile.json`. Avoid saving newer layouts in an older editor.
4. [Restart the service](update.md) and test a familiar slot in a safe window.

If Android fails to open, [disconnect Starr](remove.md). Restore the newer backup when returning to the newer version.

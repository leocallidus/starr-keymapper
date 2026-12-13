# Back up settings

Save the entire Starr folder to keep layouts and interface settings together. Note the active app, slot and one binding to check later. Save changes and close the editor and settings.

![Note a slot and its binding to verify after restoring.](MEDIA/profiles.png)

## Make a copy
From any folder in your user terminal, run the following. Success prints the location of a new copy in your home directory. If the source is missing, check your user and open Starr once.

```sh
dir="${XDG_CONFIG_HOME:-$HOME/.config}/starr-keymapper"
backup=$(mktemp -d "$HOME/starr-backup.XXXXXXXX") &&
  cp -a "$dir" "$backup/" && echo "$backup"
```

## What to keep
Some files appear only after you first change the corresponding setting.

| File | Written by |
|---|---|
| `applications.json` | App selection in settings |
| `applications/<package>/profiles-v2.json` | Settings and the editor save app slots here |
| Top-level `profiles-v2.json` | Brawl Stars layouts |
| `profile.json` | The original single layout. Starr migrates it on first use of P1. Keep the original |
| `ui.json` | Editor button visibility |
| `controls.json` | The controls panel saves label visibility |
| `fps.json` | Brawl Stars FPS limit, format, visibility and counter appearance |
| `applications/<package>/fps.json` | The same settings for each added app |
| `language.json` | Language selection in Starr settings |

## Restore
With the windows closed, rename the current `starr-keymapper` directory to an unused name and copy the saved directory into its place. Check the slot and binding. If this version cannot read them, restore the renamed folder. Use [export](../layouts/transfer.md) for a single layout.

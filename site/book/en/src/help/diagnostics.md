# Collect diagnostics

Record when it happened and the shortest path from launch to failure. Click **Copy diagnostics** in Starr and paste the text into a local editor.

![Settings in 0.3.0. Newer versions have additional controls.](MEDIA/settings.png)

## Find the event
From any folder as your desktop user, request the last ten minutes of the service journal.

```sh
journalctl --user -u droidloom.service --since "10 minutes ago" --no-pager
```

Match the time against presenter startup messages. For empty output check the time, user and [service status](startup.md).

## Before sharing
Remove usernames, private paths, unrelated app names and window contents. Avoid publishing the full journal. In an [issue](https://github.com/leocallidus/starr-keymapper/issues) include distribution and session, versions of Starr, runtime and image, steps, expected result and actual result. Add only the reviewed excerpt. Copying alone sends nothing.

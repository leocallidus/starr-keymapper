# Set up DroidLoom

Make sure Android works on its own. If DroidLoom is already set up, skip to the launch test. The screenshot shows the app list after Starr has read the catalog.

![The Android catalog in Starr lists Settings with package ID com.android.settings.](MEDIA/apps.png)

## Install the runtime
From a Wayland terminal download and review the [official installer](https://denialwm.github.io/droidloom/install.sh). It adds a package repository and updates system packages. Save your work. Review the repository trust model in the [DroidLoom guide](https://github.com/denialwm/droidloom/blob/main/docs/INSTALL.md). Run the script only if you accept those changes.

```sh
curl -fLO https://denialwm.github.io/droidloom/install.sh
less install.sh
sh install.sh
```

The first example works without Google Play. The installer may provide a newer release. Compare both components with [system requirements](compatibility.md).

## Launch test
Run these commands in order as your desktop user, without sudo.

```sh
droidloomctl start
droidloomctl status
droidloomctl applications
droidloomctl launch com.android.settings
```

Approve the system setup prompt on first launch and wait for Android to finish loading the catalog. Android Settings should open in a separate window. Try a normal click. If the window fails to open, resolve the DroidLoom issue before proceeding.

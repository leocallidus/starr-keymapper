# Build from source

On Arch x86_64 prepare base-devel, Git, Rust, pkgconf, GTK 4.18+, libxkbcommon, Noto and compatible DroidLoom packages. Get the source archive and SHA256SUMS from the [same release](SITE/#download).

## Produce a package
Verify the checksum in the download folder and extract only after an OK result. As a regular user run from the extracted project root

```sh
cd packaging/arch
makepkg
pacman -Qp ./starr-keymapper-*.pkg.tar.zst
```

The recipe fetches the DroidLoom sources pinned in `PKGBUILD`, checks SHA-256, calls `integration/prepare.sh` and builds the patched presenter and the settings app with locked Cargo dependencies. Network access is required. If verification fails, stop and compare sources with the tag.

Compare the version with PKGBUILD. The `starr-probe` feature is for the test rig. Use the regular build for [installation](../install/arch.md). Starr uses GPL-3.0-or-later. See `/usr/share/licenses/starr-keymapper/` for dependency terms after installation.

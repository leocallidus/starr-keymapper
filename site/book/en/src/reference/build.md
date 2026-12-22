# Build from source

On Arch x86_64 prepare base-devel, Git, Rust, pkgconf, GTK 4.18+, libxkbcommon, Noto and compatible DroidLoom packages. Get the source archive and SHA256SUMS from the [same release](SITE/#download).

## Produce a package
Verify the checksum in the download folder and extract only after an OK result. As a regular user run from the extracted project root

```sh
cd packaging/arch
makepkg
pacman -Qp ./starr-keymapper-*.pkg.tar.zst
```

For Starr 0.5.5-4 the recipe downloads both DroidLoom archives pinned in `PKGBUILD`, checks their SHA-256 hashes and runs `integration/prepare.sh` on each. It builds the ABI 9 presenter from 0.1.0-66 and the ABI 10 presenter from 0.1.0-69. Both use the same settings app. The build uses locked Cargo dependencies and requires network access. If verification fails, stop and compare sources with the tag.

Compare the version with PKGBUILD. The `starr-probe` feature is for the test rig. Use the regular build for [installation](../install/arch.md). Starr uses GPL-3.0-or-later. See `/usr/share/licenses/starr-keymapper/` for dependency terms after installation.

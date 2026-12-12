#!/usr/bin/env bash
# Build the other formats from exactly the same tested payload as makepkg.
set -euo pipefail
if (( $# != 2 )); then
  echo 'Expected one Arch package and one AppImage runtime' >&2
  exit 2
fi
root=$(cd "$(dirname "$0")/.." && pwd)
source_file=$(realpath "$1")
out=$(dirname "$source_file")
runtime=$(realpath "${2:?Pass path to AppImage runtime-x86_64}")
if [[ $(od -An -tx1 -N4 "$runtime" | tr -d '[:space:]') != 7f454c46 ]]; then
  echo 'Expected an ELF runtime' >&2
  exit 2
fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
bsdtar xf "$source_file" usr .PKGINFO
release=$(sed -n 's/^pkgver = //p' .PKGINFO)
[[ $release =~ ^[0-9]+\.[0-9]+\.[0-9]+-[0-9]+$ ]]
export VERSION="${release%-*}" REVISION="${release##*-}"
nfpm package --config "$root/packaging/linux.yaml" --packager deb --target "$out/starr-keymapper_${release}_amd64.deb"
nfpm package --config "$root/packaging/linux.yaml" --packager rpm --target "$out/starr-keymapper-${release}.x86_64.rpm"
mkdir AppDir
mv usr AppDir/
rm -r AppDir/usr/lib/systemd
install -m755 "$root/packaging/appimage/AppRun" AppDir/
name=org.starrkeymapper.Settings
cp "AppDir/usr/share/applications/$name.desktop" AppDir/
cp "AppDir/usr/share/icons/hicolor/scalable/apps/$name.svg" AppDir/
rsvg-convert -w 256 -h 256 "AppDir/$name.svg" -o "AppDir/$name.png"
ln -s "$name.png" AppDir/.DirIcon
desktop-file-validate "AppDir/$name.desktop"

# Type 2 uses the ELF runtime followed by the SquashFS filesystem.
# Validate the actual embedded image before moving it into the output directory.
mksquashfs AppDir payload.squashfs -noappend -all-root -comp zstd -no-progress
cat "$runtime" payload.squashfs > candidate.AppImage
chmod 755 candidate.AppImage
test "$(./candidate.AppImage --appimage-offset)" = "$(stat -c %s "$runtime")"
./candidate.AppImage --appimage-extract >/dev/null
diff -qr AppDir squashfs-root
mv candidate.AppImage "$out/Starr-Keymapper-$release-x86_64.AppImage"

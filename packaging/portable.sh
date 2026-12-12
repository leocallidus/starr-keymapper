#!/usr/bin/env bash
# Build the other formats from exactly the same tested payload as makepkg.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
source_file=$(realpath "$1")
out=$(dirname "$source_file")
runtime=$(realpath "${2:?Pass path to AppImage runtime-x86_64}")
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
ARCH=x86_64 appimagetool --runtime-file "$runtime" AppDir "$out/Starr-Keymapper-$release-x86_64.AppImage"

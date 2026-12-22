#!/usr/bin/env bash
# Real pacman transactions in a disposable root and user namespace.
set -euo pipefail
artifact="$(realpath "$1")"
previous=""
if [[ -n "${2:-}" ]]; then previous="$(realpath "$2")"; fi
runtime=""
image=""
if [[ -n "${3:-}${4:-}" ]]; then
  runtime="$(realpath "${3:?Pass the newer runtime package}")"
  image="$(realpath "${4:?Pass the matching image package}")"
fi
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/root"/{var/lib/pacman,etc,usr/lib/systemd/user}
cp -a /var/lib/pacman/local "$scratch/root/var/lib/pacman/"
cp /usr/lib/systemd/user/droidloom.service "$scratch/root/usr/lib/systemd/user/"
printf '[options]\nArchitecture = x86_64\nSigLevel = Never\n' > "$scratch/pacman.conf"
mkdir -p "$scratch/xdg/starr-keymapper/applications/org.example.demo"
printf 'retained application list\n' > "$scratch/xdg/starr-keymapper/applications.json"
printf 'retained app profile\n' > "$scratch/xdg/starr-keymapper/applications/org.example.demo/profiles-v2.json"
printf 'retained test data\n' > "$scratch/xdg/starr-keymapper/profile.json"
printf 'retained v2 test data\n' > "$scratch/xdg/starr-keymapper/profiles-v2.json"
printf 'retained fps test data\n' > "$scratch/xdg/starr-keymapper/fps.json"
printf 'retained controls test data\n' > "$scratch/xdg/starr-keymapper/controls.json"
printf 'retained language test data\n' > "$scratch/xdg/starr-keymapper/language.json"
unshare -Ur bash -eu -s -- "$scratch" "$artifact" "$previous" "$runtime" "$image" <<'TEST'
test_dir="$1"
archive="$2"
previous="$3"
runtime="$4"
image="$5"
root="$test_dir/root"
pm() {
  pacman --root "$root" --config "$test_dir/pacman.conf" --noconfirm "$@"
}
pm -Q droidloom-runtime droidloom-image
pm -U --noscriptlet "$archive"
pm -Q starr-keymapper
lib="$root/usr/lib/starr-keymapper"
# Exercise the installed launcher without opening Wayland or the user's sockets.
stub="$test_dir/launcher"
mkdir -p "$stub"/{abi9,abi10}
sed 's|exec /usr/bin/droidloom-wayland .*|echo stock|' "$lib/starr-presenter" > "$stub/starr-presenter"
cat > "$stub/check-droidloom" <<'CHECKER'
#!/bin/sh
[ "$1" = --with-abi ] && [ -n "$ABI" ] || exit 1
echo "0.1.0-100 $ABI"
CHECKER
chmod +x "$stub/check-droidloom" "$stub/starr-presenter"
for abi in 9 10; do
  test -x "$lib/abi$abi/droidloom-wayland"
  printf '#!/bin/sh\necho "%s $STARR_DROIDLOOM_VERSION $1"\n' "$abi" > "$stub/abi$abi/droidloom-wayland"
  chmod +x "$stub/abi$abi/droidloom-wayland"
done
for abi in 9 10; do
  test "$(ABI=$abi "$stub/starr-presenter" arg)" = "$abi 0.1.0-100 arg"
done
test "$(ABI='' "$stub/starr-presenter" 2>/dev/null)" = stock
chmod -x "$stub/abi10/droidloom-wayland"
test "$(ABI=10 "$stub/starr-presenter" 2>/dev/null)" = stock
grep '^ExecStart=' "$root/usr/lib/systemd/user/droidloom.service.d/78-starr-keymapper.conf"
if [[ -n "$previous" ]]; then
  pm -U --noscriptlet "$previous"
  pm -Q starr-keymapper
  grep '^retained test data$' "$test_dir/xdg/starr-keymapper/profile.json"
  grep '^retained v2 test data$' "$test_dir/xdg/starr-keymapper/profiles-v2.json"
  grep '^retained fps test data$' "$test_dir/xdg/starr-keymapper/fps.json"
  grep '^retained controls test data$' "$test_dir/xdg/starr-keymapper/controls.json"
  grep '^retained application list$' "$test_dir/xdg/starr-keymapper/applications.json"
  grep '^retained app profile$' "$test_dir/xdg/starr-keymapper/applications/org.example.demo/profiles-v2.json"
  grep '^retained language test data$' "$test_dir/xdg/starr-keymapper/language.json"
  pm -U --noscriptlet "$archive"
fi
pm -R --noscriptlet starr-keymapper
test ! -e "$root/usr/lib/systemd/user/droidloom.service.d/78-starr-keymapper.conf"
grep '^ExecStart=' "$root/usr/lib/systemd/user/droidloom.service"
grep '^retained test data$' "$test_dir/xdg/starr-keymapper/profile.json"
grep '^retained fps test data$' "$test_dir/xdg/starr-keymapper/fps.json"
grep '^retained controls test data$' "$test_dir/xdg/starr-keymapper/controls.json"
grep '^retained application list$' "$test_dir/xdg/starr-keymapper/applications.json"
grep '^retained app profile$' "$test_dir/xdg/starr-keymapper/applications/org.example.demo/profiles-v2.json"
grep '^retained language test data$' "$test_dir/xdg/starr-keymapper/language.json"
if [[ -n "$runtime" ]]; then
  pm -U --noscriptlet "$archive"
  starr="$(pm -Q starr-keymapper)"
  before="$(pm -Q droidloom-runtime droidloom-image)"
  expected="$(pm -Qp "$runtime" "$image")"
  test "$before" != "$expected"
  pm -U --noscriptlet --dbonly "$runtime" "$image"
  test "$(pm -Q droidloom-runtime droidloom-image)" = "$expected"
  test "$(pm -Q starr-keymapper)" = "$starr"
  pm -Q starr-keymapper droidloom-runtime droidloom-image
  pm -R --noscriptlet starr-keymapper
  pm -U --noscriptlet "$archive"
  test "$(pm -Q starr-keymapper)" = "$starr"
  grep '^retained v2 test data$' "$test_dir/xdg/starr-keymapper/profiles-v2.json"
fi
TEST

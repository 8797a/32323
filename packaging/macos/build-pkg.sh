#!/bin/sh
# Builds dist/wd-exit_<version>_<arch>.pkg on macOS from compiled release binaries.
#   cargo build --release -p wd-engine -p wd-agent
#   (cd apps/wd_app && cargo build --release -p wd-exit-app)
#   sh packaging/macos/build-pkg.sh
# Signing is ad-hoc: Gatekeeper asks the user to allow the package on first use.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
mac="$root/packaging/macos"
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)
case "$(uname -m)" in
arm64) arch=aarch64 ;;
x86_64) arch=x86_64 ;;
*) echo "unsupported architecture" >&2; exit 1 ;;
esac

engine_dir="${ENGINE_DIR:-$root/target/release}"
app_dir="${APP_DIR:-$root/apps/wd_app/target/release}"
for binary in "$engine_dir/wd-engine" "$engine_dir/wd-agent" "$app_dir/wd-exit"; do
    [ -x "$binary" ] || { echo "missing $binary; build it first" >&2; exit 1; }
done

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
umask 022
payload="$stage/root"
helper="$payload/Library/PrivilegedHelperTools/com.wd.agent"
app="$payload/Applications/WD Exit.app/Contents"
mkdir -p "$helper" "$app/MacOS" "$app/Resources" "$payload/Library/LaunchDaemons" "$stage/iconset"

install -m 0755 "$app_dir/wd-exit" "$app/MacOS/wd-exit"
install -m 0755 "$engine_dir/wd-engine" "$helper/wd-engine"
install -m 0755 "$engine_dir/wd-agent" "$helper/wd-agent"
install -m 0755 "$mac/uninstall.sh" "$helper/uninstall.sh"
install -m 0644 "$mac/com.wd.agent.plist" "$payload/Library/LaunchDaemons/com.wd.agent.plist"

icon="$root/apps/wd_app/src-tauri/icons/icon.png"
for size in 16 32 128; do
    sips -z $size $size "$icon" --out "$stage/iconset/icon_${size}x${size}.png" >/dev/null
done
mv "$stage/iconset" "$stage/icon.iconset"
iconutil -c icns "$stage/icon.iconset" -o "$app/Resources/icon.icns"

cat >"$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>com.wd.exit</string>
    <key>CFBundleName</key><string>WD Exit</string>
    <key>CFBundleExecutable</key><string>wd-exit</string>
    <key>CFBundleIconFile</key><string>icon</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# The Agent requires a hardened Engine without entitlements, and records the
# digest and cdhash of the signed file: sign first, hash afterwards.
codesign --force --options runtime -s - "$helper/wd-engine"
codesign --force --options runtime -s - "$helper/wd-agent"
codesign --force --options runtime -s - "$payload/Applications/WD Exit.app"
digest=$(shasum -a 256 "$helper/wd-engine" | cut -d ' ' -f 1)
cdhash=$(codesign -dvvv "$helper/wd-engine" 2>&1 | sed -n 's/^CDHash=//p')
[ ${#cdhash} -eq 40 ] || { echo "cannot read the Engine cdhash" >&2; exit 1; }
printf '{"schema":1,"version":"%s","protocol":3,"architecture":"%s","engine_sha256":"%s","engine_cdhash":"%s"}\n' \
    "$version" "$arch" "$digest" "$cdhash" >"$helper/install.json"
chmod 0644 "$helper/install.json"

# Without this the installer may update a copy of the app found elsewhere.
pkgbuild --analyze --root "$payload" "$stage/components.plist" >/dev/null
plutil -replace 0.BundleIsRelocatable -bool NO "$stage/components.plist"

# Checkouts made on Windows lose the executable bit, which pkgbuild needs.
mkdir "$stage/scripts"
install -m 0755 "$mac/scripts/preinstall" "$mac/scripts/postinstall" "$stage/scripts/"

mkdir -p "$root/dist"
package="$root/dist/wd-exit_${version}_${arch}.pkg"
pkgbuild --root "$payload" --component-plist "$stage/components.plist" \
    --scripts "$stage/scripts" --identifier com.wd.exit --version "$version" \
    --ownership recommended --install-location / "$package" >/dev/null
echo "$package"

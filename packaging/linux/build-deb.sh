#!/bin/sh
# Builds dist/wd-exit_<version>_<arch>.deb from already compiled release binaries.
#   cargo build --release -p wd-engine -p wd-agent
#   (cd apps/wd_app && cargo build --release -p wd-exit-app)
#   sh packaging/linux/build-deb.sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
linux="$root/packaging/linux"
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)
arch=$(dpkg --print-architecture)
case "$arch" in
amd64 | arm64) ;;
*) echo "unsupported architecture: $arch" >&2; exit 1 ;;
esac

engine_dir="${ENGINE_DIR:-$root/target/release}"
app_dir="${APP_DIR:-$root/apps/wd_app/target/release}"
for binary in "$engine_dir/wd-engine" "$engine_dir/wd-agent" "$app_dir/wd-exit"; do
    [ -x "$binary" ] || { echo "missing $binary; build it first" >&2; exit 1; }
done

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
# The Agent refuses installation files that group or others could write.
umask 022
chmod 0755 "$stage"

install -D -m 0755 "$app_dir/wd-exit" "$stage/usr/lib/wd/wd-exit"
install -D -m 0755 "$engine_dir/wd-engine" "$stage/usr/lib/wd/wd-engine"
install -D -m 0755 "$engine_dir/wd-agent" "$stage/usr/lib/wd/wd-agent"
strip "$stage/usr/lib/wd/wd-exit" "$stage/usr/lib/wd/wd-engine" "$stage/usr/lib/wd/wd-agent"
install -D -m 0644 "$linux/wd-agent.service" "$stage/usr/lib/systemd/system/wd-agent.service"
install -D -m 0644 "$linux/wd-exit.desktop" "$stage/usr/share/applications/wd-exit.desktop"
install -D -m 0644 "$root/apps/wd_app/src-tauri/icons/icon.png" "$stage/usr/share/pixmaps/wd-exit.png"
install -D -m 0644 "$root/LICENSE.md" "$stage/usr/share/doc/wd-exit/copyright"

# The Agent only trusts the Engine whose digest is recorded here, so the hash
# is taken after strip and nothing may modify the binary afterwards.
digest=$(sha256sum "$stage/usr/lib/wd/wd-engine" | cut -d ' ' -f 1)
mkdir -p "$stage/etc/wd"
cat >"$stage/etc/wd/install.json" <<EOF
{"schema_version":1,"version":"$version","protocol_version":3,"format":"deb","architecture":"$arch","engine_sha256":"$digest"}
EOF
chmod 0644 "$stage/etc/wd/install.json"

mkdir -p "$stage/DEBIAN"
installed_size=$(du -sk "$stage/usr" | cut -f 1)
cat >"$stage/DEBIAN/control" <<EOF
Package: wd-exit
Version: $version
Architecture: $arch
Maintainer: WD Exit <noreply@users.noreply.github.com>
Installed-Size: $installed_size
Depends: libc6, libwebkit2gtk-4.1-0, libgtk-3-0, libayatana-appindicator3-1, nftables, systemd, network-manager
Section: net
Priority: optional
Description: WD Exit desktop client
 Desktop client, user-mode engine and privileged network agent.
EOF
install -m 0755 "$linux/deb/postinst" "$linux/deb/prerm" "$linux/deb/postrm" "$stage/DEBIAN/"

mkdir -p "$root/dist"
package="$root/dist/wd-exit_${version}_${arch}.deb"
dpkg-deb --root-owner-group --build "$stage" "$package" >/dev/null
echo "$package"

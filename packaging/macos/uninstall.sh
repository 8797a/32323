#!/bin/sh
# sudo sh "/Library/PrivilegedHelperTools/com.wd.agent/uninstall.sh"
set -eu
[ "$(id -u)" -eq 0 ] || { echo "run with sudo" >&2; exit 1; }
helper=/Library/PrivilegedHelperTools/com.wd.agent
daemon=/Library/LaunchDaemons/com.wd.agent.plist

launchctl bootout system/com.wd.agent 2>/dev/null || true
if ! "$helper/wd-agent" --recover-state; then
    echo "network state was not restored; nothing was removed" >&2
    launchctl bootstrap system "$daemon" || true
    exit 1
fi
rm -f "$daemon"
rm -rf "/Applications/WD Exit.app" "$helper" "/Library/Application Support/WD/Agent"
pkgutil --forget com.wd.exit >/dev/null 2>&1 || true
echo "removed"

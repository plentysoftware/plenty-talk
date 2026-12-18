#!/usr/bin/env bash
# The Update test's steps on the emulator (.github/workflows/update-test.yml): for each app, 0.20.4 → 0.21.0 →
# the newest, then 0.20.4 straight to the newest; after every install the app is started and must still be running
# 8 seconds later, with nothing in Android's crash log. APKs: a/ (0.20.4), b/ (0.21.0), c/ (the newest).
set -uo pipefail
fail=0

start_and_check() {
  local pkg="$1" what="$2"
  adb logcat -b crash -c
  adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1
  sleep 8
  local ver
  ver=$(adb shell dumpsys package "$pkg" | grep -m1 versionName | tr -d ' ')
  if [ -z "$(adb shell pidof "$pkg")" ] || [ -n "$(adb logcat -b crash -d | grep -F "$pkg")" ]; then
    echo "::error::$pkg ($what, $ver) didn't keep running"
    adb logcat -b crash -d | tail -40
    fail=1
  else
    echo "$pkg ($what, $ver): started and running"
  fi
  adb shell am force-stop "$pkg"
}

inst() {
  adb install "$@" > /dev/null || { echo "::error::couldn't install $*"; fail=1; return 1; }
}

for app in talk phone messages contacts; do
  pkg="org.plentysoftware.$app"
  old=$(ls a/plenty-"$app"-0.20.4.apk)
  mid=$(ls b/plenty-"$app"-*-x86_64.apk)
  new=$(ls c/plenty-"$app"-*-x86_64.apk)
  echo "== $app: 0.20.4, then 0.21.0, then the newest"
  inst "$old" && start_and_check "$pkg" "0.20.4"
  inst -r "$mid" && start_and_check "$pkg" "over 0.20.4"
  inst -r "$new" && start_and_check "$pkg" "over 0.21.0"
  echo "== $app: 0.20.4 straight to the newest"
  adb uninstall "$pkg" > /dev/null
  inst "$old" && start_and_check "$pkg" "0.20.4"
  inst -r "$new" && start_and_check "$pkg" "over 0.20.4"
  adb uninstall "$pkg" > /dev/null
done
exit $fail

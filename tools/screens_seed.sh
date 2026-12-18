#!/usr/bin/env bash
# The Screens check's set-up on the emulator, before the app's first start: the made-up person has already turned off
# Hide from screenshots (and answered "Allow screenshots in this app?"), so the pictures show the app (until then, the
# app hides itself from screenshots and the pictures are black). Written only into the debug build's own folder on the
# test emulator (run-as); a release build, and any real install, still starts hidden. Kept as 0.20.4 kept it
# (shared_prefs/Prefs.xml), which the first start takes over into Prefs; nothing else is there, so first open is still
# a new person's.
#   screens_seed.sh <package>
set -euo pipefail
pkg="${1:?the package of the app}"
file=shared_prefs/Prefs.xml
kept="<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <boolean name=\"plenty_screenshots_asked\" value=\"true\" />
    <boolean name=\"plenty_secure_screen\" value=\"false\" />
    <int name=\"plenty_theme_mode\" value=\"3\" />
</map>"
# handed over as base64 inside the command (adb exec-in's stdin didn't reach run-as on the emulator)
b64="$(printf '%s' "$kept" | base64 -w0)"
adb shell "echo $b64 | run-as $pkg sh -c 'mkdir -p ${file%/*} && base64 -d > $file'"
back="$(adb exec-out run-as "$pkg" cat "$file")"
if [ "$back" != "$kept" ]; then
  echo "screenshots not allowed: $file reads '$back'"
  exit 1
fi
echo "screenshots allowed ($file)"

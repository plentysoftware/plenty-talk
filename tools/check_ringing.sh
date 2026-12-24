#!/usr/bin/env bash
# The Screens check's call step, before the emulator (0.24.4): the app tells Android it doesn't play the ringtone
# itself, so Android rings and vibrates for every call (the phone's ringtone or the contact's own, silent mode, Do
# Not Disturb, the call-waiting tone). 0.24.3 and earlier said it did, played nothing, and calls came up silent.
# Read from the built APK's own manifest; strict: missing, true or unreadable fails.
#   check_ringing.sh <apk>
set -euo pipefail
apk="${1:?the APK}"
aapt2="$(ls -1 "${ANDROID_HOME:-/usr/local/lib/android/sdk}"/build-tools/*/aapt2 2>/dev/null | sort -V | tail -1 || true)"
[ -n "$aapt2" ] || { echo "ringing check: no aapt2 in the Android SDK's build-tools"; exit 1; }
tree="$("$aapt2" dump xmltree --file AndroidManifest.xml "$apk")"
lines="$(printf '%s\n' "$tree" | grep -A1 '"android.telecom.IN_CALL_SERVICE_RINGING"' || true)"
[ -n "$lines" ] || { echo "ringing check: $apk declares no IN_CALL_SERVICE_RINGING (it must say false)"; exit 1; }
echo "ringing check: $apk says:"
printf '%s\n' "$lines"
value="$(printf '%s\n' "$lines" | grep ':value(' | sed 's/.*:value([^)]*)=//' | head -1)"
case "$value" in
  false|0|0x0|0x00000000|*"data=0x00000000"*) echo "ringing check: Android plays the ringtone (IN_CALL_SERVICE_RINGING false)" ;;
  *) echo "ringing check: IN_CALL_SERVICE_RINGING must be false (Android rings), it's '$value'"; exit 1 ;;
esac

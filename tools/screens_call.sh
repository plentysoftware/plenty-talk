#!/usr/bin/env bash
# The Screens check's call step, on the emulator only (TALK-09): after the walk through the lists and Settings, a
# made-up call from the emulator's own phone line (adb emu gsm, which no real phone has) brings up the call screen
# ringing, then on a call, then the call bar on the list while the call is up, each pictured into <out>/shots; then
# two calls while the phone is locked (rung out, and answered then hung up), after which the app must have gone away
# by itself (Talk 0.24.7). Strict:
# a screen that doesn't come is a problem in <out>/report.md and the check fails. Never run against a real phone.
#   screens_call.sh <package> <out>
set -euo pipefail
pkg="${1:?the package of the app}"
out="${2:?the output folder of the walk}"
number=0400000111
mkdir -p "$out/shots"

# the emulator only: adb emu talks to the emulator's console, which a real phone doesn't have
case "$(adb get-serialno)" in
  emulator-*) ;;
  *) echo "screens_call.sh runs on the emulator only"; exit 1 ;;
esac

problem() {
  echo "call step: $1"
  {
    echo
    echo "## Problems (the call step)"
    echo "- $1"
  } >> "$out/report.md"
  adb emu gsm cancel "$number" > /dev/null 2>&1 || true
  exit 1
}

# the screen as text: every node's words, one per line
screen_words() {
  adb shell uiautomator dump /sdcard/call.xml > /dev/null 2>&1 || true
  adb exec-out cat /sdcard/call.xml 2>/dev/null | tr '>' '\n' | sed -n 's/.* text="\([^"]*\)".* content-desc="\([^"]*\)".*/\1|\2/p'
}

# waits (up to 30 s) for words on the screen of this app
wait_for() {
  local want="$1"
  for _ in $(seq 1 30); do
    if [ "$(adb shell dumpsys window | grep -c "mCurrentFocus.*$pkg" || true)" -gt 0 ] \
      && [ "$(screen_words | grep -c "$want" || true)" -gt 0 ]; then
      return 0
    fi
    sleep 1
  done
  return 1
}

# whether the call's notification is dropped down over the app's call screen (its Answer or Decline, the phone's own)
heads_up() {
  adb shell uiautomator dump /sdcard/call.xml > /dev/null 2>&1 || true
  local n
  # counted, not grep -q: with pipefail an early stop would read as "not there"
  n="$(adb exec-out cat /sdcard/call.xml 2>/dev/null | tr '>' '\n' \
    | grep -E 'text="(Answer|Decline)"' | grep -c 'package="com.android.systemui"' || true)"
  [ "${n:-0}" -gt 0 ]
}

shot() {
  sleep 1
  adb exec-out screencap -p > "$out/shots/$1.png"
  echo "call step: $1.png"
}

# the app is the phone app, as a person's would be, and starts on its lists
adb shell cmd role add-role-holder android.app.role.DIALER "$pkg" 0
for p in READ_CONTACTS READ_CALL_LOG READ_PHONE_STATE CALL_PHONE; do
  adb shell pm grant "$pkg" "android.permission.$p" || true
done
adb shell am force-stop "$pkg"
adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1
sleep 5

# ringing: Answer and Decline
adb emu gsm call "$number"
wait_for "Answer" || problem "the call screen didn't show when a call rang (no Answer)"
wait_for "Decline" || problem "the ringing call screen has no Decline"
# the call's notification doesn't drop down over the call screen (Answer and Decline once, the app's own)
over=1
for _ in $(seq 1 5); do
  if ! heads_up; then over=0; break; fi
  sleep 1
done
[ "$over" = 0 ] || problem "the call's notification drops down over the ringing call screen (Answer and Decline twice)"
shot call-ringing

# on a call: End call and the in-call keys
adb emu gsm accept "$number"
wait_for "End call" || problem "the call screen didn't show the call once answered (no End call)"
wait_for "Mute" || problem "the call screen on a call has no Mute key"
shot call-on

# back to the app: the call bar on the list while the call is up
adb shell input keyevent 4
sleep 2
wait_for "End call" || problem "the call bar didn't show on the list during the call"
shot call-bar

# hung up: the call bar goes
adb emu gsm cancel "$number"
for _ in $(seq 1 20); do
  if [ "$(screen_words | grep -c "End call" || true)" = 0 ]; then
    echo "call step: the call bar went when the call ended"
    gone=1
    break
  fi
  sleep 1
done
[ "${gone:-0}" = 1 ] || problem "the call bar stayed after the call ended"

# Locked (Talk 0.24.7, Declan's Pixel 9a: a call silenced and rung out left a blank Talk page). A call that comes
# while the phone is locked shows the call screen over the lock screen; once it ends the app goes away by itself:
# woken and unlocked, the phone shows the home screen, never a Talk page.
left_by_itself() {
  local top=""
  sleep 2
  adb shell input keyevent KEYCODE_WAKEUP
  adb shell wm dismiss-keyguard > /dev/null 2>&1 || true
  for _ in $(seq 1 10); do
    sleep 1
    top="$(adb shell dumpsys window | grep -m1 mCurrentFocus || true)"
    case "$top" in
      *"$pkg"*) ;;
      *) echo "call step: $1: the app went away ($top)"; return 0 ;;
    esac
  done
  shot "call-left-$2"
  problem "$1: the app stayed in front when the call ended ($top)"
}
locked() {
  adb shell input keyevent KEYCODE_HOME
  sleep 1
  adb shell input keyevent KEYCODE_SLEEP
  sleep 3
}

# rang out while locked: the caller gives up
locked
adb emu gsm call "$number"
wait_for "Decline" || problem "the call screen didn't show over the lock screen when a call rang"
shot call-locked-ringing
adb emu gsm cancel "$number"
left_by_itself "a call that rang out while the phone was locked" rang-out

# answered while locked, then hung up
locked
adb emu gsm call "$number"
wait_for "Answer" || problem "the call screen didn't show over the lock screen for the second call"
adb emu gsm accept "$number"
wait_for "End call" || problem "the call screen didn't show the call answered while locked (no End call)"
adb emu gsm cancel "$number"
left_by_itself "a call answered while the phone was locked, then hung up" hung-up
echo "call step: done"

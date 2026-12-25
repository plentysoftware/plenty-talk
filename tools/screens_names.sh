#!/usr/bin/env bash
# Screens' names check (0.24.3; Declan, 24 Dec: "sometimes contact names don't load… it just has all of the phone
# numbers"): with made-up people, calls and texts (the texts from the people's numbers in the +61 form their contact
# doesn't use, and from numbers nobody has), the Messages tab must never show a bare number Android has a name for.
# A debug build logs, on each Messages draw, "check: names in Messages: N conversations, B bare numbers, K of them
# named by Android"; K is the fault. Three starts:
#   cold   the app stopped, then opened: every check line must have K = 0;
#   warm   Back, then opened again: the same;
#   late   opened with test:contacts_late (the kept copy without contacts, the first load's contacts read failing),
#          so the contacts come after the messages: Android's lookup must name them, a line with K = 0 within 3 s of
#          the first draw, and no line with K > 0 after it.
# The app is made the texting app first (the made-up texts are written by it). Also run on a phone:
#   screens_names.sh <package> [contacts] [calls] [texts]   (ADB="adb -s <serial>" for one of several)
set -euo pipefail
pkg="${1:?the package of the app}"
contacts="${2:-300}"
calls="${3:-100}"
texts="${4:-80}"
A="${ADB:-adb}"
summary="${GITHUB_STEP_SUMMARY:-/dev/stdout}"
act="$($A shell cmd package resolve-activity --brief "$pkg" | tail -1 | tr -d '\r')"
fail=0

for p in READ_CONTACTS WRITE_CONTACTS READ_CALL_LOG WRITE_CALL_LOG READ_SMS RECEIVE_SMS SEND_SMS POST_NOTIFICATIONS; do
  $A shell pm grant "$pkg" "android.permission.$p" 2>/dev/null || true
done
$A shell cmd role add-role-holder android.app.role.SMS "$pkg" 0 >/dev/null 2>&1 || true
holder="$($A shell cmd role get-role-holders android.app.role.SMS | tr -d '\r')"
[ "$holder" = "$pkg" ] || { echo "$pkg couldn't be made the texting app (it's '$holder')"; exit 1; }

# waits up to $2 seconds for a log line matching $1; prints it
wait_line() {
  local pattern="$1" secs="$2" line=""
  for _ in $(seq 1 $((secs * 2))); do
    line="$($A logcat -d -v epoch | grep -E "$pattern" | tail -1 || true)"
    if [ -n "$line" ]; then
      echo "$line"
      return 0
    fi
    sleep 0.5
  done
  return 1
}

# the Messages tab in front (Talk opens on Calls; Messages opens on it). The screen dump can come back without the
# tabs while the app redraws (a load arriving; 0.24.4's late case: the dump ran across both list fills and found no
# Messages tab, so nothing was tapped): looked for up to 3 times, 1 s apart. A tap is seen as the app's own
# "time: tab" line (one is drawn for every tab chosen); without it the tap is tried again. Fails, saying what the
# screen showed, if the tab never comes or never takes the tap.
to_messages() {
  local b="" size=0 tries
  # Messages opens on its conversations: nothing to choose
  case "$pkg" in *.messages | *.messages.debug) return 0 ;; esac
  for tries in 1 2 3; do
    $A shell uiautomator dump /sdcard/names.xml >/dev/null 2>&1 || true
    size="$($A shell cat /sdcard/names.xml 2>/dev/null | wc -c | tr -d ' ')"
    b="$($A shell cat /sdcard/names.xml 2>/dev/null | tr '>' '\n' | grep -F 'content-desc="Messages"' | tail -1 | grep -o 'bounds="[^"]*"' | grep -o '[0-9]\+' | tr '\n' ' ' || true)"
    if [ -n "$b" ]; then
      read -r x1 y1 x2 y2 <<<"$b"
      $A shell input tap $(( (x1 + x2) / 2 )) $(( (y1 + y2) / 2 ))
      if wait_line 'time: tab [0-9]+ ms' 5 >/dev/null; then
        return 0
      fi
      echo "  (look $tries: Messages tapped at $(( (x1 + x2) / 2 )),$(( (y1 + y2) / 2 )), but the app drew no tab change)"
    else
      echo "  (look $tries: no Messages tab in the screen dump, $size bytes)"
    fi
    sleep 1
  done
  echo "  in front: $($A shell dumpsys activity activities | grep -m1 topResumedActivity | tr -d '\r')"
  # the window with the focus, and any "isn't responding" since the log was cleared (Talk 0.24.8: the 0.24.7 cold
  # start's dump had no tabs while Talk drew them, so a system dialog over it is looked for); words only, no change
  # to what passes
  echo "  focus: $($A shell dumpsys window | grep -m2 -E 'mCurrentFocus|mFocusedApp' | tr -d '\r' | tr '\n' ';' || true)"
  echo "  not responding: $($A logcat -d -b events | grep -E 'am_anr|am_crash' | tail -3 | tr '\n' ';' || true)"
  # what the screen said instead (Talk 0.24.7: a cold start once showed no tabs, and Back didn't leave the app)
  echo "  the screen's words: $($A shell cat /sdcard/names.xml 2>/dev/null | tr '>' '\n' \
    | sed -n 's/.* text="\([^"]*\)".* content-desc="\([^"]*\)".*/\1|\2/p' | grep -v '^|$' | head -30 | tr '\n' ';' || true)"
  echo "  the app's last lines: $($A logcat -d | grep -E ' plenty ' | tail -8 | tr '\n' ';' || true)"
  return 1
}
# the check lines since the log was cleared: "<epoch> <B> <K>"
checks() {
  $A logcat -d -v epoch | grep -E 'check: names in Messages' |
    sed -E 's/^ *([0-9.]+) .*: ([0-9]+) conversations, ([0-9]+) bare numbers, ([0-9]+) of them.*/\1 \2 \3 \4/' || true
}

$A logcat -c
$A shell am start -n "$act" --es plenty_open "seed:$contacts:$calls:$texts" >/dev/null
seeded="$(wait_line 'seed: [0-9]+ contacts' 240)" || { echo "the app didn't seed its made-up data"; exit 1; }
echo "${seeded#*seed: }"
grep -qE ', [1-9][0-9]* texts' <<<"$seeded" || { echo "no made-up texts were written"; exit 1; }
wait_line 'time: lists filled' 120 >/dev/null || { echo "the lists were never filled"; exit 1; }
sleep 3

rows=""
run_case() {
  local name="$1" place="$2"
  $A logcat -c
  if [ "$name" = warm ]; then
    $A shell input keyevent BACK
    sleep 3
    $A logcat -c
    $A shell am start -n "$act" >/dev/null
  else
    $A shell am force-stop "$pkg"
    sleep 2
    if [ -n "$place" ]; then
      $A shell am start -n "$act" --es plenty_open "$place" >/dev/null
    else
      $A shell am start -n "$act" >/dev/null
    fi
  fi
  wait_line 'time: (first frame|back) [0-9]+ ms' 30 >/dev/null || { echo "$name: no first frame"; fail=1; return; }
  sleep 0.5
  to_messages || { echo "$name: the Messages tab couldn't be chosen"; fail=1; return; }
  wait_line 'check: names in Messages' 15 >/dev/null || { echo "$name: no names check line"; fail=1; return; }
  sleep 4
  local lines first_at good_at bad_after=0 worst=0 last_b="" last_k=""
  lines="$(checks)"
  echo "$name:"
  echo "$lines" | sed 's/^/  /'
  first_at="$(head -1 <<<"$lines" | awk '{print $1}')"
  good_at=""
  while read -r at n b k; do
    [ -z "$at" ] && continue
    [ "$k" -gt "$worst" ] && worst="$k"
    if [ "$k" -eq 0 ] && [ -z "$good_at" ]; then good_at="$at"; fi
    if [ -n "$good_at" ] && [ "$k" -gt 0 ]; then bad_after=1; fi
    last_b="$b"; last_k="$k"
  done <<<"$lines"
  if [ "$name" = late ]; then
    if [ -z "$good_at" ]; then
      echo "late: Android knew $worst of the bare numbers and they were never named"
      fail=1
    elif awk -v a="$first_at" -v g="$good_at" 'BEGIN { exit !(g - a > 3) }'; then
      echo "late: the names came $(awk -v a="$first_at" -v g="$good_at" 'BEGIN { printf "%.1f", g - a }') s after the first draw (over 3 s)"
      fail=1
    elif [ "$bad_after" -eq 1 ]; then
      echo "late: a bare number Android knows came back after the names were in"
      fail=1
    fi
  elif [ "$worst" -gt 0 ]; then
    echo "$name: $worst bare numbers Android has a name for"
    fail=1
  fi
  rows="$rows
| $name | $(wc -l <<<"$lines") | $last_b | $last_k | $worst |"
}

run_case cold ""
run_case warm ""
run_case late "test:contacts_late"

{
  echo "### Names in Messages: ${pkg} (${contacts} contacts, ${texts} texts)"
  echo
  echo "| Start | Check lines | Bare numbers (last) | Named by Android (last) | Named by Android (most) |"
  echo "|---|---|---|---|---|$rows"
  echo
} >>"$summary"
exit "$fail"

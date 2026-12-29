#!/usr/bin/env bash
# Screens' timing check (0.23.1, Declan's TF-02 and TF-03; Plenty Standard 4.3.0 §0b): on the emulator, with 1,500
# made-up contacts and 2,000 made-up calls, how long the app takes to show its first frame (cold, and coming back
# after Back) and to switch tabs. The times are written to the job's summary, and the check fails above the limits:
#   a warm first frame (coming back after Back) over 1,000 ms, a tab switch over 300 ms, or reading the lists on a
#   warm start over 2,000 ms with thousands of deleted raw contacts on the phone (0.25.2).
# The cold start is reported, not limited (the emulator draws in software).
# The app logs "time: <what> <ms> ms" once the frame after it is drawn; the first frame is timed from Android's
# START line to that frame, both read from the log's own clock.
#   screens_timing.sh <package> [contacts] [calls] [deleted raw contacts]
set -euo pipefail
pkg="${1:?the package of the app}"
contacts="${2:-1500}"
calls="${3:-2000}"
gone="${4:-3000}"
warm_limit=1000
read_limit=2000
tab_limit=300
summary="${GITHUB_STEP_SUMMARY:-/dev/stdout}"
act="$(adb shell cmd package resolve-activity --brief "$pkg" | tail -1 | tr -d '\r')"
fail=0

for p in READ_CONTACTS WRITE_CONTACTS READ_CALL_LOG WRITE_CALL_LOG READ_SMS POST_NOTIFICATIONS; do
  adb shell pm grant "$pkg" "android.permission.$p" 2>/dev/null || true
done

# waits up to $2 seconds for a log line matching $1; prints it
wait_line() {
  local pattern="$1" secs="$2" line=""
  for _ in $(seq 1 $((secs * 2))); do
    line="$(adb logcat -d -v epoch | grep -E "$pattern" | tail -1 || true)"
    if [ -n "$line" ]; then
      echo "$line"
      return 0
    fi
    sleep 0.5
  done
  return 1
}

# the epoch time (ms) a log line was written
at_ms() { awk '{ printf "%d", $1 * 1000 }' <<<"$1"; }

# the made-up people and calls, past first open (only a debug build takes this)
adb logcat -c
adb shell am start -n "$act" --es plenty_open "seed:$contacts:$calls" >/dev/null
seeded="$(wait_line 'seed: [0-9]+ contacts' 240)" || { echo "the app didn't seed its made-up data"; exit 1; }
echo "${seeded#*seed: }"
wait_line 'time: lists filled' 120 >/dev/null || { echo "the lists were never filled"; exit 1; }
sleep 3

# thousands of deleted raw contacts (0.25.2: the 6a had 7,665 after every contact was deleted and brought in again;
# Declan's 9a likely as many): made in Plenty's account and deleted as another app deletes them
adb shell am force-stop "$pkg"
sleep 2
adb logcat -c
adb shell am start -n "$act" --es plenty_open "seed:gone:$gone" >/dev/null
gone_line="$(wait_line 'seed: gone [0-9]+' 600)" || { echo "the app didn't make the deleted raw contacts"; exit 1; }
echo "${gone_line#*seed: }"
kept_deleted="$(adb shell content query --uri content://com.android.contacts/raw_contacts --projection _id --where deleted=1 | grep -c '_id=' || true)"
echo "Android keeps $kept_deleted raw contacts as deleted"
wait_line 'time: lists filled' 120 >/dev/null || true
sleep 3

# one start: the ms from Android's START to the app's first drawn frame
start_ms() {
  adb logcat -c
  adb shell am start -n "$act" >/dev/null
  local start frame
  start="$(wait_line "START u0 .*${pkg}/" 20)" || return 1
  frame="$(wait_line 'time: (first frame|back) [0-9]+ ms' 30)" || return 1
  echo $(( $(at_ms "$frame") - $(at_ms "$start") ))
}

median() { sort -n | awk '{ a[NR] = $1 } END { print a[int((NR + 1) / 2)] }'; }

cold=()
for _ in 1 2 3; do
  adb shell am force-stop "$pkg"
  sleep 2
  cold+=("$(start_ms || echo 99999)")
  wait_line 'time: lists filled' 60 >/dev/null || true
  sleep 2
done
warm=()
reads=()
for _ in 1 2 3; do
  adb shell input keyevent BACK
  sleep 3
  warm+=("$(start_ms || echo 99999)")
  wait_line 'time: lists filled' 60 >/dev/null || true
  read_line="$(adb logcat -d | grep -oE 'time: lists read in [0-9]+' | tail -1 || true)"
  reads+=("${read_line##* }")
  sleep 2
  # the app's own times for this start (how the first frame's time is made up)
  warm_lines="$(adb logcat -d | grep -oE 'time: .*' | head -12 || true)"
  # in the job's log too, so a slow warm start shows where its time went
  printf 'warm start: %s\n' "$(tr '\n' ';' <<<"$warm_lines")"
done
cold_m="$(printf '%s\n' "${cold[@]}" | median)"
for i in "${!reads[@]}"; do [ -n "${reads[$i]}" ] || reads[i]=99999; done
read_m="$(printf '%s\n' "${reads[@]}" | median)"
warm_m="$(printf '%s\n' "${warm[@]}" | median)"

# tab switches: each tab at the bottom, three rounds. The tabs are found by their names in Android's accessibility
# tree (uiautomator); a dump without them is taken again (3 at most, 2 s apart: an emulator's dump can come back
# empty), and if none has them the check fails with what each dump and the top activity showed. The times and limits
# don't change.
tab_rows=""
for look in 1 2 3; do
  adb shell uiautomator dump /sdcard/tabs.xml >/dev/null 2>&1 || true
  dump="$(adb shell cat /sdcard/tabs.xml 2>/dev/null || true)"
  for tab in Calls Messages Contacts; do
    b="$(tr '>' '\n' <<<"$dump" | grep -F "content-desc=\"$tab\"" | tail -1 | grep -o 'bounds="[^"]*"' | grep -o '[0-9]\+' | tr '\n' ' ' || true)"
    [ -z "$b" ] && continue
    read -r x1 y1 x2 y2 <<<"$b"
    echo "$tab at $(( (x1 + x2) / 2 )),$(( (y1 + y2) / 2 ))"
    eval "pos_$tab='$(( (x1 + x2) / 2 )) $(( (y1 + y2) / 2 ))'"
    tab_rows="$tab_rows $tab"
  done
  [ -n "$tab_rows" ] && break
  echo "look $look: no tabs in the dump ($(wc -c <<<"$dump") bytes); in front: $(adb shell dumpsys activity activities | grep -m1 topResumedActivity | tr -s ' ')"
  grep -o 'content-desc="[^"]*"\|text="[^"]*"' <<<"$dump" | grep -v '=""' | head -25 | sed 's/^/  /' || true
  sleep 2
done
[ -z "$tab_rows" ] && { echo "no tabs found at the bottom"; exit 1; }
# the app opens on its first tab: start from the next one, so every tap changes the tab
read -r first_tab rest_tabs <<<"$tab_rows"
order="$rest_tabs $first_tab"
declare -A tab_times
for _ in 1 2 3; do
  for tab in $order; do
    pos="pos_$tab"
    adb logcat -c
    # shellcheck disable=SC2086
    adb shell input tap ${!pos}
    line="$(wait_line 'time: tab [0-9]+ ms' 10)" || line="time: tab 99999 ms"
    ms="$(grep -oE 'tab [0-9]+' <<<"$line" | grep -oE '[0-9]+')"
    tab_times[$tab]="${tab_times[$tab]:-} $ms"
    sleep 1.5
  done
done

{
  echo "### Timing: ${pkg} (${contacts} contacts, ${calls} calls)"
  echo
  echo "| What | Each (ms) | Median (ms) | Limit (ms) |"
  echo "|---|---|---|---|"
  echo "| Cold start, first frame | ${cold[*]} | $cold_m | (reported) |"
  echo "| Back, then open (warm), first frame | ${warm[*]} | $warm_m | $warm_limit |"
  echo "| Warm start, lists read ($kept_deleted deleted raw contacts) | ${reads[*]} | $read_m | $read_limit |"
} >>"$summary"
if [ "$read_m" -gt "$read_limit" ]; then
  echo "reading the lists took $read_m ms with $kept_deleted deleted raw contacts, over $read_limit ms"
  fail=1
fi
if [ "$warm_m" -gt "$warm_limit" ]; then
  echo "warm first frame $warm_m ms is over $warm_limit ms"
  fail=1
fi
for tab in $tab_rows; do
  # shellcheck disable=SC2086
  m="$(printf '%s\n' ${tab_times[$tab]} | median)"
  echo "| Switch to $tab | ${tab_times[$tab]} | $m | $tab_limit |" >>"$summary"
  if [ "$m" -gt "$tab_limit" ]; then
    echo "switching to $tab took $m ms, over $tab_limit ms"
    fail=1
  fi
done
{
  echo
  echo "The app's own times on the last warm start:"
  echo
  echo '```'
  echo "${warm_lines:-none}"
  echo '```'
  echo
} >>"$summary"
echo "cold: ${cold[*]} (median $cold_m); warm: ${warm[*]} (median $warm_m); lists read: ${reads[*]} (median $read_m)"
for tab in $tab_rows; do echo "tab $tab: ${tab_times[$tab]}"; done
exit "$fail"

#!/usr/bin/env python3
"""The fresh-install restore check (restore.yml, Talk 0.24.6), on an emulator with the app just installed:

1. the app joins Alex's test household (tools/restore-seed.mjs put Alex's other phone's two contacts, one pinned,
   two calls and three texts there) with its join link, holding no roles and no permissions;
2. the waiting words ("… from Plenty Connect are waiting.") show, and nothing is in Android's stores yet;
3. the phone and texting roles are given (cmd role add-role-holder) with the permissions they bring;
4. within one round every contact, call and text is in Android's stores, each once, and the pin is kept;
5. after another round, still each once.

Usage: restore_check.py <package> <join link> <sent.json> <out folder>. Screenshots and report.md go to the folder.
Exits 1 with every problem listed.
"""

import json
import os
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET

PKG, JOIN, SENT, OUT = sys.argv[1:5]
ACTIVITY = f"{PKG}/org.plentysoftware.shell.PlentyActivity"
SHOTS = os.path.join(OUT, "shots")
os.makedirs(SHOTS, exist_ok=True)
problems = []
notes = []
shots = [0]


def adb(*args, check=False):
    r = subprocess.run(["adb", *args], capture_output=True, text=True)
    if check and r.returncode:
        raise SystemExit(f"adb {' '.join(args)}: {r.stderr}")
    return r.stdout


def shell(cmd):
    return adb("shell", cmd)


def note(line):
    print(line, flush=True)
    notes.append(line)


def problem(line):
    print(f"PROBLEM: {line}", flush=True)
    problems.append(line)


def shot(name):
    shots[0] += 1
    path = os.path.join(SHOTS, f"{shots[0]:02d}-{re.sub(r'[^a-z0-9]+', '-', name.lower()).strip('-')}.png")
    with open(path, "wb") as f:
        f.write(subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True).stdout)


def dump():
    for _ in range(5):
        shell("uiautomator dump /sdcard/restore.xml >/dev/null 2>&1")
        xml = shell("cat /sdcard/restore.xml")
        try:
            return ET.fromstring(xml)
        except ET.ParseError:
            time.sleep(1)
    return ET.fromstring("<hierarchy/>")


def named(root):
    """Every node with words: (words, node)."""
    out = []
    for n in root.iter("node"):
        words = (n.get("content-desc") or "") or (n.get("text") or "")
        if words:
            out.append((words, n))
    return out


def tap(n):
    x1, y1, x2, y2 = map(int, re.findall(r"\d+", n.get("bounds")))
    shell(f"input tap {(x1 + x2) // 2} {(y1 + y2) // 2}")


def find(root, test):
    return next((n for words, n in named(root) if test(words)), None)


def rows(uri, projection):
    """A content provider's rows as dicts (adb root reads every store)."""
    text = shell(f"content query --uri {uri} --projection {projection}")
    if "Permission Denial" in text or "Error" in text[:200]:
        problem(f"can't read {uri}: {text.strip()[:200]}")
        return []
    out = []
    for line in text.splitlines():
        if not line.startswith("Row:"):
            continue
        row = {}
        for part in re.split(r", (?=\w+=)", line.split(" ", 2)[2]):
            k, _, v = part.partition("=")
            row[k] = v
        out.append(row)
    return out


sent = json.load(open(SENT))
names = {c["data"]["name"]["display"]: c["data"]["starred"] for c in sent["contacts"]}
calls = [(c["data"]["number"], c["data"]["start"]) for c in sent["calls"]]
bodies = [t["data"]["body"] for t in sent["messages"]]


def counts():
    """How many times each sent contact, call and text is in Android's stores."""
    contacts = rows("content://com.android.contacts/contacts", "display_name:starred")
    log = rows("content://call_log/calls", "number:date:duration:type")
    sms = rows("content://sms", "address:body:type")
    c = {n: sum(1 for r in contacts if r.get("display_name") == n) for n in names}
    k = {f"{n}@{s}": sum(1 for r in log if r.get("number", "").endswith(n[-9:]) and abs(int(r.get("date") or 0) - s) < 1000) for n, s in calls}
    t = {b: sum(1 for r in sms if r.get("body") == b) for b in bodies}
    stars = {n: [r.get("starred") for r in contacts if r.get("display_name") == n] for n in names}
    return c, k, t, stars


def all_once(c, k, t):
    return all(v == 1 for v in [*c.values(), *k.values(), *t.values()])


def none_in(c, k, t):
    return all(v == 0 for v in [*c.values(), *k.values(), *t.values()])


# 0. root for reading the stores; no role held, no permission given
adb("root")
time.sleep(3)
adb("wait-for-device")
for role in ("android.app.role.DIALER", "android.app.role.SMS"):
    if PKG in shell(f"cmd role get-role-holders {role}"):
        problem(f"{role} is held before the check starts")
note(f"roles before: dialer {shell('cmd role get-role-holders android.app.role.DIALER').strip()!r}, "
     f"sms {shell('cmd role get-role-holders android.app.role.SMS').strip()!r}")

# 1. join with the link
shell(f"am start -a android.intent.action.VIEW -d '{JOIN}' {PKG} >/dev/null 2>&1")
joined_at = None
waiting = None
looked_in_settings = False
start = time.time()
while time.time() - start < 240 and waiting is None:
    root = dump()
    words = [w for w, _ in named(root)]
    hit = next((w for w in words if "from Plenty Connect" in w and "waiting" in w), None)
    if hit:
        waiting = hit
        shot("waiting words")
        break
    if joined_at is None:
        j = find(root, lambda w: w == "Join")
        if j is not None:
            shot("joining")
            tap(j)
            joined_at = time.time()
            note("tapped Join")
            time.sleep(4)
            continue
    else:
        later = find(root, lambda w: w == "Not now")
        if later is not None:
            shot("the roles step after the join")
            tap(later)
            note("tapped Not now on the roles step")
            time.sleep(2)
            continue
        # on the tabs a while after the join: the words are on Settings › Plenty Connect
        if time.time() - joined_at > 20 and not looked_in_settings:
            s = find(root, lambda w: w == "Settings")
            if s is not None:
                tap(s)
                time.sleep(2)
                r2 = dump()
                row = find(r2, lambda w: w.startswith("Plenty Connect"))
                if row is not None:
                    tap(row)
                    looked_in_settings = True
                    note("opened Settings › Plenty Connect")
                    time.sleep(2)
                    continue
    time.sleep(3)

if joined_at is None:
    problem("the join link didn't show a Join button")
if waiting is None:
    shot("no waiting words")
    problem("no waiting words within 4 minutes of the join (no roles held)")
else:
    note(f"waiting words: {waiting!r}")
    if "calls" not in waiting and "call" not in waiting:
        problem(f"the waiting words don't count the calls: {waiting!r}")
    if "texts" not in waiting and "text" not in waiting:
        problem(f"the waiting words don't count the texts: {waiting!r}")

c, k, t, _ = counts()
note(f"before the roles: contacts {c}, calls {k}, texts {t}")
if any(v for v in [*k.values(), *t.values()]):
    problem("calls or texts were written before the roles were given")

# 2. the roles, and what they bring
for role in ("android.app.role.DIALER", "android.app.role.SMS"):
    out = shell(f"cmd role add-role-holder --user 0 {role} {PKG}")
    if PKG not in shell(f"cmd role get-role-holders {role}"):
        out += shell(f"cmd role add-role-holder {role} {PKG} 0")
    if PKG not in shell(f"cmd role get-role-holders {role}"):
        problem(f"couldn't give {role}: {out.strip()}")
for p in ("READ_CONTACTS", "WRITE_CONTACTS", "READ_CALL_LOG", "WRITE_CALL_LOG", "READ_SMS", "RECEIVE_SMS",
          "SEND_SMS", "READ_PHONE_STATE", "CALL_PHONE", "POST_NOTIFICATIONS"):
    shell(f"pm grant {PKG} android.permission.{p} 2>/dev/null")
note("gave the phone and texting roles")
shell(f"am start -n {ACTIVITY} >/dev/null 2>&1")

# 3. within one round: everything, once
start = time.time()
while time.time() - start < 180:
    c, k, t, stars = counts()
    if all_once(c, k, t) or any(v > 1 for v in [*c.values(), *k.values(), *t.values()]):
        break
    time.sleep(5)
took = time.time() - start
shot("after the roles")
note(f"after the roles ({took:.0f} s): contacts {c}, calls {k}, texts {t}, pins {stars}")
if not all_once(c, k, t):
    problem(f"not everything came in once within 3 minutes: contacts {c}, calls {k}, texts {t}")
for n, starred in names.items():
    want = "1" if starred else "0"
    if stars.get(n) and any(s != want for s in stars[n]):
        problem(f"{n}: starred {stars[n]}, sent {'pinned' if starred else 'not pinned'}")

# 4. another round (the app opened again, then a while): still once
shell(f"am force-stop {PKG}")
shell(f"am start -n {ACTIVITY} >/dev/null 2>&1")
time.sleep(45)
c, k, t, stars = counts()
note(f"after another round: contacts {c}, calls {k}, texts {t}, pins {stars}")
if not all_once(c, k, t):
    problem(f"after another round, not each once: contacts {c}, calls {k}, texts {t}")
shot("after another round")
crash = adb("logcat", "-d", "-b", "crash")
if PKG in crash:
    problem("the app crashed:\n" + crash[-3000:])

with open(os.path.join(OUT, "report.md"), "w") as f:
    f.write("# Fresh-install restore check\n\n")
    f.write("\n".join(f"- {n}" for n in notes) + "\n\n")
    f.write("## Problems\n\n" + ("\n".join(f"- {p}" for p in problems) if problems else "None.") + "\n")
print("restore check:", "failed" if problems else "passed")
sys.exit(1 if problems else 0)

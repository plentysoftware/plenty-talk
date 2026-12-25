#!/usr/bin/env python3
"""The fresh-install restore check (restore.yml, Talk 0.24.6), on an emulator with the app just installed:

1. the app joins Alex's test household (tools/restore-seed.mjs put Alex's other phone's two contacts, one pinned,
   two calls and three texts there) with its join link, holding no roles and no permissions;
2. the waiting words ("… from Plenty Connect are waiting.") show, and nothing is in Android's stores yet;
3. the phone and texting roles are given (cmd role add-role-holder) with the permissions they bring;
4. within one round every contact, call and text is in Android's stores, each once, and the pin is kept;
5. after another round, still each once;
6. first open again (data cleared, roles back with the old apps): Start fresh's default-app step asks Android for the
   phone role and then the texting role, and both are held once each question is answered yes;
7. with Messages open, a text from the emulator's phone line to the older conversation puts that conversation at the
   top, unread, with nothing else done; opening it marks it read, at the top of the read ones below any still
   unread (Talk 0.24.7, TD-03).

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
OLD_DIALER = shell("cmd role get-role-holders android.app.role.DIALER").strip()
OLD_SMS = shell("cmd role get-role-holders android.app.role.SMS").strip()
note(f"roles before: dialer {OLD_DIALER!r}, sms {OLD_SMS!r}")

# 1. join with the link
shell(f"am start -a android.intent.action.VIEW -d '{JOIN}' {PKG} >/dev/null 2>&1")


def waiting_in(root):
    return next((w for w, _ in named(root) if "from Plenty Connect" in w and "waiting" in w), None)


def wait_for(test, seconds):
    """The screen, once `test(root)` holds, within `seconds`; None if it never did."""
    end = time.time() + seconds
    while time.time() < end:
        root = dump()
        if test(root):
            return root
        time.sleep(2)
    return None


joined = False
root = wait_for(lambda r: find(r, lambda w: w == "Join") is not None, 60)
if root is None:
    problem("the join link didn't show a Join button")
else:
    shot("joining")
    tap(find(root, lambda w: w == "Join"))
    note("tapped Join")
    joined = True

# 2. the joined screen itself says what's waiting (Declan sees it straight after joining), with Got it
waiting = None
if joined:
    root = wait_for(lambda r: find(r, lambda w: w == "Got it") is not None and waiting_in(r) is not None, 180)
    if root is None:
        shot("joined screen without the waiting words")
        problem("the joined screen didn't say what's waiting within 3 minutes of the join (no roles held)")
        root = dump()
    else:
        waiting = waiting_in(root)
        shot("joined, with the waiting words")
        note(f"joined screen: {waiting!r}")
        for word, what in (("call", "calls"), ("text", "texts")):
            if word not in waiting:
                problem(f"the joined screen's waiting words don't count the {what}: {waiting!r}")
    got = find(root, lambda w: w == "Got it")
    if got is not None:
        tap(got)
        note("tapped Got it")
        time.sleep(3)

# 3. after Got it (and Not now on the roles step), Settings › Plenty Connect says it too
if joined:
    r = wait_for(lambda r: find(r, lambda w: w in ("Not now", "Settings")) is not None, 30)
    if r is not None and find(r, lambda w: w == "Not now") is not None:
        shot("the roles step after the join")
        tap(find(r, lambda w: w == "Not now"))
        note("tapped Not now on the roles step")
        time.sleep(2)
    r = wait_for(lambda r: find(r, lambda w: w == "Settings") is not None, 20)
    page = None
    if r is not None:
        tap(find(r, lambda w: w == "Settings"))
        r2 = wait_for(lambda r: find(r, lambda w: w.startswith("Plenty Connect")) is not None, 10)
        if r2 is not None:
            tap(find(r2, lambda w: w.startswith("Plenty Connect")))
            page = wait_for(lambda r: waiting_in(r) is not None, 10)
            for _ in range(4):
                if page is not None:
                    break
                # further down the page
                size = re.findall(r"\d+", shell("wm size"))
                w_, h_ = (int(size[-2]), int(size[-1])) if len(size) >= 2 else (320, 640)
                shell(f"input swipe {w_ // 2} {h_ * 3 // 4} {w_ // 2} {h_ // 4} 300")
                page = wait_for(lambda r: waiting_in(r) is not None, 4)
    if page is None:
        shot("Plenty Connect without the waiting words")
        problem("Settings › Plenty Connect didn't say what's waiting after Got it")
    else:
        shot("Plenty Connect, with the waiting words")
        note(f"Settings › Plenty Connect: {waiting_in(page)!r}")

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

# 5. first open, Start fresh: "Make it my phone and texting app" asks Android for each role in turn (Talk 0.24.6 on
# the Pixel 3a asked the phone role only; the texting role's question never came). Every role is answered yes.
shell(f"pm clear {PKG}")
for role, old in (("android.app.role.DIALER", OLD_DIALER), ("android.app.role.SMS", OLD_SMS)):
    if old:
        shell(f"cmd role add-role-holder --user 0 {role} {old} 2>/dev/null || cmd role add-role-holder {role} {old} 0")
    if PKG in shell(f"cmd role get-role-holders {role}"):
        shell(f"cmd role remove-role-holder --user 0 {role} {PKG} 2>/dev/null || cmd role remove-role-holder {role} {PKG} 0")
note(f"first open again: data cleared, roles back with {OLD_DIALER!r} and {OLD_SMS!r}")
shell(f"am start -n {ACTIVITY} >/dev/null 2>&1")
root = wait_for(lambda r: find(r, lambda w: w == "Start fresh") is not None, 60)
asked = []
if root is None:
    problem("first open didn't show Start fresh")
else:
    tap(find(root, lambda w: w == "Start fresh"))
    root = wait_for(lambda r: find(r, lambda w: w.startswith("Make it my")) is not None, 30)
    if root is None:
        shot("no default-app step")
        problem("Start fresh didn't show the default-app step")
    else:
        step = find(root, lambda w: w.startswith("Make it my"))
        note(f"default-app step: tapped {(step.get('content-desc') or step.get('text'))!r}")
        tap(step)
        for _ in range(2):
            root = wait_for(lambda r: find(r, lambda w: w.lower() == "set as default") is not None, 30)
            if root is None:
                break
            title = find(root, lambda w: w.startswith("Set ") and " as your default" in w)
            words = (title.get("text") or title.get("content-desc")) if title is not None else "?"
            asked.append(words)
            shot(f"android asks {len(asked)}")
            m = re.match(r"Set (.+?) as your default", words)
            if m:
                rows_named = [n for w, n in named(root) if w == m.group(1)]
                if rows_named:
                    tap(rows_named[-1])
                    time.sleep(1)
                    root = dump()
            ok = find(root, lambda w: w.lower() == "set as default")
            if ok is not None:
                tap(ok)
            time.sleep(3)
note(f"Android's questions on first open: {asked}")
time.sleep(5)
held = {r: PKG in shell(f"cmd role get-role-holders android.app.role.{r}") for r in ("DIALER", "SMS")}
note(f"after the default-app step: phone role {'held' if held['DIALER'] else 'not held'}, "
     f"texting role {'held' if held['SMS'] else 'not held'}")
if len(asked) < 2:
    problem(f"first open asked Android {len(asked)} of the 2 roles' questions: {asked}")
if not all(held.values()):
    problem(f"after answering yes to every question, roles held: {held}")
shot("after the default-app step")

# 6. a text that arrives while Messages is open (Talk 0.24.7, Declan's Pixel 9a: the list stayed as it was, the
# conversation neither at the top nor unread): the emulator's own phone line sends one to the older conversation, and
# without anything else done the list puts it at the top, unread; opening it clears that.
NEW_BODY = "Restore check: a new text"
FROM = "0400700201"


def conversation_rows(root):
    """The conversation rows the restored texts (and the new one) make, top first: (words, node)."""
    out = []
    for words, n in named(root):
        if any(b in words for b in (*bodies, NEW_BODY)) and n.get("bounds"):
            y = int(re.findall(r"\d+", n.get("bounds"))[1])
            out.append((y, words, n))
    return [(w, n) for _, w, n in sorted(out, key=lambda r: r[0])]


if all(held.values()):
    shell(f"am start -n {ACTIVITY} >/dev/null 2>&1")
    tab = None
    for _ in range(10):
        root = dump()
        # the tab at the foot, not the page's own title
        tabs = [n for w, n in named(root) if w == "Messages"]
        tab = tabs[-1] if tabs else None
        if tab is not None:
            break
        # any step Start fresh still shows after the roles
        step = find(root, lambda w: w in ("Not now", "Skip", "Got it", "Done", "Continue", "Next"))
        if step is not None:
            tap(step)
        time.sleep(3)
    if tab is None:
        shot("no Messages tab")
        problem("after Start fresh, the Messages tab didn't show")
    else:
        tap(tab)
        root = wait_for(lambda r: conversation_rows(r), 30)
        if root is None:
            shot("Messages without the restored texts")
            problem("Messages didn't list the restored conversations")
        else:
            note(f"Messages before the new text: {[w for w, _ in conversation_rows(root)]}")
            adb("emu", "sms", "send", FROM, NEW_BODY)
            note(f"the emulator's phone line sent {NEW_BODY!r} from {FROM}")

            def new_on_top(r):
                rows_ = conversation_rows(r)
                return bool(rows_) and NEW_BODY in rows_[0][0]

            root = wait_for(new_on_top, 30)
            if root is None:
                shot("Messages after the new text")
                kept = sum(1 for r in rows("content://sms", "body") if r.get("body") == NEW_BODY)
                problem(f"the new text's conversation didn't come to the top of Messages within 30 s while the "
                        f"list was open (kept in Android's store: {kept}): {[w for w, _ in conversation_rows(dump())]}")
            else:
                top, node = conversation_rows(root)[0]
                shot("Messages with the new text on top")
                note(f"Messages after the new text: {[w for w, _ in conversation_rows(root)]}")
                if "Unread" not in top:
                    problem(f"the new text's conversation is on top but not shown unread: {top!r}")
                # the text's own notification drops down over the top of the list (its Reply and quick answers, where
                # a tap would send one): it's pushed away first, and the row found again under it
                def no_heads_up(r):
                    return not any(n.get("package") == "com.android.systemui"
                                   and (n.get("text") or n.get("content-desc") or "") in ("Reply", "Mark as read")
                                   for n in r.iter("node"))

                size = re.findall(r"\d+", shell("wm size"))
                w_, h_ = (int(size[-2]), int(size[-1])) if len(size) >= 2 else (320, 640)
                for _ in range(3):
                    if no_heads_up(dump()):
                        break
                    shell(f"input swipe {w_ // 2} {h_ // 6} {w_ // 2} 0 200")
                    time.sleep(2)
                root = wait_for(lambda r: no_heads_up(r) and new_on_top(r), 30)
                if root is None:
                    shot("the notification stayed over Messages")
                    problem("the new text's notification stayed over Messages for 30 s")
                    root = dump()
                rows_now = conversation_rows(root)
                node = rows_now[0][1] if rows_now else node
                tap(node)
                opened = wait_for(lambda r: find(r, lambda w: w == "Details") is not None, 10)
                words_now = [w for w, _ in named(opened if opened is not None else dump())][:12]
                note(f"after tapping the row: {'the conversation' if opened is not None else 'no conversation'}, "
                     f"{words_now}")
                shell("input keyevent 4")

                # read now: unread conversations stay above it until they're read (Declan's TD-03), and it heads
                # the read ones, newest first
                def read_and_in_place(r):
                    rows_ = [w for w, _ in conversation_rows(r)]
                    read = [w for w in rows_ if "Unread" not in w]
                    unread_first = rows_ == [w for w in rows_ if "Unread" in w] + read
                    return bool(read) and NEW_BODY in read[0] and unread_first

                root = wait_for(read_and_in_place, 15)
                if root is None:
                    shot("Messages after opening the new text")
                    words_now = [w for w, _ in named(dump())][:20]
                    problem("after opening the new text's conversation and going back, it isn't read at the top of "
                            f"the read ones, below the unread: {words_now}")
                else:
                    shot("Messages after opening the new text")
                    note(f"after opening it: {[w for w, _ in conversation_rows(root)]}")
else:
    problem("the text-arrives check couldn't run: the roles weren't held")

with open(os.path.join(OUT, "report.md"), "w") as f:
    f.write("# Fresh-install restore check\n\n")
    f.write("\n".join(f"- {n}" for n in notes) + "\n\n")
    f.write("## Problems\n\n" + ("\n".join(f"- {p}" for p in problems) if problems else "None.") + "\n")
print("restore check:", "failed" if problems else "passed")
sys.exit(1 if problems else 0)

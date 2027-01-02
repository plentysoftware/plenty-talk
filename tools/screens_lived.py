#!/usr/bin/env python3
"""
Screens' lived-in pictures (Talk 0.25.0, for the website and F-Droid): the app is given eight made-up people with
names, their calls and their texts (a debug build opened at "seed:lived", crates/app/src/lib.rs's seed_lived), then
each tab is pictured the way a person sees it on a phone in use, not a fresh install.

Public pictures show names, never phone numbers, not even made-up ones (Declan, 26 Dec 2026; the Carry list's row
93). Every call and text is with someone saved, so the lists show names; the numbers in the data are ACMA's made-up
mobile numbers (0491 570 xxx). Each picture's screen is read as text first (uiautomator), and a picture whose
screen shows anything that reads as a phone number (eight or more digits, spaces, dashes or brackets between them)
is a problem: it's kept out of the public set (moved to held/) and the check fails. Screens that must show a number
(the dial pad, a contact's card, a conversation's top bar) aren't pictured here.

Last, Contacts' + menu is checked for Scan a business card or sign (T18), and that it asks before downloading.

Then the pinned people (Mia, Oliver and Grace) are checked to scroll away with the list (0.25.0; Declan: held at
the top they took too much of the screen): sixty more made-up people and calls make the lists long ("seed:60:60:0",
after the pictures, so the public set never shows them), and on each tab the pinned row must be on screen at the
top and gone after the list is swiped up. A tab whose list is too short to move is noted, not failed.

On the same long lists, the big title folds once and opens once when a finger drags the list slowly past the fold
and back (0.25.8; Declan's screen recording: near the top the header jittered, folding and opening over and over).
The app logs each fold ("fold: folded", "fold: open"); more than two in one slow drag down and back is a problem.

Last of all, a long conversation (eighty made-up texts, "seed:1:0:80") opens at its newest text, with nothing newer
below it (0.25.8; Declan: it sometimes opened halfway up). In it, the shortcuts while typing: "@Sam" offers the
made-up Sam, ":smi" offers 😄, and an email address, a time and a link offer nothing.

Usage: screens_lived.py <package> <out dir>     (ADB="adb -s <serial>" for one of several)
Everything goes in <out>/report.md and <out>/shots/ (the public set).
"""
import os
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET

PKG, OUT = sys.argv[1], sys.argv[2]
ADB = os.environ.get("ADB", "adb").split()
SHOTS = os.path.join(OUT, "shots")
HELD = os.path.join(OUT, "held")
os.makedirs(SHOTS, exist_ok=True)
os.makedirs(HELD, exist_ok=True)
APP = PKG.split(".")[2] if PKG.count(".") >= 2 else PKG
PEOPLE = 8
# a phone number: eight or more digits with only spaces, dashes or brackets between them (never a time, a date
# with slashes, or a count with a comma)
NUMBER = re.compile(r"(?<![\d:/.,])\+?\(?\d(?:[ \-()]*\d){7,}")
# the made-up people's first names (a list may show first names only: Settings › Names)
FIRST_NAMES = re.compile(r"\b(Mia|Oliver|Charlotte|Jack|Amelia|Noah|Grace|Henry)\b")
report, problems = [], []


def adb(*args):
    return subprocess.run(ADB + list(args), capture_output=True, text=True).stdout


def shell(cmd):
    return adb("shell", cmd)


def problem(text):
    print(f"PROBLEM: {text}", flush=True)
    problems.append(text)


def wait_line(pattern, secs):
    """The app's log line matching pattern, waited for up to secs seconds."""
    rx = re.compile(pattern)
    for _ in range(secs * 2):
        for line in reversed(adb("logcat", "-d").splitlines()):
            if rx.search(line):
                return line
        time.sleep(0.5)
    return None


def dump():
    """The screen as Android's accessibility tree sees it (what a screen reader hears)."""
    text = adb("exec-out", "uiautomator", "dump", "/dev/tty")
    start, end = text.find("<?xml"), text.rfind("</hierarchy>")
    if start < 0 or end < 0:
        return None
    try:
        return ET.fromstring(text[start:end + len("</hierarchy>")])
    except ET.ParseError:
        return None


def bounds(node):
    m = re.findall(r"\d+", node.get("bounds", ""))
    return tuple(int(x) for x in m) if len(m) == 4 else None


def words(root):
    """Every text and description on the screen."""
    out = []
    for n in root.iter("node"):
        for key in ("text", "content-desc"):
            v = (n.get(key) or "").strip()
            if v:
                out.append(v)
    return out


def screen_height():
    m = re.search(r"(\d+)x(\d+)", shell("wm size").split("Override size:")[-1])
    return int(m.group(2)) if m else 2400


def tabs(root):
    """The bottom bar's tabs (a tab is a checkable button low on the screen): (name, middle), left to right."""
    low = screen_height() * 0.75
    found = []
    for n in root.iter("node"):
        b = bounds(n)
        name = (n.get("content-desc") or n.get("text") or "").strip()
        if b and name and n.get("checkable") == "true" and (b[1] + b[3]) / 2 > low:
            found.append((b[0], name.split(",")[0].strip(), ((b[0] + b[2]) // 2, (b[1] + b[3]) // 2)))
    return [(name, mid) for _, name, mid in sorted(found)]


def picture(name):
    """Reads the screen, then pictures it: public when it shows no phone number, held back when it does."""
    time.sleep(1.5)
    root = dump()
    if root is None:
        problem(f"{name}: the screen couldn't be read")
        return
    seen = sorted({m.group(0) for w in words(root) for m in [NUMBER.search(w)] if m})
    names = [w for w in words(root) if FIRST_NAMES.search(w)]
    folder = HELD if seen else SHOTS
    file = os.path.join(folder, f"{len(report) + 1:02d}-{APP}-{name.lower().replace(' ', '-')}.png")
    with open(file, "wb") as fh:
        fh.write(subprocess.run(ADB + ["exec-out", "screencap", "-p"], capture_output=True).stdout)
    if seen:
        problem(f"{name}: shows what reads as a phone number ({', '.join(seen)}); held back from the public set")
    if not names:
        problem(f"{name}: none of the made-up people's names is on the screen")
    report.append(f"- {os.path.basename(file)}: {name}; "
                  f"{'held back: ' + ', '.join(seen) if seen else 'no phone numbers'}; "
                  f"{len(names)} names seen")


PINNED = ("Mia Thompson", "Oliver Nguyen", "Grace Walker")


def pinned_row(root):
    """The pinned people's row: two or more of them side by side (a list row is never beside another)."""
    tops = {}
    for n in root.iter("node"):
        b = bounds(n)
        label = (n.get("content-desc") or "").strip()
        # 0.25.8: a pinned person says what a tap does on this tab ("Call Mia Thompson", "Message Mia Thompson")
        label = re.sub(r"^(Call|Message|Open) ", "", label)
        if b and any(label.startswith(p) for p in PINNED):
            tops.setdefault(b[1], set()).add(label)
    return any(len(v) >= 2 for v in tops.values())


def swipe(up):
    m = re.search(r"(\d+)x(\d+)", shell("wm size").split("Override size:")[-1])
    w, h = (int(m.group(1)), int(m.group(2))) if m else (1080, 2400)
    a, b = (int(h * 0.7), int(h * 0.35)) if up else (int(h * 0.4), int(h * 0.85))
    shell(f"input swipe {w // 2} {a} {w // 2} {b} 300")
    time.sleep(1.2)


def signature(root):
    return tuple(words(root)) if root is not None else ()


def pinned_scrolls(name):
    """On this tab: the pinned row at the top, gone once the list is swiped up."""
    for _ in range(4):
        swipe(False)
    top = dump()
    if top is None or not pinned_row(top):
        problem(f"{name}: the pinned people aren't at the top of the list")
        return
    for _ in range(3):
        swipe(True)
    down = dump()
    if signature(down) == signature(top):
        report.append(f"- {name}: the list is too short to scroll; the pinned row wasn't checked")
    elif down is not None and pinned_row(down):
        problem(f"{name}: the pinned people stayed on screen after the list was swiped up")
    else:
        report.append(f"- {name}: the pinned people scrolled away with the list")
    for _ in range(4):
        swipe(False)


def fold_steady(name):
    """On this tab (at the top of a long list): one slow drag up past the big title's fold and back down, the finger
    held the whole time, folds it at most once and opens it at most once."""
    m = re.search(r"(\d+)x(\d+)", shell("wm size").split("Override size:")[-1])
    w, h = (int(m.group(1)), int(m.group(2))) if m else (1080, 2400)
    x, y = w // 2, int(h * 0.7)
    adb("logcat", "-c")
    steps = list(range(0, 360, 12)) + list(range(360, -1, -12))
    if "Error" in shell(f"input touchscreen motionevent DOWN {x} {y}"):
        report.append(f"- {name}: this emulator can't hold a finger down; the fold wasn't checked")
        return
    for d in steps:
        shell(f"input touchscreen motionevent MOVE {x} {y - d}")
    shell(f"input touchscreen motionevent UP {x} {y}")
    time.sleep(1.5)
    folds = [l for l in adb("logcat", "-d").splitlines() if re.search(r"fold: (folded|open)", l)]
    if len(folds) > 2:
        problem(f"{name}: the big title folded and opened {len(folds)} times in one slow drag (jitter)")
    elif not folds:
        report.append(f"- {name}: the list didn't move far enough to fold the title; the fold wasn't checked")
    else:
        report.append(f"- {name}: the big title folded and opened without jitter ({len(folds)} changes)")
    for _ in range(2):
        swipe(False)


NEWEST = re.compile(r"Made-up text 0(?!\d)")
# Sam's row, not the one from a number nobody has ("+61 400 9…: Made-up text 3")
SAMS_ROW = re.compile(r"^(?!\+).*Made-up text \d+")


def newest_shown(root):
    return root is not None and any(NEWEST.search(w) for n in root.iter("node") for w in said(n))


def opens_at_newest(act):
    """A long conversation opens at its newest text, and swiping towards newer texts moves nothing."""
    if APP not in ("talk", "messages"):
        return
    shell(f"am force-stop {PKG}")
    adb("logcat", "-c")
    shell(f"am start -n {act} --es plenty_open seed:1:0:80")
    if wait_line(r"seed: \d+ contacts", 120) is None:
        problem("conversation: the made-up texts weren't written")
        return
    shell(f"am force-stop {PKG}")
    time.sleep(2)
    adb("logcat", "-c")
    shell(f"am start -n {act}")
    wait_line(r"time: lists filled", 60)
    time.sleep(3)
    root = dump()
    for name, (x, y) in (tabs(root) if root is not None else []):
        if name == "Messages":
            shell(f"input tap {x} {y}")
            time.sleep(2)
    root = dump()
    # the row's preview is Android's thread snippet (the text written last, not the newest by its time), so any
    # made-up text in Sam's row finds it; inside, the newest by its time must show
    row = None
    for n in (root.iter("node") if root is not None else []):
        b = bounds(n)
        if b and any(SAMS_ROW.search(w) for w in said(n)):
            row = b
            break
    if row is None:
        problem(f"conversation: its row wasn't in the list ({on_screen()})")
        return
    shell(f"input tap {(row[0] + row[2]) // 2} {(row[1] + row[3]) // 2}")
    time.sleep(4)
    opened = dump()
    if not newest_shown(opened):
        problem("conversation: it didn't open at its newest text")
        return
    swipe(True)
    after = dump()
    if signature(after) != signature(opened) and not newest_shown(after):
        problem("conversation: there was more below the newest text when it opened")
    else:
        report.append("- conversation: a long one opened at its newest text")
    typed_shortcuts()
    shell("input keyevent KEYCODE_BACK")
    time.sleep(1)


PERSON_CHIP = re.compile(r"^@Sam ")
EMOJI_CHIP = re.compile(r"^\S+ :[a-z_]+$")


def typed(text):
    """Types `text` into the empty message box and reads the screen; None when there's no box."""
    root = dump()
    boxes = [bounds(n) for n in (root.iter("node") if root is not None else [])
             if "EditText" in (n.get("class") or "") or n.get("editable") == "true"]
    boxes = [b for b in boxes if b]
    if not boxes:
        return None
    b = max(boxes, key=lambda b: b[1])
    shell(f"input tap {(b[0] + b[2]) // 2} {(b[1] + b[3]) // 2}")
    time.sleep(1)
    shell("input text " + text.replace(" ", "%s").replace("@", "\\@").replace(":", "\\:"))
    time.sleep(2)
    seen = dump()
    # emptied again, so no draft is kept
    for _ in range(len(text) + 2):
        shell("input keyevent KEYCODE_DEL")
    time.sleep(1)
    return [w for n in (seen.iter("node") if seen is not None else []) for w in said(n) if w]


def typed_shortcuts():
    """@ offers people, : offers emoji, and email addresses, times and links offer nothing."""
    checks = [
        ("@Sam", PERSON_CHIP, True),
        (":smi", EMOJI_CHIP, True),
        ("mail sam@example.com", PERSON_CHIP, False),
        ("at 7:30", EMOJI_CHIP, False),
        ("see https://example.com", EMOJI_CHIP, False),
    ]
    for text, rx, wanted in checks:
        words = typed(text)
        if words is None:
            report.append("- shortcuts: the message box wasn't found; not checked")
            return
        offered = any(rx.search(w) for w in words)
        if offered != wanted:
            problem(f"shortcuts: typing {text!r} {'offered nothing' if wanted else 'offered a shortcut'}")
        else:
            report.append(f"- shortcuts: {text!r} {'offered one' if wanted else 'offered nothing'}, as it should")
    shell("input keyevent KEYCODE_BACK")
    time.sleep(1)


def main():
    for p in ("READ_CONTACTS", "WRITE_CONTACTS", "READ_CALL_LOG", "WRITE_CALL_LOG", "READ_SMS", "RECEIVE_SMS",
              "SEND_SMS", "READ_PHONE_STATE", "CALL_PHONE", "POST_NOTIFICATIONS"):
        shell(f"pm grant {PKG} android.permission.{p} 2>/dev/null")
    # the made-up texts are written by the texting app, and a phone or texting app in use is its default
    for role in ("android.app.role.SMS", "android.app.role.DIALER"):
        shell(f"cmd role add-role-holder {role} {PKG} 0 2>/dev/null")
    act = shell(f"cmd package resolve-activity --brief {PKG}").strip().splitlines()[-1].strip()
    # seeding is read only as the app starts, never by an open one
    shell(f"am force-stop {PKG}")
    adb("logcat", "-c")
    shell(f"am start -n {act} --es plenty_open seed:lived")
    seeded = wait_line(r"seed: lived \d+ contacts", 120)
    if seeded is None:
        problem("the app didn't seed its made-up people")
        return
    print(seeded[seeded.find("seed:"):], flush=True)
    m = re.search(r"seed: lived (\d+) contacts, (\d+) calls, (\d+) texts", seeded)
    if not m or int(m.group(1)) != PEOPLE:
        problem(f"the made-up people weren't all written ({seeded[seeded.find('seed:'):]})")
    # opened afresh, as a person opens it
    shell(f"am force-stop {PKG}")
    time.sleep(2)
    adb("logcat", "-c")
    shell(f"am start -n {act}")
    if wait_line(r"time: lists filled", 60) is None:
        problem("the lists were never filled")
    time.sleep(3)
    root = dump()
    here = tabs(root) if root is not None else []
    if not here:
        picture("Home")
    for name, (x, y) in here:
        shell(f"input tap {x} {y}")
        picture(name)
    # the pinned people scroll away with a long list (after the pictures: the extra people are never pictured)
    shell(f"am force-stop {PKG}")
    adb("logcat", "-c")
    shell(f"am start -n {act} --es plenty_open seed:60:60:0")
    if wait_line(r"seed: \d+ contacts", 120) is None:
        problem("the extra made-up people for the scroll check weren't written")
        return
    shell(f"am force-stop {PKG}")
    time.sleep(2)
    adb("logcat", "-c")
    shell(f"am start -n {act}")
    wait_line(r"time: lists filled", 60)
    time.sleep(3)
    root = dump()
    here = tabs(root) if root is not None else []
    if not here:
        pinned_scrolls("Home")
        fold_steady("Home")
    for name, (x, y) in here:
        shell(f"input tap {x} {y}")
        time.sleep(2)
        pinned_scrolls(name)
        fold_steady(name)
    # a full recycle bin: Select all and Delete for good, then Empty bin
    big_bin(act, "select")
    big_bin(act, "empty")
    # Blocked numbers says plainly that emergency numbers are never blocked (TALK-08)
    emergency_note(act)
    # Contacts' + offers Scan a business card or sign, which asks before its download (T18, 0.25.6)
    scan_menu(act)
    # a long conversation opens at its newest text (0.25.8)
    opens_at_newest(act)



def said(node):
    """A node's words as a person reads them: its text and its description, with Android's no-break spaces as
    spaces ("Delete for good" keeps its words together on screen)."""
    return [w.replace("\xa0", " ") for w in (node.get("text", ""), node.get("content-desc", ""))]


def tap_text(label, secs=10, last=False):
    """Taps the first (or, for a dialog over the page, the last) thing on screen whose words are `label`; whether it
    was there."""
    end = time.time() + secs
    while time.time() < end:
        root = dump()
        if root is not None:
            found = [b for b in (bounds(n) for n in root.iter("node") if label in said(n)) if b]
            if found:
                b = found[-1] if last else found[0]
                shell(f"input tap {(b[0] + b[2]) // 2} {(b[1] + b[3]) // 2}")
                return True
        time.sleep(1)
    return False


def responsive():
    """The app still answers (no "isn't responding" from Android since the log was cleared)."""
    return "ANR in " + PKG not in adb("logcat", "-d", "-s", "ActivityManager:E")


def on_screen():
    """The words on screen now, for a problem's line (what the check saw when it gave up), digits taken out: a
    problem's line is public too, and never shows a phone number."""
    root = dump()
    if root is None:
        return "(the screen couldn't be read)"
    seen = []
    for n in root.iter("node"):
        for w in said(n):
            w = re.sub(r"\d", "#", w.strip())[:60]
            if w and w not in seen:
                seen.append(w)
    return "; ".join(seen[:40])


def seen_text(part, secs=10):
    """Whether words with `part` in them show on screen within `secs`."""
    end = time.time() + secs
    while time.time() < end:
        root = dump()
        if root is not None and any(part in w for n in root.iter("node") for w in said(n)):
            return True
        time.sleep(1)
    return False


def scan_menu(act):
    """Contacts' + (T18, 0.25.6): its menu has New contact and Scan a business card or sign, and Scan asks first
    ("Scanning needs a 12 MB download, once") before anything is downloaded; Not now leaves it, the app answering.
    Phone and Messages have no Contacts tab: noted, not failed."""
    shell(f"am force-stop {PKG}")
    adb("logcat", "-c")
    shell(f"am start -n {act}")
    wait_line(r"time: lists filled", 60)
    # "lists filled" can come before the tabs are drawn (Phone and Messages on 031e78b: none on the first look, all
    # there a second later), so the bar is looked for until it shows
    here = []
    end = time.time() + 20
    while not here and time.time() < end:
        time.sleep(1)
        root = dump()
        here = tabs(root) if root is not None else []
    names = [n for n, _ in here]
    for name, (x, y) in here:
        if name == "Contacts":
            shell(f"input tap {x} {y}")
            time.sleep(2)
    if not tap_text("Add a contact"):
        if here and "Contacts" not in names:
            print("scan: no Contacts tab in this app", flush=True)
        else:
            problem(f"scan: Contacts' + (Add a contact) wasn't found; tabs {names}; on screen: {on_screen()}")
        return
    if not (seen_text("New contact") and seen_text("Scan a business card or sign")):
        problem(f"scan: Contacts' + menu didn't offer New contact and Scan a business card or sign; on screen: {on_screen()}")
        return
    tap_text("Scan a business card or sign", last=True)
    if not seen_text("Scanning needs a", 10):
        problem(f"scan: Scan a business card or sign didn't ask before downloading what it needs; on screen: {on_screen()}")
        return
    tap_text("Not now", last=True)
    time.sleep(2)
    if not responsive():
        problem("scan: the app stopped answering after Not now")
        return
    print("scan: Contacts' + offers Scan a business card or sign, and it asks before its download", flush=True)


def emergency_note(act):
    """Blocked numbers says emergency numbers can never be blocked, and that nothing is for a day after a call to
    one (TALK-08)."""
    shell(f"am start -n {act} --es plenty_open blocked")
    end = time.time() + 20
    while time.time() < end:
        root = dump()
        if root is not None and any("can never be blocked" in w for n in root.iter("node") for w in said(n)):
            print("emergency: Blocked numbers says emergency numbers are never blocked", flush=True)
            return
        time.sleep(2)
    problem("Blocked numbers didn't say emergency numbers are never blocked")


def big_bin(act, how):
    """3,000 made-up things in the bin, then Select all and Delete for good (`select`) or Empty bin (`empty`): all
    gone within two minutes, the app answering throughout (0.25.0: a full bin froze the app)."""
    shell(f"am force-stop {PKG}")
    adb("logcat", "-c")
    shell(f"am start -n {act} --es plenty_open seed:bin:3000")
    if wait_line(r"seed: bin 3000", 120) is None:
        problem(f"bin ({how}): the 3,000 made-up things weren't put in the bin")
        return
    time.sleep(2)
    shell(f"am start -n {act} --es plenty_open bin")
    time.sleep(3)
    if how == "select":
        # the bin page fills from the store a moment after it opens (slower on the emulator): wait for a row
        b = None
        end = time.time() + 30
        while not b and time.time() < end:
            root = dump()
            first = next((n for n in root.iter("node") if any("Made-up call" in w for w in said(n))), None) \
                if root is not None else None
            b = bounds(first) if first is not None else None
            if not b:
                time.sleep(2)
        if not b:
            problem("bin (select): no made-up thing on the bin page")
            return
        x, y = (b[0] + b[2]) // 2, (b[1] + b[3]) // 2
        shell(f"input swipe {x} {y} {x} {y} 900")
        time.sleep(1)
        if not tap_text("Select all"):
            problem("bin (select): no Select all once selecting")
            return
        if not tap_text("Delete for good"):
            problem("bin (select): no Delete for good for what's chosen")
            return
    elif not tap_text("Empty bin"):
        problem("bin (empty): no Empty bin on the bin page")
        return
    time.sleep(1)
    # the family confirmation, Delete for good as its red answer
    if not tap_text("Delete for good", last=True):
        problem(f"bin ({how}): no confirmation before deleting for good")
        return
    started = time.time()
    done = wait_line(r"bulk: bin \d+ of 3000 done", 120)
    if done is None:
        problem(f"bin ({how}): 3,000 things weren't deleted within two minutes")
    elif "bin 3000 of 3000" not in done:
        problem(f"bin ({how}): not everything went ({done[done.find('bulk:'):]})")
    else:
        report.append(f"- bin ({how}): 3,000 things deleted for good in {time.time() - started:.0f} s")
    if not responsive():
        problem(f"bin ({how}): Android said the app wasn't responding")
    if dump() is None:
        problem(f"bin ({how}): the screen couldn't be read afterwards")


try:
    main()
finally:
    with open(os.path.join(OUT, "report.md"), "w") as fh:
        fh.write(f"# Lived-in pictures: {PKG}\n\n")
        fh.write("Made-up people, calls and texts; public pictures show names, never phone numbers.\n\n")
        fh.write("\n".join(report) + "\n\n")
        fh.write("## Problems\n\n" + ("\n".join(f"- {p}" for p in problems) if problems else "None") + "\n")
    print(f"{len(report)} pictures, {len(problems)} problems", flush=True)
sys.exit(1 if problems else 0)

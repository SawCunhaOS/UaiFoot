#!/usr/bin/env python3
"""Writes Assets/UaiFoot/Resources/Data/events.json from docs/design/inbox-events.md and the events of
docs/design/tactics.md, market.md, cups.md, club.md and career.md.

The documents are the source: edit the texts there and run this again. Standard library only.
Anything in the document that does not parse stops the script, so no event is lost in silence.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "docs/design/inbox-events.md"
TACTICS = ROOT / "docs/design/tactics.md"
MARKET = ROOT / "docs/design/market.md"
CUPS = ROOT / "docs/design/cups.md"
CLUB = ROOT / "docs/design/club.md"
CAREER = ROOT / "docs/design/career.md"
TARGET = ROOT / "Assets/UaiFoot/Resources/Data/events.json"

OUTCOME = re.compile(r"(\d+): (.+?) \[([^\]]*)\](?: / |$)")
OPTION = re.compile(r"- ([A-Z])(\*?) (.+?) => (.+)")
EFFECT = re.compile(
    r"(Board|Crowd|Squad|Player|FitAll|Fit|Team|Drill|Cash|Works|Youth)([+-]\d+)|(Out):(\d+)|(Next):([a-z0-9-]+):(\d+)"
    r"|(Promise):(starter|place|rest|renew)")
# what InboxRules.cs knows how to check: an event with anything else would stop the game, so it stops here
TRIGGERS = {"Any", "Preseason", "AfterWin", "AfterLoss", "AfterBigLoss", "WinStreak", "LossStreak", "DerbyWeek",
            "TopFour", "BottomFour", "LowBoard", "LowCrowd", "HighCrowd", "Chain", "FocusPhysical", "FocusTactical",
            "FocusRest", "SameStyle", "StyleWon", "StyleLost", "WindowOpen", "WindowClosing", "BoughtRecently",
            "SoldRecently", "CashLow", "CashHigh", "FacingFormer", "CupDraw", "CupWeek", "GiantWeek", "CupWon", "CupLost",
            "CupFinal", "CupDerby", "AwayTrip", "StateWeek", "StateFinal", "AfterExtraTime", "Building", "BuildDone",
            "SponsorOn", "NoSponsor", "YouthTrial", "YouthUp", "MonthReview", "ContinentSoon", "ContinentWon", "ContinentLost",
            "PastTitle", "PastCup", "PastUp", "PastDown", "PastSack", "PastGiant", "PastDerby", "PastWin", "PastLoss",
            "PastSale", "PastKid", "PastPromise"}
# a line of Bia's notebook -> the MemoryKind it tells, as the engine writes it
NOTEBOOK = {"PastTitle": "title", "PastCup": "cuptitle", "PastUp": "promotion", "PastDown": "relegation",
            "PastSack": "sacking", "PastGiant": "giantkilled", "PastDerby": "derbywin", "PastWin": "bigwin",
            "PastLoss": "bigloss", "PastSale": "sold", "PastSigned": "signed", "PastKid": "youthdebut",
            "PastPromise": "promisebroken"}
SUBJECTS = {"None", "Any", "Starter", "Keeper", "Injured", "Tired", "Booked", "Benched", "Scorer", "LowMorale",
            "Veteran", "Youngster", "Leader", "Hothead", "Vain", "Homebody", "Partygoer", "Hardworker", "Quiet", "Newcomer", "OnLoan", "Expiring", "Academy"}


def fail(message):
    sys.exit(f"{SOURCE.name}: {message}")


def section(text, title):
    found = re.search(rf"^## {title}\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    return found.group(1) if found else fail(f"section '{title}' not found")


def table_rows(text):
    """The rows of the first table, without the header and the ruler."""
    rows = [[cell.strip() for cell in line.strip().strip("|").split("|")] for line in text.splitlines() if line.startswith("|")]
    return rows[2:]


def effect(text, event_id):
    found = EFFECT.fullmatch(text.strip()) or fail(f"{event_id}: unknown effect '{text}'")
    kind, amount, out, days, then, target, after, promise, which = found.groups()
    if kind:
        return {"kind": kind, "amount": int(amount)}
    if out:
        return {"kind": out, "amount": int(days)}
    if promise:
        return {"kind": promise, "amount": 1, "event": which}
    return {"kind": then, "amount": int(after), "event": target}


def option(line, event_id):
    found = OPTION.fullmatch(line) or fail(f"{event_id}: bad option line: {line}")
    _, star, label, rest = found.groups()
    outcomes, end = [], 0
    for part in OUTCOME.finditer(rest):
        if part.start() != end:
            break
        end = part.end()
        chance, reply, effects = part.groups()
        outcomes.append({"chance": int(chance), "reply": reply,
                         "effects": [effect(e, event_id) for e in effects.split(",")]})
    if end != len(rest) or sum(o["chance"] for o in outcomes) != 100:
        fail(f"{event_id}: bad outcomes: {rest}")
    result = {"label": label}
    if star:
        result["default"] = True
    result["outcomes"] = outcomes
    return result


def decisions(text, names):
    events = []
    for block in re.split(r"^### ", section(text, "Acontecimentos"), flags=re.M)[1:]:
        lines = [line for line in block.splitlines() if line.strip()]
        event_id, _, title = lines[0].partition(" · ")
        head = re.fullmatch(r"quando: (\w+) \| sujeito: (\w+) \| peso: (\d+)", lines[1]) or fail(f"{event_id}: bad header")
        if head.group(1) not in TRIGGERS:
            fail(f"{event_id}: unknown trigger '{head.group(1)}'")
        if head.group(2) not in SUBJECTS:
            fail(f"{event_id}: unknown subject '{head.group(2)}'")
        sender, _, body = lines[2].partition(": ")
        if sender not in names or not title or not body:
            fail(f"{event_id}: bad title, sender or text")
        options = [option(line, event_id) for line in lines[3:]]
        if sum(1 for o in options if o.get("default")) != 1:
            fail(f"{event_id}: needs exactly one option marked with *")
        effects = [f for o in options for r in o["outcomes"] for f in r["effects"]]
        if head.group(2) == "None" and any(f["kind"] == "Promise" for f in effects):
            fail(f"{event_id}: a promise needs a subject")
        events.append({"id": event_id, "sender": sender, "senderName": names[sender], "title": title, "body": body,
                       "when": head.group(1), "subject": head.group(2), "weight": int(head.group(3)), "options": options})
    return events


def notebook(text, names):
    """One notice per line, caderno-<memory kind>-<n>."""
    rows = table_rows(section(text, "Linhas do caderno"))
    if [row[0] for row in rows] != list(NOTEBOOK):
        fail("Linhas do caderno: one row per memory, in the order of the script")
    return [{"id": f"caderno-{NOTEBOOK[when]}-{n}", "sender": "BIA", "senderName": names["BIA"], "body": line,
             "notice": True} for when, lines in rows for n, line in enumerate(lines.split(" // "), 1)]


def main():
    text = SOURCE.read_text(encoding="utf-8")
    names = {row[0]: row[1].split(",")[0] for row in table_rows(section(text, "Quem escreve"))}
    events = decisions(text, names)
    events += decisions(TACTICS.read_text(encoding="utf-8"), names)
    events += decisions(MARKET.read_text(encoding="utf-8"), names)
    cups = CUPS.read_text(encoding="utf-8")
    events += decisions(cups, names)
    club = CLUB.read_text(encoding="utf-8")
    # without club.json these stay out of the draw
    events += [dict(e, club=True) for e in decisions(club, names)]
    career = CAREER.read_text(encoding="utf-8")
    # the ones that recall only come out through the memory, the continental ones by their own triggers
    events += decisions(career, names)
    notice_rows = [row for doc in (text, cups, club, career) for row in table_rows(section(doc, "Avisos"))]
    for event_id, _, sender, body in notice_rows:
        events.append({"id": event_id, "sender": sender, "senderName": names[sender], "body": body, "notice": True})
    events += notebook(career, names)

    ids = [e["id"] for e in events]
    if len(ids) != len(set(ids)):
        fail("repeated id")
    for e in events:
        for o in e.get("options", []):
            for r in o["outcomes"]:
                for f in r["effects"]:
                    if f["kind"] == "Next" and f["event"] not in ids:
                        fail(f"{e['id']}: Next to an unknown event: {f['event']}")

    # one event per line keeps the diff of a text change small
    lines = ",\n".join(json.dumps(e, ensure_ascii=False, separators=(",", ":")) for e in events)
    TARGET.write_text(f"[\n{lines}\n]\n", encoding="utf-8")
    notices = sum(1 for e in events if e.get("notice"))
    print(f"{TARGET.name}: {len(events) - notices} decisions, {notices} notices, {len(names)} senders")


if __name__ == "__main__":
    main()

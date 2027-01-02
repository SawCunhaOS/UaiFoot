#!/usr/bin/env python3
"""Writes Assets/UaiFoot/Resources/Data/newspaper.json from docs/design/newspaper.md and the fronts and the
words of the long career of docs/design/career.md.

The document is the source: edit the texts there and run this again. Standard library only.
It stops, and writes nothing, on any text that does not parse, is too long with the longest names, or uses a token,
a fact or an inbox event that does not exist. `--check` validates without writing.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "Assets/UaiFoot/Resources/Data"
SOURCE = ROOT / "docs/design/newspaper.md"
TARGET = DATA / "newspaper.json"
CAREER = ROOT / "docs/design/career.md"

HEADLINE, SUBTITLE, NOTE, PLAQUE = 46, 90, 110, 60
PRESIDENT, QUESTION, LABEL, SPEECH, REACTION, QUOTE = 170, 120, 24, 110, 120, 40
CAPTAIN, ZE, LETTER = 120, 120, 320
NAME, DESCRIPTION, EMPTY_SHELF, RECORD = 24, 80, 90, 30
MEETING, CAPTION, STORY, LEGEND, PAGE_TITLE = 90, 90, 120, 90, 30
MIN_STORIES, MIN_NOTES, ACHIEVEMENTS = 5, 40, 20
STYLES = ["humble", "ambitious", "funny"]
MOMENTS = {"AfterRound", "AfterTie", "SeasonEnd", "Sacked", "Arrival", "NewSeason", "Retirement"}
CUPS = "Copas e estadual"
CLUB_TOKENS = {"club", "coach"}
MATCH_TOKENS = CLUB_TOKENS | {"opp", "score", "pos", "round"}
MOMENT_TOKENS = {"AfterRound": MATCH_TOKENS, "SeasonEnd": CLUB_TOKENS | {"pos", "year"}, "Sacked": CLUB_TOKENS | {"pos", "year"},
                 "Arrival": CLUB_TOKENS | {"speech"}, "NewSeason": CLUB_TOKENS | {"year"}, "Retirement": CLUB_TOKENS,
                 "AfterTie": CLUB_TOKENS | {"opp", "score", "pos", "phase", "steps", "year"}}
EXTRA_TOKENS = {"late-winner": {"minute"}, "hat-trick": {"goals"}, "ex-player-coach": {"p", "opp"}}
PLAQUE_TOKENS = {"club", "coach", "p", "pos", "year", "division", "points"}
EFFECTS = ("Board", "Crowd", "Squad")

# the kinds of the engine (SeasonTypes.cs) and of CareerRecords.cs: every one has words
MEETINGS = ["Coach", "Sacked", "Sold", "Home", "Giant", "Beaten"]
PHOTOS = ["Win", "Worst", "Scorer", "Deal", "Newcomer", "BiaTitle", "BiaUp", "BiaGood", "BiaMissed", "BiaDown", "BiaSacked"]
PAGES = ["First", "Best", "BestRun", "Fall", "FallGame", "Star", "Last", "Numbers", "Close"]
REMARKABLE = ["Coach", "Kid", "TopScorer", "MostApps", "Sold", "Long", "Any"]
# the longest each word of Tales can be
TALE_WIDTHS = {"score": 7, "goals": 3, "value": 9, "apps": 4, "games": 4, "wins": 4, "seasons": 3, "titles": 3,
               "year": 4, "from": 4, "to": 4}

# clubs are masculine and feminine, and the coach has no gender
ARTICLE = re.compile(r"\b(o|a|os|as|do|da|dos|das|no|na|ao|à|pelo|pela|um|uma)\s+\{(club|opp|coach)\}", re.I)
GENDERED = re.compile(r"\{(club|coach)\}[^.]*\bcampe(ão|ã)\b|\b(bem-vind[oa]|o técnico|a técnica|o treinador|a treinadora)\b", re.I)

errors = []


def fail(message):
    errors.append(message)


def section(text, title, level=2):
    marks = "#" * level
    found = re.search(rf"^{marks} {re.escape(title)}\n(.*?)(?=^#{{1,{level}}} |\Z)", text, re.M | re.S)
    if not found:
        sys.exit(f"{SOURCE.name}: section '{title}' not found")
    return found.group(1)


def tables(text):
    """Every table as a list of rows, without the header and the ruler. An escaped pipe stays in the cell."""
    found, rows = [], []
    for line in text.splitlines() + [""]:
        if line.startswith("|"):
            cells = re.split(r"(?<!\\)\|", line.strip()[1:-1])
            rows.append([cell.strip().replace("\\|", "|") for cell in cells])
        elif rows:
            found.append(rows[2:])
            rows = []
    return found


def blocks(text, level=3):
    for block in re.split(rf"^{'#' * level} ", text, flags=re.M)[1:]:
        lines = [line for line in block.splitlines() if line.strip()]
        yield lines[0].strip(), lines[1:]


def check(where, text, limit, widths, tokens=frozenset()):
    """Length with the longest names, known tokens, and the two rules of gender."""
    if not text or text != text.strip() or "  " in text:
        fail(f"{where}: empty or badly spaced text: {text!r}")
    for token in re.findall(r"\{(\w+)\}", text):
        if token not in tokens:
            fail(f"{where}: token {{{token}}} not available here")
    longest = len(re.sub(r"\{(\w+)\}", lambda m: "x" * widths.get(m.group(1), 0), text))
    if longest > limit:
        fail(f"{where}: {longest} of {limit}: {text}")
    if re.search(r"[{}]", re.sub(r"\{\w+\}", "", text)):
        fail(f"{where}: loose brace: {text}")
    if ARTICLE.search(text) or GENDERED.search(text):
        fail(f"{where}: gender of club or coach: {text}")
    return text


def condition(where, text, facts):
    for name in re.findall(r"[A-Za-z]\w*", text):
        if text != "sempre" and name not in facts:
            fail(f"{where}: unknown fact {name}")
    return "Always" if text == "sempre" else text


def read_paper(text, widths):
    fields, reporters = tables(section(text, "O jornal"))
    paper = {"name": "", "motto": "", "prices": [], "ears": []}
    for field, value in fields:
        check(f"jornal {field}", value, 60, widths)
        if field in ("nome", "lema"):
            paper["name" if field == "nome" else "motto"] = value
        else:
            paper["prices" if field == "preço" else "ears"].append(value)
    paper["reporters"] = [{"code": code, "name": who, "voice": voice} for code, who, voice in reporters]
    return paper


def read_situations(text, career, widths, facts):
    cups = section(text, CUPS)
    covers = list(blocks(section(text, "Capas"))) + list(blocks(section(cups, "Capas das copas", 3), 4))
    # the order of the tables is the order of Front in the engine: the cups come after the rest
    table = tables(section(text, "Situações"))[0]
    # the table of the cups also names the Front, and has no player
    table += [[name, moment, when, "-"] for name, _, moment, when in tables(section(cups, "Situações das copas", 3))[0]]
    # the ones of the long career: the continental cup, the former player who coaches and the end
    long = section(career, "Situações do jornal")
    covers += list(blocks(long, 4))
    table += [[name, moment, when if moment == "AfterTie" else "sempre", "p" if name == "ex-player-coach" else "-"]
              for name, _, moment, when in tables(long)[0]]
    stories = {head.partition(" · ")[0]: (head.partition(" · ")[2], lines) for head, lines in covers}
    for name in set(stories) ^ {row[0] for row in table}:
        fail(f"{name}: needs a line in the table of situations and a section in Capas")
    situations, headlines = [], set()
    for name, moment, when, player in table:
        title, lines = stories.get(name, ("", []))
        if moment not in MOMENTS:
            fail(f"{name}: unknown moment {moment}")
            continue
        tokens = MOMENT_TOKENS[moment] | EXTRA_TOKENS.get(name, set()) | ({"p"} if player != "-" else set())
        found = []
        for line in lines:
            headline, _, subtitle = line.removeprefix("- ").partition(" | ")
            check(f"{name} headline", headline, HEADLINE, widths, tokens)
            check(f"{name} subtitle", subtitle, SUBTITLE, widths, tokens)
            if headline in headlines:
                fail(f"{name}: repeated headline: {headline}")
            headlines.add(headline)
            found.append({"headline": headline, "subtitle": subtitle})
        if len(found) < MIN_STORIES:
            fail(f"{name}: {len(found)} stories, at least {MIN_STORIES}")
        situations.append({"id": name, "title": title, "moment": moment, "when": condition(name, when, facts),
                           "player": None if player == "-" else player, "stories": found})
    return situations


def read_tales(career, widths):
    """The words of Tales: the album, the story, the remarkable ones and what is said before a match."""
    widths = {**widths, **TALE_WIDTHS}
    widths.update({"who": widths["p"], "them": widths["opp"]})

    def words(where, text, limit):
        return check(where, text, limit, widths, set(widths))

    def rows(title, kinds):
        found = {row[0].replace("Top scorer", "TopScorer").replace("Most apps", "MostApps"): row[1:]
                 for row in tables(section(career, title))[0]}
        if list(found) != kinds:
            fail(f"{title}: needs one line for each of {', '.join(kinds)}, in this order")
        return found

    meeting = {kind: words(f"meeting {kind}", line, MEETING)
               for kind, (line,) in rows("Falas do reencontro", MEETINGS).items()}
    recap = {kind: {"title": words(f"photo {kind}", title, PAGE_TITLE),
                    "texts": [words(f"photo {kind}", line, CAPTION) for line in lines.split(" // ")]}
             for kind, (title, lines) in rows("Legendas da retrospectiva", PHOTOS).items()}
    story = {kind: {"title": words(f"story {kind}", title, PAGE_TITLE), "texts": [words(f"story {kind}", line, STORY)]}
             for kind, (title, line) in rows("História da carreira", PAGES).items()}
    legend = {kind: words(f"legend {kind}", line, LEGEND)
              for kind, (line,) in rows("História do jogador marcante", REMARKABLE).items()}
    return {"meeting": meeting, "recap": {**recap, **story}, "legend": legend}


def read_notes(text, widths, events):
    notes, seen = [], set()
    for kind, lines in blocks(section(text, "Notas da cidade")):
        for line in lines:
            when, _, body = line.removeprefix("- ").partition(" | ")
            note = {"id": f"{kind}-{sum(1 for n in notes if n['kind'] == kind) + 1}", "kind": kind}
            if when != "sempre":
                found = re.fullmatch(r"evento ([a-z0-9-]+)(?::([A-Z])(\d)?)?", when)
                event = events.get(found.group(1)) if found else None
                if event is None:
                    fail(f"note: unknown condition: {when}")
                    continue
                note["event"] = found.group(1)
                if found.group(2):
                    option = ord(found.group(2)) - ord("A")
                    options = event.get("options", [])
                    if option >= len(options):
                        fail(f"note: {when}: no such option")
                        continue
                    note["option"] = option
                    if found.group(3):
                        note["outcome"] = int(found.group(3)) - 1
                        if not 0 <= note["outcome"] < len(options[option]["outcomes"]):
                            fail(f"note: {when}: no such outcome")
            if kind == "legenda":
                found = re.fullmatch(r"\((.+?)\) (.+)", body)
                if not found:
                    fail(f"note: caption without the drawing: {body}")
                    continue
                note["drawing"], body = found.groups()
            note["text"] = check(f"note {kind}", body, NOTE, widths)
            if body in seen:
                fail(f"repeated note: {body}")
            seen.add(body)
            notes.append(note)
    if len(notes) < MIN_NOTES:
        fail(f"{len(notes)} notes, at least {MIN_NOTES}")
    return notes


def speaker(name, line, code):
    found = line.partition(": ")
    if found[0] != code:
        fail(f"{name}: expected {code}: {line}")
    return found[2]


def same_ids(where, table, sections):
    if [row[0] for row in table] != list(sections):
        fail(f"{where}: the table and the sections differ in names or order")


def read_presentation(text, widths):
    body = section(text, "Apresentação")
    table, sections = tables(body)[0], dict(blocks(body))
    same_ids("Apresentação", table, sections)
    variants, quotes = [], set()
    for name, when, _ in table:
        lines = sections.get(name, [])
        if len(lines) != 5:
            fail(f"{name}: needs PRESI, KATIA and 3 speeches")
            continue
        options = []
        for line in lines[2:]:
            found = re.fullmatch(r"- (\w+) · (.+?) => (.+?) \| (.+?) \| (.+?) \| (.+)", line)
            if not found:
                fail(f"{name}: bad speech: {line}")
                continue
            style, label, speech, reaction, quote, effects = found.groups()
            amounts = {}
            for effect in effects.split(", "):
                one = re.fullmatch(r"(\w+)([+-]\d+)", effect)
                if not one or one.group(1) not in EFFECTS or not -3 <= int(one.group(2)) <= 4:
                    fail(f"{name}: bad effect {effect}")
                    continue
                amounts[one.group(1)] = int(one.group(2))
            if set(amounts) != set(EFFECTS) or quote in quotes:
                fail(f"{name}: {style}: needs the three effects and its own quote")
            quotes.add(quote)
            options.append({"style": style, "label": check(f"{name} label", label, LABEL, widths),
                            "speech": check(f"{name} speech", speech, SPEECH, widths),
                            "reaction": check(f"{name} reaction", reaction, REACTION, widths),
                            "quote": check(f"{name} quote", quote, QUOTE, widths),
                            "effects": [{"kind": kind, "amount": amounts.get(kind, 0)} for kind in EFFECTS if amounts.get(kind)]})
        if [o["style"] for o in options] != STYLES:
            fail(f"{name}: speeches must be {', '.join(STYLES)}")
        variants.append({"id": name, "when": condition(name, when, {"Goal", "Level"}),
                         "president": check(f"{name} president", speaker(name, lines[0], "PRESI"), PRESIDENT, widths),
                         "question": check(f"{name} question", speaker(name, lines[1], "KATIA"), QUESTION, widths),
                         "options": options})
    return variants


def read_sacking(text, widths):
    body = section(text, "Demissão")
    table, sections = tables(body)[0], dict(blocks(body))
    same_ids("Demissão", table, sections)
    variants = []
    for name, when in table:
        lines = sections.get(name, [])
        if len(lines) != 4:
            fail(f"{name}: needs PRESI, CAPTAIN, ZE and BIA")
            continue
        captain = speaker(name, lines[1], "CAPTAIN")
        if not captain.startswith("{p}: "):
            fail(f"{name}: the captain's line starts with his name")
        variants.append({"id": name, "when": "Always" if when == "sempre" else when.replace("`", ""),
                         "president": check(f"{name} president", speaker(name, lines[0], "PRESI"), PRESIDENT, widths),
                         "captain": check(f"{name} captain", captain.removeprefix("{p}: "), CAPTAIN, widths),
                         "ze": check(f"{name} ze", speaker(name, lines[2], "ZE"), ZE, widths),
                         "letter": check(f"{name} letter", speaker(name, lines[3], "BIA"), LETTER, widths)})
    if variants and variants[-1]["when"] != "Always":
        fail("Demissão: the last variant must always be valid")
    return variants


def read_gallery(text, widths):
    medals = [{"id": i, "name": check(f"medal {i}", name, NAME, widths), "description": check(f"medal {i}", line, DESCRIPTION, widths),
               "moment": moment, "when": when} for i, name, line, moment, when in tables(section(text, "Medalhas", 3))[0]]
    plaques = [{"id": i, "when": when, "text": check(f"plaque {i}", line, PLAQUE, widths, PLAQUE_TOKENS)}
               for i, when, line in tables(section(text, "Placas", 3))[0]]
    shelves = [{"id": i, "corner": corner, "text": check(f"shelf {i}", line, EMPTY_SHELF, widths)}
               for i, corner, line in tables(section(text, "Estantes vazias", 3))[0]]
    records = [{"id": i, "corner": corner, "label": check(f"record {i}", label, RECORD, widths), "source": source}
               for i, corner, label, source in tables(section(text, "Recordes", 3))[0]]
    for name, rows in (("medal", medals), ("plaque", plaques), ("record", records)):
        if len({row["id"] for row in rows}) != len(rows):
            fail(f"repeated {name} id")
    if len(medals) != ACHIEVEMENTS:
        fail(f"{len(medals)} medals, not {ACHIEVEMENTS}")
    return {"achievements": medals, "plaques": plaques, "emptyShelves": shelves, "records": records}


def main():
    text = SOURCE.read_text(encoding="utf-8")
    events = {e["id"]: e for e in json.loads((DATA / "events.json").read_text(encoding="utf-8"))}
    cups = section(text, CUPS)
    tokens = tables(section(text, "Como ler"))[0] + tables(section(cups, "Trocas novas", 3))[0]
    widths = {row[0].strip("{}"): int(row[2]) for row in tokens}
    fact_rows = tables(section(text, "Fatos"))[0] + tables(section(cups, "Fatos novos", 3))[0]
    facts = {name.strip() for row in fact_rows for name in row[0].split(",")} | {"National", "State", "Continental", "Out"}
    career = CAREER.read_text(encoding="utf-8")

    # a club or a player longer than the limits assume would break the page in silence
    friendly = json.loads((DATA / "friendly.json").read_text(encoding="utf-8"))
    season = json.loads((DATA / "season.json").read_text(encoding="utf-8"))
    playable = {club for division in season["divisions"] for club in division["clubs"]} | set(season["pool"])
    clubs = [c["name"] for c in friendly["clubs"] if c["id"] in playable]
    for token, names in (("club", clubs), ("opp", clubs), ("p", [p[1] for p in friendly["players"]])):
        longest = max(names, key=len)
        if len(longest) > widths[token]:
            fail(f"{{{token}}} counts {widths[token]} and there is {longest!r}")

    paper = {"version": 1, "paper": read_paper(text, widths), "situations": read_situations(text, career, widths, facts),
             "notes": read_notes(text, widths, events), "presentation": read_presentation(text, widths),
             "sacking": read_sacking(text, widths), "gallery": read_gallery(text, widths),
             "career": read_tales(career, widths)}
    if errors:
        sys.exit("\n".join(f"{SOURCE.name}: {e}" for e in errors))

    if "--check" not in sys.argv:
        TARGET.write_text(render(paper), encoding="utf-8")
    stories = sum(len(s["stories"]) for s in paper["situations"])
    tied = sum(1 for n in paper["notes"] if "event" in n)
    print(f"{TARGET.name}: {len(paper['situations'])} situations, {stories} covers, {len(paper['notes'])} notes ({tied} tied to the inbox), "
          f"{len(paper['presentation'])} presentations, {len(paper['sacking'])} farewells, {len(paper['gallery']['achievements'])} medals")


def render(paper):
    """One item per line keeps the diff of a text change small."""
    def compact(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    def value(item):
        if isinstance(item, list):
            return "[\n" + ",\n".join(compact(i) for i in item) + "\n]"
        return compact(item)

    parts = []
    for key, item in paper.items():
        if key in ("gallery", "career"):
            item = "{\n" + ",\n".join(f'"{k}":{value(v)}' for k, v in item.items()) + "\n}"
        else:
            item = value(item)
        parts.append(f'"{key}":{item}')
    return "{\n" + ",\n".join(parts) + "\n}\n"


if __name__ == "__main__":
    main()

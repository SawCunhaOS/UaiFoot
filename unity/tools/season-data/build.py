#!/usr/bin/env python3
"""Writes Assets/UaiFoot/Resources/Data/season.json from data/sample and friendly.json."""
import json
import re
import sys
from pathlib import Path

UNITY = Path(__file__).resolve().parents[2]
SAMPLE = UNITY.parent / "data" / "sample"
DATA = UNITY / "Assets" / "UaiFoot" / "Resources" / "Data"
SEASON_YEAR = 2027
DIVISION_SIZE = 20
SQUAD_SIZE = 23


def participants(competition):
    text = (SAMPLE / "competicoes" / f"{competition}.ron").read_text(encoding="utf-8")
    match = re.search(r"participantes:\s*\[(.*?)\]", text, re.S)
    if not match:
        sys.exit(f"{competition}: no participantes list")
    return re.findall(r'"([^"]+)"', match.group(1))


def main():
    friendly = json.loads((DATA / "friendly.json").read_text(encoding="utf-8"))
    clubs = {club["slug"]: club for club in friendly["clubs"]}
    names = {player[0]: player[1] for player in friendly["players"]}

    series_c = participants("serie-c-2027")
    levels = [participants("serie-a"), participants("serie-b"), series_c[:DIVISION_SIZE]]
    reserve = participants("serie-d-2027") + series_c[DIVISION_SIZE:]
    every = [slug for level in levels for slug in level] + reserve
    for slug in every:
        if slug not in clubs:
            sys.exit(f"unknown club slug: {slug}")

    ids = lambda slugs: sorted(clubs[slug]["id"] for slug in slugs)
    births = []
    rivals = set()
    for slug in every:
        club = clubs[slug]
        source = json.loads((SAMPLE / "clubes" / f"{slug}.json").read_text(encoding="utf-8"))
        lineup = club["lineup"]
        squad = sorted([starter[0] for starter in lineup["s"]] + lineup["b"])
        professionals = source["profissionais"]
        if len(squad) != SQUAD_SIZE or len(professionals) != SQUAD_SIZE:
            sys.exit(f"{slug}: {len(squad)} in the lineup, {len(professionals)} professionals")
        for player_id, professional in zip(squad, professionals):
            if names[player_id] != professional["nome"]:
                sys.exit(f"{slug}: player {player_id} is {names[player_id]!r}, not {professional['nome']!r}")
            births.append([player_id, int(professional["nascimento"][:4])])
        for rival in source.get("rivais", []):
            if rival in every:
                rivals.add(tuple(ids([slug, rival])))

    season = {
        "version": 1,
        "seasonYear": SEASON_YEAR,
        "divisions": [
            {"level": level, "name": f"Série {letter}", "clubs": ids(slugs)}
            for level, (letter, slugs) in enumerate(zip("ABC", levels), start=1)
        ],
        "pool": ids(reserve),
        "births": sorted(births),
        "rivals": [list(pair) for pair in sorted(rivals)],
    }
    out = DATA / "season.json"
    out.write_text(json.dumps(season, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"{out}: {len(every)} clubs, {len(births)} players, {len(rivals)} rivalries")


if __name__ == "__main__":
    main()

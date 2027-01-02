"""Shot list of both films: (name, module, function, start, end) in seconds."""
import importlib

OPENING = [
    ('dawn', 's1_town', 'dawn', 0.0, 4.0),
    ('radio', 's1_town', 'radio_shot', 4.0, 6.0),
    ('wall', 's1_town', 'wall', 6.0, 8.5),
    ('eyes', 's1_town', 'eyes', 8.5, 9.5),
    ('strike', 's1_town', 'strike', 9.5, 10.5),
    ('era1', 's2_journey', 'era1', 10.5, 12.0),
    ('era2', 's2_journey', 'era2', 12.0, 13.5),
    ('era3', 's2_journey', 'era3', 13.5, 15.0),
    ('era4', 's2_journey', 'era4', 15.0, 16.0),
    ('board', 's3_club', 'board', 16.0, 18.0),
    ('lockers', 's3_club', 'lockers', 18.0, 19.5),
    ('deal', 's3_club', 'deal', 19.5, 20.5),
    ('count', 's3_club', 'count', 20.5, 22.0),
    ('training', 's3_club', 'training', 22.0, 24.0),
    ('tunnel', 's4_matchday', 'tunnel', 24.0, 26.0),
    ('studs', 's4_matchday', 'studs', 26.0, 27.0),
    ('light', 's4_matchday', 'light', 27.0, 29.0),
    ('whistle', 's4_matchday', 'whistle', 29.0, 30.0),
    ('passing', 's5_play', 'passing', 30.0, 31.0),
    ('dribble', 's5_play', 'dribble', 31.0, 32.0),
    ('shot', 's5_play', 'shot', 32.0, 33.0),
    ('flight', 's5_play', 'flight', 33.0, 34.0),
    ('net', 's5_play', 'net', 34.0, 35.0),
    ('party', 's6_finale', 'party', 35.0, 37.0),
    ('fist', 's6_finale', 'fist', 37.0, 38.0),
    ('logo', 's6_finale', 'logo', 38.0, 42.0),
]

STING = [
    ('sting', 'v_sting', 'sting', 0.0, 4.5),
]

_MODULES = {name: (mod, fn) for name, mod, fn, _, _ in OPENING + STING}


def scene(name):
    mod, fn = _MODULES[name]
    return getattr(importlib.import_module(mod), fn)

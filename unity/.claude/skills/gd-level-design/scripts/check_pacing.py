#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Confere o ritmo de uma fase descrita em batidas.

Uso:
  uv run check_pacing.py level.json
  uv run check_pacing.py level.json --max-gap 20 --peak 0.7 --max-peaks 2

O JSON tem speed_mps, target_minutes (opcional) e beats, cada uma com
name, type, intensity (0 a 1), seconds e distance_to_next_m.
Os avisos são perguntas para o designer. Só usa a biblioteca padrão.
"""
import argparse
import json
import sys


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("json")
    p.add_argument("--max-gap", dest="vazio_max", type=float, default=20, help="segundos andando sem batida (padrão 20)")
    p.add_argument("--peak", dest="pico", type=float, default=0.7, help="intensidade que conta como pico (padrão 0.7)")
    p.add_argument("--max-peaks", dest="picos_seguidos", type=int, default=2, help="picos seguidos aceitos (padrão 2)")
    a = p.parse_args()
    try:
        with open(a.json, encoding="utf-8") as f:
            d = json.load(f)
        vel, bs = float(d["speed_mps"]), d["beats"]
        for b in bs:
            b["intensity"], b["seconds"] = float(b["intensity"]), float(b["seconds"])
            b["andar"] = float(b.get("distance_to_next_m", 0)) / vel
            b["name"], b["type"]
    except (KeyError, ValueError, ZeroDivisionError, json.JSONDecodeError) as e:
        sys.exit(f"Erro no JSON: {e!r}")
    if not bs:
        sys.exit("Erro: a fase não tem batidas.")
    if any(not 0 <= b["intensity"] <= 1 for b in bs):
        sys.exit("Erro: intensity precisa ficar entre 0 e 1.")

    t, seguidos, avisos = 0.0, 0, []
    print(f"{'início':>7}  {'batida':<18}{'type':<11}intensidade")
    for i, b in enumerate(bs):
        print(f"{int(t // 60):>4}:{int(t % 60):02d}  {b['name'][:17]:<18}{b['type'][:10]:<11}"
              f"{'#' * round(b['intensity'] * 20):<20} {b['intensity']:.1f}")
        seguidos = seguidos + 1 if b["intensity"] >= a.pico else 0
        if seguidos > a.picos_seguidos:
            avisos.append(f"'{b['name']}' é o {seguidos}º pico seguido, sem descanso")
        if b["type"] in ("climax", "clímax") and (i == 0 or bs[i - 1]["intensity"] >= b["intensity"] / 2):
            avisos.append(f"'{b['name']}' é o clímax e não vem depois de uma queda clara")
        if b["andar"] > a.vazio_max:
            avisos.append(f"{b['andar']:.0f} s andando depois de '{b['name']}' sem nada acontecer")
        t += b["seconds"] + b["andar"]
    print(f"\nDuração estimada: {t / 60:.1f} min")
    alvo = d.get("target_minutes")
    if alvo and abs(t / 60 - alvo) / alvo > 0.25:
        avisos.append(f"duração fora do alvo de {alvo} min em mais de 25%")
    print("\nAvisos:")
    print("\n".join(f"  - {x}" for x in avisos) or "  nenhum")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Compara o tempo por quadro de duas medições e acusa piora.

  uv run compare_frames.py before.csv after.csv --column ms --target 16.7 [--tolerance 5] [--fps]

Cada CSV tem uma linha por quadro. Use --fps se a coluna traz quadros por segundo.
Sai com código 1 se a mediana ou o p99 piorou mais que a tolerância.
"""
import argparse
import csv
import math
import sys


def ler(caminho, coluna, fps):
    try:
        with open(caminho, encoding="utf-8-sig", newline="") as f:
            amostra = f.read(4096)
            f.seek(0)
            sep = ";" if amostra.count(";") > amostra.count(",") else ","
            linhas = csv.DictReader(f, delimiter=sep)
            nomes = {(n or "").strip(): n for n in linhas.fieldnames or []}
            if coluna not in nomes:
                sys.exit(f"Erro: {caminho} não tem a coluna '{coluna}'. Colunas: {', '.join(nomes) or 'nenhuma'}")
            vals, fora = [], 0
            for r in linhas:
                t = (r[nomes[coluna]] or "").strip()
                try:
                    v = float(t.replace(",", ".") if sep == ";" else t)
                except ValueError:
                    v = math.nan
                if math.isfinite(v) and v > 0:
                    vals.append(1000 / v if fps else v)
                else:
                    fora += 1
    except OSError as e:
        sys.exit(f"Erro: não li {caminho}: {e.strerror}")
    if len(vals) < 100:
        sys.exit(f"Erro: {caminho} tem {len(vals)} quadros válidos. Meça pelo menos 100, de preferência 30 segundos.")
    if fora:
        print(f"Aviso: {caminho}: {fora} linha(s) sem número foram ignoradas")
    return sorted(vals)


def pct(v, p):
    return v[max(0, math.ceil(len(v) * p / 100) - 1)]


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("antes")
    p.add_argument("depois")
    p.add_argument("--column", dest="coluna", default="ms")
    p.add_argument("--target", dest="meta", type=float, help="orçamento por quadro, em ms")
    p.add_argument("--tolerance", dest="tolerancia", type=float, default=5, help="piora aceita, em %% (padrão 5)")
    p.add_argument("--fps", action="store_true")
    a = p.parse_args()
    x, y = ler(a.antes, a.coluna, a.fps), ler(a.depois, a.coluna, a.fps)
    print(f"Quadros: {len(x)} antes, {len(y)} depois\n{'':10}{'antes':>9}{'depois':>9}{'mudança':>10}")
    piora = []
    for nome, q in (("mediana", 50), ("p95", 95), ("p99", 99)):
        m, n = pct(x, q), pct(y, q)
        d = (n / m - 1) * 100
        print(f"{nome:10}{m:9.2f}{n:9.2f}{d:+9.1f}%")
        if q != 95 and d > a.tolerancia:
            piora.append(f"{nome} {d:+.1f}%")
    if a.meta:
        c = [100 * sum(v > a.meta for v in s) / len(s) for s in (x, y)]
        print(f"Acima de {a.meta} ms: {c[0]:.1f}% dos quadros antes, {c[1]:.1f}% depois")
        print("Meta no p99: " + ("cumprida" if pct(y, 99) <= a.meta else "não cumprida"))
    if piora:
        print("PIOROU: " + ", ".join(piora))
        sys.exit(1)
    print("Sem piora além da tolerância")


if __name__ == "__main__":
    main()

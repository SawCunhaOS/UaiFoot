#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Ajusta uma curva de custo e mostra opções fortes, fracas e dominadas.

Uso:
  uv run cost_curve.py items.csv --cost cost --weight dps=1 --weight range_m=4
  uv run cost_curve.py items.csv --cost cost --weight dps=1 --weight cooldown_s=-10

O CSV precisa de uma coluna de nome (padrão: name), uma de custo e as dos pesos.
--exclude NOME mostra a opção sem deixá-la entortar a curva das outras
(use para as situacionais, cujo valor não está nas colunas).
Peso negativo significa "quanto menor, melhor". Só usa a biblioteca padrão.
"""
import argparse
import csv
import sys


def numero(texto, coluna, linha):
    try:
        return float(texto.strip().replace(",", "."))
    except (ValueError, AttributeError):
        sys.exit(f"Erro: linha {linha}, coluna '{coluna}': '{texto}' não é número.")


def ajustar(xs, ys):
    """Reta por mínimos quadrados: y = a + b*x."""
    n = len(xs)
    mx, my = sum(xs) / n, sum(ys) / n
    sxx = sum((x - mx) ** 2 for x in xs)
    if sxx == 0:
        return my, 0.0
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx
    return my - b * mx, b


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("csv")
    p.add_argument("--name", dest="nome", default="name")
    p.add_argument("--cost", dest="custo", default="cost")
    p.add_argument("--weight", dest="peso", action="append", required=True, metavar="COLUMN=WEIGHT")
    p.add_argument("--limit", dest="limite", type=float, default=15.0, help="desvio em %% que vira alerta (padrão 15)")
    p.add_argument("--exclude", dest="fora", action="append", default=[], metavar="NOME", help="opção que não entra no ajuste")
    a = p.parse_args()

    pesos = {}
    for item in a.peso:
        col, _, val = item.partition("=")
        if not val:
            sys.exit(f"Erro: use --weight COLUMN=WEIGHT (recebi '{item}').")
        pesos[col] = numero(val, col, 0)

    with open(a.csv, encoding="utf-8-sig", newline="") as f:
        amostra = f.read()
    cabecalho = amostra.splitlines()[0] if amostra.strip() else sys.exit("Erro: CSV vazio.")
    sep = ";" if cabecalho.count(";") > cabecalho.count(",") else ","
    linhas = list(csv.DictReader(amostra.splitlines(), delimiter=sep))
    faltam = [c for c in [a.nome, a.custo, *pesos] if not linhas or c not in linhas[0]]
    if faltam:
        sys.exit(f"Erro: colunas ausentes: {', '.join(faltam)}. Existem: {cabecalho}")
    if len(linhas) < 3:
        sys.exit("Erro: preciso de pelo menos 3 opções para ajustar uma curva.")

    itens = []
    for i, r in enumerate(linhas, 2):
        attrs = {c: numero(r[c], c, i) for c in pesos}
        itens.append({"nome": r[a.nome], "custo": numero(r[a.custo], a.custo, i), "attrs": attrs,
                      "valor": sum(attrs[c] * w for c, w in pesos.items())})

    ausentes = set(a.fora) - {i["nome"] for i in itens}
    if ausentes:
        sys.exit(f"Erro: --exclude com nome que não está no CSV: {', '.join(ausentes)}.")
    base = [i for i in itens if i["nome"] not in a.fora]
    if len(base) < 3:
        sys.exit("Erro: sobraram menos de 3 opções para ajustar a curva.")
    inter, incl = ajustar([i["custo"] for i in base], [i["valor"] for i in base])
    print(f"Curva: valor = {inter:.2f} + {incl:.4f} x custo\n")
    if incl <= 0:
        print("ATENÇÃO: pagar mais não traz mais valor. Reveja pesos ou preços.\n")
    print(f"{'opção':<22}{'custo':>9}{'valor':>10}{'esperado':>10}{'desvio':>9}  leitura")
    for i in sorted(itens, key=lambda x: x["custo"]):
        esp = inter + incl * i["custo"]
        d = (i["valor"] - esp) / abs(esp) * 100 if esp else 0.0
        leitura = "forte?" if d > a.limite else "fraca?" if d < -a.limite else "na curva"
        if i["nome"] in a.fora:
            leitura = "fora do ajuste"
            if incl > 0:
                leitura += f"; na curva custaria {(i['valor'] - inter) / incl:.0f}"
        print(f"{i['nome'][:21]:<22}{i['custo']:>9.1f}{i['valor']:>10.1f}{esp:>10.1f}{d:>8.0f}%  {leitura}")

    def melhor_ou_igual(x, y):
        return x["custo"] <= y["custo"] and all(
            x["attrs"][c] >= y["attrs"][c] if w >= 0 else x["attrs"][c] <= y["attrs"][c]
            for c, w in pesos.items())

    dominadas = [(y["nome"], x["nome"]) for y in itens for x in itens
                 if x is not y and melhor_ou_igual(x, y) and not melhor_ou_igual(y, x)]
    print("\nDominadas (nunca compensam pelos atributos medidos):")
    for pior, melhor in dominadas:
        print(f"  {pior} perde para {melhor}")
    if not dominadas:
        print("  nenhuma")
    print("\nEfeitos fora das colunas (área, lentidão, combinação) não entram nesta conta.")


if __name__ == "__main__":
    main()

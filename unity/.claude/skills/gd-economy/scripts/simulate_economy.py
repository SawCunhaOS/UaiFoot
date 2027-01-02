#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Simula o saldo dos recursos de um jogo, passo a passo.

Uso:
  uv run simulate_economy.py economy.json --steps 20
  uv run simulate_economy.py economy.json --steps 20 --income 0.7 --income-in scrap

Cada fluxo do JSON aceita:
  name, resource, value (positivo = fonte, negativo = dreno)
  growth_per_step    0.10 = cresce 10% a cada passo (composto)
  variation          0.15 = sorteia entre -15% e +15%
  every              5 = só acontece nos passos 5, 10, 15...
  from_step          primeiro passo em que vale
  min_balance        só acontece se o saldo do próprio recurso for pelo menos isso
  requires           {"other_resource": 10} = só acontece se houver isso
Os fluxos rodam na ordem do arquivo. --income multiplica só as fontes
(0.7 = jogador ruim, 1.3 = ótimo). Se a IA também tem recursos, diga em
--income-in quais são do jogador, para não mudar os dois lados juntos.
Só usa a biblioteca padrão.
"""
import argparse
import json
import random
import sys


def rodar(dados, passos, ganho, do_jogador, rng):
    saldo = {r: float(c.get("start", 0)) for r, c in dados["resources"].items()}
    historico, negados, perdido = [], {}, {}
    for passo in range(1, passos + 1):
        for f in dados["flows"]:
            r, nome = f["resource"], f["name"]
            if passo < f.get("from_step", 1) or passo % f.get("every", 1):
                continue
            if saldo[r] < f.get("min_balance", float("-inf")):
                continue
            if any(saldo[o] < q for o, q in f.get("requires", {}).items()):
                continue
            v = f["value"] * (1 + f.get("growth_per_step", 0)) ** (passo - 1)
            var = f.get("variation", 0)
            v *= 1 + rng.uniform(-var, var) if var else 1
            if v > 0 and r in do_jogador:
                v *= ganho
            if saldo[r] + v < 0:
                negados.setdefault(nome, []).append(passo)
                continue
            novo = saldo[r] + v
            teto = dados["resources"][r].get("cap")
            if teto is not None and novo > teto:
                perdido[r] = perdido.get(r, 0) + novo - teto
                novo = teto
            saldo[r] = novo
        historico.append(dict(saldo))
    return historico, negados, perdido


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("json")
    p.add_argument("--steps", dest="passos", type=int, default=20)
    p.add_argument("--income", dest="ganho", type=float, default=1.0)
    p.add_argument("--income-in", dest="ganho_em", action="append", metavar="RESOURCE", help="recursos do jogador (padrão: todos)")
    p.add_argument("--runs", dest="rodadas", type=int, default=200)
    p.add_argument("--seed", dest="semente", type=int, default=1)
    a = p.parse_args()
    if a.passos < 1 or a.rodadas < 1:
        sys.exit("Erro: --steps e --runs precisam ser pelo menos 1.")
    try:
        with open(a.json, encoding="utf-8") as f:
            dados = json.load(f)
        for fl in dados["flows"]:
            for r in [fl["resource"], *fl.get("requires", {})]:
                if r not in dados["resources"]:
                    sys.exit(f"Erro: o fluxo '{fl['name']}' usa o recurso '{r}', que não existe.")
            fl["value"] + 0
    except (KeyError, json.JSONDecodeError, TypeError) as e:
        sys.exit(f"Erro no JSON: {e!r}")

    do_jogador = set(a.ganho_em or dados["resources"])
    if do_jogador - set(dados["resources"]):
        sys.exit(f"Erro: --income-in usa recurso que não existe: {', '.join(do_jogador - set(dados['resources']))}.")
    rng = random.Random(a.semente)
    execs = [rodar(dados, a.passos, a.ganho, do_jogador, rng) for _ in range(a.rodadas)]
    nomes = list(dados["resources"])
    print(f"{a.rodadas} rodadas, ganho x{a.ganho}. Cada célula: média (mínimo a máximo)\n")
    print("passo  " + "".join(f"{n:>28}" for n in nomes))
    for i in range(a.passos):
        linha = f"{i + 1:>5}  "
        for n in nomes:
            vs = [e[0][i][n] for e in execs]
            linha += f"{f'{sum(vs) / len(vs):.0f} ({min(vs):.0f} a {max(vs):.0f})':>28}"
        print(linha)

    print("\nGastos que não couberam no saldo (% das rodadas em que falhou ao menos uma vez):")
    falhas = {}
    for _, neg, _ in execs:
        for n in neg:
            falhas[n] = falhas.get(n, 0) + 1
    for n, q in falhas.items():
        print(f"  {n}: {q / a.rodadas:.0%}")
    if not falhas:
        print("  nenhum")
    for n in nomes:
        perda = sum(e[2].get(n, 0) for e in execs) / a.rodadas
        if perda:
            print(f"Desperdício por causa do teto em {n}: média de {perda:.0f}")


if __name__ == "__main__":
    main()

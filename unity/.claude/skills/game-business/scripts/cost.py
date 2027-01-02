#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Quanto o jogo custa e quantas cópias pagam a conta.

  uv run cost.py --hours 800 --rate 40 --expenses 6000 --price 30
  uv run cost.py --hours 800 --rate 40 --expenses 6000 --price 30 --withholding 9
  uv run cost.py --hours 800 --rate 40 --expenses 6000 --price 30 --share 42 --advance 20000 --recoup 60

É uma conta de planejamento, e não uma previsão de venda nem conselho de imposto. Troque cada porcentagem pela sua.
"""
import argparse
import math
import re
import sys

TETO = 100_000_000  # cópias; acima disto a conta não fecha


def numero(texto):
    """Aceita 99.90, 99,90, 6.000 (seis mil) e 1.234,56, e recusa nan, inf e negativo."""
    t = texto.strip()
    if "," in t:
        t = t.replace(".", "").replace(",", ".")
    elif re.fullmatch(r"[1-9]\d{0,2}(\.\d{3})+", t):
        t = t.replace(".", "")
    try:
        v = float(t)
    except ValueError:
        raise argparse.ArgumentTypeError(f"'{texto}' não é um número") from None
    if not math.isfinite(v) or v < 0:
        raise argparse.ArgumentTypeError(f"'{texto}' precisa ser um número de zero para cima")
    return v


def dinheiro(v, moeda):
    s = f"{abs(v):,.2f}" if abs(v) < 100 else f"{abs(v):,.0f}"
    return ("-" if v < 0 else "") + f"{moeda} " + s.replace(",", "x").replace(".", ",").replace("x", ".")


def passos(a):
    """O que sobra de uma cópia para dividir, passo a passo, antes da publicadora e do seu imposto."""
    lista, v = [("preço na página", a.price)], a.price
    for nome, taxa in (("desconto médio, com preço regional", a.discount), ("imposto de venda dos países", a.vat), ("devoluções", a.refunds), ("parte da loja", a.store), ("retenção nos Estados Unidos", a.withholding)):
        if taxa:
            v *= 1 - taxa / 100
            lista.append((f"menos {nome} ({taxa:g}%)", v))
    return lista, v


def ganho(n, a, liquido):
    """O que fica com você em n cópias, depois do imposto e das despesas. O adiantamento já está dentro."""
    vendas = n * liquido
    # Enquanto recupera o adiantamento, a publicadora fica com a parte 'recoup'. Depois, com a parte 'share'
    ate = a.advance / (a.recoup / 100) if a.advance else 0
    antes = min(vendas, ate)
    bruto = a.advance + antes * (1 - a.recoup / 100) + (vendas - antes) * (1 - a.share / 100)
    return bruto * (1 - a.tax / 100) - a.expenses


def copias(alvo, a, liquido):
    """Menor número de cópias em que o ganho chega ao alvo."""
    if ganho(TETO, a, liquido) < alvo:
        return None
    baixo, alto = 0, TETO
    while baixo < alto:
        meio = (baixo + alto) // 2
        baixo, alto = (baixo, meio) if ganho(meio, a, liquido) >= alvo - 1e-6 else (meio + 1, alto)
    return baixo


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--hours", type=numero, required=True, help="horas de trabalho até lançar, de todo mundo que não recebe")
    p.add_argument("--rate", type=numero, default=0, help="quanto vale a sua hora")
    p.add_argument("--expenses", type=numero, default=0, help="o que sai do bolso: taxas, arte, som, tradução, aparelhos")
    p.add_argument("--price", type=numero, required=True, help="preço na página")
    p.add_argument("--discount", type=numero, default=35, help="%% de queda do preço médio, por promoção e preço regional. 35 é palpite")
    p.add_argument("--vat", type=numero, default=8.5, help="%% de imposto de venda, que a loja desconta antes. 8,5 é a média de um estudo de 2020")
    p.add_argument("--refunds", type=numero, default=10, help="%% de devoluções")
    p.add_argument("--store", type=numero, default=30, help="%% da loja")
    p.add_argument("--withholding", type=numero, default=0, help="%% retido nos Estados Unidos: 30%% só da parte vendida lá. Se 30%% das vendas forem lá, 9")
    p.add_argument("--share", type=numero, default=0, help="%% da PUBLICADORA. Se o contrato diz que você fica com 58%%, use 42")
    p.add_argument("--advance", type=numero, default=0, help="adiantamento que a publicadora paga a você")
    p.add_argument("--recoup", type=numero, default=100, help="%% das vendas que fica com a publicadora até recuperar o adiantamento")
    p.add_argument("--tax", type=numero, default=15, help="%% do seu imposto. 15 é palpite: pergunte ao contador")
    p.add_argument("--sold", type=int, nargs="+", default=[100, 500, 2000, 10000], help="quantidades para comparar")
    p.add_argument("--currency", default="R$")
    a = p.parse_args()
    if a.price == 0 or min(a.sold) < 0:
        sys.exit("Erro: o preço precisa ser maior que zero, e as quantidades não podem ser negativas.")
    if ruim := [n for n in ("discount", "vat", "refunds", "store", "withholding", "share", "tax") if getattr(a, n) >= 100]:
        sys.exit(f"Erro: de 0 a 99 em {', '.join('--' + n for n in ruim)}.")
    if a.advance and not 0 < a.recoup <= 100:
        sys.exit("Erro: --recoup vai de 1 a 100.")
    m = a.currency
    lista, liquido = passos(a)
    print("De cada cópia:")
    for nome, v in lista:
        print(f"  {nome}: {dinheiro(v, m)}")
    if a.share:
        print(f"  menos parte da publicadora ({a.share:g}%): {dinheiro(liquido * (1 - a.share / 100), m)}")
    if a.tax:
        print(f"  menos o seu imposto ({a.tax:g}%): {dinheiro(liquido * (1 - a.share / 100) * (1 - a.tax / 100), m)}")
    horas = a.hours * a.rate
    print(f"\nCusto: {dinheiro(a.expenses, m)} do bolso" + (f", mais {dinheiro(horas, m)} de {a.hours:g} horas: {dinheiro(a.expenses + horas, m)}" if horas else f". As {a.hours:g} horas não têm valor: use --rate para ver a conta inteira"))
    if a.advance:
        fim = math.ceil(a.advance / (a.recoup / 100 * liquido) - 1e-9)
        print(f"Adiantamento: {dinheiro(a.advance, m)}, recuperado com {a.recoup:g}% das vendas em {fim} cópias." + (" Até lá você não recebe mais nada." if a.recoup == 100 else ""))
    dizer = lambda n: "mais cópias do que dá para esperar" if n is None else f"{n} cópias"
    print(f"Pagam o bolso: {dizer(copias(0, a, liquido))}." + (f" Pagam também as horas: {dizer(copias(horas, a, liquido))}." if horas else ""))
    print("\nSe vender:")
    for n in a.sold:
        g = ganho(n, a, liquido)
        print(f"  {n} cópias: {dinheiro(g, m)} depois das despesas" + (f", {dinheiro(g / a.hours, m)} por hora trabalhada" if a.hours else ""))
    print("\nPalpites que mais mudam o resultado: desconto médio, imposto e horas. Quantas cópias jogos parecidos vendem: gd-validate-idea.")


if __name__ == "__main__":
    main()

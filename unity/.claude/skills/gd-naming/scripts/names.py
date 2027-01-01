#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Confere nomes e descrições no que dá para conferir sem gente e sem internet.

  uv run names.py title "Nome um" "Nome dois"                       tamanho, símbolos, difícil de achar ou de escrever
  uv run names.py cast --root .                                     personagens de story.md que se confundem
  uv run names.py text ARQUIVO --kind steam-short [--section "X"]   tamanho, links, datas e frases gastas

Não diz se o nome está livre: isso se procura nas lojas e nas marcas. Só usa a biblioteca padrão.
"""
import argparse
import difflib
import itertools
import pathlib
import re
import sys
import unicodedata

DE_IA = {"elias", "elara", "mara", "kael", "lyra", "thorne", "elena", "marcus", "aria", "orion"}
GASTAS = ["embark on", "dive into", "like never before", "in a world where", "unique experience", "immersive", "epic journey", "unforgettable",
          "embarque em", "mergulhe em", "como nunca antes", "em um mundo onde", "experiência única", "imersiv", "jornada épica", "inesquecível", "prepare-se para", "desvende os mistérios"]
# (unidade, mínimo, máximo)
TAMANHOS = {"one-line": ("palavras", 6, 25), "steam-short": ("letras", 100, 300), "steam-long": ("palavras", 80, 250), "select": ("palavras", 3, 15), "press": ("palavras", 30, 60)}


def simples(t):
    return "".join(c for c in unicodedata.normalize("NFD", t.lower()) if not unicodedata.combining(c))


def som(t):
    """Aproximado: o que soa igual em português fica igual."""
    t = re.sub(r"[^a-z]", "", simples(t.lower().replace("ç", "ss")))  # sem a cedilha, soaria como k
    for a, b in (("ph", "f"), ("th", "t"), ("lh", "li"), ("ch", "x"), ("sh", "x"), ("qu", "k"), ("ck", "k"), ("ss", "s"), ("sc", "s"), ("y", "i"), ("w", "v"), ("z", "s"), ("h", "")):
        t = t.replace(a, b)
    t = re.sub(r"c(?=[ei])", "s", t).replace("c", "k")
    return re.sub(r"(.)\1+", r"\1", re.sub(r"g(?=[ei])", "j", t))


def titulo(nomes):
    for n in nomes:
        p, avisos = re.findall(r"[\w'’]+", n), []
        if len(p) > 4:
            avisos.append(f"{len(p)} palavras: difícil de lembrar e corta na loja")
        if len(n) > 30:
            avisos.append(f"{len(n)} letras: some na capa pequena")
        if len(p) == 1 and len(n) <= 6:
            avisos.append("uma palavra curta: se for comum, ninguém acha na busca")
        if re.search(r"[^\w\s'’:\-!?.&]", n):
            avisos.append("símbolo que não se digita na busca")
        if re.search(r"\d", n) or re.search(r"[A-Za-z]\d|\d[A-Za-z]", n):
            avisos.append("número: a pessoa não sabe se escreve em algarismo")
        if ":" in n:
            avisos.append("dois pontos: funciona sem o que vem depois?")
        if simples(n) != n.lower():
            avisos.append("tem acento: confira a busca e o endereço sem ele")
        if re.search(r"(.)\1\1|[bcdfghjklmnpqrstvwxz]{4,}", simples(n)):
            avisos.append("sequência difícil de falar")
        if m := [x for x in p if simples(x) in DE_IA]:
            avisos.append(f"nome batido em texto de IA: {', '.join(m)}")
        print(f"{n}\n" + ("\n".join(f"  - {x}" for x in avisos) or "  sem aviso") + "\n")
    for a, b in itertools.combinations(nomes, 2):
        if som(a) == som(b):
            print(f"Soam igual: {a} e {b}")
    print("Falta procurar nas lojas, na web e nas marcas, e testar com pessoas.")


def elenco(raiz):
    d = pathlib.Path(raiz) / "docs/design"
    f = next((x for x in (d / "story/story.md", d / "story.md") if x.exists()), None)
    if not f:
        sys.exit("Erro: não achei docs/design/story/story.md.")
    nomes, dentro = [], False
    for x in "\n\n".join(p.read_text(encoding="utf-8-sig") for p in [f, *sorted(d.glob("story/episodes/*/episode.md"))]).splitlines():
        c = x.strip().strip("|").split("|")[0].strip() if x.lstrip().startswith("|") else None
        if c is None:
            dentro = False
        elif c.lower() == "character":
            dentro = True
        elif dentro and not re.fullmatch(r"[:\- ]*", c):
            nomes.append(c)
    if not nomes:
        sys.exit("Erro: story.md não tem a tabela de personagens.")
    # Título não distingue ninguém: Rei Baltasar e Rei Belmiro começam os dois por B
    proprio = {n: next((p for p in n.split() if simples(p) not in {"rei", "rainha", "dona", "dom", "seu", "conde", "condessa", "duque", "princesa", "principe", "king", "queen", "lady", "lord", "sir", "dr", "doutor", "doutora", "capitao", "capitan", "captain"}), n) for n in nomes}
    avisos = []
    for a, b in itertools.combinations(nomes, 2):
        x, y = simples(proprio[a]), simples(proprio[b])
        if x[0] == y[0]:
            avisos.append(f"{a} e {b} começam pela mesma letra")
        if som(x) == som(y) or difflib.SequenceMatcher(None, x, y).ratio() >= 0.72:
            avisos.append(f"{a} e {b} se parecem demais")
        elif len(x) > 3 and x[-3:] == y[-3:]:
            avisos.append(f"{a} e {b} terminam igual")
    avisos += [f"{n}: nome batido em texto de IA" for n in nomes if any(simples(p) in DE_IA for p in n.split())]
    print("\n".join(f"- {x}" for x in avisos) or f"{len(nomes)} nomes, nenhum se confunde.")


def descricao(a):
    try:
        t = pathlib.Path(a.arquivo).read_text(encoding="utf-8-sig")
    except OSError:
        sys.exit(f"Erro: não achei {a.arquivo}.")
    if a.secao:
        m = re.search(rf"^(#+) {re.escape(a.secao)}\s*$\n(.*?)(?=^#|\Z)", t, re.M | re.S)
        if not m:
            sys.exit(f"Erro: não há seção '{a.secao}'.")
        t = m[2]
    t = t.strip()
    unidade, menor, maior = TAMANHOS[a.kind]
    n = len(t) if unidade == "letras" else len(t.split())
    erros, avisos = [], []
    if n > maior:
        erros.append(f"{n} {unidade}, e o máximo aqui é {maior}")
    elif n < menor:
        avisos.append(f"{n} {unidade}: curto demais para dizer o que se faz")
    if a.kind.startswith("steam") and re.search(r"https?://|www\.", t):
        erros.append("tem link")
    if a.kind == "steam-short" and re.search(r"[*_#\[\]]|\n", t):
        erros.append("a curta é texto puro, em um parágrafo")
    if re.search(r"\b20\d\d\b|em breve|coming soon|now available|já disponível|\d+ ?% ", t, re.I):
        avisos.append("fala de data ou promoção, que envelhece")
    if g := [x for x in GASTAS if x in t.lower()]:
        avisos.append(f"frase gasta: {', '.join(g)}")
    if t.count("!") > 1:
        avisos.append("exclamação demais")
    for x in erros:
        print(f"Erro: {x}")
    for x in avisos:
        print(f"Aviso: {x}")
    if erros:
        sys.exit(1)
    print(f"Cabe: {n} {unidade}.")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    t, c, d = (s.add_parser(x) for x in ("title", "cast", "text"))
    t.add_argument("nomes", nargs="+")
    c.add_argument("--root", dest="raiz", default=".")
    d.add_argument("arquivo")
    d.add_argument("--kind", choices=list(TAMANHOS), required=True)
    d.add_argument("--section", dest="secao")
    a = p.parse_args()
    titulo(a.nomes) if a.acao == "title" else elenco(a.raiz) if a.acao == "cast" else descricao(a)


if __name__ == "__main__":
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    main()

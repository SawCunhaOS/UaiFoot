#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Confere os fatos da história: quem sabe o quê, estado das coisas, tempo e quem já saiu de cena.

  uv run facts.py create --root .     cria docs/design/story/facts.csv, já com o tempo e o que cada um aprende, tirados das fichas e dos roteiros de cena
  uv run facts.py check --root .      aponta contradição entre as cenas, em qualquer ordem que o jogador possa seguir
  uv run facts.py list --root .       o que está anotado, por coisa e por pessoa, para achar nomes repetidos

A ordem das cenas vem de story.md e dos episódios, como no story.py. Um erro da planilha e um furo da história parecem iguais: volte ao trecho.
Só usa a biblioteca padrão.
"""
import argparse
import csv
import pathlib
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "gd-story/scripts"))
import story  # noqa: E402

COLUNAS = ["scene", "kind", "who", "what", "value", "why", "note"]
TIPOS = {"is", "needs", "learns", "knows", "time", "rule"}
FORA = {"dead", "gone", "jailed", "morto", "morta", "foi embora", "preso", "presa"}
AQUI_ESTA = {"here", "alive", "back", "aqui", "vivo", "viva", "voltou", "presente"}
ANTES = "0"  # o que aconteceu antes da história


def chave(t):
    return re.sub(r"\s+", " ", t or "").strip().casefold()


def ler(arquivo):
    try:
        with arquivo.open(encoding="utf-8-sig", newline="") as f:
            r = csv.DictReader(f)
            if falta := [c for c in COLUNAS if c not in (r.fieldnames or [])]:
                sys.exit(f"Erro: faltam colunas em {arquivo.name}: {', '.join(falta)}. O cabeçalho é {','.join(COLUNAS)}")
            return [{c: (x.get(c) or "").strip() for c in COLUNAS} | {"n": i} for i, x in enumerate(r, 2) if any((x.get(c) or "").strip() for c in COLUNAS)]
    except (OSError, UnicodeDecodeError, csv.Error) as e:
        sys.exit(f"Erro: não li {arquivo} ({type(e).__name__}). Crie com: facts.py create")


def roteiros(h):
    """{cena: {when, who, sabe}} dos arquivos scenes/ID.md. Eles dizem quem está na cena com mais detalhe que a tabela."""
    fora = {}
    for c in h["cenas"]:
        f = h["de"][c["scene"]] / "scenes" / f"{c['scene']}.md"
        if f.is_file():
            t = f.read_text(encoding="utf-8-sig", errors="replace")
            campo = lambda k: m[1].strip() if (m := re.search(rf"(?m)^- {k}:[ \t]*(.*)$", t)) else ""
            fora[c["scene"]] = {"when": campo("when"), "who": story.lista(campo("who")), "sabe": story.tabela(t, "fact")}
    return fora


def do_roteiro(h):
    """As linhas que já estão escritas nos roteiros, para não copiar à mão."""
    r = roteiros(h)
    for b in [*sorted(h["pasta"].glob("bible.md")), *sorted(h["pasta"].glob("episodes/*/episode.md"))]:
        for f in story.tabela(b.read_text(encoding="utf-8-sig", errors="replace"), "fact"):
            yield from ([ANTES, "learns", q, f["fact"], "", "", f.get("truth", "")] for q in story.lista(f.get("known by")))
    for c in h["cenas"]:
        s, x = c["scene"], r.get(c["scene"])
        if not x:
            continue
        if m := re.match(r"-?\d+(?:[.,]\d+)?", x["when"]):
            yield [s, "time", "", "day", m[0], "", x["when"]]
        for kind, coluna in (("learns", "learned by"), ("knows", "used by")):
            for f in x["sabe"]:
                yield from ([s, kind, q, f["fact"], "", "", "do roteiro"] for q in story.lista(f.get(coluna)))


class Ordem:
    """Antes e depois entre cenas, com ordem livre e escolhas. '0' vem antes de tudo."""

    def __init__(self, h):
        self.h = h

    def sempre(self, a, b):
        return a != b and (a == ANTES or b != ANTES and story.sempre_antes(self.h, a, b))

    def pode(self, a, b):
        return a != b and (a == ANTES or b != ANTES and story.pode_antes(self.h, a, b))

    def ultimos(self, donos, cena):
        """Dos fatos que mudam a mesma coisa, os que podem estar valendo quando a cena começa."""
        vem = [d for d in donos if self.pode(d["scene"], cena)]
        return [d for d in vem if not any(self.sempre(d["scene"], o["scene"]) and self.sempre(o["scene"], cena) for o in vem)]


def conferir(h, fatos):
    ordem, erros, avisos = Ordem(h), [], []
    cenas = [c["scene"] for c in h["cenas"]]
    bons = []
    for f in fatos:
        onde = f"linha {f['n']}"
        if f["kind"] not in TIPOS:
            erros.append(f"{onde}: kind '{f['kind']}' não vale. Use {', '.join(sorted(TIPOS))}")
        elif f["scene"] != ANTES and f["scene"] not in cenas:
            erros.append(f"{onde}: não existe a cena {f['scene'] or '(vazia)'}. Antes da história é 0")
        elif f["kind"] != "time" and not (f["who"] and f["what"]) or f["kind"] in ("is", "needs", "time") and not f["value"]:
            erros.append(f"{onde}: falta who, what ou value")
        else:
            bons.append(f)
    de = lambda k: [f for f in bons if f["kind"] == k]
    donos = {}
    for f in de("is"):
        donos.setdefault((chave(f["who"]), chave(f["what"])), []).append(f)

    # quem sabe sem ter aprendido
    for f in de("knows"):
        fontes = [x for x in de("learns") if chave(x["who"]) == chave(f["who"]) and chave(x["what"]) == chave(f["what"])]
        s, frase = f["scene"], f"{f['scene']}: {f['who']} já sabe '{f['what']}'"
        if any(x["scene"] == s and x["n"] < f["n"] or ordem.sempre(x["scene"], s) for x in fontes):
            continue
        if any(x["scene"] == s for x in fontes):
            avisos.append(f"{frase} numa linha antes daquela em que aprende. Na cena é essa a ordem?")
            continue
        antes = [x["scene"] for x in fontes if ordem.pode(x["scene"], s)]
        if antes and story.menos_visto(h, antes, s):
            continue  # em todo caminho passa por uma das cenas que contam
        if antes:
            erros.append(f"{frase}, mas há um caminho em que não passou por {' nem '.join(antes)}")
        elif fontes:
            erros.append(f"{frase}, e só aprende depois, em {', '.join(x['scene'] for x in fontes)}")
        else:
            erros.append(f"{frase}, e nenhuma cena mostra como soube")

    # estado que não bate, ou que muda sem motivo
    for f in de("needs"):
        quais = donos.get((chave(f["who"]), chave(f["what"])), [])
        nela = [x for x in quais if x["scene"] == f["scene"] and x["n"] < f["n"]]  # dentro da cena, vale a ordem das linhas
        vale = nela[-1:] or ordem.ultimos(quais, f["scene"])
        frase = f"{f['scene']}: precisa de {f['who']}, {f['what']} = {f['value']}"
        ruins = [x for x in vale if chave(x["value"]) != chave(f["value"])]
        if not vale:
            avisos.append(f"{frase}, e nenhuma cena antes diz isso")
        elif ruins:
            so = "" if len(ruins) == len(vale) else ", em algum caminho"
            erros.append(f"{frase}, mas está {' ou '.join(dict.fromkeys(x['value'] + ' desde ' + ('antes da história' if x['scene'] == ANTES else x['scene']) for x in ruins))}{so}")
    for (_, _), fs in donos.items():
        for i, f in enumerate(fs):
            if f["why"]:
                continue
            if any(x["scene"] == f["scene"] and chave(x["value"]) != chave(f["value"]) for x in fs[:i]):
                erros.append(f"{f['scene']}: {f['who']}, {f['what']} tem dois valores na mesma cena. Se mudou nela, diga por quê em why")
            elif velhos := [x["value"] for x in ordem.ultimos(fs, f["scene"]) if chave(x["value"]) != chave(f["value"])]:
                avisos.append(f"{f['scene']}: {f['who']}, {f['what']} passa de {' ou '.join(dict.fromkeys(velhos))} para {f['value']}, sem motivo em why. É mudança ou engano?")

    # quem aparece depois de sair
    for f in de("is"):
        if chave(f["what"]) == "status" and chave(f["value"]) not in FORA | AQUI_ESTA:
            avisos.append(f"linha {f['n']}: status '{f['value']}' não diz se {f['who']} pode aparecer. Fora: {', '.join(sorted(FORA))}. De volta: {', '.join(sorted(AQUI_ESTA))}")
    r = roteiros(h)
    for c in h["cenas"]:
        na_tabela, no_roteiro = story.lista(c.get("who")), r.get(c["scene"], {}).get("who", [])
        if no_roteiro and (dif := [q for q in {**dict.fromkeys(na_tabela), **dict.fromkeys(no_roteiro)} if (chave(q) in map(chave, na_tabela)) != (chave(q) in map(chave, no_roteiro))]):
            avisos.append(f"{c['scene']}: a tabela de cenas e o roteiro não têm as mesmas pessoas: {', '.join(dif)}")
        for q in dict.fromkeys(na_tabela + no_roteiro):
            vale = ordem.ultimos(donos.get((chave(q), "status"), []), c["scene"])
            volta = any(x["scene"] == c["scene"] and chave(x["value"]) not in FORA for x in donos.get((chave(q), "status"), []))
            if (saiu := [x for x in vale if chave(x["value"]) in FORA]) and not volta:
                so = "" if len(saiu) == len(vale) else " em algum caminho"
                erros.append(f"{c['scene']}: {q} aparece{so}, mas está {saiu[0]['value']} desde {'antes da história' if saiu[0]['scene'] == ANTES else saiu[0]['scene']}")

    # o tempo só anda para a frente
    tempos = []
    for f in de("time"):
        try:
            tempos.append((f, float(f["value"].replace(",", "."))))
        except ValueError:
            erros.append(f"linha {f['n']}: o tempo é um número, em dias ou horas, e não '{f['value']}'")
    normais = [(f, t) for f, t in tempos if "flashback" not in chave(f["why"])]
    if len({chave(f["what"]) for f, _ in normais}) > 1:
        erros.append("time em unidades diferentes: " + ", ".join(sorted({f["what"] or "(vazia)" for f, _ in normais})) + ". Use uma só")
    else:
        for b, tb in normais:
            antes = [(a, ta) for a, ta in normais if ta > tb and ordem.sempre(a["scene"], b["scene"])]
            if antes:
                a, ta = max(antes, key=lambda x: x[1])
                erros.append(f"{b['scene']}: acontece em {tb:g}, e {a['scene']}, que vem antes, em {ta:g}. Se é lembrança, escreva flashback em why")
    if vazias := [s for s in cenas if not any(f["scene"] == s for f in bons)]:
        avisos.append(f"cena sem nenhum fato anotado: {', '.join(vazias)}")
    return erros, avisos


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("acao", choices=["create", "check", "list"])
    p.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    d = story.pasta(a.raiz)
    arquivo = d / "facts.csv"
    if a.acao == "create":
        if arquivo.exists():
            sys.exit(f"Erro: {arquivo} já existe.")
        if not d.is_dir():
            sys.exit(f"Erro: não achei {d}. A história vem antes: gd-story.")
        linhas = list(do_roteiro(story.juntar(a.raiz)))
        with arquivo.open("w", encoding="utf-8", newline="") as f:
            csv.writer(f, lineterminator="\n").writerows([COLUNAS, *linhas])
        print(f"Criado {arquivo}, com {len(linhas)} linha(s) tiradas das fichas e dos roteiros. Faltam os fatos que só o texto diz: references/facts.md")
        return
    fatos = ler(arquivo)
    if a.acao == "list":
        grupos = {}
        for f in fatos:
            grupos.setdefault((f["who"] or "-", f["what"]), []).append(f)
        for (q, o), fs in sorted(grupos.items(), key=lambda x: (chave(x[0][0]), chave(x[0][1]))):
            print(f"{q} | {o}: " + "; ".join(f"{f['scene']} {f['kind']} {f['value']}".strip() for f in fs))
        return
    h = story.juntar(a.raiz)
    if not h["cenas"]:
        sys.exit("Erro: não achei a tabela de cenas em story.md.")
    story.montar(h)
    if soltas := story.conferir(h)[0]:
        print(f"Aviso: o story.py aponta {len(soltas)} erro(s) nas tabelas. A ordem das cenas pode estar errada: resolva antes")
    erros, avisos = conferir(h, fatos)
    for x in erros:
        print(f"Furo: {x}")
    for x in avisos:
        print(f"Aviso: {x}")
    if erros:
        sys.exit(1)
    print(f"Nenhuma contradição em {len(fatos)} fato(s) de {len({f['scene'] for f in fatos} - {ANTES})} cena(s). Só vale para o que foi anotado.")


if __name__ == "__main__":
    main()

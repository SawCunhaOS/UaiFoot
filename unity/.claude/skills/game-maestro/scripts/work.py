#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Registra quem fez e quem conferiu o que não passa por plano: falas, cenas, arte e protótipos.

  uv run work.py add "Falas de duas cenas" --files docs/design/story/lines.csv --by "game-writer x2" --checked game-story-editor --root .
  uv run work.py add "Cor do botão" --files docs/design/art.md --by main --why "só um valor" --root .
  uv run work.py check --root .        o que ainda não tem registro de quem conferiu

Quem fez não confere. Sem outra pessoa ou agente, --why diz o motivo. A pessoa que joga ou lê também confere: --checked user.
Fica em docs/versions/VERSAO/work.csv. Pacote de plano não precisa: ele já tem 'used:'.
"""
import argparse
import csv
import datetime
import pathlib
import re
import sys

sys.dont_write_bytecode = True
import config  # noqa: E402
import project  # noqa: E402

COLUNAS = ["date", "work", "files", "by", "checked", "why"]
IMAGENS = {".png", ".jpg", ".jpeg", ".webp", ".gif", ".svg"}
POUCO = 1500  # em bytes: falas menores do que isto a própria conversa confere


def ler(raiz):
    """As linhas de todas as versões: o que foi conferido na anterior continua conferido."""
    linhas = []
    for f in sorted((raiz / "docs/versions").glob("*/work.csv")):
        with f.open(encoding="utf-8-sig", newline="") as x:
            linhas += list(csv.DictReader(x))
    return linhas


def vigiados(raiz):
    """O que costuma sair errado quando quem faz é quem confere."""
    h = raiz / "docs/design/story"
    for f in sorted(h.glob("**/lines.csv")):
        if f.stat().st_size > POUCO:
            yield f.relative_to(raiz).as_posix()
    for d in sorted(h.glob("**/scenes")):
        if any(d.glob("*.md")):
            yield d.relative_to(raiz).as_posix()
    arte = raiz / "docs/design/art"
    # uma pasta por assunto: estilos, elenco, peças
    for d in sorted({f.relative_to(arte).parts[0] for f in arte.rglob("*") if f.suffix.lower() in IMAGENS and f.parent != arte}):
        yield f"docs/design/art/{d}"
    for p in project.prototipos(raiz):
        yield p["nome"]


def faltam(raiz):
    feitos = [x.strip().strip("/") for r in ler(raiz) if (r.get("checked") or r.get("why") or "").strip() for x in (r.get("files") or "").split(";")]
    return [v for v in vigiados(raiz) if not any(v == f or v.startswith(f + "/") or f.startswith(v + "/") for f in feitos if f)]


def nomes(t):
    return {re.sub(r"\s*x\d+$", "", x.strip().split(":")[-1].lower()) for x in re.split(r"[,;+]", t or "") if x.strip()}


def pelo_id(raiz, t):
    """Troca o nome dado ao agente pelo id: 'Lia x2' vira 'game-writer x2'. O registro sobrevive a uma troca de nome."""
    ids = {v.casefold(): k.removeprefix("agents.") for k, v in config.ler(raiz)[0].items() if k.startswith("agents.") and v}
    return re.sub(r"[^,;+]+", lambda m: re.sub(r"^(\s*)(.+?)(\s*(?:x\d+)?\s*)$", lambda n: n[1] + ids.get(n[2].casefold(), n[2]) + n[3], m[0]), t)


def anotar(raiz, a):
    a.por, a.conferiu = pelo_id(raiz, a.por), pelo_id(raiz, a.conferiu)
    if iguais := nomes(a.por) & nomes(a.conferiu):
        if iguais - {"user"}:
            sys.exit(f"Erro: {', '.join(sorted(iguais))} fez e conferiu. Outra pessoa ou outro agente confere, ou diga o motivo só em --why.")
    if not a.conferiu and not a.motivo:
        sys.exit("Erro: diga quem conferiu (--checked) ou por que ninguém conferiu (--why).")
    arquivos = []
    for f in a.arquivos:
        p = pathlib.Path(f)
        p = p if p.is_absolute() else raiz / p
        if not p.exists():
            sys.exit(f"Erro: não achei {f}.")
        arquivos.append(p.resolve().relative_to(raiz.resolve()).as_posix())
    alvo = project.versao(raiz) / "work.csv"
    novo = not alvo.exists()
    alvo.parent.mkdir(parents=True, exist_ok=True)
    with alvo.open("a", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, COLUNAS, lineterminator="\n")
        if novo:
            w.writeheader()
        w.writerow({"date": datetime.date.today().isoformat(), "work": a.trabalho, "files": ";".join(arquivos), "by": a.por, "checked": a.conferiu, "why": a.motivo})
    print(f"Anotado em {alvo.relative_to(raiz).as_posix()}.")


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    ad, ch = s.add_parser("add"), s.add_parser("check")
    ad.add_argument("trabalho")
    ad.add_argument("--files", dest="arquivos", nargs="+", required=True)
    ad.add_argument("--by", dest="por", required=True, help="agente e quantos, como 'game-writer x3', ou o nome dele na configuração; main é a conversa principal")
    ad.add_argument("--checked", dest="conferiu", default="")
    ad.add_argument("--why", dest="motivo", default="")
    for x in (ad, ch):
        x.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    raiz = pathlib.Path(a.raiz)
    if a.acao == "add":
        return anotar(raiz, a)
    if f := faltam(raiz):
        sys.exit("Sem registro de quem conferiu: " + ", ".join(f))
    print("Tudo tem registro de quem conferiu.")


if __name__ == "__main__":
    main()

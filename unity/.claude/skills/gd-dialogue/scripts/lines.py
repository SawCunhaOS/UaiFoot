#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Confere, conta e exporta as falas de docs/design/story/lines.csv.

  uv run lines.py check --root .                      id repetido, sumido ou trocado, texto longo, sem contexto, personagem desconhecido
  uv run lines.py stats --root .                      falas e palavras por personagem e por cena
  uv run lines.py export unity --lang "Portuguese (Brazil)(pt-BR)" --output lines-unity.csv --root .
  uv run lines.py export unreal --output lines-unreal.csv --root .

O check compara com o último commit para achar o que precisa de nova tradução ou gravação. Só usa a biblioteca padrão.
"""
import argparse
import collections
import csv
import io
import pathlib
import re
import subprocess
import sys

FALAS, HISTORIA = "docs/design/story/lines.csv", "docs/design/story/story.md"
ANTES = {FALAS: "docs/design/lines.csv", HISTORIA: "docs/design/story.md"}  # projeto de antes da 1.5.0
COLUNAS = ["id", "scene", "speaker", "text", "context", "max", "status"]
SITUACOES = ["draft", "approved", "recorded"]
LINHA, LINHAS = 40, 2  # da legenda, pela diretriz 104 do Xbox
ID = re.compile(r"[A-Z0-9]+(_[A-Z0-9]+)+")


def onde(raiz, qual):
    return ANTES[qual] if not (raiz / qual).exists() and (raiz / ANTES[qual]).exists() else qual


def tabelas(raiz):
    """A tabela da história e a de cada episódio, a partir da raiz."""
    soltas = [onde(raiz, FALAS)] if (raiz / onde(raiz, FALAS)).exists() else []
    return soltas + sorted(p.relative_to(raiz).as_posix() for p in (raiz / "docs/design/story/episodes").glob("*/lines.csv"))


def abrir(texto, de):
    r = csv.DictReader(io.StringIO(texto.lstrip("\ufeff"), newline=""))
    if falta := [c for c in COLUNAS if c not in (r.fieldnames or [])]:
        sys.exit(f"Erro: {de} está sem a(s) coluna(s) {', '.join(falta)}. Separe com vírgula.")
    linhas = []
    for x in r:
        if None in x or None in x.values():
            sys.exit(f"Erro: {de}, linha {r.line_num}: número errado de colunas. Texto com vírgula vai entre aspas.")
        linhas.append({c: x[c].strip() for c in COLUNAS})
    return linhas


def ler(raiz):
    if not (nomes := tabelas(raiz)):
        sys.exit(f"Erro: não achei {FALAS}, nem em episodes/.")
    falas = []
    for n in nomes:
        try:
            falas += abrir((raiz / n).read_text(encoding="utf-8-sig"), n)
        except UnicodeDecodeError:
            sys.exit(f"Erro: {n} não está em UTF-8. Salve como 'CSV UTF-8'.")
    return falas


def do_commit(raiz):
    """As falas do último commit, por id. Vazio se não há git ou o arquivo é novo."""
    falas = {}
    try:
        for n in {*tabelas(raiz), FALAS, ANTES[FALAS]}:
            r = subprocess.run(["git", "show", f"HEAD:./{n}"], cwd=raiz, capture_output=True)
            if r.returncode == 0:
                falas |= {x["id"]: x for x in abrir(r.stdout.decode("utf-8"), "o último commit")}
    except (OSError, UnicodeDecodeError):
        pass
    return falas


def da_historia(raiz):
    """Personagens e cenas de story.md e dos episódios, se houver."""
    try:
        t = (raiz / onde(raiz, HISTORIA)).read_text(encoding="utf-8-sig")
        t += "".join("\n\n" + f.read_text(encoding="utf-8-sig") for f in sorted((raiz / "docs/design/story/episodes").glob("*/episode.md")))
    except OSError:
        return set(), set()
    achados = {"character": set(), "scene": set()}
    atual = None
    for x in t.splitlines():
        if not x.lstrip().startswith("|"):
            atual = None
            continue
        c = x.strip().strip("|").split("|")[0].strip()
        if c.lower() in achados:
            atual = c.lower()
        elif atual and not re.fullmatch(r"[:\- ]*", c):
            achados[atual].add(c)
    return achados["character"], achados["scene"]


def conferir(raiz, falas):
    erros, avisos = [], []
    personagens, cenas = da_historia(raiz)
    for n, q in collections.Counter(x["id"] for x in falas).items():
        if q > 1:
            erros.append(f"{n or '(sem id)'} aparece {q} vezes")
    for x in falas:
        n = x["id"]
        if not ID.fullmatch(n):
            erros.append(f"'{n}' não é um id como S3_KING_010: maiúsculas, números e _")
        if not x["text"]:
            erros.append(f"{n}: sem texto")
        if x["max"] and not x["max"].isdigit():
            erros.append(f"{n}: max é um número")
            continue
        limite = int(x["max"] or LINHA * LINHAS)
        if len(x["text"]) > limite:
            erros.append(f"{n}: {len(x['text'])} letras, e cabem {limite}. Corte ou divida em dois balões")
        if x["text"].count("{") != x["text"].count("}"):
            erros.append(f"{n}: chave sem par na variável")
        if x["status"] not in SITUACOES:
            erros.append(f"{n}: status é {', '.join(SITUACOES)}")
        if not x["context"]:
            avisos.append(f"{n}: sem contexto. O tradutor e o ator só veem isso")
        if personagens and x["speaker"] not in personagens:
            erros.append(f"{n}: {x['speaker'] or '(ninguém)'} não está nos personagens de story.md")
        if cenas and x["scene"] not in cenas | {"BARK"}:
            erros.append(f"{n}: a cena {x['scene'] or '(vazia)'} não está em story.md")
    antes, agora = do_commit(raiz), {x["id"]: x for x in falas}
    novos = {x["text"]: n for n, x in agora.items() if n not in antes}
    for n, x in antes.items():
        if n not in agora:
            if x["text"] in novos:
                erros.append(f"{n} virou {novos[x['text']]} com o mesmo texto. O id não muda: tradução e áudio se perdem")
            else:
                avisos.append(f"{n} saiu da tabela. Não use esse id de novo")
        elif agora[n]["text"] != x["text"]:
            avisos.append(f"{n} mudou de texto: revisar a tradução" + (" e gravar de novo" if x["status"] == "recorded" else ""))
    return erros, avisos


def check(raiz, a):
    falas = ler(raiz)
    erros, avisos = conferir(raiz, falas)
    for t, xs in (("Erro", erros), ("Aviso", avisos)):
        for x in xs[:20]:
            print(f"{t}: {x}")
        if len(xs) > 20:
            print(f"{t}: e mais {len(xs) - 20}")
    if erros:
        sys.exit(1)
    print(f"Tabela certa: {len(falas)} fala(s).")


def stats(raiz, a):
    falas = ler(raiz)
    print(f"{len(falas)} fala(s), {sum(len(x['text'].split()) for x in falas)} palavra(s)")
    for titulo, campo in (("Por personagem", "speaker"), ("Por cena", "scene"), ("Por situação", "status")):
        print(f"\n{titulo}:")
        for n, q in collections.Counter(x[campo] for x in falas).most_common():
            print(f"  {n:<20} {q:>5} fala(s) {sum(len(x['text'].split()) for x in falas if x[campo] == n):>6} palavra(s)")


def export(raiz, a):
    falas = ler(raiz)
    erros, _ = conferir(raiz, falas)
    if erros:
        sys.exit(f"Erro: há {len(erros)} erro(s) na tabela. Rode 'check' e conserte antes de exportar.")
    if a.engine == "unity" and not re.fullmatch(r".+\([A-Za-z]{2,3}(-[A-Za-z0-9]+)*\)", a.lang or ""):
        sys.exit("Erro: diga o idioma como a Unity escreve, em --lang \"Portuguese (Brazil)(pt-BR)\".")
    saida = pathlib.Path(a.saida)
    saida = saida if saida.is_absolute() else raiz / saida
    if saida.resolve() in [(raiz / n).resolve() for n in tabelas(raiz)]:
        sys.exit("Erro: a saída não pode ser a própria tabela.")
    saida.parent.mkdir(parents=True, exist_ok=True)
    nota = lambda x: f"{x['speaker']}: {x['context']}"
    with open(saida, "w", encoding="utf-8" if a.engine == "unity" else "utf-8-sig", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        if a.engine == "unity":
            w.writerow(["Key", "Shared Comments", a.lang])
            w.writerows([x["id"], nota(x), x["text"]] for x in falas)
        else:
            w.writerow(["Key", "SourceString", "Comment"])
            w.writerows([x["id"], x["text"], nota(x)] for x in falas)
    print(f"{len(falas)} fala(s) em {saida}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    c, t, e = (s.add_parser(x) for x in ("check", "stats", "export"))
    e.add_argument("engine", choices=["unity", "unreal"])
    e.add_argument("--lang", help="só na Unity: nome da coluna do idioma")
    e.add_argument("--output", dest="saida", required=True)
    for x in (c, t, e):
        x.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    {"check": check, "stats": stats, "export": export}[a.acao](pathlib.Path(a.raiz), a)


if __name__ == "__main__":
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    main()

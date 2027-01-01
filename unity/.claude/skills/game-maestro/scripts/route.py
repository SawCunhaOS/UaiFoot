#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Acha a skill certa sem gastar contexto: lê os cabeçalhos no disco e imprime poucas linhas.

  uv run route.py search "salvar progresso" --engine unity [--n 3]
  uv run route.py names --engine unity                todos os nomes, por assunto, para escolher lendo
  uv run route.py list
  uv run route.py partners unity|unreal [--names]     quais são, de quem e para quê

Procura nas pastas de skills do projeto e da pessoa. Quem instala é o instalador do conjunto.
"""
import argparse
import csv
import json
import math
import pathlib
import re
import sys
import unicodedata

CASA = pathlib.Path.home()
PASTA = pathlib.Path(__file__).resolve().parents[1]
# De qual agente é esta cópia: OpenCode e Antigravity usam .agents, o Claude Code usa .claude
MEU, OUTRO = (".agents", ".claude") if PASTA.parts[-3:-1] == (".agents", "skills") else (".claude", ".agents")


REPOS = json.loads((PASTA / "references" / "repositories.json").read_text(encoding="utf-8"))
AVISOS = {n: t for r in REPOS.values() for n, t in r.get("avisos", {}).items()}
# Nomes de antes da versão 1.2.0. Fichas antigas ainda citam, e o instalador tira as pastas
ANTIGOS = json.loads((PASTA / "references" / "old-names.json").read_text(encoding="utf-8"))
# Skills de nicho (VR, por exemplo) só aparecem na busca quando o assunto cita o nicho
NICHO = {n: set(r["so_com"]) for r in REPOS.values() if r.get("so_com") for n in r["skills"]}
CONDUTORAS = {"router", "game-loop", "using-unity", "unreal-skill", "create-toolset", "ue-project-context"}
VAZIAS = set("a o e de da do das dos em no na para por com um uma que the and for use when not or in to of on is meu minha quero fazer criar cria faz jogo game esse essa este esta isso isto eu ele ela eles elas voce me mim se as os ao aos la aqui ja so mais muito muita tudo nada algo alguma algum coisa coisas sem tem ter tenho ser era foi vai vou esta estou estao fica ficou ficar ate como quando onde quem qual quais porque pra pro pelo pela pelos pelas nao sim bem mal preciso precisa posso pode dar deu coloca colocar poe por ponha bota deixa deixar my want make create game how it with an from".split())
OUTRAS = ("godot", "roblox", "phaser", "pixijs", "threejs", "bevy", "defold", "love2d", "pygame", "ebitengine")


def palavras(texto):
    texto = re.sub(r"\bc\+\+", "cpp", re.sub(r"\bc#", "csharp", texto, flags=re.I), flags=re.I)
    t = unicodedata.normalize("NFKD", texto).encode("ascii", "ignore").decode().lower()
    return [p for p in re.findall(r"[a-z0-9]+", t) if p not in VAZIAS and len(p) > 1]


def parecidas(a, b):
    a, b = (x[:-1] if len(x) > 3 and x.endswith("s") else x for x in (a, b))
    return a == b or (min(len(a), len(b)) >= 5 and a[:5] == b[:5] and abs(len(a) - len(b)) < 5)


INTEIRA = "# full-description:"


def resumir(desc, teto=80):
    """O começo da descrição, sem cortar palavra. Serve para a lista de skills, que entra em toda conversa."""
    primeira = re.split(r"(?<=[a-z0-9)])\.\s", desc.replace('"', "'"))[0].rstrip(".")
    if len(primeira) <= teto:
        return primeira
    corte = primeira[:teto + 1].rsplit(" ", 1)[0]
    if corte.rfind(", ") > teto * 0.6:
        corte = corte[: corte.rfind(", ")]
    return re.sub(r"(?:[\s,;:(-]+(?:a|an|the|and|or|of|in|on|with|for|to|from|by|its|using|when|that|as|at|into))*[\s,;:(-]*$", "", corte)


def cabecalho(caminho, na_lista=False):
    """(nome, descrição). Com na_lista, a descrição que o agente vê, que pode ter sido encurtada."""
    try:
        with open(caminho, encoding="utf-8", errors="ignore") as f:
            texto = f.read(6000)
    except OSError:
        return None
    m = re.match(r"---\r?\n(.*?)\r?\n---", texto, re.S)
    if not m:
        return None
    bloco = m.group(1)
    inteira = re.search(rf"^{INTEIRA} (.+)$", bloco, re.M)
    nome = re.search(r"^name:\s*(.+)$", bloco, re.M)
    desc = re.search(r"^description:\s*[>|]?-?\s*(.*?)(?=^\S+:|^#|\Z)", bloco, re.M | re.S)
    if not nome or not desc:
        return None
    if na_lista:
        inteira = None
    return nome.group(1).strip("\"' "), inteira[1] if inteira else " ".join(desc.group(1).split()).strip("\"'")


def coletar(raiz):
    """Devolve {nome: item}. A primeira achada vence repetida."""
    achadas = {}

    def por(caminho, modo, prefixo=""):
        c = cabecalho(caminho)
        if not c or c[0] in CONDUTORAS or c[0] in achadas:
            return
        achadas[c[0]] = {"nome": c[0], "desc": c[1], "arquivo": caminho, "modo": modo, "chamada": prefixo + c[0]}

    def guias(arquivos):
        """A skill oficial da Unity é um índice: aponte direto para o guia de dentro."""
        for f in sorted(arquivos):
            if f.stem == f.parent.name:
                por(f, "read")

    # O Claude Code só chama o que está em .claude; OpenCode e Antigravity, o que está em .agents. O resto se lê.
    bases = [(b / d / "skills", modo) for d, modo in ((MEU, "call"), (OUTRO, "read")) for b in (raiz, CASA)]
    for base, modo in bases:
        for f in sorted(base.glob("*/SKILL.md")):
            por(f, modo)
        guias(base.glob("using-unity/references/*/*.md"))
    for f in sorted((CASA / ".claude" / "plugins" / "cache").glob("*/*/*/skills/*/SKILL.md")):
        por(f, *(("call", f.parts[-5] + ":") if MEU == ".claude" else ("read",)))
    guias((CASA / ".claude" / "plugins" / "cache").glob("*/*/*/skills/using-unity/references/*/*.md"))
    propria = pathlib.Path(__file__).resolve().parents[2]
    for f in sorted([*propria.glob("*/SKILL.md"), *propria.glob("*/GUIDE.md")]):
        por(f, "read")
    return achadas


def serve(nome, engine):
    if nome.startswith(OUTRAS):
        return False
    if engine == "unity":
        return not nome.startswith(("ue-", "cpp-")) and "unreal" not in nome and not nome.endswith("-cpp")
    if engine == "unreal":
        return "unity" not in nome and "csharp" not in nome
    return True


def buscar(a):
    itens = {n: i for n, i in coletar(pathlib.Path(a.raiz)).items() if serve(n, a.engine)}
    a.assunto = ANTIGOS.get(a.assunto.strip(), a.assunto)
    termos = palavras(a.assunto)
    if not termos:
        sys.exit("Erro: diga o assunto em 2 a 4 palavras.")
    if not itens:
        print("Nenhuma skill achada. Rode o instalador do conjunto na pasta do jogo.")
        return
    itens = {n: i for n, i in itens.items() if n not in NICHO or NICHO[n] & set(termos) or n == a.assunto.strip()}
    notas = {}
    with open(PASTA / "references" / "routes.csv", encoding="utf-8") as f:
        linhas = [(r, palavras(r["termos"])) for r in csv.DictReader(f) if r["engine"] in ("todas", a.engine or r["engine"])]
    # Palavra que leva a poucas skills diz mais do que 'fase' ou 'personagem', que levam a muitas
    peso = {t: math.log(1 + len(linhas) / max(1, len({r["skill"] for r, ps in linhas if any(parecidas(t, p) for p in ps)}))) for t in termos}
    rotas = {}
    for r, ps in linhas:
        rotas.setdefault(r["skill"], []).append((sum(peso[t] * (1 if t in ps else 0.8) for t in set(termos) if any(parecidas(t, p) for p in ps)), r["engine"] == a.engine))
    for s, achados in rotas.items():
        n, propria = max(achados)
        if n:
            notas[s] = 1.6 * n + 0.5 * propria
    faltam = sorted((s for s in notas if s not in itens), key=lambda s: -notas[s])
    em_pt = {novo: velho for velho, novo in ANTIGOS.items()}  # para achar também com a palavra em português
    textos = {n: set(palavras(n + " " + em_pt.get(n, "") + " " + i["desc"].split("Not for")[0].split("Não use")[0])) for n, i in itens.items()}
    for t in termos:
        com = [n for n, ps in textos.items() if any(parecidas(t, p) for p in ps)]
        for n in com:
            notas[n] = notas.get(n, 0) + math.log(1 + len(itens) / len(com)) * (1.6 if t in palavras(n + " " + em_pt.get(n, "")) else 1) * 0.6
    if "-" in a.assunto and a.assunto.strip() in itens:
        notas = {a.assunto.strip(): 1}
        faltam = []
    ordem = sorted((n for n in notas if n in itens), key=lambda n: (-notas[n], n))
    corte = notas[ordem[0]] * 0.45 if ordem else 0
    for n in [x for x in ordem if notas[x] >= corte][: a.n]:
        i = itens[n]
        tam = i["arquivo"].stat().st_size // 3500 + 1
        alvo = i["chamada"] if i["modo"] == "call" else i["arquivo"]
        print(f"{i['modo']}  {n}  (~{tam} mil tokens)\n  {i['desc'][:150]}\n  {alvo}")
        if n in AVISOS:
            print(f"  Atenção: {AVISOS[n]}")
    # Menos da metade das palavras explica a primeira: é palpite, e a IA precisa saber
    if not ordem or sum(any(parecidas(t, p) for p in {*textos[ordem[0]], *(p for r, ps in linhas if r["skill"] == ordem[0] for p in ps)}) for t in termos) * 2 <= len(termos) and ordem[0] != a.assunto.strip():
        print(("Nada encontrado." if not ordem else "Pouca certeza.") + " Busque pelo assunto em 2 a 4 palavras, e não pela frase da pessoa, ou escolha pelo nome: route.py names" + (f" --engine {a.engine}" if a.engine else ""))
    if faltam and (not ordem or notas[faltam[0]] > notas[ordem[0]]):
        print(f"A indicada seria '{faltam[0]}', que não está instalada. O instalador do conjunto a traz.")


def nomes(a):
    """Só os nomes. Eles dizem o assunto, e a IA escolhe melhor lendo do que a busca acerta com uma frase solta."""
    grupos = {}
    for n, i in coletar(pathlib.Path(a.raiz)).items():
        if serve(n, a.engine) and i["modo"] == "call":
            grupos.setdefault(n.split("-")[0], []).append(n)
    outros = sorted(n for ns in grupos.values() if len(ns) < 3 for n in ns)
    for g, ns in sorted(grupos.items()):
        if len(ns) >= 3:
            print(f"{g}-: " + ", ".join(n[len(g) + 1:] or n for n in sorted(ns)))
    print("sem grupo: " + ", ".join(outros))


def do_grupo(grupos):
    return [(n, r) for n, r in REPOS.items() if {*grupos, "comum"} & set(r["grupos"])]


def parceiras(a):
    alvos = [(n, r, [s for s in r["skills"] if any(serve(s, g) for g in a.grupos)]) for n, r in do_grupo(a.grupos)]
    print(f"{len(alvos)} pacotes, {sum(len(s) for *_, s in alvos)} skills")
    for n, (nome, r, skills) in enumerate(alvos, 1):
        print(f"\n{n:>2}. {nome}  ({'OFICIAL, ' if r['oficial'] else ''}{r['autor']}, {r['licenca']})")
        print(f"    {len(skills)} skill(s): {r['para']}")
        print(f"    {r['url'].removesuffix('.git')}, conferida em {r['commit'][:7]}")
        if a.nomes:
            print("    " + ", ".join(skills))


def listar(a):
    itens = coletar(pathlib.Path(a.raiz))
    cham = [i for i in itens.values() if i["modo"] == "call"]
    print(f"Na lista do agente: {len(cham)} skills, cerca de {round(sum(sum(map(len, cabecalho(i['arquivo'], na_lista=True))) for i in cham) / 3.5)} tokens de descrições")
    print(f"Outras que dá para ler pelo caminho: {len(itens) - len(cham)}")


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    b = s.add_parser("search")
    b.add_argument("assunto")
    b.add_argument("--engine", choices=["unity", "unreal"])
    b.add_argument("--n", type=int, default=3)
    pa = s.add_parser("partners")
    pa.add_argument("grupos", nargs="+", choices=["unity", "unreal"])
    pa.add_argument("--names", dest="nomes", action="store_true", help="lista cada skill")
    li = s.add_parser("list")
    no = s.add_parser("names")
    no.add_argument("--engine", choices=["unity", "unreal"])
    for x in (b, li, no):
        x.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    {"search": buscar, "names": nomes, "list": listar, "partners": parceiras}[a.acao](a)


if __name__ == "__main__":
    main()

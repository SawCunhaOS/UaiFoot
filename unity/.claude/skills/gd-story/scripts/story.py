#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Confere as tabelas de docs/design/story/story.md: cenas, personagens e promessas.

  uv run story.py check --root .            aponta cena que não muda nada, "e então", personagem solto, promessa não paga
  uv run story.py check --file story.md     o mesmo, em um arquivo solto
  uv run story.py episode E1 --title "A chegada" --root .
                                            cria episodes/E1/. As cenas que estavam soltas em story/ passam para ele

História longa se divide em episodes/ID/, cada um com episode.md, scenes/, storyboards/ e lines.csv. O check junta todos.
A ordem é a da tabela. Se o jogador escolhe, a coluna After diz o que vem antes de cada um: "E1, E2" são os dois, "E2 or E3" é qualquer um, vazio abre a história,
"not E3" é o que impede. Escolha dentro do episódio: a coluna From da tabela de cenas, com a mesma escrita. Vazio é a cena de cima.

Confere se a história está inteira e coerente no papel. Não diz se ela é boa. Só usa a biblioteca padrão.
"""
import argparse
import os
import pathlib
import re
import sys

LIGACOES = {"start", "therefore", "but", "meanwhile"}
TIPOS = {"setup", "question", "twist"}
PISTAS = 3  # o jogador pula, esquece ou entende errado: menos que isso e a virada parece trapaça
# Os nomes e lugares que se repetem nas histórias de IA, medidos em 2026
BATIDOS = re.compile(r"\b(Elias|Elara|Mara|lighthouse|clockmaker|farol|faroleir[oa]|relojoeir[oa])\b", re.I)


def pasta(raiz):
    """docs/design/story/. Projeto de antes da 1.5.0 tem os arquivos soltos em docs/design/."""
    d = pathlib.Path(raiz) / "docs/design"
    return d if (d / "story.md").exists() and not (d / "story/story.md").exists() else d / "story"


def tabela(texto, primeira):
    """As linhas da tabela cuja primeira coluna tem este nome, cada uma como dicionário."""
    linhas, titulos = [], None
    for x in [*texto.splitlines(), ""]:
        if not x.lstrip().startswith("|"):
            if titulos:
                break
            continue
        partes = [p.strip() for p in x.strip().strip("|").split("|")]
        if not titulos:
            titulos = [p.lower() for p in partes] if partes[0].lower() == primeira else None
        elif not re.fullmatch(r"[:\- ]+", partes[0] or "-"):
            linhas.append(dict(zip(titulos, partes + [""] * len(titulos))))
    return linhas


def lista(t):
    return [x.strip() for x in re.split(r"[,;]", t or "") if x.strip(" -—")]


def ler(caminho):
    try:
        t = pathlib.Path(caminho).read_text(encoding="utf-8-sig")
    except OSError as e:
        sys.exit(f"Erro: não consegui ler {caminho} ({type(e).__name__}).")
    return {"texto": t, "personagens": tabela(t, "character"), "cenas": tabela(t, "scene"), "promessas": tabela(t, "promise")}


def episodios(d, texto):
    """[(id, pasta)] na ordem da tabela 'Episode' de story.md. A pasta pode ainda não existir: episódio só planejado."""
    ids = [x["episode"].strip("* ") for x in tabela(texto, "episode")]
    ids += sorted(p.name for p in (d / "episodes").glob("*/") if p.name not in ids) if (d / "episodes").is_dir() else []
    return [(x, d / "episodes" / x) for x in ids]


def juntar(raiz):
    """story.md com as cenas, promessas e personagens de cada episódio, na ordem da história."""
    d = pasta(raiz)
    h = ler(d / "story.md")
    h |= {"pasta": d, "episodios": [], "de": {c["scene"]: d for c in h["cenas"]}, "soltos": []}
    linhas = tabela(h["texto"], "episode")
    na_tabela = {x["episode"].strip("* ") for x in linhas}
    h["livre"] = any("after" in x for x in linhas)
    depois, h["impede"] = {}, set()
    for x in linhas:
        n = x["episode"].strip("* ")
        gs, nao = grupos(x.get("after"))
        depois[n] = gs
        h["impede"] |= {frozenset((n, y)) for y in nao}
    for n, p in episodios(d, h["texto"]):
        x = ler(p / "episode.md") if (p / "episode.md").exists() else {"texto": "", "personagens": [], "cenas": [], "promessas": []}
        h["episodios"].append((n, [c["scene"] for c in x["cenas"]]))
        h["de"] |= {c["scene"]: p for c in x["cenas"]}
        for k in ("personagens", "cenas", "promessas"):
            h[k] = h[k] + x[k]
        h["texto"] += "\n\n" + x["texto"]
        if n not in na_tabela and x["texto"]:
            h["soltos"].append(f"episodes/{n} não está na tabela 'Episode' de story.md: não dá para saber a ordem")
        h["soltos"] += [f"{c['scene']}: em episodes/{n}, a cena se chama {n}-S1, {n}-S2..." for c in x["cenas"] if not c["scene"].startswith(f"{n}-")]
    h["soltos"] += [f"o id de episódio '{n}' precisa ser em maiúsculas, sem espaço nem hífen, como E1" for n in na_tabela if not re.fullmatch(r"[A-Z][A-Z0-9]*", n)]
    h["notas"] = [n for n, p in episodios(d, ler(d / "story.md")["texto"]) if n not in na_tabela and not (p / "episode.md").exists()] if na_tabela else []
    ids = [n for n, _ in h["episodios"]]
    fila = {n: [[ids[i - 1]]] if i else [] for i, n in enumerate(ids)}
    if h["livre"]:
        h["soltos"] += [f"{n}: em After, não existe o episódio {x}" for n, gs in depois.items() for g in gs for x in g if x not in ids]
        h["soltos"] += [f"em After, não existe o episódio {x}, de 'not'" for par in h["impede"] for x in par if x not in ids]
        depois = {n: [g for g in ([x for x in g if x in ids] for g in depois.get(n, [])) if g] for n in ids}
    h["depois"] = depois if h["livre"] else fila
    return h


# ---------- o que vem antes do quê
# Cada cena é um nó. '^E1' é o começo do episódio e '$E1', o fim. O de nome vazio é a própria story.md, antes de todos.
# O que um nó espera é uma lista de grupos: precisa de um de cada grupo.

def grupos(t):
    """'E1, E2 or E3, not E4' vira ([[E1], [E2, E3]], [E4])."""
    partes = lista(t)
    nao = [m[1] for x in partes if (m := re.fullmatch(r"(?:not|não|nao)\s+(\S+)", x, re.I))]
    return [re.split(r"\s+(?:or|ou)\s+", x) for x in partes if not re.match(r"(?:not|não|nao)\s", x, re.I)], nao


def montar(h):
    """h['espera'] = {nó: grupos}, com o que está escrito errado em h['soltos']."""
    if "espera" in h:
        return h["espera"]
    por_id, ep_de, espera = {c["scene"]: c for c in h["cenas"]}, {}, {}
    nos = [("", [c["scene"] for c in h["cenas"] if not any(c["scene"] in cs for _, cs in h.get("episodios", []))]), *h.get("episodios", [])]
    for ep, cenas in nos:
        espera[f"^{ep}"] = [[f"${x}" for x in g] for g in h.get("depois", {}).get(ep, [])] + ([["$"]] if ep else [])
        seguidas = set()
        for i, s in enumerate(cenas):
            ep_de[s] = ep
            gs, nao = grupos(por_id[s].get("from"))
            if nao:
                h.setdefault("soltos", []).append(f"{s}: em From, 'not' não vale. Separe os caminhos com cenas diferentes")
            ruins = [x for g in gs for x in g if x not in cenas and x.lower() != "start"]
            if ruins:
                h.setdefault("soltos", []).append(f"{s}: em From, não existe neste episódio a cena {', '.join(ruins)}")
                gs = []
            gs = [[f"^{ep}" if x.lower() == "start" else x for x in g] for g in gs] or [[cenas[i - 1] if i else f"^{ep}"]]
            espera[s] = gs
            seguidas |= {x for g in gs for x in g}
        # Termina em qualquer uma das cenas que não levam a outra
        espera[f"${ep}"] = [[s for s in cenas if s not in seguidas] or [f"^{ep}"]]
    h["ep_de"], h["ramos"] = ep_de, any(c.get("from") for c in h["cenas"])
    h["espera"] = espera
    h["alcanca"] = {n for n, c in caminhos(h, ()).items() if c}
    return espera


def caminhos(h, contam):
    """{nó: menores conjuntos, entre os que contam, vistos antes de chegar nele}. Vazio: ninguém chega."""
    espera, impede = h["espera"], h.get("impede", set())
    conta = {*contam, *(f"^{x}" for par in impede for x in par)}
    pares = [frozenset(f"^{x}" for x in par) for par in impede]
    c = dict.fromkeys(espera, frozenset())
    mudou = True
    while mudou:  # repete porque a ordem livre pode dar voltas: E2 depois de E1 ou E3, E3 depois de E1 ou E2
        mudou = False
        for n, gs in espera.items():
            tem = {frozenset()}
            for g in gs:
                op = {s | ({x} & conta) for x in g for s in c.get(x, ())}
                tem = {a | b for a in tem for b in op}
                tem = {s for s in tem if not any(o < s for o in tem)}
            proprio = {n} & conta
            tem = frozenset(s for s in tem if not any(p <= s | proprio for p in pares))
            if tem != c[n]:
                c[n], mudou = tem, True
    return c


def certos(h):
    """{nó: tudo o que todo jogador já viu ao chegar nele}."""
    if "certos" not in h:
        espera, c = montar(h), {}
        mudou = True
        while mudou:
            mudou = False
            for n, gs in espera.items():
                partes = [[c[x] | {x} for x in g if x in c] for g in gs]
                if all(partes):
                    novo = frozenset().union(*(frozenset.intersection(*p) for p in partes))
                    if c.get(n) != novo:
                        c[n], mudou = novo, True
        h["certos"] = c
    return h["certos"]


def no(h, x, fim=False):
    """O nó de uma cena ou de um episódio inteiro, ou None. O episódio vale do começo quando planta, e até o fim quando paga."""
    espera = montar(h)
    return x if x in h["ep_de"] else f"{'$' if fim else '^'}{x}" if x and f"^{x}" in espera else None


def sempre_antes(h, a, b):
    """Em qualquer ordem que o jogador escolha, a cena a acontece antes da b."""
    return no(h, a) in certos(h).get(no(h, b, True), ())


def pode_antes(h, a, b):
    """Em alguma ordem, a acontece antes de b."""
    a, b = no(h, a), no(h, b, True)
    ea, eb = (h["ep_de"].get(x, x[1:]) for x in (a, b))
    if ea == eb:  # dentro do episódio, só se há caminho de um ao outro: o ramo ao lado não conta
        vistos, fila = set(), [b]
        while fila:
            for g in h["espera"][fila.pop()]:
                fila += [x for x in g if x not in vistos and not x.startswith("^")]
                vistos |= set(g)
        return a in vistos
    return frozenset((ea, eb)) not in h.get("impede", ()) and (ea == "" or (eb != "" and f"${eb}" not in certos(h).get(a, ())))


def menos_visto(h, fontes, alvo):
    """No pior caminho até o alvo, quantas destas cenas o jogador já viu."""
    f = frozenset(no(h, x) for x in fontes)
    memo = h.setdefault("_caminhos", {})
    if f not in memo:
        montar(h)
        memo[f] = caminhos(h, f)
    return min((len(s & f) for s in memo[f][no(h, alvo, True)]), default=len(f))


def conferir(h):
    if h["cenas"]:
        montar(h)
    erros, avisos = list(h.get("soltos", [])), []
    if h.get("notas"):
        avisos.append(f"fora da tabela 'Episode' de story.md, só com notas: {', '.join(h['notas'])}. Ponha na ordem da história quando souber")
    nomes = [p["character"] for p in h["personagens"]]
    ordem = [c["scene"] for c in h["cenas"]]
    if not ordem:
        return ["não achei a tabela de cenas, com a primeira coluna 'Scene'"], []
    if not nomes:
        erros.append("não achei a tabela de personagens, com a primeira coluna 'Character'")
    if perdidos := [n for n in [*(x for x, _ in h.get("episodios", []) if f"^{x}" not in h["alcanca"]), *(s for s in ordem if s not in h["alcanca"] and f"^{h['ep_de'][s]}" in h["alcanca"])]]:
        erros.append(f"ninguém consegue chegar a {', '.join(perdidos)}: em After ou From, um espera pelo outro, ou por algo que o impede")
    livre = h.get("livre") or h["ramos"]
    todos = ordem + nomes + [p["promise"] for p in h["promessas"]]
    erros += [f"{x} aparece mais de uma vez" for x in dict.fromkeys(todos) if todos.count(x) > 1]
    for p in h["personagens"]:
        if falta := [k for k in ("wants", "voice") if not p.get(k)]:
            avisos.append(f"{p['character']}: sem {' e '.join(falta)}")
    # Quando o jogador escolhe por onde começar, há mais de uma primeira cena
    aberturas = {cenas[0] for n, cenas in h.get("episodios", []) if cenas and not h["depois"][n]}
    # uma tabela de promessas com outro título na primeira coluna passa despercebida
    for m in re.finditer(r"(?m)^\|\s*([^|\n]+?)\s*\|([^\n]*\b(?:planted|plantad[ao]s?)\b[^\n]*)\|\s*\n\|[-:| ]+\|", h["texto"], re.I):
        if m[1].strip("* ").lower() != "promise":
            avisos.append(f"a tabela que começa por '{m[1]}' parece de promessas, e não é lida: use Promise, Kind, What, Planted e Paid. Planted e Paid aceitam um episódio inteiro")
    vistos, ids = set(), {p["promise"] for p in h["promessas"]}
    for i, c in enumerate(h["cenas"]):
        s = c["scene"]
        if falta := [k for k in ("who", "wants", "obstacle", "before", "after") if not c.get(k)]:
            erros.append(f"{s}: falta {', '.join(falta)}")
        elif c["before"].casefold() == c["after"].casefold():
            erros.append(f"{s}: nada muda, continua '{c['after']}'. Corte ou junte com outra")
        liga = c.get("link", "").lower()
        if liga not in LIGACOES:
            erros.append(f"{s}: link '{liga}' não vale. Use {', '.join(sorted(LIGACOES))}. Se for 'e então', as cenas só estão em fila")
        elif i == 0 and liga != "start" or liga == "start" and i and s not in aberturas:
            erros.append(f"{s}: só a primeira cena usa 'start'")
        quem = lista(c.get("who"))
        vistos |= set(quem)
        erros += [f"{s}: {q} não está na tabela de personagens" for q in quem if nomes and q not in nomes]
        erros += [f"{s}: a promessa {p} não existe na tabela" for p in lista(c.get("promises")) if p not in ids]
    avisos += [f"{n} não aparece como 'who' em nenhuma cena. Tem função?" for n in nomes if n not in vistos]
    for p in h["promessas"]:
        n, tipo = p["promise"], p.get("kind", "").lower()
        plantada, paga = lista(p.get("planted")), lista(p.get("paid"))
        if tipo not in TIPOS:
            erros.append(f"{n}: kind é {', '.join(sorted(TIPOS))}")
        if soltas := [x for x in plantada + paga if not no(h, x)]:
            erros.append(f"{n}: não existe a cena {', '.join(soltas)}")
            continue
        if not plantada:
            erros.append(f"{n}: acontece sem ter sido plantada")
        if not paga:
            erros.append(f"{n}: plantada e nunca paga")
        if plantada and paga:
            visto, y = min((menos_visto(h, set(plantada), y), y) for y in paga)
            pede = PISTAS if tipo == "twist" else 1
            if not any(pode_antes(h, x, y) for x in plantada for y in paga) or (not visto and not livre):
                erros.append(f"{n}: paga antes de ser plantada")
            elif not visto:
                erros.append(f"{n}: há um caminho em que o jogador chega a {y} sem ter visto onde foi plantada. Plante também em algo que todos fazem antes")
            elif visto < pede:
                erros.append(f"{n}: a virada tem {visto} pista(s) antes dela" + (f" no caminho mais curto até {y}" if livre else "") + f". Ponha pelo menos {PISTAS}, em cenas diferentes")
    if batidos := sorted({m[0] for m in BATIDOS.finditer(h["texto"])}):
        avisos.append(f"nomes ou lugares que quase toda história de IA usa: {', '.join(batidos)}")
    return erros, avisos


MODELO = """---
summary: {titulo}
---
# {id}: {titulo}
**Step:** / **What changes in the campaign:** / **Boss:** / **What the player learns here:**

## Scenes
| Scene | Level | Who | Wants | Obstacle | Before | After | Link | Promises |
|---|---|---|---|---|---|---|---|---|
{cenas}

## Promises
| Promise | Kind | What | Planted | Paid |
|---|---|---|---|---|
{promessas}
"""


def cortar(t, primeira):
    """Tira de story.md a tabela e devolve (texto sem ela, as linhas dela)."""
    linhas = t.splitlines()
    ini = next((i for i, x in enumerate(linhas) if re.match(rf"\| *{primeira} *\|", x, re.I)), None)
    if ini is None:
        return t, ""
    fim = ini
    while fim < len(linhas) and linhas[fim].lstrip().startswith("|"):
        fim += 1
    return "\n".join(linhas[:ini] + linhas[fim:]) + "\n", "\n".join(linhas[ini + 2:fim])


JUNTOS = ("../scenes/", "../storyboards/", "../lines.csv")  # vão para o episódio com quem os cita


def religar(t, antes, agora):
    """Refaz os caminhos relativos de um arquivo que mudou de pasta. Só os que apontam para algo que existe fora dela."""
    def troca(m):
        alvo = antes / m[2]
        return m[0] if not m[2].startswith("../") or m[2].startswith(JUNTOS) or not alvo.exists() else m[1] + pathlib.PurePath(os.path.relpath(alvo, agora)).as_posix()
    return re.sub(r"(`|\]\()([\w./-]+)", troca, t)


def novo_episodio(raiz, n, titulo):
    if not re.fullmatch(r"[A-Z][A-Z0-9]*", n):
        sys.exit("Erro: o id do episódio é curto, em maiúsculas, como E1 ou CAP2.")
    d = pasta(raiz)
    p, f = d / "episodes" / n, d / "story.md"
    if (p / "episode.md").exists():
        sys.exit(f"Erro: {p / 'episode.md'} já existe.")
    t = ler(f)["texto"]
    t, cenas = cortar(t, "scene")
    promessas = ""
    if cenas:
        t, promessas = cortar(t, "promise")
    renomeia = lambda x: re.sub(r"(?<![\w-])([SP]\d+)(?![\w-])", rf"{n}-\1", x)
    levar = lambda x: re.sub(rf"(?<![\w/])(scenes|storyboards)/{n}-", rf"episodes/{n}/\1/{n}-", x)  # quem ficou cita o que saiu
    p.mkdir(parents=True, exist_ok=True)
    movidos = []
    if cenas:
        for sub in ("scenes", "storyboards"):
            for x in sorted((d / sub).glob("S*.md")):
                (p / sub).mkdir(exist_ok=True)
                novo = p / sub / f"{n}-{x.name}"
                texto = x.read_text(encoding="utf-8-sig")
                x.rename(novo)
                if (certo := religar(texto, d / sub, novo.parent)) != texto:
                    novo.write_text(certo, encoding="utf-8", newline="\n")
                movidos.append(f"{sub}/{x.name}")
            if (d / sub).is_dir() and not any((d / sub).iterdir()):
                (d / sub).rmdir()
        if (d / "lines.csv").exists():
            (d / "lines.csv").rename(p / "lines.csv")  # os ids das falas não mudam: tradução e áudio dependem deles
            q = p / "lines.csv"
            q.write_text(re.sub(r"(?m)^([^,\n]+),(S\d+),", rf"\1,{n}-\2,", q.read_text(encoding="utf-8-sig")), encoding="utf-8", newline="")
            movidos.append("lines.csv")
        for x in d.rglob("*.md"):
            if x != f:
                velho = x.read_text(encoding="utf-8-sig")
                novo = renomeia(velho)
                if (novo := levar(novo) if x.parent == d else novo) != velho:
                    x.write_text(novo, encoding="utf-8", newline="\n")
        t = levar(renomeia(t))
        cenas, promessas = religar(cenas, d, p), religar(promessas, d, p)
    if not tabela(t, "episode"):
        t = t.rstrip("\n") + "\n\n## Episodes\nOne row per episode, in the order of the story. Its scenes live in `episodes/ID/`. A promise may cite an episode that has no scenes yet.\n\n| Episode | Title | What changes in the story | Status |\n|---|---|---|---|\n"
    if n not in [x["episode"].strip("* ") for x in tabela(t, "episode")]:
        linhas = t.splitlines()
        i = next(i for i, x in enumerate(linhas) if re.match(r"\| *episode *\|", x, re.I))
        while i + 1 < len(linhas) and linhas[i + 1].lstrip().startswith("|"):
            i += 1
        linhas.insert(i + 1, f"| {n} | {titulo} | | draft |")
        t = "\n".join(linhas) + "\n"
    f.write_text(t, encoding="utf-8", newline="\n")
    (p / "episode.md").write_text(re.sub(r"\n{3,}", "\n\n", MODELO.format(id=n, titulo=titulo, cenas=renomeia(cenas), promessas=renomeia(promessas))), encoding="utf-8", newline="\n")
    print(f"Criado {p / 'episode.md'}" + (f", com {len(cenas.splitlines())} cena(s) e {', '.join(movidos) or 'nenhum roteiro'}. S1 agora é {n}-S1. Reveja os títulos que ficaram vazios em story.md" if cenas else ""))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    acoes = p.add_subparsers(dest="acao", required=True)
    s, ep = acoes.add_parser("check"), acoes.add_parser("episode")
    ep.add_argument("id")
    ep.add_argument("--title", dest="titulo", default="")
    ep.add_argument("--root", dest="raiz", default=".")
    s.add_argument("--root", dest="raiz", default=".")
    s.add_argument("--file", dest="arquivo", help="em vez de docs/design/story/story.md")
    a = p.parse_args()
    if a.acao == "episode":
        return novo_episodio(a.raiz, a.id, a.titulo or a.id)
    h = ler(a.arquivo) if a.arquivo else juntar(a.raiz)
    erros, avisos = conferir(h)
    for x in erros:
        print(f"Erro: {x}")
    for x in avisos:
        print(f"Aviso: {x}")
    if erros:
        sys.exit(1)
    print(f"Tabelas certas: {len(h['cenas'])} cena(s), {len(h['personagens'])} personagem(ns), {len(h['promessas'])} promessa(s)" + (f", {len(h['episodios'])} episódio(s)" if h.get("episodios") else "") + ". Se é boa, só lendo e testando.")


if __name__ == "__main__":
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    main()

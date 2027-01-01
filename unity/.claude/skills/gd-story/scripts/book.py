#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Junta a história inteira: confere cenas, fichas, falas e storyboards, e monta uma página para folhear.

  uv run book.py check --root .                 o que falta e o que se contradiz entre os arquivos
  uv run book.py overview --root .              uma linha por cena: lugar, tensão, minutos, falas
  uv run book.py build --root .                 docs/design/story/storybook.html, com mapas, esboços e o storyboard tocando
  uv run book.py new scene S3 --root .          cria docs/design/story/scenes/S3.md
  uv run book.py new storyboard S3 --root .     cria docs/design/story/storyboards/S3.md

Lê docs/design/story/: story.md, bible.md, lines.csv, scenes/, storyboards/ e o mesmo em cada episodes/ID/. Com --episode ID, só um. Só usa a biblioteca padrão.
"""
import argparse
import csv
import html
import io
import pathlib
import re
import sys

sys.dont_write_bytecode = True
import story  # noqa: E402

NIVEIS = ["simple", "medium", "special"]
CONTROLES = ["play", "mixed", "watch"]
ESTADOS = ["draft", "review", "graybox", "locked"]
SITUACOES = ["fails", "waits", "explores", "leaves", "skips", "reloads"]
CAMPOS = ["tier", "control", "place", "when", "who", "tension", "minutes", "trigger", "exit", "status"]
PLANOS = ["wide", "full", "medium", "close", "insert"]
ANGULOS = ["eye", "high", "low", "top", "shoulder", "pov"]
CAMERAS = ["fix", "pan-left", "pan-right", "tilt-up", "tilt-down", "in", "out", "follow", "shake"]
SAIDAS = ["cut", "dissolve", "fade", "gameplay"]
MARCAS = ["start", "path", "trigger", "person", "item", "danger", "block", "exit"]
POSES = ["stand", "walk", "sit", "bend", "reach", "up", "kneel", "lie"]
ROSTOS = ["happy", "sad", "angry", "scared"]
LADOS = ["left", "right", "front", "back"]
MARCAS_DE_GENTE = ["crown", "hat", "bun", "long", "beard", "apron", "dress", "glasses"]
FALA = 2.5  # palavras por segundo, para começar. Meça lendo em voz alta e ajuste em 'speech'
JOGADOR = {"player", "jogador", "jogadora"}
e = html.escape
ID = r"\b[A-Z0-9]+(?:_[A-Z0-9]+)+\b"
NA_TELA = {"wide": "aberto", "full": "corpo inteiro", "medium": "médio", "close": "rosto", "insert": "detalhe", "eye": "na altura dos olhos", "high": "de cima", "low": "de baixo", "top": "do alto", "shoulder": "por cima do ombro", "pov": "pelos olhos de quem vê",
           "fix": "câmera parada", "pan-left": "gira para a esquerda", "pan-right": "gira para a direita", "tilt-up": "sobe o olhar", "tilt-down": "desce o olhar", "in": "aproxima", "out": "afasta", "follow": "acompanha", "shake": "treme",
           "simple": "simples", "special": "especial", "play": "livre", "mixed": "joga e assiste", "watch": "só assiste", "Place": "Lugar", "What for": "Para quê", "Landmark": "Marco", "Mood": "Clima", "Changes": "Muda",
           "Rule": "Regra", "Cost or limit": "Custo ou limite", "Where it is seen": "Onde se vê", "Fact": "Fato", "Truth": "Verdade", "Known by": "Quem já sabe"}
tela = lambda x: NA_TELA.get(x, "médio" if x == "medium" else x)


def texto(f):
    try:
        return f.read_text(encoding="utf-8-sig")
    except OSError:
        return ""
    except UnicodeDecodeError:
        sys.exit(f"Erro: {f} não está em UTF-8.")


def topo(t):
    """Os '- chave: valor' antes da primeira seção."""
    return {m[1]: m[2].strip() for m in re.finditer(r"^- ([a-z_]+):[ \t]*(.*)$", re.split(r"^## ", t, maxsplit=1, flags=re.M)[0], re.M)}


def numero(t):
    try:
        return float(str(t).replace(",", "."))
    except ValueError:
        return None


def tempo(t, fps):
    """'4+12' são 4 segundos e 12 quadros."""
    m = re.fullmatch(r"(\d+)(?:\+(\d+))?", (t or "").strip())
    return int(m[1]) + int(m[2] or 0) / fps if m and int(m[2] or 0) < fps else None


def ler(raiz):
    h = story.juntar(raiz)
    d = h["pasta"]
    if not h["cenas"]:
        sys.exit("Erro: não achei a tabela de cenas em story.md nem em episodes/. Comece pela gd-story.")
    b = texto(d / "bible.md")
    partes = [b, *(texto(d / "episodes" / n / "episode.md") for n, _ in h["episodios"])]  # lugar e fato de um episódio só podem ficar nele
    h |= {"biblia": b, "lugares": [x for t in partes for x in story.tabela(t, "place")], "fatos": [x for t in partes for x in story.tabela(t, "fact")], "falas": {}, "roteiros": {}, "quadros": {}}
    for p in (d, *(d / "episodes" / n for n, _ in h["episodios"])):
        if t := texto(p / "lines.csv"):
            h["falas"] |= {x.get("id"): x for x in csv.DictReader(io.StringIO(t, newline=""))}
    for c in h["cenas"]:
        s = c["scene"]
        if t := texto(h["de"][s] / "scenes" / f"{s}.md"):
            h["roteiros"][s] = {**topo(t), "_texto": t, "_acoes": story.tabela(t, "beat"), "_quando": story.tabela(t, "when"), "_fatos": story.tabela(t, "fact"), "_mapa": story.tabela(t, "mark")}
        if t := texto(h["de"][s] / "storyboards" / f"{s}.md"):
            h["quadros"][s] = {**topo(t), "_texto": t, "_cortes": story.tabela(t, "cut")}
    return h


def so_um(h, n):
    """A história com as cenas de um episódio só, para mostrar."""
    cenas = dict(h["episodios"]).get(n)
    if not cenas:
        sys.exit(f"Erro: não há cenas no episódio {n}. Tem: {', '.join(x for x, c in h['episodios'] if c) or 'nenhum'}.")
    corta = lambda d: {k: v for k, v in d.items() if k in cenas}
    return {**h, "cenas": [c for c in h["cenas"] if c["scene"] in cenas], "roteiros": corta(h["roteiros"]), "quadros": corta(h["quadros"]),
            "falas": {k: v for k, v in h["falas"].items() if v.get("scene") in cenas}, "promessas": [p for p in h["promessas"] if any(x == n or x in cenas for x in story.lista(p.get("planted")) + story.lista(p.get("paid")))]}


def ritmo(q):
    return int(numero(q.get("fps")) or 24), numero(q.get("speech")) or FALA


def palavras(h, ids):
    return sum(len((h["falas"].get(i, {}).get("text") or "").split()) for i in ids)


# ---------- conferência

def citadas(h, t):
    """As falas citadas no meio de um texto, como as de quem fica parado."""
    return [i for i in re.findall(ID, t or "") if i in h["falas"]]


def conferir_quadros(h, s, q, erros, avisos):
    fps, fala = ritmo(q)
    if not q["_cortes"]:
        erros.append(f"{s}: o storyboard não tem a tabela de cortes")
        return 0
    for n, marcas in aparencia(q).items():
        if ruins := [x for x in marcas if x not in MARCAS_DE_GENTE]:
            erros.append(f"{s}: em look, não conheço {', '.join(ruins)}. Use {', '.join(MARCAS_DE_GENTE)}")
    total, usadas = 0, []
    for i, c in enumerate(q["_cortes"], 1):
        n = f"{s} corte {c['cut']}"
        if c["cut"] != str(i):
            erros.append(f"{n}: devia ser o {i}. Os cortes seguem em ordem, sem pular")
        for k, vale in (("size", PLANOS), ("angle", ANGULOS), ("camera", CAMERAS), ("out", SAIDAS)):
            if c.get(k) not in vale:
                erros.append(f"{n}: {k} é {', '.join(vale)}")
        dur = tempo(c.get("time"), fps)
        if dur is None:
            erros.append(f"{n}: time é segundos ou segundos+quadros, como 3+12, com menos de {fps} quadros")
            continue
        total += dur
        ids = story.lista(c.get("lines"))
        usadas += ids
        erros += [f"{n}: a fala {x} não está em lines.csv" for x in ids if x not in h["falas"]]
        precisa = palavras(h, ids) / fala + 0.5 * bool(ids)
        if dur < precisa - 0.05:
            erros.append(f"{n}: dura {dur:.1f} s, e as falas pedem {precisa:.1f} s")
        if dur > 12:
            avisos.append(f"{n}: {dur:.0f} s sem cortar. É de propósito?")
        if not c.get("draw"):
            erros.append(f"{n}: sem desenho")
        erros += [f"{n}: {x}" for x in desenhar(c.get("draw", ""), {})[1]]
    if not any(c.get("size") in ("wide", "full") for c in q["_cortes"]):
        avisos.append(f"{s}: nenhum corte aberto. Quem vê não sabe onde está")
    iguais = [(c.get("size"), c.get("angle")) for c in q["_cortes"]]
    if any(len(set(iguais[i:i + 3])) == 1 for i in range(len(iguais) - 2)):
        avisos.append(f"{s}: três cortes seguidos com o mesmo plano e ângulo")
    if faltam := [i for i, x in h["falas"].items() if x.get("scene") == s and i not in usadas]:
        if h["roteiros"].get(s, {}).get("control") == "watch":
            erros.append(f"{s}: falas fora do storyboard: {', '.join(faltam[:6])}")
    return total


def conferir(h):
    erros, avisos = story.conferir(h)
    ordem, gente = [c["scene"] for c in h["cenas"]], [p["character"] for p in h["personagens"]]
    lugares, fatos = [x["place"] for x in h["lugares"]], {f["fact"]: f for f in h["fatos"]}
    sabe = {(n, f) for f, x in fatos.items() for n in story.lista(x.get("known by"))}  # quem já começa sabendo
    # Antes de olhar cena a cena, porque o jogador pode escolher a ordem dos episódios
    aprende, escreve, dias, tensoes, onde = {}, {}, {}, [], {}
    for s, r in ((s, h["roteiros"][s]) for s in ordem if s in h["roteiros"]):
        for x in story.lista(r.get("writes")):
            escreve.setdefault(x, []).append(s)
        for x in r["_fatos"]:
            for n in story.lista(x.get("learned by")):
                aprende.setdefault((n, x["fact"]), []).append(s)
        if (m := re.match(r"(\d+)", r.get("when", ""))) and r.get("flashback") != "yes":
            dias[s] = int(m[1])
    for s in ordem:
        r = h["roteiros"].get(s)
        if not r:
            avisos.append(f"{s}: ainda sem roteiro em scenes/{s}.md")
            continue
        if falta := [k for k in CAMPOS if not r.get(k)]:
            erros.append(f"{s}: falta {', '.join(falta)} no topo")
        for k, vale in (("tier", NIVEIS), ("control", CONTROLES), ("status", ESTADOS)):
            if r.get(k) and r[k] not in vale:
                erros.append(f"{s}: {k} é {', '.join(vale)}")
        t = numero(r.get("tension"))
        if r.get("tension") and t not in (1, 2, 3, 4, 5):
            erros.append(f"{s}: tension vai de 1 a 5")
        tensoes.append((s, t))
        if r.get("minutes") and not numero(r["minutes"]):
            erros.append(f"{s}: minutes é um número maior que zero")
        quem = story.lista(r.get("who"))
        erros += [f"{s}: {x} não está nos personagens de story.md" for x in quem if x not in gente]
        if lugares and r.get("place") and r["place"] not in lugares:
            erros.append(f"{s}: o lugar '{r['place']}' não está em bible.md")
        # O tempo da história: dia primeiro, e só volta se for lembrança
        if m := re.match(r"(\d+)", r.get("when", "")):
            dia = max((d for o, d in dias.items() if story.sempre_antes(h, o, s)), default=0)
            if int(m[1]) < dia and r.get("flashback") != "yes":
                erros.append(f"{s}: volta do dia {dia} para o {m[1]}. Se é lembrança, ponha '- flashback: yes'")
            for x in quem:
                outra = onde.setdefault((x, r["when"]), (s, r.get("place")))
                if outra[1] != r.get("place") and (story.sempre_antes(h, outra[0], s) or story.sempre_antes(h, s, outra[0])):
                    avisos.append(f"{x} está em dois lugares em '{r['when']}': {outra[0]} e {s}")
        elif r.get("when"):
            erros.append(f"{s}: when começa pelo dia, como '2 noite'")
        # Estado do jogo
        erros += [f"{s}: lê '{x}', que nenhuma cena anterior escreve" for x in story.lista(r.get("reads")) if not any(story.pode_antes(h, o, s) for o in escreve.get(x, []))]
        # O que acontece, passo a passo
        if not r["_acoes"]:
            erros.append(f"{s}: sem a tabela de momentos, com a primeira coluna 'Beat'")
        jogada, usadas = r.get("control") in ("play", "mixed"), []
        tem = {x["when"].lower(): x.get("happens", "") for x in r["_quando"]}
        usadas += [i for x in tem.values() for i in citadas(h, x)]
        for a in r["_acoes"]:
            usadas += story.lista(a.get("lines"))
            if not a.get("story shows"):
                erros.append(f"{s} {a['beat']}: falta o que a história mostra")
            if not numero(a.get("seconds")):
                erros.append(f"{s} {a['beat']}: seconds é um número")
        if jogada and r["_acoes"] and not any(a.get("player does", "").strip(" -—") for a in r["_acoes"]):
            erros.append(f"{s}: control é {r['control']}, mas em nenhum momento o jogador faz algo")
        erros += [f"{s}: a fala {x} não está em lines.csv" for x in dict.fromkeys(usadas) if x not in h["falas"]]
        if soltas := [i for i, x in h["falas"].items() if x.get("scene") == s and i not in usadas]:
            avisos.append(f"{s}: falas que nenhum momento usa: {', '.join(soltas[:6])}")
        for x in dict.fromkeys(usadas):
            if x in h["falas"] and h["falas"][x].get("speaker") not in quem:
                erros.append(f"{s}: {h['falas'][x].get('speaker')} fala ({x}) e não está em 'who'")
        if falta := [k for k in (SITUACOES if jogada else ["skips"]) if not tem.get(k)]:
            erros.append(f"{s}: falta dizer o que acontece se o jogador: {', '.join(falta)}")
        # Quem sabe o quê
        for x in r["_fatos"]:
            if x["fact"] not in fatos:
                erros.append(f"{s}: o fato {x['fact']} não está em bible.md")
                continue
            for n in story.lista(x.get("used by")):
                fontes = aprende.get((n, x["fact"]), [])
                if (n, x["fact"]) in sabe or s in fontes or fontes and story.menos_visto(h, fontes, s):
                    continue
                diz = f"{s}: {n} age sabendo {x['fact']} ({fatos[x['fact']].get('truth')}) "
                if any(story.pode_antes(h, o, s) for o in fontes):
                    avisos.append(diz + f"e, em alguma ordem, ainda não passou por {', '.join(fontes)}. Diga na cena o que muda")
                else:
                    erros.append(diz + "sem ter descoberto")
        for m in r["_mapa"]:
            if m.get("kind") not in MARCAS:
                erros.append(f"{s} mapa {m['mark']}: kind é {', '.join(MARCAS)}")
            elif any(numero(m.get(k)) is None or not 0 <= numero(m[k]) <= 100 for k in ("x", "y")):
                erros.append(f"{s} mapa {m['mark']}: x e y vão de 0 a 100")
        if jogada and r["_mapa"] and not {"start", "exit"} <= {m.get("kind") for m in r["_mapa"]}:
            erros.append(f"{s}: o mapa precisa de start e exit")
        if jogada and not r["_mapa"]:
            avisos.append(f"{s}: cena jogada sem mapa")
        q = h["quadros"].get(s)
        if r.get("tier") == "special" and not q:
            erros.append(f"{s}: é especial e não tem storyboards/{s}.md")
        if q:
            total = conferir_quadros(h, s, q, erros, avisos)
            if r.get("control") == "watch" and numero(r.get("minutes")) and abs(total - numero(r["minutes"]) * 60) > max(10, total * 0.25):
                avisos.append(f"{s}: o storyboard dura {total:.0f} s e a cena diz {numero(r['minutes']) * 60:.0f} s")
    cheios = [t for _, t in tensoes if t]
    if len(cheios) == len(ordem) and len(ordem) > 3:
        for i in range(len(tensoes) - 2):
            if len({t for _, t in tensoes[i:i + 3]}) == 1 and (not (h["livre"] or h["ramos"]) or len({h["de"][s] for s, _ in tensoes[i:i + 3]}) == 1):
                avisos.append(f"{tensoes[i][0]} a {tensoes[i + 2][0]}: tensão igual em três cenas seguidas")
                break
        pico = max(i for i, t in enumerate(cheios) if t == max(cheios))
        if pico < len(cheios) * 0.6 and not (h["livre"] or h["ramos"]):
            avisos.append(f"o ponto mais tenso é {ordem[pico]}, cedo demais. A segunda metade cai")
    for f, x in fatos.items():
        if not (x.get("revealed in") or "").strip(" -—") and h["roteiros"] and len(h["roteiros"]) == len(ordem) and not any(n.lower() in JOGADOR and g == f for n, g in {*sabe, *aprende}):
            avisos.append(f"{f} ({x.get('truth')}): o jogador nunca descobre. Se é depois, diga onde na coluna 'Revealed in' de Facts")
    return list(dict.fromkeys(erros)), list(dict.fromkeys(avisos))


# ---------- desenho

CORES = ["#3f6fb5", "#c2513f", "#3d8b63", "#8a5ca8", "#b8862b", "#4a8f9c", "#a8486f", "#6b6f3a"]
CORPOS = {  # cabeça, ombro, quadril, pés e mãos, com os pés em 0,0 e 100 de altura
    "stand": ((0, -89), (0, -74), (0, -44), ((-6, 0), (6, 0)), ((-14, -44), (14, -44))),
    "walk": ((2, -89), (1, -74), (0, -44), ((-17, 0), (15, 0)), ((-14, -48), (15, -50))),
    "sit": ((1, -72), (0, -57), (0, -27), ((18, 0), (24, 0)), ((17, -34), (20, -32))),
    "bend": ((33, -74), (22, -65), (0, -44), ((-6, 0), (6, 0)), ((36, -40), (30, -38))),
    "reach": ((0, -89), (0, -74), (0, -44), ((-6, 0), (6, 0)), ((34, -72), (-13, -45))),
    "up": ((0, -89), (0, -74), (0, -44), ((-7, 0), (7, 0)), ((-19, -104), (19, -104))),
    "kneel": ((3, -64), (2, -49), (0, -21), ((-16, 0), (14, 0)), ((14, -26), (16, -24))),
    "lie": ((0, -89), (0, -74), (0, -44), ((-6, 0), (6, 0)), ((-14, -44), (14, -44))),
}


def pessoa(nome, x, y, a, lado, pose, rosto, cor, marcas=()):
    cab, om, qu, pes, maos = CORPOS[pose]
    traco = lambda p, q, w: f'<line x1="{p[0]}" y1="{p[1]}" x2="{q[0]}" y2="{q[1]}" stroke-width="{w}"/>'
    joelho = [((q[0] + p[0]) / 2 + (9 if pose == "sit" else 0), qu[1] + (0 if pose == "sit" else (p[1] - qu[1]) / 2)) for q, p in ((qu, p) for p in pes)]
    corpo = "".join(traco(qu, j, 9) + traco(j, p, 8) for j, p in zip(joelho, pes)) + traco(om, qu, 21) + "".join(traco((om[0], om[1] + 3), m, 6) for m in maos)
    cx, cy = cab
    if "dress" in marcas:
        corpo += f'<path d="M{om[0] - 8} {om[1] + 14}L{qu[0] - 19} {qu[1] * .28}H{qu[0] + 19}L{om[0] + 8} {om[1] + 14}z" stroke-width="3" stroke-linejoin="round"/>'
    if "apron" in marcas:
        corpo += f'<path d="M{om[0] - 5} {om[1] + 5}h10L{qu[0] + 9} {qu[1] * .55}h-18z" fill="#fff" stroke="none" opacity=".85"/>'
    tras = f'<path d="M{cx - 12} {cy}a12 12 0 0 1 24 0v17h-24z" stroke="none"/>' if "long" in marcas else ""
    corpo = tras + corpo + f'<circle cx="{cx}" cy="{cy}" r="11" fill="{cor if lado == "back" else "#f6e7d3"}" stroke-width="1.6"/>'
    if "bun" in marcas:
        corpo += f'<circle cx="{cx - (0 if lado in ("front", "back") else 7)}" cy="{cy - 13}" r="5" stroke="none"/>'
    if lado != "back" and "hat" not in marcas:
        corpo += f'<path d="M{cx - 11} {cy - 2}a11 11 0 0 1 {22 if lado == "front" else 18} {0 if lado == "front" else -5}q-6 0 -9 -1q-5 0 -9 6z" stroke="none"/>'
    if "beard" in marcas and lado != "back":
        corpo += f'<path d="M{cx - 9} {cy + 3}q9 5 18 0q0 13 -9 14q-9 -1 -9 -14z" stroke="none"/>'
    if "crown" in marcas:
        corpo += f'<path d="M{cx - 9} {cy - 8}l-2 -11l6 5l5 -7l5 7l6 -5l-2 11z" fill="#e0b23c" stroke="#8a6a17" stroke-width="1" stroke-linejoin="round"/>'
    if "hat" in marcas:
        corpo += f'<path d="M{cx - 16} {cy - 5}h32M{cx - 9} {cy - 6}v-11h18v11z" stroke-width="3" stroke-linejoin="round"/>'
    face = ""
    if lado != "back":
        dx = 0 if lado == "front" else 4
        olhos = [(-4 + dx, -1.5), (4 + dx, -1.5)] if lado == "front" else [(5, -1.5)]
        boca = {"happy": "q3 4 6 0", "sad": "q3 -4 6 0", "scared": "q3 3 6 0 q-3 -5 -6 0", "angry": "h6"}.get(rosto, "h5")
        face = "".join(f'<circle cx="{cab[0] + ox}" cy="{cab[1] + oy}" r="1.3" fill="#24221f" stroke="none"/>' for ox, oy in olhos)
        if "glasses" in marcas:
            face += "".join(f'<circle cx="{cab[0] + ox}" cy="{cab[1] + oy}" r="3.2" fill="none" stroke="#24221f" stroke-width=".8"/>' for ox, oy in olhos)
        face += f'<path d="M{cab[0] + (-3 if lado == "front" else 2)} {cab[1] + (6 if rosto == "sad" else 4.5)}{boca}" fill="none" stroke="#24221f" stroke-width="1.2"/>'
        if rosto in ("angry", "sad", "scared"):
            k = 1.6 if rosto == "angry" else -1.6
            face += "".join(f'<line x1="{cab[0] + ox - 2}" y1="{cab[1] + oy - 3 - (k if ox - dx > 0 or lado != "front" else -k) * -.5}" x2="{cab[0] + ox + 2}" y2="{cab[1] + oy - 3 + (k if ox - dx < 0 else -k) * .5}" stroke="#24221f" stroke-width="1.1"/>' for ox, oy in olhos)
    k = a * 0.9 / 100
    gira = " rotate(-90)" if pose == "lie" else ""
    vira = " scale(-1 1)" if lado == "left" else ""
    alto = y * 0.9 - (26 if pose == "lie" else -cab[1] + (24 if {"crown", "hat", "bun"} & set(marcas) else 14)) * k
    nome_ = f'<text x="{x * 1.6:.1f}" y="{max(4.5, alto):.1f}" class="n">{e(nome)}</text>' if a < 95 else ""
    return f'<g transform="translate({x * 1.6:.1f} {y * 0.9:.1f}) scale({k:.3f}){vira}{gira}" stroke="{cor}" fill="{cor}" stroke-linecap="round">{corpo}{face}</g>{nome_}'


def desenhar(t, cores, visual=None):
    """O esboço de um corte. Devolve o SVG de dentro e o que não deu para entender."""
    saida, erros = [], []
    for peca in [x.strip() for x in (t or "").split(";") if x.strip()]:
        tipo, *resto = peca.split()
        i = next((k for k, x in enumerate(resto) if re.fullmatch(r"-?\d+(\.\d+)?", x)), len(resto))
        nome, n, fim = " ".join(resto[:i]), [], []
        for x in resto[i:]:
            (n if re.fullmatch(r"-?\d+(\.\d+)?", x) and not fim else fim).append(x)
        n = [float(x) for x in n]
        quantos = {"person": 3, "box": 4, "oval": 4, "shade": 4, "line": 4, "arrow": 4}.get(tipo)
        if not quantos:
            erros.append(f"desenho '{tipo}' não existe. Use person, box, oval, line, shade ou arrow")
            continue
        if len(n) != quantos or (tipo in ("person", "box", "oval") and not nome):
            erros.append(f"'{peca}': {tipo} pede {'nome e ' if tipo in ('person', 'box', 'oval') else ''}{quantos} números")
            continue
        if tipo == "person":
            if ruins := [x for x in fim if x not in LADOS + POSES + ROSTOS + MARCAS_DE_GENTE]:
                erros.append(f"'{peca}': não conheço {', '.join(ruins)}. Lado: {', '.join(LADOS)}. Pose: {', '.join(POSES)}. Rosto: {', '.join(ROSTOS)}. Marca: {', '.join(MARCAS_DE_GENTE)}")
                continue
            de = lambda op, padrao: next((x for x in fim if x in op), padrao)
            cor = cores.setdefault(nome, CORES[len(cores) % len(CORES)])
            saida.append(pessoa(nome, *n, de(LADOS, "front"), de(POSES, "stand"), de(ROSTOS, ""), cor, [*(visual or {}).get(nome, []), *(x for x in fim if x in MARCAS_DE_GENTE)]))
            continue
        x, y, w, a = n[0] * 1.6, n[1] * 0.9, n[2] * 1.6, n[3] * 0.9
        if tipo == "line":
            saida.append(f'<line x1="{x:.1f}" y1="{y:.1f}" x2="{w:.1f}" y2="{a:.1f}" class="l"/>')
        elif tipo == "arrow":
            saida.append(f'<line x1="{x:.1f}" y1="{y:.1f}" x2="{w:.1f}" y2="{a:.1f}" class="s" marker-end="url(#seta)"/>')
        elif tipo == "shade":
            saida.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{a:.1f}" class="d"/>')
        else:
            forma = f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{a:.1f}" rx="1" class="b"/>' if tipo == "box" else f'<ellipse cx="{x + w / 2:.1f}" cy="{y + a / 2:.1f}" rx="{w / 2:.1f}" ry="{a / 2:.1f}" class="b"/>'
            saida.append(forma + f'<text x="{x + w / 2:.1f}" y="{min(88, y + (6 if a > 22 else a / 2 + 1.5)):.1f}" class="o">{e(nome)}</text>')
    return "".join(saida), erros


def camera(c):
    """A câmera se move com seta branca, na borda. O que anda na cena usa seta preta."""
    seta = lambda x, y, g: f'<path d="M-9 -2.5h10v-3l8 5.5l-8 5.5v-3h-10z" transform="translate({x} {y}) rotate({g})" class="c"/>'
    if c in ("in", "out"):
        g = 0 if c == "in" else 180
        return '<rect x="24" y="13.5" width="112" height="63" class="q"/>' + "".join(seta(x, y, a + g) for x, y, a in ((14, 9, 35), (146, 9, 145), (14, 81, -35), (146, 81, 215)))
    return {"pan-left": seta(80, 83, 180), "pan-right": seta(80, 83, 0), "tilt-up": seta(152, 45, -90), "tilt-down": seta(152, 45, 90), "follow": seta(80, 83, 0), "shake": seta(74, 83, 180) + seta(90, 83, 0)}.get(c, "")


def aparencia(q):
    """'- look: Rei crown apron; Ana bun' no topo do storyboard vale para todos os cortes."""
    r = {}
    for x in (q.get("look") or "").split(";"):
        p = x.split()
        i = next((k for k, y in enumerate(p) if y in MARCAS_DE_GENTE), len(p))
        if p:
            r[" ".join(p[:i])] = p[i:]
    return r


def quadro(c, cores, visual=None):
    return f'<svg viewBox="0 0 160 90" role="img" aria-label="{e(c.get("action", ""))}"><rect width="160" height="90" class="f"/>{desenhar(c.get("draw", ""), cores, visual)[0]}{camera(c.get("camera"))}</svg>'


def mapa(marcas):
    p, caminho = [], []
    for m in marcas:
        x, y = numero(m.get("x")) or 0, numero(m.get("y")) or 0
        k, w, a = m.get("kind"), numero(m.get("w")) or 10, numero(m.get("h")) or 10
        X, Y = x * 1.6, y * 0.9
        if k in ("start", "path", "exit"):
            caminho.append(f"{X:.1f},{Y:.1f}")
        if k == "block":
            p.insert(0, f'<rect x="{X:.1f}" y="{Y:.1f}" width="{w * 1.6:.1f}" height="{a * 0.9:.1f}" class="b"/><text x="{X + w * .8:.1f}" y="{Y + a * .45 + 1.5:.1f}" class="o">{e(m["mark"])}</text>')
        elif k in ("trigger", "danger"):
            p.append(f'<rect x="{X:.1f}" y="{Y:.1f}" width="{w * 1.6:.1f}" height="{a * 0.9:.1f}" class="{"t" if k == "trigger" else "p"}"/><text x="{X + 1.5:.1f}" y="{Y + 5:.1f}" class="o i">{e(m["mark"])}</text>'.replace(f'y="{Y + 5:.1f}" class="o i"', f'y="{Y + a * 0.9 - 1.8:.1f}" class="o i"'))
        elif k != "path":
            forma = {"start": f'<circle cx="{X:.1f}" cy="{Y:.1f}" r="3.4" class="v"/>', "exit": f'<path d="M{X - 3.5:.1f} {Y - 3.5:.1f}h7v7h-7z" class="x"/>', "person": f'<circle cx="{X:.1f}" cy="{Y:.1f}" r="3" class="g"/>', "item": f'<path d="M{X:.1f} {Y - 3.6:.1f}l3.6 3.6l-3.6 3.6l-3.6 -3.6z" class="g"/>'}.get(k, "")
            fora = "start" if X < 18 else "end" if X > 142 else "middle"
            p.append(forma + f'<text x="{max(3, X - 3) if fora == "start" else min(157, X + 3) if fora == "end" else X:.1f}" y="{Y + 8.5 if k == "exit" and Y < 78 else Y - 5:.1f}" class="o" style="text-anchor:{fora}">{e(m["mark"])}</text>')
    linha = f'<polyline points="{" ".join(caminho)}" class="w" marker-end="url(#seta)"/>' if len(caminho) > 1 else ""
    return f'<svg viewBox="0 0 160 90" role="img" aria-label="Mapa visto de cima"><rect width="160" height="90" class="f"/>{"".join(p[:sum("class=\"b\"" in x for x in p)])}{linha}{"".join(p[sum("class=\"b\"" in x for x in p):])}</svg>'


def curva(h):
    pts = [(c["scene"], numero(h["roteiros"].get(c["scene"], {}).get("tension"))) for c in h["cenas"]]
    if sum(bool(t) for _, t in pts) < 2:
        return ""
    passo = 720 / max(1, len(pts) - 1)
    xy = [(40 + i * passo, 170 - t * 28, s, int(t)) for i, (s, t) in enumerate(pts) if t]
    grade = "".join(f'<line x1="30" x2="770" y1="{170 - k * 28}" y2="{170 - k * 28}" class="gr"/><text x="14" y="{174 - k * 28}" class="ax">{k}</text>' for k in range(1, 6))
    return f'<svg viewBox="0 0 800 200" class="curva" role="img" aria-label="Tensão de 1 a 5 em cada cena">{grade}<polyline points="{" ".join(f"{x:.0f},{y:.0f}" for x, y, *_ in xy)}" class="cv"/>' + "".join(f'<a href="#{s}"><circle cx="{x:.0f}" cy="{y:.0f}" r="7" class="pt"/><text x="{x:.0f}" y="192" class="ax m">{e(s)}</text></a>' for x, y, s, _ in xy) + "</svg>"


# ---------- página

ESTILO = """
:root{--fundo:#faf8f4;--papel:#fff;--tinta:#24221f;--fraca:#6d675e;--linha:#ddd6ca;--acento:#a5452f;--quadro:#fdfcf9;--obj:#e4ddd0;--risco:#8b8375}
@media (prefers-color-scheme:dark){:root{--fundo:#1b1a18;--papel:#252320;--tinta:#ece7de;--fraca:#a69f93;--linha:#3d3933;--acento:#e58a6f}}
*{box-sizing:border-box}body{margin:0;background:var(--fundo);color:var(--tinta);font:17px/1.6 Georgia,'Times New Roman',serif}
main{max-width:1000px;margin:auto;padding:24px 16px 80px}h1{font-size:2rem;line-height:1.2;margin:.4em 0}h2{font-size:1.45rem;margin:2.4em 0 .4em;padding-top:.6em;border-top:2px solid var(--tinta)}h3{font-size:1.05rem;margin:1.6em 0 .4em}
p{max-width:68ch}.r{color:var(--fraca);font:14px/1.5 system-ui,sans-serif}nav{position:sticky;top:0;background:var(--fundo);border-bottom:1px solid var(--linha);padding:8px 16px;display:flex;gap:4px;overflow-x:auto;z-index:2;font:14px system-ui,sans-serif}
nav a{color:var(--tinta);text-decoration:none;padding:8px 10px;white-space:nowrap}nav a:hover{color:var(--acento)}
.t{overflow-x:auto}table{border-collapse:collapse;width:100%;font:14px/1.45 system-ui,sans-serif}th{text-align:left;color:var(--fraca);font-weight:600}td,th{padding:8px 10px;border-bottom:1px solid var(--linha);vertical-align:top}
.k{display:flex;flex-wrap:wrap;gap:4px 18px;padding:0;list-style:none}.fala{margin:.25em 0}.fala b{font-variant:small-caps}.fala i{color:var(--fraca);font-size:.86em}
.qs{display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:18px;margin:14px 0}.qd{background:var(--papel);border:1px solid var(--linha);padding:8px 8px 12px;font-size:15px;line-height:1.45}.qd p{margin:.4em 4px}
svg{display:block;width:100%;height:auto}.f{fill:var(--quadro);stroke:#24221f;stroke-width:.6}.mapa{max-width:640px;margin:14px 0}.b{fill:var(--obj);stroke:var(--risco);stroke-width:.7}.l{stroke:var(--risco);stroke-width:.9}.d{fill:#24221f;opacity:.28}
.s,.w{stroke:#24221f;stroke-width:1.5;fill:none}.w{stroke-dasharray:3 2}.c{fill:#fff;stroke:#24221f;stroke-width:.9}.q{fill:none;stroke:#24221f;stroke-width:.7;stroke-dasharray:3 2}
.n,.o{font:4.6px system-ui,sans-serif;text-anchor:middle;fill:#24221f}.o{font-size:4.2px}.i{text-anchor:start}.tr,.mapa .t{fill:#3f6fb5;fill-opacity:.16;stroke:#3f6fb5;stroke-width:.7;stroke-dasharray:2 1.5;overflow:visible}.p{fill:#c2513f;fill-opacity:.18;stroke:#c2513f;stroke-width:.7}.v{fill:#3d8b63}.x{fill:#24221f}.g{fill:#b8862b}
.curva{max-width:800px}.gr{stroke:var(--linha)}.ax{font:13px system-ui,sans-serif;fill:var(--fraca)}.m{text-anchor:middle}.cv{fill:none;stroke:var(--acento);stroke-width:3}.pt{fill:var(--acento)}
button{font:600 15px system-ui,sans-serif;background:var(--tinta);color:var(--fundo);border:0;padding:12px 18px;cursor:pointer;min-height:44px}button:focus-visible,a:focus-visible{outline:3px solid var(--acento);outline-offset:2px}
dialog{width:min(94vw,1000px);max-width:none;border:0;padding:0;background:#141312;color:#fff}dialog::backdrop{background:#000c}#leg{min-height:4.4em;padding:12px 16px;text-align:center;font:18px/1.4 system-ui,sans-serif}#leg small{color:#b8b1a5}.bt{display:flex;justify-content:space-between;align-items:center;padding:8px 12px;font:14px system-ui,sans-serif}.bt button{background:#fff;color:#141312}
@media print{nav,button{display:none}.qd{break-inside:avoid}}
"""
TOCAR = """
const D=document.querySelector('dialog'),T=D.querySelector('#tela'),L=D.querySelector('#leg'),N=D.querySelector('#num');let r=[];
function para(){r.forEach(clearTimeout);r=[]}D.addEventListener('close',para);
function toca(s,i=0){para();const q=[...document.querySelectorAll('#'+s+' .qd')];if(i>=q.length){D.close();return}
if(!D.open)D.showModal();const c=q[i];T.replaceChildren(c.querySelector('svg').cloneNode(true));N.textContent=s+', corte '+(i+1)+' de '+q.length;
const f=[...c.querySelectorAll('.fala')],ms=+c.dataset.ms,p=f.map(x=>x.dataset.p*1+1),soma=p.reduce((a,b)=>a+b,0);let t=0;L.textContent=f.length?'':(c.dataset.som||'');
f.forEach((x,k)=>{r.push(setTimeout(()=>{L.replaceChildren(Object.assign(document.createElement('small'),{textContent:x.dataset.q}),document.createElement('br'),x.dataset.t)},t));t+=ms*p[k]/soma});r.push(setTimeout(()=>toca(s,i+1),ms))}
document.querySelectorAll('[data-toca]').forEach(b=>b.onclick=()=>toca(b.dataset.toca));D.querySelector('button').onclick=()=>D.close();
"""


def marcado(t):
    """Só o Markdown que estas fichas usam: títulos, listas, negrito, parágrafos e tabelas."""
    negrito = lambda x: re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", e(x))
    saida, tab, par = [], [], []

    def fecha():
        if par:
            saida.append(f"<p>{negrito(' '.join(par))}</p>")
            par.clear()
        if tab:
            linhas = [[negrito(tela(c.strip())) for c in x.strip().strip("|").split("|")] for x in tab if not re.fullmatch(r"[|:\- ]+", x.strip())]
            saida.append('<div class="t"><table>' + "".join("<tr>" + "".join(f"<{'td' if i else 'th'}>{c}</{'td' if i else 'th'}>" for c in l) + "</tr>" for i, l in enumerate(linhas)) + "</table></div>")
            tab.clear()
    for x in t.splitlines():
        if x.lstrip().startswith("|"):
            if par:
                fecha()
            tab.append(x)
            continue
        if tab:
            fecha()
        if m := re.match(r"(#+) (.+)", x):
            fecha()
            saida.append(f"<h3>{negrito(m[2])}</h3>")
        elif x.startswith("- "):
            fecha()
            saida.append(f"<p>• {negrito(x[2:])}</p>")
        elif x.strip():
            par.append(x.strip())
        else:
            fecha()
    fecha()
    return "".join(saida)


def falas(h, ids):
    return "".join(f'<p class="fala" data-p="{len(x["text"].split())}" data-q="{e(x["speaker"])}" data-t="{e(x["text"])}"><b>{e(x["speaker"])}:</b> {e(x["text"])}<br><i>{e(x.get("context") or "")}</i></p>' for x in (h["falas"][i] for i in ids if i in h["falas"]))


def pagina(h):
    cores = {p["character"]: CORES[i % len(CORES)] for i, p in enumerate(h["personagens"])}
    t = h["texto"]
    titulo = topo(t).get("title") or (m[1] if (m := re.search(r"^# (.+)$", t, re.M)) else "História")
    antes = re.split(r"^\|", re.sub(r"^# .+$", "", t, count=1, flags=re.M), maxsplit=1, flags=re.M)[0]
    antes = re.sub(r"^#+ [^\n]*\s*\Z", "", antes.rstrip(), flags=re.M)
    antes = re.sub(r"^- title:.*$", "", antes, flags=re.M)
    cabeca, *resto = re.split(r"(?=^## )", antes, maxsplit=1, flags=re.M)
    antes = re.sub(r"^([^\s#|\-][^:\n]{1,40}:)(.*)$", r"\n**\1**\2\n", cabeca, flags=re.M) + "".join(resto)
    c = [f"<h1>{e(titulo)}</h1>", marcado(antes)]
    c.append('<h2 id="ritmo">Tensão e visão geral</h2>' + curva(h) + '<div class="t"><table><tr><th>Cena</th><th>Lugar e hora</th><th>O que muda</th><th>Nível</th><th>Minutos</th></tr>')
    for x in h["cenas"]:
        r = h["roteiros"].get(x["scene"], {})
        c.append(f'<tr><td><a href="#{e(x["scene"])}">{e(x["scene"])}</a></td><td>{e(r.get("place", "sem roteiro"))}<br><span class="r">dia {e(r.get("when", "?"))}</span></td><td>{e(x["before"])} → {e(x["after"])}</td><td>{e(tela(r.get("tier", "")))}</td><td>{e(r.get("minutes", ""))}</td></tr>')
    c.append("</table></div>")
    if h["biblia"]:
        c.append(f'<h2 id="mundo">Personagens e mundo</h2>{marcado(re.sub(r"^# .+$", "", h["biblia"], count=1, flags=re.M))}')
    for x in h["cenas"]:
        s, r, q = x["scene"], h["roteiros"].get(x["scene"]), h["quadros"].get(x["scene"])
        nome = re.search(r"^# (.+)$", r["_texto"], re.M)[1] if r and re.search(r"^# (.+)$", r["_texto"], re.M) else s
        c.append(f'<section id="{e(s)}"><h2>{e(nome)}</h2>')
        if not r:
            c.append('<p class="r">Ainda sem roteiro.</p></section>')
            continue
        c.append('<ul class="k r">' + "".join(f"<li>{e(rot)}: {e(tela(r.get(k, '')))}</li>" for k, rot in (("place", "Lugar"), ("when", "Dia"), ("who", "Quem"), ("control", "Controle"), ("trigger", "Começa quando"), ("exit", "Termina quando")) if r.get(k)) + "</ul>")
        corpo = re.split(r"^## ", r["_texto"], flags=re.M)[1:]
        for parte in corpo:
            if not re.search(r"^\|", parte, re.M):
                c.append(marcado("## " + parte))
        c.append("<h3>Passo a passo</h3>")
        for a in r["_acoes"]:
            faz = a.get("player does", "").strip(" -—")
            c.append(f'<p><b>{e(a["beat"])}.</b> {e(a.get("story shows", ""))}' + (f"<br><b>O jogador:</b> {e(faz)}" if faz else "") + (f'<br><span class="r">Som: {e(a["sound"])}</span>' if a.get("sound", "").strip(" -—") else "") + (f'<br><span class="r">Música: {e(a["music"])}</span>' if a.get("music", "").strip(" -—") else "") + f"</p>{falas(h, story.lista(a.get('lines')))}")
        if r["_mapa"]:
            c.append(f'<h3>Mapa</h3><div class="mapa">{mapa(r["_mapa"])}</div>' + "".join(f'<p class="r">{e(m["mark"])}: {e(m["note"])}</p>' for m in r["_mapa"] if m.get("note")))
        if q:
            fps, _ = ritmo(q)
            c.append(f'<h3>Storyboard</h3><button data-toca="{e(s)}">Assistir</button><p class="r">Seta preta: quem anda. Seta branca: a câmera.</p><div class="qs">')
            for k in q["_cortes"]:
                dur = tempo(k.get("time"), fps) or 2
                c.append(f'<div class="qd" data-ms="{round(dur * 1000)}" data-som="{e(k.get("sound", ""))}">{quadro(k, cores, aparencia(q))}<p class="r">{e(k["cut"])} · {e(tela(k.get("size", "")))}, {e(tela(k.get("angle", "")))}, {e(tela(k.get("camera", "")))} · {dur:.1f} s</p><p>{e(k.get("action", ""))}</p>{falas(h, story.lista(k.get("lines")))}' + (f'<p class="r">Som: {e(k["sound"])}</p>' if k.get("sound", "").strip(" -—") else "") + (f'<p class="r">Música: {e(k["music"])}</p>' if k.get("music", "").strip(" -—") else "") + "</div>")
            c.append("</div>")
        if r["_quando"]:
            rot = {"fails": "falhar", "waits": "ficar parado", "explores": "explorar", "leaves": "sair", "skips": "pular", "reloads": "carregar o save"}
            c.append("<h3>E se o jogador…</h3>" + "".join(f'<p><b>{rot.get(w["when"].lower(), e(w["when"]))}:</b> {e(re.sub(r"[ ,(]*" + ID + r"[),]*", "", w.get("happens", "")))}</p>{falas(h, citadas(h, w.get("happens")))}' for w in r["_quando"]))
        c.append("</section>")
    nav = '<a href="#ritmo">Visão geral</a>' + ('<a href="#mundo">Mundo</a>' if h["biblia"] else "") + "".join(f'<a href="#{e(x["scene"])}">{e(x["scene"])}</a>' for x in h["cenas"])
    return f"""<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{e(titulo)}</title><style>{ESTILO}</style></head><body>
<svg width="0" height="0" style="position:absolute"><defs><marker id="seta" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" orient="auto"><path d="M0 0l10 5l-10 5z" fill="#24221f"/></marker></defs></svg>
<nav>{nav}</nav><main>{"".join(c)}</main><dialog><div class="bt"><span id="num"></span><button>Fechar</button></div><div id="tela"></div><div id="leg"></div></dialog><script>{TOCAR}</script></body></html>"""


# ---------- modelos

CENA = """# {s}: ___

- tier: simple
- control: play
- place:
- when: 1
- who:
- tension: 2
- minutes: 3
- trigger:
- exit:
- reads:
- writes:
- status: draft

## Plot

## Beats
| Beat | Player does | Story shows | Lines | Sound | Seconds |
|---|---|---|---|---|---|
| B1 | | | | | 20 |

## What if the player
| When | Happens |
|---|---|
{q}

## Knowledge
| Fact | Learned by | Used by |
|---|---|---|

## Map
| Mark | Kind | X | Y | W | H | Note |
|---|---|---|---|---|---|---|
"""
QUADROS = """# {s}: storyboard

- look:
- fps: 24
- speech: 2.5

| Cut | Size | Angle | Camera | Draw | Action | Lines | Sound | Time | Out |
|---|---|---|---|---|---|---|---|---|---|
| 1 | wide | eye | fix | | | | | 3 | cut |
"""


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    ch, ov, bu, ne = (s.add_parser(x) for x in ("check", "overview", "build", "new"))
    ne.add_argument("tipo", choices=["scene", "storyboard"])
    ne.add_argument("cena")
    bu.add_argument("--output", dest="saida")
    for x in (ch, ov, bu):
        x.add_argument("--episode", dest="episodio", help="só este episódio")
    for x in (ch, ov, bu, ne):
        x.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    h = ler(a.raiz)
    if a.acao == "new":
        if a.cena not in [c["scene"] for c in h["cenas"]]:
            sys.exit(f"Erro: {a.cena} não está em nenhuma tabela de cenas.")
        f = h["de"][a.cena] / ("scenes" if a.tipo == "scene" else "storyboards") / f"{a.cena}.md"
        if f.exists():
            sys.exit(f"Erro: {f} já existe.")
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text((CENA if a.tipo == "scene" else QUADROS).format(s=a.cena, q="\n".join(f"| {x} | |" for x in SITUACOES)), encoding="utf-8", newline="\n")
        print(f)
    elif a.acao == "overview":
        h = so_um(h, a.episodio) if a.episodio else h
        for c in h["cenas"]:
            r = h["roteiros"].get(c["scene"], {})
            t = int(numero(r.get("tension")) or 0)
            print(f"{c['scene']:<5} {'#' * t:<5} {r.get('minutes', '-'):>4} min  {r.get('tier', '-'):<8} {sum(x.get('scene') == c['scene'] for x in h['falas'].values()):>3} falas  {'storyboard' if c['scene'] in h['quadros'] else '-':<10}  dia {r.get('when', '?')}, {r.get('place', 'sem roteiro')}")
        soma = sum(numero(r.get("minutes")) or 0 for r in h["roteiros"].values())
        print(f"\n{len(h['roteiros'])} de {len(h['cenas'])} cenas com roteiro, {soma:.0f} min, {len(h['falas'])} falas, {palavras(h, h['falas'])} palavras, {len({r.get('place') for r in h['roteiros'].values()})} lugares")
    else:
        erros, avisos = conferir(h)
        if a.episodio:  # confere tudo, porque um fato pode vir de antes, e mostra só o que é dele
            h = so_um(h, a.episodio)
            erros, avisos = ([x for x in xs if f"{a.episodio}-" in x or f"episodes/{a.episodio} " in x] for xs in (erros, avisos))
        for x in erros:
            print(f"Erro: {x}")
        for x in avisos:
            print(f"Aviso: {x}")
        if a.acao == "build":
            f = pathlib.Path(a.saida) if a.saida else (h["pasta"] / "episodes" / a.episodio if a.episodio else h["pasta"]) / "storybook.html"
            f.write_text(pagina(h), encoding="utf-8", newline="\n")
            print(f"Página em {f}" + (f", com {len(erros)} erro(s) para corrigir" if erros else ""))
        elif erros:
            sys.exit(1)
        else:
            print(f"Tudo combina: {len(h['roteiros'])} de {len(h['cenas'])} cena(s) com roteiro, {len(h['quadros'])} storyboard(s). Se é boa, só lendo e testando.")


if __name__ == "__main__":
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    main()

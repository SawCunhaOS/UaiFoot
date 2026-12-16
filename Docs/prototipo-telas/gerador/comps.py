"""Componentes do protótipo: shell, cartões, chips, tabelas, campo."""
from ui import *

W, H = 1440, 900
RED_T = "#fca5a5"  # vermelho para texto sobre fundo escuro (o RED puro dá 4,3:1 em SURF2)
GK = "#d1d5db"     # goleiro: cor neutra, com a borda da cor do time (P3)
OUT_ = "#fb923c"   # despesas: laranja, distinto do azul das receitas (não depende de verde/vermelho)

ICONS = {
    "Início": "M3 11 L12 4 L21 11 M5 10 V20 H19 V10",
    "Caixa de entrada": "M3 13 L6 5 H18 L21 13 V19 H3 Z M3 13 H8 L9.5 15.5 H14.5 L16 13 H21",
    "Calendário": "M4 6 H20 V20 H4 Z M4 10 H20 M8 3 V7 M16 3 V7",
    "Elenco": "M9 11 A3.5 3.5 0 1 0 9 4 A3.5 3.5 0 1 0 9 11 M3 20 C3 15 15 15 15 20 M16 4.5 A3 3 0 0 1 16 10.5 M18 14.5 C20 15.5 21 17 21 20",
    "Tática": "M4 4 H20 V20 H4 Z M4 12 H20 M9.5 12 A2.5 2.5 0 1 0 14.5 12 A2.5 2.5 0 1 0 9.5 12",
    "Partidas": "M12 3 A9 9 0 1 0 12 21 A9 9 0 1 0 12 3 M12 8 L15.5 10.5 L14 14.5 H10 L8.5 10.5 Z",
    "Treinos & Base": "M6 8 V16 M3 10 V14 M18 8 V16 M21 10 V14 M6 12 H18",
    "Finanças": "M16 7 C15 5 9 5 9 8 C9 11 16 10.5 16 14.5 C16 18 9.5 18 8 16 M12 4 V20",
    "Meu clube": "M12 3 L20 6 V12 C20 16.5 16.5 19.5 12 21 C7.5 19.5 4 16.5 4 12 V6 Z",
    "Contratações": "M4 8 H18 M14 4 L18 8 L14 12 M20 16 H6 M10 12 L6 16 L10 20",
    "Clubes": "M4 4 H10 V10 H4 Z M14 4 H20 V10 H14 Z M4 14 H10 V20 H4 Z M14 14 H20 V20 H14 Z",
    "Feed": "M4 6 H20 M4 12 H20 M4 18 H14",
    "Competições": "M7 4 H17 V9 C17 12 14.5 14 12 14 C9.5 14 7 12 7 9 Z M7 6 H4 C4 9 5.5 10 7 10 M17 6 H20 C20 9 18.5 10 17 10 M12 14 V18 M8 20 H16",
    "Técnicos": "M12 11 A4 4 0 1 0 12 3 A4 4 0 1 0 12 11 M4 21 C4 15 20 15 20 21",
    "Seleção": "M5 21 V4 M5 4 H17 L15 8 L17 12 H5",
    "Carreira": "M4 20 H20 M6 16 L10 11 L13 14 L19 7 M15 7 H19 V11",
    "Saves": "M5 4 H16 L20 8 V20 H5 Z M8 4 V9 H15 V4 M8 20 V14 H16 V20",
    "Configurações": "M12 9 A3 3 0 1 0 12 15 A3 3 0 1 0 12 9 M12 2 V5 M12 19 V22 M2 12 H5 M19 12 H22 M4.9 4.9 L7 7 M17 17 L19.1 19.1 M4.9 19.1 L7 17 M17 7 L19.1 4.9",
    "Sair": "M10 4 H5 V20 H10 M14 8 L18 12 L14 16 M18 12 H9",
    "Mais": "M5 12 H5.1 M12 12 H12.1 M19 12 H19.1",
    "Buscar": "M11 4 A7 7 0 1 0 11 18 A7 7 0 1 0 11 4 M16 16 L21 21",
}


def icon(name, color=MUTED, s=16):
    return Shape("icon", s, s, None, color, 1.8, extra=ICONS[name])


def T(s, size=13, weight=400, color=TEXT, **k):
    return Text(s, size, weight, color, **k)


def M(s, size=12, **k):
    return Text(s, size, 400, MUTED, **k)


def B(s, size=13, color=TEXT, **k):
    return Text(s, size, 700, color, **k)


def label(s, color=MUTED):
    return Text(s, 11, 700, color, upper=True, ls=0.8)


def sp(w=None, h=None):
    """Espaçador: sem medida estica no eixo principal."""
    b = Box(w=w if w is not None else "fill", h=h if h is not None else "fill")
    return b


def hsp():
    return Box(w="fill", h=1)


def vsp():
    return Box(w=1, h="fill")


def row(*c, gap=10, align="center", **k):
    return Box(*c, d="h", gap=gap, align=align, **k)


def col(*c, gap=8, **k):
    return Box(*c, d="v", gap=gap, **k)


def card(*c, title=None, action=None, w="fill", h=None, pad=18, gap=12, fill=SURF, accent=None, **k):
    head = None
    if title:
        head = row(B(title, 15), hsp(), action, w="fill") if action else B(title, 15)
    return Box(*( [head] if head else []), *c, d="v", w=w, h=h, pad=pad, gap=gap, fill=fill,
               stroke=accent or BORDER, r=10, **k)


def chip(s, color=ACC, solid=False, size=11):
    if solid:
        return Box(Text(s, size, 700, BG), d="h", pad=(3, 8), fill=color, r=5)
    tc = RED_T if color == RED else color
    return Box(Text(s, size, 700, tc), d="h", pad=(3, 8), fill=dim(color, 0.15), r=5)


def toggle_chip(s, on=True):
    """Opção liga/desliga: ligada tem ✓ e fundo; desligada, borda tracejada (P13c)."""
    if on:
        return Box(Text("✓ " + s, 12, 700, ACC), d="h", pad=(4, 9), fill=dim(ACC, 0.15), stroke=dim(ACC, 0.5), r=6)
    return Box(Text(s, 12, 500, MUTED), d="h", pad=(4, 9), stroke=MUTED, dash=True, r=6)


def kbd(s):
    return Box(Text(s, 11, 600, MUTED), d="h", pad=(1, 5), stroke=BORDER, r=4)


def btn(s, kind="sec", key=None, w=None, size=13, h=34, off=False):
    fill, color, stroke = {
        "pri": (ACC, BG, None), "sec": (SURF3, TEXT, None), "ghost": (None, MUTED, BORDER),
        "warn": (AMBER, BG, None), "danger": (dim(RED, 0.15), RED, dim(RED, 0.4)),
    }[kind]
    kids = [Text(s, size, 700 if kind in ("pri", "warn") else 600, color)]
    if key:
        kids.append(Box(Text(key, 11, 600, color if kind in ("pri", "warn") else MUTED), d="h", pad=(1, 5),
                        stroke=dim(BG, 0.3) if kind in ("pri", "warn") else BORDER, r=4))
    return Box(*kids, d="h", gap=8, pad=(0, 14), h=h, w=w, fill=fill, stroke=stroke, r=7, align="center",
               justify="center", op=0.4 if off else None)


def seg(options, active=0, size=12, keys=None):
    kids = []
    for i, o in enumerate(options):
        on = i == active
        k = Text(keys[i], 11, 700, dim(BG, 0.75) if on else MUTED) if keys else None
        kids.append(Box(Text(o, size, 700 if on else 500, BG if on else MUTED), k, d="h", gap=6, pad=(6, 12),
                        fill=ACC if on else None, r=6, align="center"))
    return Box(*kids, d="h", gap=2, pad=3, fill=SURF, stroke=BORDER, r=8, align="center")


def tabs(options, active=0):
    kids = []
    for i, o in enumerate(options):
        on = i == active
        kids.append(Box(Text(o, 13, 700 if on else 500, TEXT if on else MUTED), d="v", pad=(10, 4),
                        sides="b" if on else None, stroke=ACC if on else None))
    return Box(row(*kids, gap=22, align="end"), d="v", w="fill", sides="b", stroke=BORDER)


def bar(frac, color=ACC, w=80, h=6):
    return Abs(w, h, [(0, 0, Shape("rect", w, h, SURF3, r=h / 2)),
                      (0, 0, Shape("rect", max(h, w * frac), h, color, r=h / 2))])


def bar_fill(frac, color=ACC, h=8, total=300):
    return bar(frac, color, total, h)


def crest(c1, c2="#ffffff", s=28, txt=None):
    items = [(0, 0, Shape("circle", s, s, c1, c2, max(1.5, s / 16)))]
    if txt:
        items.append((0, s * 0.27, Text(txt, s * 0.34, 800, c2, w=s, align="c", h=s * 0.46, deco=True)))
    return Abs(s, s, items)


def shirt(c, s=44, stroke="#ffffff", sw=2):
    return Shape("shirt", s * 48 / 44, s, c, stroke, sw)


def kv(k, v, vcolor=TEXT, w="fill"):
    return row(M(k, 13), hsp(), Text(v, 13, 600, vcolor), w=w)


def stat(lbl, value, sub=None, color=TEXT, w="fill"):
    # sub sempre presente (vazio se for o caso) para os cartões de uma linha terem a mesma altura (P28)
    return card(label(lbl), Text(value, 24, 800, color), M(sub or " "), w=w, gap=6, pad=16)


def table(cols, rows, highlight=None, row_h=36, zebra=True, head=True, sel=None, sort=None, scroll=None):
    """cols: [(titulo, largura|None, align)], rows: [[cel...]] (str ou Node).
    sort: índice da coluna ordenada (seta ▼). scroll: (mostrando, total) desenha a rolagem visível."""
    out = []
    if head:
        hc = []
        for j, (t, w, a) in enumerate(cols):
            on = sort == j and t
            tt = Text(t + (" ▼" if on else ""), 11, 700, TEXT if on else MUTED, upper=True, ls=0.6)
            hc.append(Box(tt, w=w if w else "fill", d="h", justify={"l": "start", "c": "center", "r": "end"}[a]))
        out.append(row(*hc, gap=12, pad=(0, 10), h=30, w="fill", sides="b", stroke=BORDER))
    for i, r in enumerate(rows):
        cells = []
        for (t, w, a), v in zip(cols, r):
            n = Text(v, 13, 400, TEXT) if isinstance(v, str) else v
            jus = {"l": "start", "c": "center", "r": "end"}[a]
            cells.append(Box(n, d="h", w=w if w else "fill", justify=jus, align="center"))
        fill = None
        stroke = None
        if highlight == i:
            fill = dim(ACC, 0.13)
        elif sel == i:
            fill = dim(ACC, 0.13); stroke = dim(ACC, 0.4)
        elif zebra and i % 2 == 1:
            fill = dim("#ffffff", 0.025)
        out.append(row(*cells, gap=12, pad=(0, 10), h=row_h, w="fill", fill=fill, r=6, stroke=stroke))
    if not scroll:
        return col(*out, gap=0, w="fill")
    shown, total = scroll
    return scroll_wrap(col(*out, gap=0, w="fill"), shown, total, f"mostrando {shown} de {total}")


def scroll_wrap(body, shown, total, note=None, fill=SURF):
    """Rolagem visível (P1): degradê na borda com mais conteúdo, barra de 6 px e rodapé "mostrando N de M"."""
    frac = max(0.12, min(1, shown / total))
    track = Box(Box(w=6, h=int(240 * frac), fill=MUTED, r=3), d="v", w=6, h="fill", fill=SURF3, r=3)
    foot = col(Shape("fade", 10, 22, fill), row(M(note or "", 11), hsp(), M("role para ver mais ↓", 11), w="fill", pad=(0, 10)), gap=0, w="fill")
    foot.children[0].w = "fill"
    return row(col(body, foot, gap=0, w="fill"), track, gap=8, w="fill", align="start")


def pos_chip(p):
    color = {"GOL": AMBER, "LD": BLUE, "LE": BLUE, "ZAG": BLUE, "VOL": ACC, "MC": ACC, "MEI": ACC,
             "PE": RED, "PD": RED, "CA": RED, "ATA": RED, "SA": RED}.get(p, MUTED)
    color = RED_T if color == RED else color
    return Box(Text(p, 11, 800, color, w=28, align="c"), d="h", pad=(2, 4), fill=dim(color, 0.14), r=4)


def force(n, better=False):
    """Força do jogador. Borda verde e ▲ só quando é melhor que o seu titular na posição (P13d)."""
    if better:
        return Box(Text(f"{n}▲", 12, 800, ACC, w=30, align="c"), d="h", pad=(2, 4), stroke=dim(ACC, 0.6), r=4)
    return Box(Text(str(n), 12, 800, TEXT, w=22, align="c"), d="h", pad=(2, 4), stroke=BORDER, r=4)


def tag(s, color):
    return Box(Text(s, 11, 800, BG, w=10, align="c"), d="h", pad=(1, 3), fill=color, r=8)


NAV = [
    ("PRINCIPAL", [("Início", "H"), ("Caixa de entrada", "I"), ("Calendário", "C")]),
    ("TIME", [("Elenco", "E"), ("Tática", "A"), ("Partidas", "P"), ("Treinos & Base", "R"), ("Finanças", "F"),
              ("Meu clube", "M"), ("Contratações", "J")]),
    ("MUNDO", [("Clubes", "B"), ("Feed", "N"), ("Competições", "T"), ("Técnicos", "O")]),
    ("GESTÃO", [("Seleção", "L"), ("Carreira", "K")]),
    ("SISTEMA", [("Saves", "V"), ("Configurações", "G")]),
]


INBOX_PENDING = 5  # fonte única: itens da Caixa sem resposta (selo, aba e Início mostram o mesmo número)


def sidebar(active, focus=None):
    kids = [col(row(Text("UaiFoot", 19, 800, ACC), Text("1.0", 12, 700, MUTED), gap=6, align="end"),
                M("Temporada 2027", 12), gap=2, pad=(0, 8)), sp(h=6)]
    for grp, items in NAV:
        kids.append(Box(Text(grp, 11, 700, MUTED, ls=1), pad=(8, 10, 3, 10)))
        for name, key in items:
            on = name == active
            badge = chip(str(INBOX_PENDING), AMBER, True, 11) if name == "Caixa de entrada" else None
            kids.append(Box(icon(name, ACC if on else MUTED), Text(name, 13, 600 if on else 400, TEXT if on else MUTED), hsp(), badge,
                            Text(key, 11, 600, MUTED), d="h", gap=7, w="fill", h=28, pad=(0, 8),
                            align="center", fill=dim(ACC, 0.13) if on else None, r=6,
                            sides="l" if on else None, stroke=ACC if on else None))
    kids += [vsp(), col(btn("Salvar", "ghost", "F5", w="fill", size=12, h=30),
                        Box(icon("Sair", MUTED, 14), Text("Sair ao título", 12, 600, MUTED), hsp(), Text("Ctrl+Q", 11, 600, MUTED),
                            d="h", gap=8, w="fill", h=30, pad=(0, 10), align="center", r=6), gap=4, w="fill")]
    return Box(*kids, d="v", w=210, h="fill", pad=(16, 10), fill=SURF, sides="r", stroke=BORDER, gap=0)


def topbar(next_txt="Próximo: Casa vs União Zanto · 11/01", adv="Avançar", back=True, date="Sex, 02/01/2027", noclub=False, adv_off=False):
    """adv_off: botão principal desabilitado (ex.: escalação inválida trava o Apito inicial); o motivo vai numa dica."""
    day_off = adv in ("Apito inicial", "Continuar", "Começar 2028")
    if noclub:
        ident = [Abs(30, 30, [(0, 0, Shape("circle", 30, 30, SURF3, BORDER, 1)), (0, 8, Text("S", 12, 800, MUTED, w=30, align="c", h=14))]),
                 col(B("Samuel · sem clube", 14), M(date, 11), gap=0)]
        nxt, money = None, None
    else:
        ident = [crest(HOME, "#ffffff", 30, "GB"), col(B("Grêmio Bagadal", 14), M(date, 11), gap=0)]
        nxt = Box(Text(next_txt, 12, 600, TEXT), d="h", pad=(7, 12), fill=SURF2, r=7, stroke=BORDER) if next_txt else None
        money = Box(Text("Saldo R$ 727 mil", 12, 600, TEXT), d="h", pad=(7, 12), r=7, stroke=BORDER)
    return row(
        btn("‹ Voltar", "ghost", size=12, h=30) if back else None,
        *ident, nxt,
        hsp(),
        money,
        btn("+1 dia", "sec", "D", size=12, off=day_off),
        btn(adv, "pri", "Espaço", off=adv_off),
        Box(Text("?", 13, 700, MUTED, w=12, align="c"), d="h", pad=(8, 9), r=7, stroke=BORDER),
        gap=12, w="fill", h=60, pad=(0, 24), fill=SURF, sides="b", stroke=BORDER)


def page_head(title, sub=None, right=None):
    return row(col(Text(title, 24, 800, TEXT), M(sub, 13) if sub else None, gap=3), hsp(), right, w="fill",
               align="end")


def screen(active, *content, gap=18, title=None, sub=None, right=None, adv="Avançar", next_txt=None, h=H, date=None,
           noclub=False, crumb=None, adv_off=False):
    head = page_head(title, sub, right) if title else None
    cr = row(*sum([[Text(c, 12, 600, MUTED if i < len(crumb) - 1 else TEXT), Text("›", 12, 600, MUTED) if i < len(crumb) - 1 else None]
                   for i, c in enumerate(crumb)], []), gap=6) if crumb else None
    main = Box(cr, head, *content, d="v", w="fill", h="fill", pad=(22, 28, 24, 28), gap=gap)
    kw = {"next_txt": next_txt} if next_txt is not None else {}
    if date:
        kw["date"] = date
    tb = topbar(adv=adv, noclub=noclub, adv_off=adv_off, **kw)
    return Box(sidebar(active), Box(tb, main, d="v", w="fill", h="fill"), d="h", w=W, h=h)


def overlay(base_nodes, modal, mw=560):
    """Escurece a tela e centraliza o modal."""
    return base_nodes, modal, mw


# ---------------------------------------------------------------- campo

PITCH = "#2a6338"; STRIPE = "#2d6b3c"; LINE = "#ffffff59"


def pitch_v(w, h, players, crest_c=None):
    """Campo vertical (gol próprio embaixo). players: [(cx%, cy%, node)]."""
    it = []
    n = 7
    for i in range(n):
        if i % 2 == 0:
            it.append((0, h * i / n, Shape("rect", w, h / n + 0.5, STRIPE)))
    m = 10
    it += [(m, m, Shape("rect", w - 2 * m, h - 2 * m, None, LINE, 2)),
           (m, h / 2 - 1, Shape("rect", w - 2 * m, 2, LINE)),
           (w / 2 - h * 0.085, h / 2 - h * 0.085, Shape("circle", h * 0.17, h * 0.17, None, LINE, 2)),
           (w * 0.21, m, Shape("rect", w * 0.58, h * 0.14, None, LINE, 2)),
           (w * 0.21, h - m - h * 0.14, Shape("rect", w * 0.58, h * 0.14, None, LINE, 2)),
           (w * 0.37, m, Shape("rect", w * 0.26, h * 0.055, None, LINE, 2)),
           (w * 0.37, h - m - h * 0.055, Shape("rect", w * 0.26, h * 0.055, None, LINE, 2))]
    for cx, cy, node in players:
        nw, nh = size_of(node)
        it.append((w * cx - nw / 2, h * cy - nh / 2, node))
    return Abs(w, h, [(0, 0, Shape("rect", w, h, PITCH, r=8))] + it)


def pitch_h(w, h, players, crests=()):
    it = []
    n = 8
    for i in range(n):
        if i % 2 == 0:
            it.append((w * i / n, 0, Shape("rect", w / n + 0.5, h, STRIPE)))
    for cx, c in crests:
        it.append((w * cx - 55, h / 2 - 55, Shape("circle", 110, 110, dim(c, 0.3), "#ffffff26", 4)))
    m = 10
    it += [(m, m, Shape("rect", w - 2 * m, h - 2 * m, None, LINE, 2)),
           (w / 2 - 1, m, Shape("rect", 2, h - 2 * m, LINE)),
           (w / 2 - h * 0.11, h / 2 - h * 0.11, Shape("circle", h * 0.22, h * 0.22, None, LINE, 2)),
           (m, h * 0.25, Shape("rect", w * 0.13, h * 0.5, None, LINE, 2)),
           (w - m - w * 0.13, h * 0.25, Shape("rect", w * 0.13, h * 0.5, None, LINE, 2)),
           (m, h * 0.375, Shape("rect", w * 0.05, h * 0.25, None, LINE, 2)),
           (w - m - w * 0.05, h * 0.375, Shape("rect", w * 0.05, h * 0.25, None, LINE, 2))]
    for cx, cy, node in players:
        nw, nh = size_of(node)
        it.append((w * cx - nw / 2, h * cy - nh / 2, node))
    return Abs(w, h, [(0, 0, Shape("rect", w, h, PITCH, r=8))] + it)


def cond_color(pct, injured=False):
    """Cor da condição física (%), a mesma nas listas e nas camisas: ≥ 86 verde, 66 a 85 âmbar, ≤ 65 ou lesionado vermelho."""
    if injured or pct <= 65:
        return RED_T
    return ACC if pct >= 86 else AMBER


def stats_pill(cond, force_, injured=False):
    """Segunda linha da camisa (pedido do usuário, 16/12/2026): condição e força, "92% · 74", sempre em fundo escuro
    para a cor da condição ler igual no gramado, na etiqueta verde do escolhido e na vermelha do lesionado."""
    c = Text("lesão" if injured else f"{cond}%", 11, 700, cond_color(cond, injured))
    return Box(c, Text("·", 11, 700, MUTED), Text(str(force_), 11, 700, TEXT), d="h", gap=3, h=15, pad=(0, 6), fill="#0f1512e6", r=7, align="center")


def player_token(num, name, color=HOME, stroke="#ffffff", gk=False, badges=(), status=None, sel=False, s=40,
                 name_fill=None, name_color=TEXT, show_name=True, fit=None, stats=None, tw=None):
    """Camisa com número, nome numa etiqueta e marcadores (C, F, P, E, pendurado, lesão).
    fit: (classe, perda%) de quem joga fora da posição natural; desenha a perda num selo sob o nome (fit_badge).
    stats: (condição %, força) desenha a segunda linha "92% · 74" sob o nome (stats_pill); a força é a efetiva.
    tw: largura da etiqueta + 12; o padrão (92) é o da Tática em 1440, os campos menores passam um valor menor."""
    tw = tw or 92
    c = GK if gk else color
    st = color if gk else stroke
    if status == "lesao":
        st = RED
    numc = BG if gk else "#ffffff"
    sw = s * 48 / 44
    items = []
    if sel:
        items.append(((tw - sw) / 2 - 6, -6, Shape("rect", sw + 12, s + 12, None, ACC, 3, r=10)))
    items += [((tw - sw) / 2, 0, shirt(c, s, st, 3 if (status == "lesao" or gk) else 2)),
              ((tw - sw) / 2, s * 0.32, Text(str(num), s * 0.36, 800, numc, w=sw, align="c", h=s * 0.5))]
    lf = name_fill or (RED if status == "lesao" else (ACC if sel else "#0f1512d9"))
    lc = BG if (status == "lesao" or sel) else name_color
    if show_name or sel:
        items.append((6, s + 4, Box(Text(name, 11, 700, lc), d="h", w=tw - 12, h=18, fill=lf, r=9,
                                    justify="center", align="center")))
    below = s + (24 if (show_name or sel) else 4)
    if stats:
        sp_ = stats_pill(*stats, injured=status == "lesao")
        pw, _ = size_of(sp_)
        items.append(((tw - pw) / 2, below, sp_))
        below += 17
    if fit and fit[0] != "natural":
        fb = fit_badge(*fit)
        fw, _ = size_of(fb)
        items.append(((tw - fw) / 2, below, fb))
    bx = (tw - sw) / 2 - 8
    for b in badges:
        colr = AMBER if b == "C" else BLUE
        items.append((bx, -5, Box(Text(b, 11, 800, BG, w=10, align="c"), d="h", pad=(1, 3), fill=colr, r=8,
                                  stroke=BG, sw=1.5)))
        bx -= 17
    if status == "pendurado":
        items.append(((tw + sw) / 2 + 1, -4, Shape("rect", 10, 14, AMBER, BG, 1.5, r=2)))
    if status == "lesao":
        items.append(((tw + sw) / 2 - 2, -6, Box(Text("+", 11, 800, BG, w=10, align="c"), d="h", pad=(1, 3),
                                                  fill=RED, r=8)))
    return Abs(tw, s + 24 + (17 if stats else 0), items)


def disc(color, stroke="#ffffff", s=26, num=None, numc="#ffffff", gk_of=None, card=None):
    """Disco do jogador no campo ao vivo. gk_of: cor do time do goleiro (neutro + contorno duplo, P3).
    card: 'CA' desenha o cartão amarelo no disco (P14)."""
    if gk_of:
        items = [(-3, -3, Shape("circle", s + 6, s + 6, None, gk_of, 2.5)), (0, 0, Shape("circle", s, s, GK, BG, 1.5))]
        numc = BG
    else:
        items = [(0, 0, Shape("circle", s, s, color, stroke, 2))]
    if num is not None:
        items.append((0, s * 0.2, Text(str(num), 11, 800, numc, w=s, align="c", h=s * 0.6)))
    if card:
        items.append((s - 6, -4, Shape("rect", 8, 11, AMBER if card == "CA" else RED, BG, 1, r=1.5)))
    return Abs(s, s, items)


def toast(title, sub=None, kind="ok", undo=True):
    """Retorno de ação (P2): canto inferior direito, acima de qualquer modal; sucesso ou erro."""
    c = ACC if kind == "ok" else RED
    mark = "✓" if kind == "ok" else "!"
    return Box(Abs(22, 22, [(0, 0, Shape("circle", 22, 22, dim(c, .2), c, 1.5)), (0, 3, Text(mark, 12, 800, RED_T if kind != "ok" else c, w=22, align="c", h=16))]),
               col(T(title, 13, 700), M(sub, 12) if sub else None, gap=2, w="fill"),
               Text("Desfazer", 12, 700, ACC) if undo else Text("Tentar de novo", 12, 700, ACC),
               d="h", gap=10, w=380, pad=(12, 14), fill=SURF3, stroke=dim(c, .5), r=10, shadow=True, align="center")


# ---------------------------------------------------------------- encaixe de posição (telas 47 a 49)
# Componente novo (frente D, 16/12/2026): a classe de encaixe da matriz de Docs/regras-posicoes-taticas.md §3.1.
# Cor + nome da classe + perda: a cor nunca é o único sinal. Natural não ganha selo (o normal não chama atenção).
FIT = {"natural": ("Natural", ACC), "boa": ("Boa", ACC), "aceitavel": ("Aceitável", AMBER),
       "ruim": ("Ruim", RED), "emergencia": ("Emergência", RED)}


def fit_chip(cls, loss=0):
    """Chip da classe de encaixe para tabelas: "Boa · −10%". Emergência é sólido (proibido fora do gol vazio)."""
    name, c = FIT[cls]
    return chip(name if not loss else f"{name} · −{loss}%", c, solid=cls == "emergencia")


def fit_badge(cls, loss):
    """Selo curto para o campo: só a perda ("−15%"), na cor da classe, com contorno escuro para ler sobre o gramado."""
    _, c = FIT[cls]
    solid = cls in ("ruim", "emergencia")
    tc = BG if solid else (RED_T if c == RED else c)
    return Box(Text(f"−{loss}%", 11, 800, tc), d="h", pad=(1, 6), fill=c if solid else "#0f1512e6", stroke=c, sw=1.5, r=8)


def notice_box(title, sub=None, *actions, color=RED, mark="!"):
    """Aviso em linha (mesmo desenho da confirmação do "Excluir save", tela 22): ícone, título, motivo e ações."""
    tc = RED_T if color == RED else color
    return Box(row(Text(mark, 14, 800, tc, w=10, align="c"), col(T(title, 13, 700), M(sub, 12) if sub else None, gap=2, w="fill"), *actions, gap=10, w="fill"),
               d="v", w="fill", pad=(10, 12), fill=dim(color, .1), stroke=dim(color, .4), r=8)


def tip(title, sub=None):
    """Dica de botão desabilitado (prancha 40): o motivo sempre à vista ao passar o mouse ou focar."""
    return Box(T(title, 12, 700), M(sub, 11) if sub else None, d="v", gap=2, pad=(6, 10), fill=SURF3, stroke=BORDER, r=6, shadow=True)


def aux_card(reason, steps, result, key=None, w="fill"):
    """Cartão "Auxiliar sugere" (frente D, 16/12/2026; SuggestionDto da frente P2): o motivo, os passos da troca numerados
    e o resultado. Remanejamento (`moved`) vira 3 passos: sai o titular, outro titular muda de vaga, o reserva entra no
    lugar dele. Só indica: a troca acontece no clique em "Trocar" (no ao vivo, vai para a fila).
    steps: [(verbo, pos, nome, nó da classe ou None)]."""
    def step(i, verb, p, n, cls):
        num = Box(Text(str(i + 1), 11, 800, BG, w=8, align="c"), d="h", pad=(1, 4), fill=ACC, r=8)
        return row(num, M(verb, 12, w=58), pos_chip(p), T(n, 13, 600), cls, gap=8, h=26)
    return card(row(label("Auxiliar sugere", ACC), hsp(), M(reason, 12), w="fill"),
                *[step(i, *s_) for i, s_ in enumerate(steps)],
                row(M(result, 12), hsp(), btn("Trocar", "pri", key, size=12, h=30), w="fill"),
                gap=8, pad=14, fill=SURF2, accent=dim(ACC, .4), w=w)


# ---------------------------------------------------------------- tema claro (proposta, telas 86 a 88)
# Componente novo (frente D, 16/12/2026): em vez de duplicar cada componente, a tela escura é desenhada e as cores
# dos tokens são trocadas no SVG pelo par claro. Só para a decisão do usuário; o pitch e as cores dos clubes não mudam.
LIGHT = {BG: "#f3f6f4", SURF: "#ffffff", SURF2: "#eef3ef", SURF3: "#e2e9e4", BORDER: "#cfd9d2", SOFT: "#e3eae5",
         TEXT: "#14201a", MUTED: "#56665c", ACC: "#15803d", AMBER: "#b45309", RED: "#dc2626", RED_T: "#b91c1c",
         BLUE: "#1d4ed8", PURPLE: "#6d28d9", OUT_: "#c2410c"}


class Recolor(Node):
    """Desenha o filho e troca cada cor de token pelo par de `mapping` (hex de 6 dígitos, minúsculo)."""
    def __init__(self, child, mapping=LIGHT):
        import re
        self.child, self.map, self.re = child, {k.lower(): v for k, v in mapping.items()}, re
        self.w, self.h = size_of(child)

    def measure(self):
        return self.w, self.h

    def svg(self, x, y, w, h, out):
        tmp = []
        self.child.svg(x, y, w, h, tmp)
        s_ = "\n".join(tmp)
        # número escuro sobre a camisa ou o disco do goleiro (GK, que não muda de cor): fica escuro nos dois temas
        s_ = self.re.sub(r'(fill="%s"[^\n]*\n<text[^>]*fill=")%s' % (GK, BG), r"\1#0F1512", s_)
        # idem para o número escuro no disco amarelo do visitante (AWAY também não muda de cor)
        s_ = self.re.sub(r'(<circle[^>]*fill="%s"[^\n]*\n<text[^>]*fill=")%s' % (AWAY, BG), r"\1#0F1512", s_)
        s_ = self.re.sub(r"#[0-9a-f]{6}\b", lambda m: self.map.get(m.group(0), m.group(0)), s_)
        s_ = s_.replace('fill="#000000" fill-opacity="0.35"', 'fill="#000000" fill-opacity="0.10"')  # sombra mais leve no claro
        out.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" fill="{self.map[BG.lower()]}"/>')
        out.append(s_)


def contrast(a, b):
    """Razão de contraste WCAG 2 entre duas cores hex."""
    def lum(c):
        v = [int(c[i:i + 2], 16) / 255 for i in (1, 3, 5)]
        v = [x / 12.92 if x <= 0.03928 else ((x + 0.055) / 1.055) ** 2.4 for x in v]
        return 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)

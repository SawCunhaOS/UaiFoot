"""Todas as telas do protótipo. `python3 screens.py [filtro]` gera os SVGs."""
import sys, os
from comps import *

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "svg")  # relativo ao gerador: funciona em qualquer worktree
SCREENS = {}


def scr(key):
    def deco(f):
        SCREENS[key] = f
        return f
    return deco


# ============================================================ 00 Título
@scr("00-titulo")
def titulo():
    left = col(
        chip("Motor em Rust · 100% offline", AMBER),
        row(Text("UaiFoot", 56, 800, TEXT), Text("1.0", 56, 800, ACC), gap=14, align="end"),
        M("Futebol brasileiro em que o mundo vive sozinho.\nVocê é o técnico: comece de baixo e construa uma carreira.", 15),
        sp(h=14),
        Box(col(row(crest(HOME, "#fff", 40, "GB"), col(B("Continuar carreira", 16, BG), Text("Grêmio Bagadal · 02/01/2027 · Série D", 12, 500, BG), gap=2), hsp(), Box(Text("Enter", 10, 700, BG), d="h", pad=(1, 5), stroke=dim(BG, .4), r=4), gap=12, w="fill"), gap=0),
            d="v", w=420, pad=(14, 18), fill=ACC, r=10),
        btn("Novo jogo", "sec", "N", w=420, h=44, size=14),
        btn("Carregar jogo", "sec", "L", w=420, h=44, size=14),
        row(btn("Editor de packs", "ghost", "E", w="fill", h=40), btn("Configurações", "ghost", "G", w="fill", h=40), w=420),
        gap=12, w=460)
    saves = card(
        *[row(crest(c, "#fff", 34, t), col(B(n, 14), M(d), gap=2), hsp(), M(when), gap=12, w="fill", pad=(10, 12), fill=SURF2 if i == 0 else None, r=8)
          for i, (c, t, n, d, when) in enumerate([
              (HOME, "GB", "Grêmio Bagadal", "Série D · 02/01/2027 · Samuel", "há 5 min"),
              ("#b91c1c", "FM", "Ferroviária MG", "Série B · 14/08/2029 · Samuel", "ontem"),
              ("#7c3aed", "AN", "Atlético Nara", "Série A · 03/03/2031 · Samuel", "12/12")])],
        title="Saves recentes", action=Text("Ver todos ›", 12, 600, ACC), w=420, gap=6)
    body = row(left, sp(w=80), col(saves, gap=0), align="center", h="fill", justify="center", w="fill")
    foot = row(M("Espaço avança · letras abrem as telas · Esc volta · ? mostra os atalhos", 12), justify="center", w="fill", pad=(0, 0, 24, 0))
    return Box(body, foot, d="v", w=W, h=H)


# ============================================================ 01 Novo jogo
@scr("01-novo-jogo")
def novo_jogo(shell=None):
    pack = card(row(Box(Text("BR", 14, 800, ACC, w=30, align="c"), d="h", pad=(10, 4), fill=dim(ACC, .15), r=8),
                    col(B("Brasfoot BRA 2027", 15), M("830 clubes · 27.181 jogadores · com escudos e camisas"), gap=2), hsp(), chip("Válido", ACC), gap=12, w="fill"),
                row(btn("Trocar pack…", "sec", size=12), M("abre o seletor de arquivos do sistema", 12), gap=10), title=None, gap=14, fill=SURF2)
    seed = col(label("Seed do mundo"), row(Box(Text("138904477", 14, 600, TEXT), d="h", w=240, h=38, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), btn("Sortear", "sec"), M("mesmo pack + mesma seed + mesmas decisões = o mesmo mundo", 12), gap=10), gap=8)
    paises = col(label("Países com liga simulada"), row(*[chip(f"{p}", ACC if on else MUTED) for p, on in [("Brasil · 216 clubes", 1), ("Argental", 0), ("Iberia", 0), ("Franconia", 0), ("+ 12", 0)]], gap=8),
                 M("Os outros países entram só como seleções e adversários continentais.", 12), gap=8)

    def toggle(n, c, on=True):
        return row(Abs(34, 20, [(0, 0, Shape("rect", 34, 20, ACC if on else SURF3, r=10)), (16 if on else 2, 2, Shape("circle", 16, 16, "#ffffff"))]),
                   col(T(n, 13, 600), M(c, 11), gap=0), gap=10)
    comps = col(label("Competições"), row(toggle("Estaduais", "27 torneios"), toggle("Copas regionais", "3"), toggle("Continentais", "8"), toggle("Seleções", "12", False), gap=30), gap=10)
    # o passo 1 usa o mesmo molde dos passos 2 a 4 (wizard, logo abaixo); o compacto (101) passa wizard_c
    return (shell or wizard)(0, "Mundo", "Escolha o pack de dados e como o mundo vai ser gerado.", pack, seed, paises, comps, next_lbl="Próximo: técnico")


# ============================================================ 02 Propostas (sem clube)
@scr("02-propostas")
def propostas():
    offers = [("#7c3aed", "SR", "Sociedade Ruvinto", "Série D · Estadual RR", "Escapar do rebaixamento", "R$ 18 mil/mês", "1 ano", 0.35, "−10% da média", "Estádio Ruvas · 9 mil"),
              (HOME, "GB", "Grêmio Bagadal", "Série D · Estadual RR", "Meio de tabela no estadual", "R$ 22 mil/mês", "2 anos", 0.55, "+10% da média", "Estádio Donto · 26,7 mil"),
              ("#0891b2", "EL", "Esporte Clube Lidal", "Sem divisão · Estadual RR", "Brigar pelo acesso", "R$ 12 mil/mês", "1 ano", 0.2, "−40% da média", "Campo do Lidal · 3 mil")]
    cards = []
    for i, (c, t, n, d, meta, sal, dur, f, avg, est) in enumerate(offers):
        cards.append(card(row(crest(c, "#fff", 48, t), col(B(n, 16), M(d), gap=2), gap=12),
                          chip("★ melhor para a sua reputação", ACC) if i == 1 else Box(h=21),
                          col(label("Meta da diretoria"), T(meta, 14, 600), gap=4),
                          row(col(label("Salário"), B(sal, 15), M(avg, 11), gap=3), col(label("Contrato"), B(dur, 15), M(" ", 11), gap=3), gap=30),
                          col(row(label("Força do elenco"), hsp(), M(f"{int(f*100)}", 12), w="fill"), bar(f, ACC if f > .4 else AMBER, 300, 6), gap=6),
                          kv("Estádio", est),
                          vsp(), row(btn("Ver clube", "ghost"), hsp(), btn("Aceitar", "pri"), w="fill"),
                          h="fill", gap=16, pad=22))
    body = row(*cards, gap=20, w="fill", h=420, align="start")
    tip = card(row(M("Sem clube? Avance os dias: novas propostas chegam pela Caixa conforme a sua reputação (1,7 de 10).", 13), hsp(), btn("Avançar 7 dias", "sec"), w="fill"), gap=0, pad=14)
    return screen(None, body, tip, title="Propostas de emprego", sub="3 clubes querem você · respondem até 09/01/2027", noclub=True)


# ============================================================ 03 Início
@scr("03-inicio")
def inicio(fold=True):
    yday = Box(row(Text("ONTEM · 01/01", 11, 800, ACC, ls=0.6), T("1 proposta de patrocínio · 1 rumor de mercado · treino tático (condição 100%)", 13), hsp(),
                   Text("Ver no Feed ›", 12, 600, ACC), gap=14, w="fill"), d="v", w="fill", pad=(10, 14), fill=SURF, stroke=BORDER, r=8)
    conf = card(row(
        col(row(T("Diretoria", 13, 600), hsp(), Text("60", 20, 800, ACC), w="fill"), bar(.6, ACC, 230, 8), M("▲ Boa · +2 na semana"), gap=8, w="fill"),
        col(row(T("Torcida", 13, 600), hsp(), Text("48", 20, 800, AMBER), w="fill"), bar(.48, AMBER, 230, 8), M("▼ Dividida · cobra vitória em casa"), gap=8, w="fill"),
        Box(w=1, h=78, fill=BORDER),
        col(label("Metas da temporada"),
            row(Shape("circle", 8, 8, ACC), T("Estadual: semifinal", 13, w="fill"), Text("no caminho", 12, 600, ACC), w="fill"),
            row(Shape("circle", 8, 8, MUTED), T("Série D: passar da 1ª fase", 13, w="fill"), Text("começa 10/04", 12, 600, MUTED), w="fill"),
            row(Shape("circle", 8, 8, AMBER), T("Folha ≤ R$ 400 mil/mês", 13, w="fill"), Text("em risco", 12, 600, AMBER), w="fill"),
            gap=7, w=300),
        gap=24, w="fill", align="center"), pad=18)

    nxt = card(row(label("Próximo jogo · domingo, 11/01 · 16h", ACC), hsp(), M("Estadual RR · rodada 1"), w="fill"),
               row(col(crest(HOME, "#fff", 60, "GB"), B("Grêmio Bagadal", 16), M("força 63 · 4º"), gap=6, align="center"),
                   Text("×", 28, 300, MUTED),
                   col(crest(AWAY, "#111", 60, "UZ"), B("União Zanto", 16), M("força 74 · 3º"), gap=6, align="center"),
                   gap=46, w="fill", justify="center"),
               row(btn("Escalação ✓ válida", "sec", size=12), btn("Ajustar tática", "sec", "A", size=12), btn("Ver adversário", "ghost", size=12), gap=10, w="fill", justify="center"),
               fill=SURF2, accent=dim(ACC, .45), gap=16, pad=20)

    def comp_row(c, n, s, tagc, tagt, last=False):
        return row(Shape("rect", 4, 30, c, r=2), col(T(n, 14, 600), M(s), gap=1, w="fill"), chip(tagt, tagc), Text("›", 18, 400, MUTED), gap=12, w="fill", h=50, sides=None if last else "b", stroke=None if last else SOFT)
    comps = card(comp_row(ACC, "Campeonato Estadual RR", "Próx.: União Zanto (C) · 11/01", ACC, "4º de 8"),
                 comp_row(BLUE, "Série D", "Começa 10/04 · Grupo A", BLUE, "1ª fase"),
                 comp_row(MUTED, "Copa do Brasil", "1ª fase em 25/02 · fora", MUTED, "sorteio", True),
                 title="Competições em disputa", gap=0, pad=(16, 18, 8, 18))

    def feed_row(d, t, c, s, last=False):
        return row(M(d, 12, w=38), Box(Text(t, 11, 800, c), d="h", w=84, pad=(3, 0), fill=dim(c, .15), r=5, justify="center"), T(s, 13, w="fill"), gap=12, w="fill", h=44, sides=None if last else "b", stroke=None if last else SOFT)
    feed = card(feed_row("02/01", "CLUBE", ACC, "Diretoria aprova orçamento: teto da folha em R$ 400 mil"),
                feed_row("01/01", "PATROCÍNIO", AMBER, "Pequi Telecom oferece R$ 40 mil/mês por 24 meses"),
                feed_row("01/01", "MERCADO", BLUE, "Atlético Ferjone compra Litinto Neltine por R$ 540 mil"),
                feed_row("01/01", "FINANÇAS", PURPLE, "Balanço de dezembro fechado: +R$ 38 mil", True),
                title="Notícias", action=Text("Ver todas ›", 12, 600, ACC), gap=0, pad=(16, 18, 8, 18))

    def dec(title, sub, *bs, warn=False):
        return Box(T(title, 13, 600), M(sub), row(*bs, gap=8), d="v", gap=6, w="fill", pad=12, fill=dim(AMBER, .14) if warn else SURF2, r=8)
    decs = card(row(label("Caixa"), chip(str(INBOX_PENDING), AMBER, True), hsp(), Text("Ver todas ›", 12, 600, ACC), gap=8, w="fill"),
                dec("4 propostas de patrocínio · até 16/01", "Melhor: Pequi Telecom, R$ 40 mil/mês por 24 meses",
                    btn("Aceitar a melhor", "warn", size=12, h=30), btn("Comparar", "ghost", size=12, h=30), warn=True),
                dec("Madores (GOL) quer renovar · até 31/01", "Pede R$ 14,7 mil/mês por 2 anos", btn("Renovar · R$ 14,7 mil", "sec", size=12, h=30)),
                row(label("Avisos do time"), w="fill"),
                row(Shape("rect", 9, 13, AMBER, r=2), col(T("Zimres (ZAG) está pendurado", 13, 600), M("Mais um amarelo e fica fora do jogo seguinte"), gap=2, w="fill"), Text("Ver ›", 12, 600, ACC), gap=10, w="fill", pad=12, fill=SURF2, r=8),
                title="Decisões pendentes", gap=10)
    tbl = card(table([("#", 22, "l"), ("Clube", None, "l"), ("J", 22, "c"), ("SG", 26, "c"), ("P", 22, "c")],
                     [["1", "Grêmio Maxi", "0", "+0", "0"], ["2", "Grêmio Mominto", "0", "+0", "0"], ["3", "União Zanto", "0", "+0", "0"],
                      ["4", Text("Grêmio Bagadal", 13, 700, TEXT), "0", "+0", "0"], ["5", "União Malures", "0", "+0", "0"]], highlight=3, row_h=32),
               title="Estadual RR", action=Text("Tabela ›", 12, 600, ACC), gap=8)
    left = col(conf, nxt, comps, feed, gap=18, w="fill")
    right = col(decs, tbl, gap=18, w=390)
    page = screen("Início", yday, row(left, right, gap=18, w="fill", h="fill", align="start"), title="Início", sub="Grêmio Bagadal · Série D · técnico Samuel", h=1130)
    if not fold:
        return page
    # rolagem da página (P1): barra à direita e a dobra da tela de 900 px marcada
    track = Box(Box(w=6, h=int((H - 60) * (H - 60) / (1130 - 60)), fill=MUTED, r=3), d="v", w=6, h=1130 - 66, fill=SURF3, r=3)
    return Abs(W, 1130, [(0, 0, page), (W - 10, 63, track), (210, H, Shape("dashline", W - 210, 1, AMBER)),
                         (W - 330, H - 26, Box(Text("dobra em 1440×900 · a página rola", 11, 700, BG), d="h", pad=(3, 8), fill=AMBER, r=5))])


# ============================================================ 04 Caixa
@scr("04-caixa")
def caixa():
    items = [("PATROCÍNIO", AMBER, "Master · Pequi Telecom", "R$ 40 mil/mês · 24 meses", "até 16/01", True),
             ("PATROCÍNIO", AMBER, "Material esportivo · Pequi Fut", "R$ 20 mil/mês · 36 meses", "até 16/01", False),
             ("PATROCÍNIO", AMBER, "Secundária · Pequi Energia", "R$ 7,5 mil/mês · 12 meses", "até 16/01", False),
             ("PATROCÍNIO", AMBER, "Naming rights · Pequi Center", "R$ 12,5 mil/mês · 60 meses", "até 16/01", False),
             ("CONTRATO", BLUE, "Madores (GOL) quer renovar", "Pede R$ 14,7 mil/mês", "até 31/01", False)]
    lst = []
    for i, (t, c, n, s, d, sel) in enumerate(items):
        lst.append(Box(row(chip(t, c, size=10), hsp(), M(d, 11), w="fill"), T(n, 14, 600), M(s), d="v", gap=5, w="fill", pad=14,
                       fill=SURF2 if sel else None, stroke=dim(ACC, .5) if sel else None, r=8,
                       sides=None if sel else "b"))
    left = card(row(seg([f"Pendentes {INBOX_PENDING}", "Urgentes 0", "Todas 6"]), w="fill"), *lst, vsp(), M("Itens respondidos ou lidos ficam em Todas.", 11), w=430, h="fill", gap=6, pad=14)

    def term(k, v, sub=None):
        return card(label(k), B(v, 18), M(sub) if sub else None, gap=4, pad=14, fill=SURF2)
    detail = card(row(chip("PATROCÍNIO MASTER", AMBER), hsp(), M("Responder até 16/01/2027 · faltam 14 dias"), w="fill"),
                  row(Box(Text("PT", 18, 800, "#fff", w=36, align="c"), d="h", pad=(14, 8), fill="#7c3aed", r=10), col(Text("Pequi Telecom", 22, 800), M("Quer a marca na frente da camisa do Grêmio Bagadal.", 13), gap=2), gap=14),
                  row(term("Valor", "R$ 40 mil/mês", "R$ 960 mil no contrato"), term("Duração", "24 meses", "até 01/2029"), term("Bônus", "R$ 240 mil", "terminar até o 4º lugar"), term("Multa", "R$ 120 mil", "se você rescindir"), gap=12, w="fill"),
                  card(row(label("Comparado às outras ofertas"), w="fill"), row(M("Master · Pequi Telecom", 12, w=200), bar(1, ACC, 320, 8), T("R$ 40 mil", 12, 600), gap=12),
                       row(M("Material · Pequi Fut", 12, w=200), bar(.5, MUTED, 320, 8), M("R$ 20 mil", 12), gap=12),
                       row(M("Naming · Pequi Center", 12, w=200), bar(.31, MUTED, 320, 8), M("R$ 12,5 mil", 12), gap=12), gap=10, fill=SURF2, pad=14),
                  row(btn("Recusar", "danger"), hsp(), btn("Pedir 48 meses", "sec"), btn("Pedir R$ 44 mil/mês", "sec"), btn("Aceitar", "pri", "Enter"), gap=10, w="fill"),
                  h="fill", gap=20, pad=24)
    page = screen("Caixa de entrada", row(left, detail, gap=18, w="fill", h="fill"), title="Caixa de entrada",
                  sub="Itens urgentes travam o Avançar. Sem resposta no prazo, vale a política padrão.")
    t = toast("Contraproposta enviada à Pequi Fut", "Pedido de 48 meses · resposta em até 2 dias")
    return Abs(W, H, [(0, 0, page), (W - 380 - 24, H - 90, t)])


# ============================================================ 05 Calendário
@scr("05-calendario")
def calendario():
    games = {11: ("C", "UZA · 16h", ACC), 14: ("F", "GMX · 19h", BLUE), 17: ("C", "ECN · 16h", ACC), 20: ("F", "GVF · 21h", BLUE),
             23: ("C", "UMA · 16h", ACC), 26: ("F", "GMO · 16h", BLUE), 29: ("C", "Semi · 16h", ACC)}
    head = row(*[Text(d, 11, 700, MUTED, w="fill", align="c", upper=True) for d in ["Dom", "Seg", "Ter", "Qua", "Qui", "Sex", "Sáb"]], gap=8, w="fill")
    weeks = []
    day = -4
    for wk in range(5):
        cells = []
        for k in range(7):
            day += 1
            if day < 1 or day > 31:
                cells.append(Box(w="fill", h=96)); continue
            g = games.get(day)
            today = day == 2
            fifa = day in (27, 28)
            kids = [row(Text(str(day), 13, 700 if today else 500, ACC if today else TEXT), hsp(), chip("HOJE", ACC, True, 9) if today else None, w="fill")]
            if g:
                hc, opp, c = g
                kids.append(vsp())
                kids.append(Box(row(Box(Text(hc, 11, 800, BG, w=9, align="c"), d="h", pad=(1, 3), fill=c, r=3), Text(opp, 11, 600, TEXT), gap=5), d="v", w="fill", pad=(5, 6), fill=dim(c, .16), r=5))
            elif fifa:
                kids.append(vsp())
                kids.append(Box(Text("Data FIFA", 11, 700, AMBER), d="h", w="fill", pad=(4, 6), fill=dim(AMBER, .14), r=5))
            cells.append(Box(*kids, d="v", w="fill", h=96, pad=8, fill=SURF2 if not today else dim(ACC, .1), stroke=ACC if today else None, sw=1.5, r=8, gap=4))
        weeks.append(row(*cells, gap=8, w="fill"))
    grid = card(row(Text("Janeiro 2027", 18, 800), hsp(), btn("‹", "ghost", size=13, h=30), btn("Hoje", "sec", size=12, h=30), btn("›", "ghost", size=13, h=30), gap=6, w="fill"),
                head, *weeks, row(chip("C  em casa", ACC), chip("F  fora", BLUE), chip("Data FIFA", AMBER), M("sigla do adversário · nome inteiro na dica", 11), gap=8), gap=10, h="fill")
    nxt = [("11/01", "C", "União Zanto", "Estadual · rodada 1"), ("14/01", "F", "Grêmio Maxi", "Estadual · rodada 2"), ("17/01", "C", "Esporte Clube Nessu", "Estadual · rodada 3"),
           ("20/01", "F", "Grêmio Vafilia", "Estadual · rodada 4"), ("23/01", "C", "União Malures", "Estadual · rodada 5")]
    side = col(card(label("Hoje · sexta, 02/01"), T("Treino tático · sem jogo", 14, 600), M("Condição média 100% · moral 57%"), gap=6),
               card(*[row(M(d, 12, w=40), chip(h, ACC if h == "C" else BLUE, size=10), col(T(o, 13, 600), M(c, 11), gap=0), gap=10, w="fill", h=42, sides="b", stroke=SOFT) for d, h, o, c in nxt],
                    title="Próximos jogos", gap=0, pad=(16, 18, 8, 18)), gap=18, w=360)
    return screen("Calendário", row(grid, side, gap=18, w="fill", h="fill", align="start"), title="Calendário")


SQUAD = [("GOL", "Timassu Rubadal", 21, 59, 1, .57, "11,0", "2029", None, ()), ("GOL", "Madores Fine", 19, 58, 1, .63, "10,0", "2027", "acaba", ()),
         ("ZAG", "Tivel Rovelra", 31, 64, 1, .66, "22,4", "2031", None, ("C",)), ("LE", "Laxi Tidranxi", 23, 64, 1, .66, "22,4", "2029", None, ()),
         ("ZAG", "Zimres Gadarim", 22, 62, .9, .52, "17,2", "2031", "pendurado", ()), ("LD", "Brubassu Pevel", 24, 55, 1, .6, "9,8", "2028", None, ()),
         ("VOL", "Ravixi Virim", 27, 65, 1, .7, "24,0", "2030", None, ()), ("MC", "Dassu Rilura", 25, 62, .8, .55, "15,0", "2029", None, ("F",)),
         ("MEI", "Mivel Davadal", 22, 63, 1, .61, "16,5", "2030", None, ()), ("PE", "Velres Mixi", 20, 61, 1, .58, "8,0", "2028", "lesao", ("E",)),
         ("CA", "Canto Brimdal", 29, 61, .95, .64, "19,0", "2028", None, ("P",)), ("PD", "Brimnara Josedal", 26, 57, 1, .5, "11,2", "2029", None, ())]


def status_cell(st):
    if st == "lesao":
        return chip("Lesão · 2 sem", RED, size=10)
    if st == "pendurado":
        return row(Shape("rect", 9, 13, AMBER, r=2), M("Pendurado", 12), gap=6)
    if st == "acaba":
        return chip("Contrato acaba", AMBER, size=10)
    return M("Apto", 12)


def squad_table(sel=None, compact=False):
    rows = []
    for p, n, a, f, cond, mor, sal, ct, st, tags in SQUAD:
        name = row(T(n, 13, 600), *[tag(t, AMBER if t == "C" else BLUE) for t in tags], gap=6)
        cells = [pos_chip(p), name, str(a), force(f), row(bar(cond, ACC if cond > .85 else AMBER, 40, 6), Text(f"{int(cond*100)}", 11, 600, TEXT), gap=6), Text(f"{int(mor*100)}%", 12, 600, ACC if mor >= .6 else AMBER)]
        if not compact:
            cells += [f"R$ {sal} mil", ct, status_cell(st), row(btn("Renovar", "ghost", size=11, h=26), Text("⋯", 16, 700, MUTED), gap=8)]
        rows.append(cells)
    cols = [("Pos", 36, "l"), ("Jogador", None, "l"), ("Idade", 40, "c"), ("Força", 44, "c"), ("Cond.", 60, "l"), ("Moral", 44, "c")]
    if not compact:
        cols += [("Salário", 90, "r"), ("Contrato", 60, "c"), ("Situação", 110, "l"), ("", 120, "r")]
    return table(cols, rows, sel=sel, row_h=40, sort=3, scroll=(12, 23))


# ============================================================ 06 Elenco
@scr("06-elenco")
def elenco():
    filters = row(seg(["Profissionais 23", "Sub-21 7"]), seg(["Todas", "GOL", "DEF", "MEI", "ATA"]),
                  Box(Text("Filtrar por nome ou posição", 12, 400, MUTED), d="h", w=260, h=36, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG),
                  hsp(), btn("Comparar (0)", "ghost", "X", size=12), gap=12, w="fill")
    summ = row(stat("Força média", "61", "titulares 63"), stat("Folha", "R$ 382 mil", "teto R$ 400 mil", AMBER), stat("Condição", "98%", "1 abaixo de 85%"), stat("Contratos", "3 acabam", "em 2027", AMBER), gap=14, w="fill")
    return screen("Elenco", summ, filters, card(squad_table(), h="fill", pad=(8, 14), gap=0), title="Elenco",
                  sub="23 profissionais · 7 na base sub-21", right=btn("Ir para Tática", "sec", "A"))


# ============================================================ 07 Ficha do jogador
@scr("07-ficha-jogador")
def ficha_jogador():
    def attr(n, v):
        c = ACC if v >= 15 else (TEXT if v >= 10 else MUTED)
        return row(M(n, 12, w=100), bar(v / 20, c, 70, 6), Text(str(v), 12, 700, c, w=18, align="r"), gap=10)
    drawer = Box(
        row(label("Ficha do jogador", ACC), hsp(), btn("Comparar", "ghost", "X", size=11, h=28), btn("Fechar", "ghost", "Esc", size=11, h=28), gap=8, w="fill"),
        row(Abs(64, 64, [(0, 0, Shape("circle", 64, 64, SURF3, BORDER, 1)), (0, 18, Text("TR", 22, 800, MUTED, w=64, align="c", h=28))]),
            col(row(Text("Timassu Rubadal", 22, 800), force(59), gap=10), M("GOL · 21 anos · Brasil · camisa 2", 13), row(chip("Apto", ACC), chip("Observado por 2 clubes", BLUE), gap=6), gap=4), gap=14),
        row(stat("Valor", "R$ 1,1 mi"), stat("Salário", "R$ 11 mil"), stat("Contrato", "até 2029"), gap=10, w="fill"),
        card(row(label("Estado"), w="fill"), row(M("Condição", 12, w=110), bar(1, ACC, 150, 6), T("100%", 12, 700), gap=10), row(M("Moral", 12, w=110), bar(.57, AMBER, 150, 6), T("57%", 12, 700), gap=10),
             row(M("Forma", 12, w=110), bar(.55, AMBER, 150, 6), T("55%", 12, 700), gap=10), gap=10, fill=SURF2, pad=14),
        row(card(label("Goleiro"), attr("Reflexos", 14), attr("Posicionamento", 12), attr("Saída do gol", 9), attr("Jogo aéreo", 11), gap=10, fill=SURF2, pad=14),
            card(label("Físico e mental"), attr("Velocidade", 8), attr("Resistência", 13), attr("Decisão", 10), attr("Liderança", 6), gap=10, fill=SURF2, pad=14), gap=10, w="fill"),
        vsp(),
        row(btn("Emprestar", "ghost"), btn("Pôr à venda", "ghost"), hsp(), btn("Renovar · R$ 14,7 mil/mês", "pri"), gap=8, w="fill"),
        d="v", w=600, h="fill", pad=22, gap=16, fill=SURF, sides="l", stroke=BORDER)
    left = col(page_head("Elenco", "23 profissionais · 7 na base sub-21"), card(squad_table(sel=0, compact=True), h="fill", pad=(8, 14), gap=0), gap=18, w="fill", h="fill", pad=(22, 0, 24, 28))
    return Box(sidebar("Elenco"), Box(topbar(), row(left, drawer, gap=24, w="fill", h="fill", align="start"), d="v", w="fill", h="fill"), d="h", w=W, h=H)


# condição (%) e força de cada titular nas camisas da Tática (pedido do usuário, 16/12/2026), as mesmas do SQUAD;
# LIVE_ST é o mesmo time aos 71' (tela 37/49), com o cansaço do jogo e Gorlan no lugar de Velres
ST = {"Timassu": (100, 59), "Laxi": (100, 64), "Tivel": (100, 64), "Zimres": (90, 62), "Brubassu": (100, 55), "Ravixi": (100, 65),
      "Dassu": (80, 62), "Mivel": (100, 63), "Velres": (0, 61), "Canto": (95, 61), "Brimnara": (100, 57), "Gorlan": (100, 60), "Henrique": (100, 58)}
LIVE_ST = {"Timassu": (92, 59), "Laxi": (74, 64), "Tivel": (81, 64), "Zimres": (79, 62), "Brubassu": (76, 55), "Ravixi": (70, 65),
           "Dassu": (58, 62), "Mivel": (77, 63), "Gorlan": (96, 60), "Canto": (66, 61), "Brimnara": (72, 57), "Henrique": (88, 58)}


# ============================================================ 08 Tática
@scr("08-tatica")
def tatica():
    P = [(.5, .9, player_token(1, "Timassu", gk=True, stats=ST["Timassu"])), (.15, .74, player_token(3, "Laxi", stats=ST["Laxi"])), (.38, .78, player_token(4, "Tivel", badges=("C",), stats=ST["Tivel"])),
         (.62, .78, player_token(5, "Zimres", status="pendurado", stats=ST["Zimres"])), (.85, .74, player_token(2, "Brubassu", stats=ST["Brubassu"])), (.5, .6, player_token(8, "Ravixi", stats=ST["Ravixi"])),
         (.27, .47, player_token(6, "Dassu", badges=("F",), sel=True, stats=ST["Dassu"])), (.73, .47, player_token(10, "Mivel", stats=ST["Mivel"])),
         (.15, .26, player_token(11, "Velres", status="lesao", badges=("E",), stats=ST["Velres"])), (.5, .2, player_token(9, "Canto", badges=("P",), stats=ST["Canto"])), (.85, .26, player_token(7, "Brimnara", stats=ST["Brimnara"]))]
    field = card(pitch_v(470, 680, P), M("92% · 74 = condição · força · C capitão · F faltas · P pênaltis · E escanteios · ▮ pendurado · + lesão", 11), w="hug", gap=8, pad=14, align="center")
    field.w = None

    def cond_cell(cond, st):
        c = ACC if cond > .85 else (RED if st == "lesao" else AMBER)
        return row(bar(cond, c, 34, 6), Text(f"{int(cond*100)}%", 11, 600, RED_T if st == "lesao" else TEXT), gap=6)
    rows = []
    for i, (p, n, a, f, cond, mor, sal, ct, st, tags) in enumerate(SQUAD[:1] + SQUAD[3:4] + SQUAD[2:3] + SQUAD[4:12]):
        nm = row(T(n, 13, 600, color=RED_T if st == "lesao" else TEXT), *[tag(t, AMBER if t == "C" else BLUE) for t in tags],
                 Shape("rect", 8, 12, AMBER, r=2) if st == "pendurado" else None, chip("lesionado", RED, size=11) if st == "lesao" else None, gap=6)
        rows.append([pos_chip(p), nm, force(f), cond_cell(0 if st == "lesao" else cond, st)])
    tit = table([("Pos", 36, "l"), ("Titulares", None, "l"), ("Força", 44, "c"), ("Cond.", 74, "l")], rows, sel=6, row_h=32)
    res = table([("Pos", 36, "l"), ("Reservas · clique para trocar com Dassu", None, "l"), ("Força", 44, "c"), ("Cond.", 74, "l")],
                [[pos_chip("PE"), T("Gorlan Vixe", 13, 600), force(60), cond_cell(1, None)], [pos_chip("ZAG"), T("Henrique Lomba", 13), force(58), cond_cell(1, None)],
                 [pos_chip("ATA"), T("Igor Sabre", 13), force(57), cond_cell(1, None)]], row_h=32)
    lineup = card(tit, Box(w="fill", h=6), res, h="fill", gap=0, pad=(8, 14))
    roles = card(row(label("Funções-chave"), hsp(), M("clique para trocar", 11), w="fill"),
                 row(*[row(M(k, 12), T(v, 13, 600), gap=8, w="fill") for k, v in [("Capitão", "Tivel"), ("Faltas", "Dassu"), ("Escanteios", "Velres ⚠")]], gap=10, w="fill"),
                 row(M("Pênaltis", 12), *[row(Box(Text(str(i + 1), 11, 800, BG, w=8, align="c"), d="h", pad=(1, 4), fill=BLUE, r=8), T(n, 13, 600), gap=5) for i, n in enumerate(["Canto", "Mivel", "Dassu"])],
                     M("ordem de batida · arraste para mudar", 11), gap=12, w="fill"), gap=10, pad=14)
    style = card(row(label("Postura"), seg(["Retranca", "Defensiva", "Equilibrada", "Ofensiva", "Ataque"], 2, 12), hsp(),
                     label("Estilo"), toggle_chip("Marcação média"), toggle_chip("Toque curto"), toggle_chip("Pelas laterais", False), gap=10, w="fill"), gap=10, pad=(10, 14))
    right = col(style, roles, lineup, gap=12, w="fill", h="fill")
    shirtsel = row(M("Camisa", 12), *[Box(shirt(c, 18, s, 1), d="h", pad=(5, 7), fill=dim(ACC, .15) if i == 0 else None, stroke=ACC if i == 0 else None, r=6)
                                     for i, (c, s) in enumerate([(HOME, "#fff"), ("#f2f6f3", HOME), ("#111111", ACC)])], gap=4, pad=(3, 3, 3, 10), fill=SURF, stroke=BORDER, r=8)
    head_right = row(seg(["4-3-3", "4-4-2", "4-2-3-1", "3-5-2"]), shirtsel, btn("Escalar melhores", "sec"), btn("⋯", "sec"), gap=10)
    menu = Box(*[row(T(n, 13, 500), hsp(), M(k, 11), w="fill", h=32, pad=(0, 12), r=6, fill=SURF3 if i == 0 else None) for i, (n, k) in enumerate(
        [("Exportar tática…", "Ctrl+E"), ("Importar tática…", "Ctrl+I"), ("Sugestão de rodízio", "R")])],
        Box(w="fill", h=1, fill=BORDER), M("Outras formações", 11), row(*[chip(f, MUTED) for f in ["5-3-2", "4-5-1", "4-1-4-1", "3-4-3"]], gap=6),
        d="v", w=250, pad=8, gap=4, fill=SURF2, stroke=BORDER, r=10, shadow=True)
    page = screen("Tática", row(field, right, gap=18, w="fill", h="fill", align="start"), title="Tática",
                  sub="Força 63 · defesa 65 · meio 65 · ataque 64 · ⚠ Velres (lesionado) está entre os titulares", right=head_right)
    return Abs(W, H, [(0, 0, page), (W - 28 - 250, 140, menu)])

# ============================================================ 09 Partidas
@scr("09-partidas")
def partidas():
    def res_chip(r):
        c = {"V": ACC, "E": MUTED, "D": RED}[r]
        return Box(Text(r, 11, 800, BG, w=12, align="c"), d="h", pad=(3, 5), fill=c, r=5)
    played = [("29/11", "Série D 2026", "C", "Grêmio Maxi", "2 × 1", "V"), ("06/12", "Série D 2026", "F", "Grêmio Mominto", "0 × 0", "E"), ("13/12", "Série D 2026", "F", "União Malures", "1 × 2", "D")]
    crests_ = {"União Zanto": AWAY, "Grêmio Maxi": "#16a34a", "Esporte Clube Nessu": "#64748b", "Grêmio Vafilia": "#ea580c", "União Malures": "#b91c1c",
               "Grêmio Sabrimssu": "#0891b2", "Sociedade Saxi": "#7c3aed", "Grêmio Mominto": "#0e7490"}
    upcoming = [("11/01", "Estadual", "C", "União Zanto", "16h"), ("14/01", "Estadual", "F", "Grêmio Maxi", "19h"), ("17/01", "Estadual", "C", "Esporte Clube Nessu", "16h"),
                ("20/01", "Estadual", "F", "Grêmio Vafilia", "21h"), ("23/01", "Estadual", "C", "União Malures", "16h"), ("10/04", "Série D", "F", "Grêmio Sabrimssu", "16h"),
                ("17/04", "Série D", "C", "Sociedade Saxi", "16h")]
    rows2 = [[M(d, 12), chip(c, BLUE if c == "Série D" else ACC, size=11), chip(h, ACC if h == "C" else BLUE, size=11), row(crest(crests_[o], "#fff", 20), T(o, 13, 600), gap=8), M(s, 13), Text("", 11), Text("›", 16, 400, MUTED)] for d, c, h, o, s in upcoming]
    cols = [("Data", 50, "l"), ("Competição", 90, "l"), ("Local", 46, "c"), ("Adversário", None, "l"), ("Placar/hora", 84, "c"), ("", 30, "c"), ("", 20, "r")]
    left = card(tabs(["Resultados 0", "Próximos 14", "Todos 14"], 1), table(cols, rows2, highlight=0, row_h=42, sort=0, scroll=(7, 14)), M("Clique na linha para ver o adversário.", 11), h="fill", gap=10)
    form = card(row(*[res_chip(r) for r in "VED"], gap=6), M("Últimos 3 jogos de 2026 · 4 pontos de 9", 12), label("Gols"), row(stat("Marcados", "3"), stat("Sofridos", "3"), gap=10, w="fill"),
                label("Resultados"), table(cols[:1] + [("Jogo", None, "l"), ("", 44, "c")], [[M(d, 12), T(f"{o} ({h})", 12), res_chip(r)] for d, c, h, o, s, r in played], head=False, row_h=34),
                title="Forma", gap=10, w=380)
    return screen("Partidas", row(left, form, gap=18, w="fill", h="fill", align="start"), title="Partidas", sub="Temporada 2027 · 14 jogos marcados")


# ============================================================ 10 Treinos
@scr("10-treinos")
def treinos():
    kinds = [("Físico", RED), ("Tático", ACC), ("Técnico", BLUE), ("Bolas paradas", PURPLE), ("Recuperação", AMBER), ("Folga", MUTED)]
    plan = ["Recuperação", "Físico", "Tático", "Técnico", "Bolas paradas", "Tático", "Jogo"]
    days = ["Seg 05", "Ter 06", "Qua 07", "Qui 08", "Sex 09", "Sáb 10", "Dom 11"]
    cols_ = []
    for d, p in zip(days, plan):
        c = dict(kinds).get(p, ACC)
        if p == "Jogo":
            body = col(chip("JOGO", ACC, True), T("vs União Zanto", 12, 600), M("dia fixo", 11), gap=6)
            cols_.append(Box(M(d, 12), body, d="v", w="fill", h=130, pad=12, gap=10, fill=dim(ACC, .1), stroke=ACC, r=8))
        else:
            cols_.append(Box(M(d, 12), Box(Text(p, 12, 700, RED_T if c == RED else c), d="h", w="fill", pad=(6, 0), fill=dim(c, .15), r=6, justify="center"), vsp(), M("trocar ▾", 11), d="v", w="fill", h=130, pad=12, gap=10, fill=SURF2, r=8))
    week = card(row(seg(["Leve", "Normal", "Forte"], 1), btn("Plano padrão", "ghost", size=12), btn("Delegar ao auxiliar", "ghost", size=12), hsp(), row(*[chip(k, c) for k, c in kinds], gap=5), gap=10, w="fill"),
                row(*cols_, gap=10, w="fill"), title="Semana · 05 a 11/01", gap=14)
    eff = card(row(stat("Condição no jogo", "98%", "prevista para 11/01"), stat("Moral", "+3", "treino leve no sábado", ACC), stat("Risco de lesão", "Baixo", "intensidade normal", ACC), gap=12, w="fill"), title="Efeito previsto", gap=12)
    base = card(table([("Pos", 36, "l"), ("Jogador", None, "l"), ("Idade", 40, "c"), ("Força", 44, "c"), ("Potencial", 90, "l"), ("", 100, "r")],
                      [[pos_chip(p), T(n, 13, 600), str(a), force(f), bar(pt, ACC, 80, 6), btn("Promover", "sec", size=11, h=26)] for p, n, a, f, pt in
                       [("GOL", "Balane Fergassu", 18, 51, .8), ("ZAG", "Toni Vadral", 17, 48, .7), ("MEI", "Ruan Pexil", 19, 55, .9), ("ATA", "Kelvin Duro", 18, 52, .6)]], row_h=40),
                title="Base sub-21", action=M("7 jogadores · promover antes do jogo", 12), gap=8, h="fill")
    return screen("Treinos & Base", week, row(eff, base, gap=18, w="fill", h="fill", align="start"), title="Treinos & Base")


# ============================================================ 11 Finanças
@scr("11-financas")
def financas():
    kpis = row(stat("Saldo", "R$ 727 mil", "▲ R$ 38 mil no mês", ACC), stat("Receita 12 meses", "R$ 2,9 mi", "TV 44% · bilheteria 31%"), stat("Folha mensal", "R$ 382 mil", "96% do teto (R$ 400 mil)", AMBER), stat("Verba para reforços", "R$ 0", "diretoria libera em 05/01", MUTED), gap=14, w="fill")
    months = ["Jan", "Fev", "Mar", "Abr", "Mai", "Jun", "Jul", "Ago", "Set", "Out", "Nov", "Dez"]
    inc = [0.62, .55, .7, .66, .74, .6, .58, .8, .72, .69, .77, .7]; exp = [.58, .6, .61, .64, .6, .62, .66, .63, .65, .64, .66, .62]
    bars = []
    for i, (m, a, b) in enumerate(zip(months, inc, exp)):
        items = [(4, 180 - 180 * a, Shape("rect", 13, 180 * a, BLUE, r=3)), (19, 180 - 180 * b, Shape("rect", 13, 180 * b, OUT_, r=3))]
        bars.append(col(Abs(36, 180, items), M(m, 11), gap=6, align="center"))
    axis = col(*[M(v, 11, w=34, align="r", h=60) for v in ["400", "200", "0"]], gap=0)
    hover = Box(T("Ago · receitas R$ 320 mil", 12, 700), M("despesas R$ 252 mil · +R$ 68 mil", 11), d="v", gap=2, pad=(6, 10), fill=SURF3, stroke=BORDER, r=6, shadow=True)
    plot = Abs(560, 200, [(0, 0, row(*bars, gap=0, w=560, justify="between")), (300, 4, hover)])
    chart = card(row(axis, plot, gap=8, align="start"), row(Box(Shape("rect", 10, 10, BLUE, r=2), M("Receitas", 12), d="h", gap=6, align="center"), Box(Shape("rect", 10, 10, OUT_, r=2), M("Despesas", 12), d="h", gap=6, align="center"), hsp(), M("passe o mouse para ver os valores", 11), gap=14, w="fill"),
                 title="Últimos 12 meses", action=M("R$ mil", 12), gap=14, w="fill")
    month = card(*[kv(k, v, c) for k, v, c in [("Cota de TV", "+ R$ 230 mil", ACC), ("Bilheteria (prevista)", "+ R$ 48 mil", ACC), ("Patrocínios", "+ R$ 0", MUTED), ("Folha salarial", "− R$ 382 mil", RED_T), ("Manutenção do estádio", "− R$ 40 mil", RED_T)]],
                 Box(w="fill", h=1, fill=BORDER), kv("Resultado do mês", "− R$ 144 mil", RED_T), title="Mês corrente · janeiro", gap=10, w=420)
    loan = card(M("Teto do banco: R$ 1,3 mi · juros de 24% em 12 parcelas", 12), row(btn("R$ 345 mil", "sec", size=12), btn("R$ 690 mil", "sec", size=12), btn("R$ 1,3 mi", "sec", size=12), gap=8),
                title="Empréstimo bancário", gap=10, w="fill")
    budget = card(kv("Verba para reforços", "R$ 0"), kv("Teto da folha", "R$ 400 mil"), kv("Folga na folha", "R$ 18 mil", AMBER), title="Orçamento da diretoria", gap=10, w="fill")
    return screen("Finanças", kpis, row(chart, month, gap=18, w="fill", align="start"), row(budget, loan, gap=18, w="fill", align="start"), title="Finanças")


# ============================================================ 12 Meu clube
@scr("12-meu-clube")
def meu_clube():
    kpis = row(stat("Público projetado", "6.513", "24% do estádio"), stat("Renda por jogo", "R$ 124 mil", "contra Grêmio Maxi"), stat("Gramado", "90/100", "iluminação · sem cobertura", ACC), stat("Fator casa", "+2,9%", "na força do time", ACC), gap=14, w="fill")

    def stepper(v):
        return row(Box(Text("−", 13, 700, MUTED, w=10, align="c"), d="h", pad=(4, 7), stroke=BORDER, r=5), T(v, 13, 700, w=48, align="c"), Box(Text("+", 13, 700, MUTED, w=10, align="c"), d="h", pad=(4, 7), stroke=BORDER, r=5), gap=6)
    sectors = card(table([("Setor", None, "l"), ("Lugares", 70, "r"), ("Ocupação", 130, "l"), ("Público", 60, "r"), ("Preço", 150, "c")],
                         [[T(s, 13, 600), l, row(bar(o, ACC if o > .3 else AMBER, 70, 6), M(f"{int(o*100)}%", 12), gap=8), p, stepper(pr)] for s, l, o, p, pr in
                          [("Arquibancada", "16.020", .23, "3.844", "R$ 12"), ("Cadeiras", "6.675", .23, "1.601", "R$ 27"), ("Camarotes", "1.335", .2, "267", "R$ 90"), ("Visitante", "2.670", .3, "801", "R$ 18")]], row_h=44),
                   M("Sócios-torcedores: 1.133 · preço acima da referência afasta público e irrita a torcida.", 12), title="Estádio Donto · próximo jogo", action=chip("Só Estadual RR", MUTED), gap=10, w="fill")

    def obra(n, cost, days, ok):
        return row(col(T(n, 13, 600), M(f"{cost} · {days} dias", 12), gap=1, w="fill"), btn("Iniciar", "sec", size=11, h=28) if ok else chip("saldo insuficiente", MUTED), gap=10, w="fill", h=48, sides="b", stroke=SOFT)
    obras = card(obra("Ampliar arquibancada", "R$ 9,5 mi", 180, False), obra("Ampliar cadeiras", "R$ 7,0 mi", 150, False), obra("Novos camarotes", "R$ 5,0 mi", 120, False), obra("Melhorar CT (nível 1)", "R$ 600 mil", 90, True),
                 title="Obras", action=M("CT 0/3 · base 0/3", 12), gap=0, w=420)
    manut = card(row(M("Manutenção do gramado", 13), hsp(), seg(["Baixa", "Normal", "Alta"], 1, 11), btn("Alugar para shows", "ghost", size=11, h=28), gap=10, w="fill"), gap=10, w="fill")
    return screen("Meu clube", kpis, row(col(sectors, manut, gap=18, w="fill"), obras, gap=18, w="fill", align="start"), title="Meu clube", sub="Estádio Donto · 26.700 lugares")


# ============================================================ 13 Contratações
@scr("13-contratacoes")
def contratacoes():
    def fgroup(t, opts, a=0):
        return col(label(t), row(*[chip(o, ACC if i == a else MUTED, size=11) for i, o in enumerate(opts)], gap=5), gap=7)
    filt = card(fgroup("Posição", ["Todas", "GOL", "DEF", "MEI", "ATA"]), fgroup("Idade", ["Todas", "≤21", "≤25", "≤29"]), fgroup("Força", ["Todas", "60+", "70+", "80+"]),
                fgroup("Valor", ["Todos", "≤500 mil", "≤2 mi"], 1), fgroup("País", ["Todos", "Brasil", "Outros"]),
                row(Abs(34, 20, [(0, 0, Shape("rect", 34, 20, SURF3, r=10)), (2, 2, Shape("circle", 16, 16, "#ffffff"))]), T("Só sem clube", 13), gap=10),
                vsp(), btn("Limpar filtros", "ghost", size=12, w="fill"), title="Filtros", w=280, h="fill", gap=16)
    starter = {"ZAG": 64, "MEI": 63, "ATA": 61, "LD": 55, "GOL": 59, "VOL": 65, "PE": 61, "CA": 61}
    rows = [[pos_chip(p), col(T(n, 13, 600), M(c, 11), gap=0), str(a), force(f, f > starter[p]), M(v, 12), row(btn("Observar", "ghost", size=11, h=26), btn("Propor", "sec", size=11, h=26), gap=6)] for p, n, c, a, f, v in
            [("ZAG", "Mozerim Gorseres", "EC Bruquassu · Brasil", 20, 71, "R$ 480 mil"), ("MEI", "Lupe Danvira", "Sem clube", 27, 66, "livre"), ("ATA", "Rumalia Jozimrim", "União Zezera · Brasil", 21, 69, "R$ 450 mil"),
             ("LD", "Teco Brandal", "Clube Cassu · Brasil", 24, 64, "R$ 300 mil"), ("GOL", "Tanto Torrim", "União Jofidal · Brasil", 33, 68, "R$ 200 mil"), ("VOL", "Faro Quintel", "Sem clube", 30, 62, "livre"),
             ("PE", "Diel Marrano", "Atlético Nara · Brasil", 19, 63, "R$ 420 mil"), ("CA", "Ivo Pradal", "Grêmio Quarim · Brasil", 26, 65, "R$ 490 mil")]]
    res = card(row(Box(Text("Buscar nome ou clube", 12, 400, MUTED), d="h", w=280, h=34, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), M("1.204 atletas · mostrando os mais fortes", 12), hsp(), M("Ordenar: Força ▾", 12), gap=12, w="fill"),
               table([("Pos", 36, "l"), ("Jogador", None, "l"), ("Idade", 40, "c"), ("Força", 50, "c"), ("Pedido", 80, "l"), ("", 150, "r")], rows, row_h=44, sort=3, scroll=(50, 1204)),
               row(M("▲ = melhor que o seu titular na posição", 11), hsp(), btn("Carregar mais 50", "ghost", size=11, h=26), w="fill"), h="fill", gap=10)
    banner = Box(row(Shape("circle", 8, 8, AMBER), T("Janela fechada — abre em 05/01. Você pode observar e negociar contratos que começam depois.", 13), hsp(), M("Verba: R$ 0", 12), gap=10, w="fill"), d="v", w="fill", pad=(10, 14), fill=dim(AMBER, .1), stroke=dim(AMBER, .35), r=8)
    return screen("Contratações", tabs(["Busca", "Observados 2", "Propostas 0", "Contratos", "Leilão 0"]), banner, row(filt, res, gap=18, w="fill", h="fill", align="start"), title="Contratações", gap=14)


# ============================================================ 14 Clubes
@scr("14-clubes")
def clubes():
    data = [("AF", "#dc2626", "Atlético Ferfernto", "BA", "Jojonto Malia", "Estádio Ferra", 72), ("AM", "#ca8a04", "Atlético Mirim", "SP", "Finto Zabrimne", "Estádio Basene", 73),
            ("AN", "#7c3aed", "Atlético Nara", "SE", "Doferra Marane", "Estádio Roronto", 70), ("CC", "#2563eb", "Clube Cassu", "PA", "Dranridal Torrim", "Estádio Velne", 72),
            ("EB", "#16a34a", "EC Bruquassu", "GO", "Nebrimra Brimlia", "Estádio Brimdranlia", 75), ("EN", "#0891b2", "EC Nane", "AM", "Vares Sexi", "Estádio Rozimdal", 71),
            ("EZ", "#1d4ed8", "EC Zezimne", "AL", "Cavel Fernto", "Estádio Garoxi", 72), ("EZ", "#b91c1c", "EC Zimtires", "RJ", "Lirara Mozimra", "Estádio Ridal", 75),
            ("GF", "#e5e7eb", "Grêmio Fernto", "PB", "Nebaxi Dranpane", "Estádio Narone", 75), ("GQ", "#9333ea", "Grêmio Quarim", "RS", "Tilia Dojora", "Estádio Moxi", 71)]
    rows = [[row(crest(c, "#fff" if c != "#e5e7eb" else "#111", 26, t), T(n, 13, 600), gap=10), M(u, 12), T(tec, 13), M(e, 12), force(f), Text("›", 16, 400, MUTED)] for t, c, n, u, tec, e, f in data]
    tbl = card(table([("Clube", None, "l"), ("UF", 40, "c"), ("Técnico", 200, "l"), ("Estádio", 200, "l"), ("Força", 50, "c"), ("", 20, "c")], rows, row_h=44, sort=4, scroll=(10, 20)), h="fill", pad=(8, 14), gap=0)
    filters = row(seg(["Série A", "Série B", "Série C", "Série D", "Estadual", "Todas"]), Box(Text("País: Brasil ▾", 12, 600, TEXT), d="h", pad=(9, 12), stroke=BORDER, r=7),
                  Box(Text("Filtrar por clube, técnico ou estádio", 12, 400, MUTED), d="h", w=300, h=36, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), hsp(), M("20 clubes · Ctrl+K busca qualquer nome", 12), gap=12, w="fill")
    return screen("Clubes", filters, tbl, title="Clubes")


# ============================================================ 15 Feed
@scr("15-feed")
def feed():
    cats = [("CLUBE", ACC), ("PATROCÍNIO", AMBER), ("MERCADO", BLUE), ("FINANÇAS", PURPLE), ("CLÁSSICO", RED)]
    filters = row(seg(["Todos os clubes", "Meu clube"]), Box(Text("Competição: todas ▾", 12, 600, TEXT), d="h", pad=(9, 12), stroke=BORDER, r=7),
                  Box(Text("Tipo: todos ▾", 12, 600, TEXT), d="h", pad=(9, 12), stroke=BORDER, r=7), hsp(), M("6 eventos", 12), gap=12, w="fill")

    def item(t, c, s, sub, mine=False):
        return row(Shape("rect", 3, 40, c, r=2), col(row(Box(Text(t, 10, 800, c), d="h", pad=(2, 6), fill=dim(c, .15), r=4), T(s, 14, 600), gap=10), M(sub, 12), gap=4, w="fill"),
                   chip("Meu clube", ACC, size=10) if mine else None, gap=12, w="fill", pad=(12, 14), fill=SURF2, r=8)

    def day(d, *its):
        return col(label(d), *its, gap=8, w="fill")
    body = card(day("Hoje · 02/01", item("CLUBE", ACC, "Diretoria aprova o orçamento da temporada", "Teto da folha em R$ 400 mil; verba para reforços sai em 05/01.", True)),
                day("Ontem · 01/01", item("PATROCÍNIO", AMBER, "Quatro marcas querem patrocinar o Grêmio Bagadal", "Pequi Telecom lidera com R$ 40 mil/mês. Resposta até 16/01.", True),
                    item("MERCADO", BLUE, "Atlético Ferjone compra Litinto Neltine", "R$ 540 mil ao Clube Dovel; contrato até 2030."),
                    item("FINANÇAS", PURPLE, "Balanço de dezembro fechado", "Grêmio Bagadal termina o mês com +R$ 38 mil.", True),
                    item("CLÁSSICO", RED, "Grêmio Maxi × Grêmio Mominto abre o estadual", "Clássico da capital no dia 04/01, às 16h.")),
                gap=18, h="fill")
    side = card(*[row(chip(t, c, size=10), hsp(), M(n, 12), w="fill") for (t, c), n in zip(cats, ["1", "1", "1", "1", "1"])], title="Por tipo", gap=10, w=300)
    return screen("Feed", filters, row(body, side, gap=18, w="fill", h="fill", align="start"), title="Feed do mundo")


# ============================================================ 16 Competições
@scr("16-competicoes")
def competicoes():
    zones = {0: ACC, 1: ACC, 2: ACC, 3: ACC}
    clubs = ["Grêmio Maxi", "Grêmio Mominto", "União Zanto", "Grêmio Bagadal", "União Malures", "EC Nessu", "Sociedade Saxi", "Grêmio Vafilia"]
    rows = []
    for i, n in enumerate(clubs):
        rows.append([row(Shape("rect", 3, 20, zones.get(i, "#00000000"), r=2), T(str(i + 1), 13, 700, ACC if i < 4 else MUTED), gap=8), row(crest(["#16a34a", "#0891b2", AWAY, HOME, "#b91c1c", "#64748b", "#7c3aed", "#ea580c"][i], "#fff", 22), T(n, 13, 700 if i == 3 else 500), gap=10),
                     "0", "0", "0", "0", "+0", B("0"), row(*[Shape("circle", 8, 8, SURF3) for _ in range(5)], gap=3)])
    tbl = card(row(B("Campeonato Estadual RR", 16), chip("1ª fase · rodada 0 de 7", MUTED), hsp(), btn("Fases e chaves", "ghost", size=12), w="fill"),
               table([("#", 40, "l"), ("Clube", None, "l"), ("J", 28, "c"), ("V", 28, "c"), ("E", 28, "c"), ("D", 28, "c"), ("SG", 34, "c"), ("P", 30, "c"), ("Últimos", 70, "c")], rows, highlight=3, row_h=42, sort=7),
               row(chip("Semifinal", ACC), M("os 4 primeiros", 12), gap=8), h="fill", gap=12)
    side = col(card(M("Ninguém marcou ainda. Jogue a primeira rodada.", 12), title="Artilharia", gap=8), card(M("Nenhuma assistência ainda.", 12), title="Assistências", gap=8),
               card(*[kv(k, v) for k, v in [("Campeão 2026", "Grêmio Maxi"), ("Mais títulos", "União Zanto (9)"), ("Maior goleada", "6 × 0")]], title="Histórico", gap=8), gap=18, w=340)
    sel = row(Box(tabs(["Estadual RR", "Série D", "Copa do Brasil"], 0), w="fill", d="v"), Box(Text("Outras competições ▾", 12, 600, TEXT), d="h", pad=(9, 12), stroke=BORDER, r=7), gap=16, w="fill", align="end")
    return screen("Competições", sel, row(tbl, side, gap=18, w="fill", h="fill", align="start"), title="Competições")


# ============================================================ 17 Ficha da competição
@scr("17-ficha-competicao")
def ficha_comp():
    def group(n, clubs):
        return card(table([("#", 20, "l"), ("Clube", None, "l"), ("J", 24, "c"), ("SG", 30, "c"), ("P", 24, "c")], [[str(i + 1), T(c, 13, 600), "0", "+0", "0"] for i, c in enumerate(clubs)], row_h=34, zebra=False),
                    title=n, gap=6, pad=(14, 14))
    gs = [("Grupo A", ["Sociedade Ruvinto", "EC Jozelia", "Grêmio Velnene", "Sociedade Gornelia"]), ("Grupo B", ["EC Dranvel", "EC Lidal", "Atlético Mores", "Grêmio Nelssu"]),
          ("Grupo C", ["Grêmio Bagadal", "União Lires", "EC Baladal", "Clube Rixi"]), ("Grupo D", ["Sociedade Brimlira", "União Toral", "Grêmio Peixal", "EC Vanor"])]
    phases = tabs(["Grupos", "16 avos", "Oitavas", "Quartas", "Semifinal", "Final"], 0)
    body = col(phases, row(group(*gs[0]), group(*gs[1]), gap=16, w="fill"), row(group(*gs[2]), group(*gs[3]), gap=16, w="fill"), gap=16, w="fill")
    side = col(card(*[kv(k, v) for k, v in [("Formato", "64 clubes · grupos de 4"), ("Acesso", "4 sobem para a Série C"), ("Início", "10/04/2027"), ("Final", "15/09/2027")]], title="Sobre", gap=8),
               card(*[kv(k, "—") for k in ["Maior campeão", "Maior goleada", "Artilheiro de uma temporada"]], title="Recordes", gap=8), gap=18, w=340)
    body.children.append(row(M("Mostrando 4 de 16 grupos", 11), hsp(), Text("Ver os 16 grupos ↓", 12, 600, ACC), w="fill"))
    return screen("Competições", row(body, side, gap=18, w="fill", h="fill", align="start"), title="Série D", sub="Fase 1 · grupos · começa em 10/04", crumb=["Competições", "Série D"])


# ============================================================ 18 Técnicos
@scr("18-tecnicos")
def tecnicos():
    data = [("Finto Zabrimne", "Atlético Mirim", 8.2, "▲ 2"), ("Lirara Mozimra", "EC Zimtires", 7.9, "—"), ("Nelbrimlia Tane", "União Nadal", 7.6, "▼ 1"), ("Tilia Dojora", "Grêmio Quarim", 7.4, "▲ 1"),
            ("Gazane Nassu", "União Zezera", 7.1, "—"), ("Jojonto Malia", "Atlético Ferfernto", 6.9, "▼ 2"), ("Negassu Zevires", "União Tires", 6.5, "—"), ("Tazimssu Dranzelia", "Sociedade Torzane", 6.4, "▲ 3")]
    rows = [[T(str(i + 1), 13, 700, ACC if i < 3 else MUTED), Text(d, 11, 700, ACC if "▲" in d else (RED if "▼" in d else MUTED)), row(Abs(28, 28, [(0, 0, Shape("circle", 28, 28, SURF3)), (0, 7, Text(n[:1] + n.split()[1][:1], 11, 800, MUTED, w=28, align="c", h=14))]), T(n, 13, 600), gap=10),
             M(c, 13), row(bar(r / 10, ACC, 90, 6), T(f"{r:.1f}".replace(".", ","), 12, 700), gap=8)] for i, (n, c, r, d) in enumerate(data[:5])]
    rows.append([M("⋯", 14), "", M("209 técnicos", 12), "", ""])

    def me(pos, n, c, r, you=False):
        av = Abs(28, 28, [(0, 0, Shape("circle", 28, 28, dim(ACC, .2) if you else SURF3, ACC if you else None, 1.5)), (0, 7, Text("SC" if you else n[:1] + n.split()[1][:1], 11, 800, ACC if you else MUTED, w=28, align="c", h=14))])
        return [T(pos, 13, 700, ACC if you else MUTED), Text("—", 11, 700, MUTED), row(av, T(n, 13, 700 if you else 600), gap=10), M(c, 13), row(bar(r / 10, AMBER, 90, 6), T(f"{r:.1f}".replace(".", ","), 12, 700), gap=8)]
    rows += [me("213", "Jandral Mox", "EC Lidal", 1.8), me("214", "Samuel (você)", "Grêmio Bagadal", 1.7, True), me("215", "Ruvo Tanes", "Sociedade Ruvinto", 1.7), me("216", "Gael Brindo", "União Lires", 1.6)]
    tbl = card(table([("#", 36, "l"), ("Δ", 36, "c"), ("Técnico", None, "l"), ("Clube", 220, "l"), ("Reputação", 140, "l")], rows, highlight=7, row_h=42, sort=0), h="fill", pad=(8, 14), gap=0)
    return screen("Técnicos", row(Box(Text("Filtrar por técnico ou clube", 12, 400, MUTED), d="h", w=300, h=36, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), M("Atualizado no início de cada mês pelos resultados e pela reputação.", 12), gap=12),
                  tbl, title="Técnicos", sub="Ranking nacional")


# ============================================================ 19 Ficha do técnico
@scr("19-ficha-tecnico")
def ficha_tecnico():
    head = card(row(Abs(72, 72, [(0, 0, Shape("circle", 72, 72, SURF3, BORDER, 1)), (0, 22, Text("FZ", 24, 800, MUTED, w=72, align="c", h=28))]),
                    col(Text("Finto Zabrimne", 24, 800), M("Técnico · Brasil · 48 anos", 13), row(chip("1º no ranking", ACC), chip("Atlético Mirim", BLUE), gap=6), gap=4), hsp(),
                    row(stat("Reputação", "8,2", "de 10", ACC, w=130), stat("Títulos", "4", "carreira", w=130), stat("Tática", "14", "de 20", w=130), gap=10), gap=16, w="fill"), gap=0, pad=20)
    hist = card(table([("Temporada", 90, "l"), ("Clube", None, "l"), ("Divisão", 90, "l"), ("Posição", 80, "c"), ("Títulos", 120, "l")],
                      [["2026", "Atlético Mirim", "Série A", "2º", "Paulista"], ["2025", "Atlético Mirim", "Série A", "5º", "—"], ["2024", "Clube Cassu", "Série B", "1º", "Série B"], ["2023", "Clube Cassu", "Série B", "7º", "—"]], row_h=40),
                title="Carreira", gap=8, h="fill")
    attrs = card(*[row(M(k, 12, w=120), bar(v / 20, ACC if v >= 12 else AMBER, 160, 6), T(str(v), 12, 700), gap=10) for k, v in [("Tática", 14), ("Leitura de jogo", 13), ("Motivação", 15), ("Gestão de elenco", 12), ("Desenvolvimento", 9), ("Negociação", 11)]],
                 title="Atributos", gap=10, w=380)
    return screen("Técnicos", head, row(hist, attrs, gap=18, w="fill", h="fill", align="start"), title=None, crumb=["Técnicos", "Finto Zabrimne"])


# ============================================================ 20 Seleção
@scr("20-selecao")
def selecao():
    empty = card(row(Abs(56, 56, [(0, 0, Shape("circle", 56, 56, dim(ACC, .12), dim(ACC, .4), 1.5)), (0, 15, Text("BR", 18, 800, ACC, w=56, align="c", h=24))]),
                     col(B("Você ainda não treina uma seleção", 16), M("Os convites chegam pela Caixa quando a sua reputação passa de 6,0. Hoje: 1,7.", 13), bar(.17 / .6, AMBER, 360, 6), gap=6), gap=16), gap=0, pad=20)
    data = [("Brasil", 800), ("Franconia", 790), ("Argental", 780), ("Germania", 770), ("Iberia", 740), ("Estadana", 700), ("Lusitana", 680), ("Mexara", 660), ("Uruvia", 650), ("Japonia", 640)]
    rows = [[T(str(i + 1), 13, 700, ACC if i < 3 else MUTED), row(Box(w=22, h=15, fill=["#16a34a", "#2563eb", "#93c5fd", "#111", "#dc2626", "#ca8a04", "#15803d", "#0d9488", "#60a5fa", "#f5f5f5"][i], r=2, stroke=dim(MUTED, .6)), T(n, 13, 600), gap=10), M("0 jogos", 12), row(bar(p / 800, ACC, 160, 6), T(str(p), 12, 700), gap=8)] for i, (n, p) in enumerate(data)]
    tbl = card(table([("#", 36, "l"), ("Seleção", None, "l"), ("Jogos", 80, "c"), ("Pontos", 210, "l")], rows, row_h=40), title="Ranking mundial", action=M("define os potes dos sorteios", 12), gap=8, h="fill")
    return screen("Seleção", empty, tbl, title="Seleção")


# ============================================================ 21 Carreira
@scr("21-carreira")
def carreira():
    rep = card(row(Text("1,7", 44, 800, AMBER), M("de 10", 14), gap=8, align="end"), bar(.17, AMBER, 360, 10), M("Resultados acima do esperado, títulos e acessos sobem a reputação.", 12), title="Reputação", gap=10, w="fill")
    ct = card(row(crest(HOME, "#fff", 40, "GB"), col(B("Grêmio Bagadal", 15), M("Série D · desde 01/01/2027"), gap=2), gap=12),
              kv("Salário", "R$ 270,9 mil"), kv("Até", "31/12/2028"), kv("Multa para sair", "R$ 67,6 mil"),
              row(btn("Pedir +10%", "sec", size=12), btn("Pedir +25%", "sec", size=12), hsp(), btn("Pedir demissão", "danger", size=12), gap=8, w="fill"), title="Contrato", gap=10, w="fill")
    def plus(on=True):
        return Box(Text("+", 13, 800, BG if on else MUTED, w=10, align="c"), d="h", pad=(3, 6), fill=ACC if on else None, stroke=None if on else BORDER, r=6)
    attrs = card(row(*[col(*[row(M(k, 12, w=130), bar(v / 20, ACC, 150, 6), T(f"{v}/20", 12, 700, ACC if add else TEXT), Text(f"+{add}", 12, 800, ACC) if add else Box(w=18), plus(), gap=10) for k, v, add in grp], gap=12) for grp in
                       [[("Tática", 6, 1), ("Leitura de jogo", 5, 0), ("Motivação", 5, 0)], [("Gestão de elenco", 5, 0), ("Desenvolvimento", 5, 0), ("Negociação", 5, 0)]]], gap=40),
                 row(M("Jogos e títulos da temporada viram pontos na virada; cursos de licença somam mais.", 12), hsp(), btn("Desfazer", "ghost", size=12, h=30), btn("Aplicar 1 ponto", "pri", size=12, h=30), gap=8, w="fill"),
                 title="Atributos do técnico", action=chip("2 de 3 pontos restantes", ACC), gap=14, w="fill")
    hist = card(row(Abs(40, 40, [(0, 0, Shape("circle", 40, 40, SURF3))]), col(T("Primeira temporada", 14, 600), M("A sua história começa no Grêmio Bagadal.", 12), gap=2), gap=12), title="Histórico", gap=8, w="fill", h="fill")
    return screen("Carreira", row(rep, ct, gap=18, w="fill", align="start"), attrs, hist, title="Carreira", sub="Samuel · técnico desde 2027")


# ============================================================ 22 Saves
@scr("22-saves")
def saves():
    def sv(c, t, n, d, when, size, auto=False):
        return card(row(crest(c, "#fff", 44, t), col(B(n, 15), M(d), gap=2), hsp(), chip("autosave", MUTED) if auto else None, gap=12, w="fill"),
                    row(M(f"Salvo {when}", 12), hsp(), M(size, 12), w="fill"),
                    row(btn("Carregar", "pri", size=12, h=30), btn("Exportar…", "ghost", size=12, h=30), hsp(), btn("Excluir", "danger", size=12, h=30), gap=8, w="fill"), gap=12, w="fill")
    confirm = card(row(crest("#b91c1c", "#fff", 44, "FM"), col(B("Ferroviária MG", 15), M("Série B · 14/08/2029 · temporada 3"), gap=2), gap=12, w="fill"),
                   Box(row(Text("!", 14, 800, RED_T), col(T("Excluir este save?", 13, 700), M("A cópia .bak também sai. Não dá para desfazer.", 12), gap=2, w="fill"), gap=10, w="fill"), d="v", w="fill", pad=10, fill=dim(RED, .1), stroke=dim(RED, .4), r=8),
                   row(hsp(), btn("Cancelar", "ghost", "Esc", size=12, h=30), btn("Excluir de vez", "danger", "Enter", size=12, h=30), gap=8, w="fill"), gap=12, w="fill", accent=dim(RED, .5))
    grid = col(row(sv(HOME, "GB", "Grêmio Bagadal", "Série D · 02/01/2027 · temporada 1", "há 5 min", "4,2 MB"), sv(HOME, "GB", "Grêmio Bagadal", "Série D · 01/01/2027", "há 12 min", "4,1 MB", True), gap=18, w="fill"),
               row(confirm, sv("#7c3aed", "AN", "Atlético Nara", "Série A · 03/03/2031 · temporada 5", "12/12", "18,0 MB"), gap=18, w="fill"), gap=18, w="fill")
    info = Box(row(M("Pasta: ~/.local/share/uaifoot/saves · cada save guarda uma cópia .bak do anterior", 12), hsp(), Text("Abrir pasta", 12, 600, ACC), w="fill"), d="v", w="fill", pad=(10, 14), fill=SURF, stroke=BORDER, r=8)
    return screen("Saves", info, grid, title="Saves", sub="4 saves", right=row(Box(Text("Buscar técnico, clube ou pack", 12, 400, MUTED), d="h", w=260, h=34, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), btn("Importar…", "sec"), gap=10))


# ============================================================ 23 Configurações
@scr("23-config")
def config():
    def setting(n, sub, ctl):
        return row(col(T(n, 14, 600), M(sub, 12) if sub else None, gap=2, w="fill"), ctl, gap=16, w="fill", h=58, sides="b", stroke=SOFT)
    a = card(setting("Idioma", None, seg(["Português (Brasil)", "English", "Español"])), setting("Tema", None, seg(["Escuro", "Claro", "Sistema"])),
             setting("Tamanho da fonte", "ajusta toda a interface", seg(["Pequena", "Normal", "Grande", "Muito grande"], 1)),
             setting("Movimento", "reduzido tira confete e transições", seg(["Normal", "Reduzido"])), title="Aparência e acessibilidade", gap=0, w="fill")
    b = card(setting("Ritmo do avanço", "tempo de cada dia no modal de avanço", seg(["Lento", "Normal", "Rápido", "Instantâneo"], 1)),
             setting("Parar o avanço em", "o avanço para sozinho nesses eventos", row(toggle_chip("Jogo"), toggle_chip("Proposta"), toggle_chip("Lesão"), toggle_chip("Notícia", False), gap=6)),
             setting("Pausar a partida em", "gol e pênalti pausam 3 s; expulsão e lesão esperam você", row(toggle_chip("Gol"), toggle_chip("Pênalti"), toggle_chip("Expulsão"), toggle_chip("Lesão"), gap=6)),
             setting("Velocidade do ao vivo", None, seg(["1×", "2×", "4×"])),
             setting("Nível de caos", "zebras, lesões e viradas inesperadas", seg(["Baixo", "Normal", "Alto"], 1)), title="Jogo", gap=0, w="fill")
    c = card(setting("Sons da interface", None, seg(["Desligado", "Baixo", "Médio", "Alto"], 2)), setting("Som da partida", "apito, gol e cartão", seg(["Desligado", "Baixo", "Médio", "Alto"], 2)), title="Som", gap=0, w="fill")
    d = card(kv("Versão do jogo", "UaiFoot 1.0.0"), kv("Formato do save", "57"), kv("Pack carregado", "Brasfoot BRA 2027"), kv("Threads do motor", "18 de 24"), M("Versão e formato lidos do próprio jogo.", 11), title="Sobre", gap=10, w="fill")
    return screen("Configurações", row(col(a, b, gap=18, w="fill"), col(c, d, gap=18, w=460), gap=18, w="fill", align="start"), title="Configurações")


# ============================================================ 24 Avanço de dias (modal)
@scr("24-avanco")
def avanco():
    base = inicio(False)
    days = [("09/01", "Sex", [("JOGO", BLUE, "Estadual: Grêmio Maxi 2 × 1 União Malures"), ("LESÃO", RED, "Velres Mixi (PE) fora 2 semanas")], False),
            ("08/01", "Qui", [("TREINO", ACC, "Técnico · condição média 99%")], False),
            ("07/01", "Qua", [("MERCADO", BLUE, "Atlético Ferjone sonda Tivel Rovelra (ZAG)")], False)]
    rows = []
    for d, wd, evs, _ in days:
        rows.append(row(col(B(d, 14), M(wd, 11), gap=0, w=50), col(*[row(chip(t, c), T(s, 13), gap=8) for t, c, s in evs], gap=6, w="fill"), gap=14, w="fill", pad=(12, 0), sides="b", stroke=SOFT, align="start"))
    modal = Box(row(label("Avançando", ACC), hsp(), M("Ritmo: Normal", 12), w="fill"),
                row(Text("Sábado, 10/01", 30, 800), hsp(), col(M("falta 1 dia para o jogo", 12), bar(.85, ACC, 200, 8), gap=6, align="end"), w="fill", align="end"),
                *rows, vsp(),
                row(M("Resumo: 1 jogo do estadual · 1 lesão · 1 sondagem", 12), hsp(), btn("Parar", "ghost", "Esc"), btn("Ir para o jogo", "pri", "Enter"), gap=10, w="fill"),
                d="v", w=640, h=520, pad=26, gap=14, fill=SURF, stroke=BORDER, r=14, shadow=True)
    return Abs(W, H, [(0, 0, base), (0, 0, Shape("rect", W, H, "#000000a6")), ((W - 640) / 2, (H - 520) / 2, modal)])


# ============================================================ 25 Pré-jogo
@scr("25-pre-jogo")
def pre_jogo():
    def lineup(team, c, cs, force_, players, bench, you=False):
        if you:
            pick = col(M("Camisa", 11), row(*[Box(shirt(cc, 18, ss, 1), d="h", pad=(4, 6), stroke=ACC if i == 0 else BORDER, r=6, fill=dim(ACC, .12) if i == 0 else None) for i, (cc, ss) in enumerate([(c, cs), ("#f2f6f3", c), ("#111", c)])], gap=3), gap=3, align="end")
        else:
            pick = col(M("Camisa (escolha dele)", 11), Box(shirt(c, 18, cs, 1), d="h", pad=(4, 6)), gap=3, align="end")
        return card(row(crest(c, cs, 44, team[:1] + team.split()[1][:1]), col(row(B(team, 16), chip("Você", ACC) if you else None, gap=8), M(f"4-3-3 · força dos titulares {force_}"), gap=2), hsp(), pick, gap=12, w="fill"),
                    row(M("Forma", 12), *[Box(Text(r, 11, 800, BG, w=10, align="c"), d="h", pad=(2, 4), fill={"V": ACC, "E": MUTED, "D": RED}[r], r=4) for r in "VEDVV"], gap=5),
                    table([("", 32, "l"), ("", None, "l"), ("", 40, "c")], [[pos_chip(p), row(shirt(c, 14, cs, 1), T(n, 13, 600), gap=8), force(f)] for p, n, f in players], head=False, row_h=30, zebra=True),
                    row(Text("▸ Banco (7)", 13, 700, TEXT), M(bench, 12), hsp(), Text("abrir", 12, 600, ACC) if you else None, gap=10, w="fill", h=36, pad=(0, 10), fill=SURF2, r=6),
                    w="fill", gap=10)
    home = [("GOL", "Timassu Rubadal", 59), ("LE", "Laxi Tidranxi", 64), ("ZAG", "Tivel Rovelra", 64), ("ZAG", "Zimres Gadarim", 62), ("LD", "Brubassu Pevel", 55), ("VOL", "Ravixi Virim", 65), ("MC", "Dassu Rilura", 62), ("MEI", "Mivel Davadal", 63), ("PE", "Gorlan Vixe", 60), ("CA", "Canto Brimdal", 61), ("PD", "Brimnara Josedal", 57)]
    away = [("GOL", "Darim Cares", 76), ("LE", "Dovirim Ferxi", 63), ("ZAG", "Cabrulia Ronto", 75), ("ZAG", "Nexi Jone", 74), ("LD", "Torbrimdal Velpalia", 61), ("VOL", "Dabavel Lanto", 76), ("MC", "Gagorra Danto", 74), ("MEI", "Luxi Nelcane", 73), ("PE", "Cares Quaquassu", 74), ("CA", "Rurim Nerora", 76), ("PD", "Gornto Brulixi", 73)]
    mid = col(card(Text("63 × 72", 26, 800, TEXT, w="fill", align="c"), M("força dos titulares", 11, w="fill", align="c"), Box(w="fill", h=1, fill=BORDER),
                   *[col(row(M(k, 12), hsp(), w="fill"), row(T(a, 12, 700, w=30), bar(fa, HOME, 70, 6), bar(fb, AWAY, 70, 6), T(b, 12, 700, w=30, align="r"), gap=6), gap=4) for k, a, b, fa, fb in
                     [("Defesa", "65", "73", .65, .73), ("Meio", "65", "74", .65, .74), ("Ataque", "64", "75", .64, .75)]], gap=10, pad=14),
              card(M("Primeiro encontro entre os\ndois nas temporadas guardadas.", 12), title="Confronto", gap=6, pad=14),
              card(M("Chance pelo motor", 11), row(col(B("22%", 15, ACC), M("vitória", 11), gap=0, align="center"), col(B("26%", 15), M("empate", 11), gap=0, align="center"), col(B("52%", 15, RED_T), M("derrota", 11), gap=0, align="center"), gap=18, w="fill", justify="center"), gap=8, pad=14),
              gap=14, w=250)
    return screen("Início", row(lineup("Grêmio Bagadal", HOME, "#ffffff", 63, home, "Gorlan, Henrique, Igor, Jonas…", True), mid, lineup("União Zanto", AWAY, "#111111", 72, away, "7 reservas"), gap=16, w="fill", h="fill", align="start"),
                  title="Dia de jogo", sub="Campeonato Estadual RR · rodada 1 · Estádio Donto · público estimado 7.657",
                  right=row(btn("Simular direto", "ghost", "S"), btn("Ajustar tática", "sec", "A"), gap=10), adv="Apito inicial", date="Dom, 11/01/2027", next_txt="Hoje: Casa vs União Zanto · 16h")

# ============================================================ 26 Ao vivo
SCORE_Y = 108  # topo da área abaixo do placar: gavetas e avisos nunca cobrem o placar (P29)

# 4-3-3 clássico (4-1-2-3) ao vivo, postura Equilibrada: (número, x, y) em % no referencial de quem ataca
# (x 0 = própria linha de fundo, y 0 = lateral esquerda). Alturas e corredores de Docs/formacoes-referencia.md
# §6 (linhas em 25 + 8,5·row, GOL em 8, LE/LD +12, PE/PD −4); todos caem na faixa real da §7. Dois desvios para
# os discos dos dois times não se sobreporem: os MC em 55 (na linha 3, 50,5, ficam em cima dos MC do adversário)
# e PE/PD no corredor 20/80 (em 24/76 encostam no zagueiro adversário no celular).
LIVE_433 = [(1, 8, 50), (3, 45.5, 14), (4, 33.5, 29), (5, 33.5, 71), (2, 45.5, 86), (8, 42, 50),
            (6, 55, 38), (10, 55, 62), (11, 63.5, 20), (9, 67.5, 50), (7, 63.5, 80)]


def live_xy(home, vertical=False):
    """[(cx, cy, número)] do LIVE_433 no campo. Horizontal: o mandante ataca para a direita (esquerda dele em cima);
    vertical (celular): o mandante ataca para cima. O visitante é o espelho nos dois eixos."""
    out = []
    for n, x, y in LIVE_433:
        cx, cy = (y / 100, 1 - x / 100) if vertical else (x / 100, y / 100)
        out.append((cx, cy, n) if home else (1 - cx, 1 - cy, n))
    return out


def live_base(minute="21'", score=("1", "0"), modal=None, notice=None):
    pl = [(x, y, disc(HOME, "#ffffff", 26, n, "#fff", gk_of=HOME if n == 1 else None, card="CA" if n == 4 else None)) for x, y, n in live_xy(True)]
    pl += [(x, y, disc(AWAY, "#111111", 26, n, BG, gk_of=AWAY if n == 1 else None)) for x, y, n in live_xy(False)]
    pl.append((.70, .47, Shape("circle", 11, 11, "#ffffff", BG, 1)))
    pl.append((.675, .4, Box(Text("9 · Canto", 11, 700, BG), d="h", pad=(3, 8), fill=ACC, r=9)))
    ph = 380 if notice else 410
    controls = col(row(M("Postura", 12, w=64), seg(["Retranca", "Defensiva", "Equilibrada", "Ofensiva", "Ataque"], 2, 11, keys=list("QWERY")), hsp(),
                       btn("Substituir · 5", "pri", "T", size=12), gap=10, w="fill"),
                   row(M("Formação", 12, w=64), seg(["4-3-3", "4-4-2", "4-2-3-1"], 0, 11), btn("Outras ⋯", "ghost", "F", size=11, h=28), hsp(),
                       M("clique num jogador para trocá-lo", 11), gap=10, w="fill"), gap=8, w="fill")
    field = card(pitch_h(720, ph, pl), controls, gap=10, pad=14, align="center")
    score_bar = row(col(label("Estadual RR · rodada 1"), M("Estádio Donto · 7.657", 11), gap=2), hsp(), chip("Você", ACC), B("Grêmio Bagadal", 17), crest(HOME, "#fff", 36, "GB"),
                    Box(Text(score[0], 32, 800, TEXT), Text("×", 18, 400, MUTED), Text(score[1], 32, 800, TEXT), d="h", gap=12, pad=(4, 16), fill=BG, r=8, align="center"),
                    crest(AWAY, "#111", 36, "UZ"), B("União Zanto", 17), hsp(),
                    Box(Shape("circle", 8, 8, ACC), Text(minute, 18, 800, ACC), d="h", gap=8, pad=(7, 12), fill=dim(ACC, .14), r=8, align="center"),
                    seg(["Pausar", "1×", "2×", "4×"], 1, 11, keys=["Espaço", "1", "2", "3"]), btn("Pular", "ghost", "S", size=12), gap=12, w="fill", h=76, pad=(0, 18), fill=SURF, stroke=BORDER, r=12)
    stats = card(row(crest(HOME, "#fff", 18, "GB"), hsp(), crest(AWAY, "#111", 18, "UZ"), w="fill"),
                 *[row(T(a, 13, 700, w=32), bar(fa, HOME, 80, 6), M(k, 11, w=74, align="c"), bar(1 - fa, AWAY, 80, 6), T(b, 13, 700, w=32, align="r"), gap=6, w="fill", justify="center") for k, a, b, fa in
                   [("Posse", "52%", "48%", .52), ("Finalizações", "1", "3", .25), ("No alvo", "0", "0", .5), ("Escanteios", "2", "1", .67), ("Faltas", "1", "6", .14)]], gap=7, pad=14)

    def ev(m, t, c, s, hl=False):
        return row(T(m, 12, 800, ACC if hl else MUTED, w=26), Box(Text(t, 11, 800, BG if c != MUTED else TEXT), d="h", pad=(1, 5), fill=c, r=4) if t else Box(w=0), T(s, 12, 600 if hl else 400, TEXT if hl else MUTED, w="fill"), gap=8, w="fill", pad=(6, 8), fill=dim(ACC, .12) if hl else None, r=6)
    narr = card(ev("18'", "GOL", ACC, "Canto Brimdal de cabeça! Bagadal na frente.", True), ev("18'", "", MUTED, "Brimnara cruza da direita"), ev("14'", "", MUTED, "Nexi Jone finaliza por cima"),
                ev("6'", "CA", AMBER, "Amarelo para Tivel Rovelra"), ev("1'", "", MUTED, "Bola rolando no Estádio Donto"), title="Lance a lance", gap=4, h="fill", pad=14)

    def gm(a, s, b, hl=False, mine=False):
        return row(T(a, 12, 700 if mine else 400, TEXT if mine else MUTED, w="fill", align="r"), Box(Text(s, 12, 800, ACC if hl else TEXT), d="h", w=44, justify="center"), T(b, 12, 700 if mine else 400, TEXT if mine else MUTED, w="fill"),
                   gap=6, w="fill", h=24, fill=dim(ACC, .12) if hl else None, r=5)
    games = card(gm("Grêmio Bagadal", "1×0", "União Zanto", True, True), gm("Grêmio Maxi", "0×0", "Grêmio Mominto"), gm("União Malures", "1×0", "Grêmio Vafilia", True), gm("EC Nessu", "0×1", "Sociedade Saxi"),
                 title="Jogos agora · Estadual", action=M("Tab: todos (108)", 11), gap=2, pad=14, w="fill")
    tb = card(table([("#", 20, "l"), ("Δ", 18, "c"), ("Clube", None, "l"), ("P", 22, "c"), ("SG", 26, "c")],
                    [["1", Text("▲", 11, 700, ACC), T("Grêmio Bagadal", 12, 700), "3", "+1"], ["2", Text("▲", 11, 700, ACC), "União Malures", "3", "+1"], ["3", Text("▼", 11, 700, RED_T), "Sociedade Saxi", "3", "+1"],
                     ["4", "", "Grêmio Maxi", "1", "+0"], ["5", "", "Grêmio Mominto", "1", "+0"]], highlight=0, row_h=26, head=True),
              title="Classificação ao vivo", gap=4, pad=14, w="fill")
    left = col(score_bar, notice, row(col(field, row(games, tb, gap=14, w="fill"), gap=14, w="fill"), col(stats, narr, gap=14, w=360, h="fill"), gap=14, w="fill", h="fill"), gap=14, w="fill", h="fill")
    base = Box(left, d="v", w=W, h=H, pad=(18, 22))
    if not modal:
        return base
    mw, mh = 620, 330
    return Abs(W, H, [(0, 0, base), (0, 0, Shape("rect", W, H, "#000000a6")), ((W - mw) / 2, (H - mh) / 2, Box(*modal, d="v", w=mw, h=mh, pad=26, gap=14, fill=SURF, stroke=BORDER, r=14, shadow=True))])

@scr("26-ao-vivo")
def ao_vivo():
    return live_base()


@scr("27-intervalo")
def intervalo():
    m = [label("Intervalo", ACC), Text("Grêmio Bagadal 1 × 0 União Zanto", 22, 800), M("Na frente, mas o adversário cresceu nos últimos 15 minutos.", 13),
         label("Preleção · escolha uma"), row(btn("Elogiar", "sec", "1", w="fill", h=40), btn("Cobrar intensidade", "sec", "2", w="fill", h=40), btn("Pedir calma", "sec", "3", w="fill", h=40), gap=10, w="fill"),
         M("A postura do 2º tempo muda na barra da partida (Q W E R Y). Com o modal aberto, só os atalhos dele valem.", 12), vsp(), row(hsp(), btn("Substituir", "ghost", "T"), btn("Começar 2º tempo", "pri", "Enter"), gap=10, w="fill")]
    return live_base("Intervalo", ("1", "0"), m)


# ============================================================ 28 Pós-jogo
@scr("28-pos-jogo")
def pos_jogo():
    head = card(row(hsp(), col(crest(HOME, "#fff", 56, "GB"), B("Grêmio Bagadal", 15), gap=6, align="center"),
                    col(Text("2 × 1", 44, 800), chip("VITÓRIA", ACC, True), gap=6, align="center"),
                    col(crest(AWAY, "#111", 56, "UZ"), B("União Zanto", 15), gap=6, align="center"), hsp(), gap=50, w="fill", align="center"),
                row(M("18' Canto · 63' Mivel", 12, w="fill", align="r"), M("·", 12), M("71' Rurim", 12, w="fill"), gap=10, w="fill"), gap=12, pad=22, fill=SURF2, accent=dim(ACC, .4))
    notes = card(table([("", 32, "l"), ("Jogador", None, "l"), ("Nota", 50, "c"), ("", 90, "l")],
                       [[pos_chip(p), row(T(n, 13, 600), chip("Craque", AMBER) if n == "Canto Brimdal" else None, gap=8), Box(Text(f"{v:.1f}".replace(".", ","), 12, 800, BG), d="h", pad=(2, 6), fill=ACC if v >= 7 else (AMBER if v >= 6 else RED), r=4), M(s, 11)] for p, n, v, s in
                        [("CA", "Canto Brimdal", 8.4, "1 gol"), ("MEI", "Mivel Davadal", 7.6, "1 gol"), ("ZAG", "Tivel Rovelra", 7.0, ""), ("VOL", "Ravixi Virim", 6.8, ""), ("GOL", "Timassu Rubadal", 6.5, "1 defesa difícil"), ("LD", "Brubassu Pevel", 5.6, "amarelo")]], row_h=36),
                 title="Notas", action=Text("Ver todas ›", 12, 600, ACC), gap=8, w="fill", h="fill")
    stats = card(row(crest(HOME, "#fff", 20, "GB"), hsp(), crest(AWAY, "#111", 20, "UZ"), w="fill"),
                 *[row(T(a, 13, 700, w=36), bar(fa, HOME, 96, 6), M(k, 11, w=80, align="c"), bar(1 - fa, AWAY, 96, 6), T(b, 13, 700, w=36, align="r"), gap=6, w="fill", justify="center") for k, a, b, fa in
                   [("Posse", "48%", "52%", .48), ("Finalizações", "9", "11", .45), ("No alvo", "5", "3", .62), ("Escanteios", "4", "6", .4), ("Faltas", "12", "9", .57)]], title="Estatísticas", gap=10, w=420)
    effects = card(kv("Torcida", "▲ +4", ACC), kv("Diretoria", "▲ +2", ACC), kv("Bilheteria", "R$ 124 mil", ACC), kv("Lesões", "nenhuma"), title="Efeitos", gap=8, w=300)
    tb = card(table([("#", 20, "l"), ("Clube", None, "l"), ("P", 22, "c")], [["1", T("Grêmio Bagadal", 12, 700), "3"], ["2", "União Malures", "3"], ["3", "Sociedade Saxi", "3"], ["4", "Grêmio Maxi", "1"]], highlight=0, row_h=28), title="Estadual RR", gap=6, w=300)
    return screen("Início", head, row(notes, stats, col(effects, tb, gap=18), gap=18, w="fill", h="fill", align="start"), title="Fim de jogo", adv="Continuar",
                  date="Dom, 11/01/2027", next_txt="Próximo: Fora vs Grêmio Maxi · 14/01")


# ============================================================ 29 Fim de temporada
@scr("29-fim-temporada")
def fim_temporada():
    head = card(row(col(label("Temporada 2027 encerrada", ACC), Text("Acesso à Série C!", 30, 800), M("O Grêmio Bagadal terminou a Série D em 3º e subiu.", 14), gap=6), hsp(),
                    row(stat("Série D", "3º", "acesso", ACC, w=140), stat("Estadual", "Vice", "final perdida", AMBER, w=140), stat("Copa do Brasil", "2ª fase", "eliminado", w=140), gap=10), w="fill", align="center"), pad=22, fill=SURF2, accent=dim(ACC, .4))
    goals = card(*[row(Shape("circle", 10, 10, c), T(m, 13, w="fill"), Text(r, 12, 700, c), w="fill") for m, r, c in [("Estadual: semifinal", "cumprida", ACC), ("Série D: passar da 1ª fase", "superada", ACC), ("Folha ≤ R$ 400 mil", "falhou", RED_T)]],
                 Box(w="fill", h=1, fill=BORDER), kv("Reputação", "1,7 → 2,9", ACC), kv("Pontos de atributo", "+3", ACC), title="Metas", gap=10, w="fill")
    awards = card(*[row(chip(t, AMBER), T(n, 13, 600, w="fill"), M(s, 12), w="fill") for t, n, s in [("ARTILHEIRO", "Canto Brimdal", "14 gols"), ("CRAQUE", "Mivel Davadal", "nota 7,4"), ("REVELAÇÃO", "Ruan Pexil", "19 anos")]],
                  title="Destaques do clube", gap=10, w="fill")
    nxt = card(*[row(M(k, 13, w=150), T(v, 13, 600)) for k, v in [("Contratos que acabam", "5 jogadores"), ("Aposentadorias", "Tivel Rovelra (31)"), ("Promoções da base", "2 sugeridas"), ("Orçamento 2028", "R$ 4,1 mi (+38%)")]],
               title="Antes da próxima temporada", gap=10, w="fill")
    return screen("Início", head, row(goals, awards, nxt, gap=18, w="fill", align="start"), title="Fim de temporada", adv="Começar 2028", date="Dom, 12/12/2027", next_txt="")


# ============================================================ 30 Demissão
@scr("30-demissao")
def demissao():
    base = inicio(False)
    modal = Box(row(Abs(48, 48, [(0, 0, Shape("circle", 48, 48, dim(RED, .15), dim(RED, .5), 1.5)), (0, 11, Text("!", 22, 800, RED, w=48, align="c", h=26))]),
                    col(label("Diretoria", RED), Text("Você foi demitido", 24, 800), gap=2), gap=14),
                M("Cinco derrotas seguidas e a confiança da diretoria abaixo de 20%.\nO Grêmio Bagadal agradece o trabalho e paga a multa do contrato.", 13),
                row(stat("Jogos", "24", "8V 4E 12D"), stat("Multa recebida", "R$ 67 mil", ""), stat("Reputação", "2,9 → 2,4", "", RED), gap=10, w="fill"), vsp(),
                row(btn("Ver carreira", "ghost"), hsp(), btn("Procurar clube", "pri", "Enter"), gap=10, w="fill"),
                d="v", w=600, h=380, pad=26, gap=16, fill=SURF, stroke=dim(RED, .4), r=14, shadow=True)
    return Abs(W, H, [(0, 0, base), (0, 0, Shape("rect", W, H, "#000000b3")), ((W - 600) / 2, (H - 380) / 2, modal)])


# ============================================================ 31 Ficha do clube
@scr("31-ficha-clube")
def ficha_clube():
    head = card(row(crest(AWAY, "#111", 72, "UZ"), col(Text("União Zanto", 26, 800), M("Estadual RR · sem divisão nacional · fundado em 1921", 13),
                                                    row(chip("3º no estadual", ACC), chip("Técnico: Vaxi Dorral", BLUE), gap=6), gap=4), hsp(),
                    row(stat("Força", "74", "", ACC, w=130), stat("Torcida", "Média", "", w=130), stat("Saldo", "R$ 1,9 mi", "", w=130), gap=10), gap=16, w="fill"), pad=20)
    squad = card(table([("Pos", 36, "l"), ("Jogador", None, "l"), ("Idade", 40, "c"), ("Força", 44, "c"), ("", 140, "r")],
                       [[pos_chip(p), T(n, 13, 600), str(a), force(f), row(btn("Observar", "ghost", size=11, h=26), btn("Propor", "sec", size=11, h=26), gap=6)] for p, n, a, f in
                        [("GOL", "Darim Cares", 28, 76), ("ZAG", "Cabrulia Ronto", 26, 75), ("VOL", "Dabavel Lanto", 24, 76), ("CA", "Rurim Nerora", 29, 76), ("MEI", "Luxi Nelcane", 22, 73)]], row_h=42),
                 title="Elenco", action=M("23 jogadores", 12), gap=8, w="fill", h="fill")
    side = col(card(*[kv(k, v) for k, v in [("Estádio", "Arena Zanto · 31 mil"), ("Títulos", "9 estaduais"), ("Rival", "Grêmio Bagadal"), ("Uniformes", "")]],
                    row(*[shirt(c, 30, s, 1.5) for c, s in [(AWAY, "#111"), ("#111111", AWAY), ("#f2f6f3", AWAY)]], gap=12), title="Clube", gap=10),
               card(*[row(M(d, 12, w=40), T(s, 13, w="fill")) for d, s in [("2026", "Campeão estadual"), ("2025", "Vice estadual"), ("2024", "3º estadual")]], title="Histórico", gap=8), gap=18, w=360)
    return screen("Clubes", head, row(squad, side, gap=18, w="fill", h="fill", align="start"), title=None, crumb=["Clubes", "União Zanto"])


# ============================================================ 32 Editor de packs
@scr("32-editor-packs")
def editor():
    tree = card(*[row(Text(i, 12, 700 if on else 400, TEXT if on else MUTED), hsp(), M(n, 11), w="fill", pad=(7, 10), fill=dim(ACC, .12) if on else None, r=6) for i, n, on in
                  [("Países", "16", False), ("Competições", "52", False), ("Clubes", "830", True), ("Jogadores", "27.181", False), ("Técnicos", "830", False), ("Estádios", "812", False)]], title="Brasfoot BRA 2027", gap=2, w=240, h="fill")
    rows = [[row(crest(c, "#fff", 22, t), T(n, 13, 600), gap=10), M(u, 12), M(d, 12), force(f)] for t, c, n, u, d, f in
            [("GB", HOME, "Grêmio Bagadal", "RR", "Série D", 63), ("UZ", AWAY, "União Zanto", "RR", "—", 74), ("GM", "#16a34a", "Grêmio Maxi", "RR", "—", 70), ("AM", "#ca8a04", "Atlético Mirim", "SP", "Série A", 73)]]
    lst = card(Box(Text("Buscar clube", 12, 400, MUTED), d="h", w="fill", h=34, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG),
               table([("Clube", None, "l"), ("UF", 34, "c"), ("Divisão", 70, "l"), ("Força", 44, "c")], rows, sel=0, row_h=40, scroll=(4, 830)), w=480, h="fill", gap=10)

    def field(k, v, w="fill"):
        return col(label(k), Box(Text(v, 13, 500, TEXT), d="h", w="fill", h=36, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), gap=6, w=w)
    form = card(row(crest(HOME, "#fff", 52, "GB"), col(B("Grêmio Bagadal", 18), M("id clube/rr/gremio-bagadal", 11), gap=2), hsp(), btn("Trocar escudo…", "ghost", size=12), gap=12, w="fill"),
                row(field("Nome", "Grêmio Bagadal"), field("Sigla", "GB", 90), gap=12, w="fill"), row(field("Estado", "RR"), field("Estádio", "Estádio Donto"), gap=12, w="fill"),
                col(label("Cores"), row(*[Box(w=32, h=32, fill=c, r=6, stroke=dim(MUTED, .6)) for c in [HOME, "#ffffff", "#111111"]], gap=8), gap=6),
                vsp(), row(M("Alterações não salvas: 2", 12), hsp(), btn("Descartar", "ghost"), btn("Salvar no pack", "pri"), gap=10, w="fill"), w="fill", h="fill", gap=16)
    content = row(tree, lst, form, gap=18, w="fill", h="fill", align="start")
    top = row(btn("‹ Título", "ghost", "Esc", size=12, h=30), Text("Editor de packs", 24, 800), chip("2 alterações não salvas", AMBER), hsp(), btn("Validar", "sec"), btn("Exportar pack…", "pri"), gap=12, w="fill")
    return Box(top, content, d="v", w=W, h=H, pad=(24, 28), gap=18)


# ============================================================ 33+ Ao vivo: alertas e edição
# Três classes de alerta (P6): PAUSA ATÉ DECIDIR (lesão que tira de campo, expulsão sua), selo "Jogo pausado",
# sem relógio e sempre "Decidir depois"; PAUSA CURTA (gol dos dois times, pênalti), a mesma barra de contagem e
# "Esperar"; AVISO (amarelo, cansaço, lesão leve, outro campo), faixa sob o placar que some em 6 s.
def over(base, node, x=None, y=None, dimc="#000000a6"):
    nw, nh = size_of(node)
    x = (W - nw) / 2 if x is None else x
    y = (H - nh) / 2 if y is None else y
    return Abs(W, H, [(0, 0, base), (0, 0, Shape("rect", W, H, dimc)), (x, y, node)])


def paused():
    return row(chip("⏸ Jogo pausado", AMBER), M("o jogo espera a sua decisão", 12), gap=10)


def countdown(txt, frac=.6):
    return col(row(chip("Pausa curta", BLUE), M(txt, 12), hsp(), M("muda em Configurações › Pausar a partida em", 11), gap=8, w="fill"), bar(frac, BLUE, 548, 4), gap=8, w="fill")


def goal_modal(ours=True):
    c, cs, sc, minute = (HOME, "#fff", ("1", "0"), "18'") if ours else (AWAY, "#111", ("1", "1"), "52'")
    who = ("Canto Brimdal", "9", "18' · de cabeça · assistência de Brimnara Josedal", ["3º gol na temporada", "nota 7,8"]) if ours else \
          ("Rurim Nerora", "9", "52' · chute de fora da área · sem assistência", ["7º gol na temporada"])
    title = "GOL!" if ours else "GOL do União Zanto"
    acc = ACC if ours else AWAY
    card_ = Box(
        Text(title, 64 if ours else 40, 800, acc, w="fill", align="c"),
        row(crest(HOME, "#fff", 40, "GB"), Box(Text(sc[0], 40, 800), Text("×", 22, 400, MUTED), Text(sc[1], 40, 800), d="h", gap=14, align="center"), crest(AWAY, "#111", 40, "UZ"), gap=22, w="fill", justify="center"),
        row(Abs(52, 48, [(0, 0, shirt(c, 48, cs, 2)), (0, 15, Text(who[1], 18, 800, "#fff" if ours else BG, w=52, align="c", h=22))]),
            col(B(who[0], 18), M(who[2], 13), row(*[chip(t, acc) for t in who[3]], gap=6), gap=4), gap=14, w="fill", pad=14, fill=SURF2, r=10),
        countdown("o jogo continua em 3 s"),
        row(btn("Esperar", "ghost", "Esc"), hsp(), btn("Substituir", "sec", "T") if ours else btn("Ajustar tática", "sec", "A"), btn("Continuar", "pri", "Espaço"), gap=10, w="fill"),
        d="v", w=600, pad=28, gap=18, fill=SURF, stroke=dim(acc, .6), sw=2, r=16, shadow=True)
    return over(live_base(minute, sc), card_)


@scr("33-ao-vivo-gol")
def ao_vivo_gol():
    return goal_modal(True)


@scr("33b-ao-vivo-gol-adversario")
def ao_vivo_gol_adv():
    return goal_modal(False)


@scr("34-ao-vivo-lesao")
def ao_vivo_lesao():
    bench = [("PE", "Gorlan Vixe", 60, True), ("ATA", "Igor Sabre", 57, False), ("MC", "Jonas Prado", 58, False)]
    rows = [row(pos_chip(p), col(T(n, 13, 600), M("mesma posição · entra no lugar direto" if rec else "muda a formação para 4-4-2", 11), gap=0, w="fill"), force(f), M("cond. 100%", 11),
                btn("Entrar", "pri" if rec else "sec", "Enter" if rec else None, size=12, h=30), gap=12, w="fill", pad=(10, 12), fill=dim(ACC, .1) if rec else SURF2, r=8, stroke=dim(ACC, .4) if rec else None) for p, n, f, rec in bench]
    card_ = Box(
        row(Abs(48, 48, [(0, 0, Shape("circle", 48, 48, dim(RED, .15), dim(RED, .5), 1.5)), (0, 10, Text("+", 24, 800, RED_T, w=48, align="c", h=28))]),
            col(label("Lesão · 34'", RED_T), Text("Velres Mixi não pode continuar", 20, 800), M("Sentiu a coxa numa arrancada · previsão: 2 semanas fora", 13), gap=3), gap=14),
        row(paused(), hsp(), M("Trocas: 1 de 5 · janelas: 0 de 3", 12), w="fill"),
        label("Quem entra?"), *rows,
        row(btn("Decidir depois (fica com 10)", "ghost", "Esc"), hsp(), btn("Ver todo o banco", "sec", "T"), gap=10, w="fill"),
        d="v", w=620, pad=26, gap=14, fill=SURF, stroke=dim(RED, .5), sw=1.5, r=16, shadow=True)
    return over(live_base("34'", ("1", "0")), card_)


@scr("35-ao-vivo-penalti")
def ao_vivo_penalti():
    takers = [("CA", "Canto Brimdal", "1º da ordem · 4 de 5 na carreira", True), ("MEI", "Mivel Davadal", "2º da ordem · 2 de 3", False), ("MC", "Dassu Rilura", "3º da ordem · 0 de 1", False)]
    rows = [row(Box(Text("●" if on else "○", 14, 700, ACC if on else MUTED), d="h", w=18), pos_chip(p), col(T(n, 13, 600), M(s, 11), gap=0, w="fill"),
                Text(str(i + 1), 12, 700, MUTED), gap=12, w="fill", pad=(10, 12), fill=dim(ACC, .1) if on else SURF2, r=8, stroke=dim(ACC, .4) if on else None) for i, (p, n, s, on) in enumerate(takers)]
    card_ = Box(
        row(Abs(48, 48, [(0, 0, Shape("circle", 48, 48, dim(ACC, .15), dim(ACC, .5), 1.5)), (13, 13, Shape("circle", 22, 22, "#ffffff", BG, 1.5))]),
            col(label("Pênalti · 57'", ACC), Text("Pênalti para o Grêmio Bagadal!", 20, 800), M("Nexi Jone derruba Canto Brimdal na área · amarelo para Nexi", 13), gap=3), gap=14),
        countdown("bate o 1º da ordem em 5 s"),
        label("Quem bate? · teclas 1 2 3"), *rows,
        row(M("Goleiro deles: Darim Cares · defendeu 3 de 11", 12), hsp(), btn("Esperar", "ghost", "Esc"), btn("Cobrar", "pri", "Enter"), gap=10, w="fill"),
        d="v", w=600, pad=26, gap=14, fill=SURF, stroke=dim(ACC, .5), sw=1.5, r=16, shadow=True)
    return over(live_base("57'", ("1", "1")), card_)


@scr("36-ao-vivo-expulsao")
def ao_vivo_expulsao():
    opts = [("Manter a formação", "4-3-2 · Brimnara recua para o meio", False), ("Recompor a defesa", "Sai Mivel (MEI), entra Henrique (ZAG) · 4-4-1", True), ("Ir para o ataque", "Mantém 3 na frente · 3-4-3 arriscado", False)]
    rows = [row(Box(Text("●" if on else "○", 14, 700, ACC if on else MUTED), d="h", w=18), col(T(n, 13, 600), M(s, 11), gap=0, w="fill"), chip("sugerido", ACC) if on else None, Text(str(i + 1), 12, 700, MUTED), gap=12, w="fill", pad=(10, 12),
                fill=dim(ACC, .1) if on else SURF2, r=8, stroke=dim(ACC, .4) if on else None) for i, (n, s, on) in enumerate(opts)]
    card_ = Box(
        row(Abs(40, 52, [(6, 0, Shape("rect", 30, 44, RED, BG, 2, r=4))]),
            col(label("Expulsão · 62'", RED_T), Text("Tivel Rovelra (ZAG) expulso", 20, 800), M("Segundo amarelo · o time fica com 10 e ele cumpre suspensão no próximo jogo", 13), gap=3), gap=14),
        paused(),
        label("Como reorganizar? · teclas 1 2 3"), *rows,
        row(btn("Decidir depois", "ghost", "Esc"), hsp(), btn("Abrir tática", "sec", "A"), btn("Aplicar", "pri", "Enter"), gap=10, w="fill"),
        d="v", w=620, pad=26, gap=14, fill=SURF, stroke=dim(RED, .5), sw=1.5, r=16, shadow=True)
    return over(live_base("62'", ("1", "1")), card_)


MINI_W, MINI_H = 270, 400  # minicampo da gaveta "Editar time": cresceu de 240×340 para caber nome, condição e força


def live_tokens(status=None, fits=None, lb="Brubassu", sel="Dassu", s_=26, tw=66):
    """Os 11 titulares aos 71' no minicampo da gaveta, cada um com nome e a linha "condição · força" (LIVE_ST)."""
    status, fits = status or {}, fits or {}
    # linhas mais juntas que na Tática (campo menor, camisa com 3 linhas): mesma ordem e corredores, sem sobreposição
    xi = [(.5, .91, 1, "Timassu"), (.15, .69, 3, "Laxi"), (.38, .73, 4, "Tivel"), (.62, .73, 5, "Zimres"), (.85, .69, 2, lb), (.5, .55, 8, "Ravixi"),
          (.27, .43, 6, "Dassu"), (.73, .43, 10, "Mivel"), (.15, .24, 11, "Gorlan"), (.5, .18, 9, "Canto"), (.85, .24, 7, "Brimnara")]
    def st_(nm):
        c, f = LIVE_ST[nm]
        return c, f - f * fits[nm][1] // 100 if nm in fits else f  # força efetiva, como na coluna Força
    return [(x, y, player_token(n, nm, gk=n == 1, s=s_, tw=tw, sel=nm == sel, status=status.get(nm), fit=fits.get(nm), stats=st_(nm))) for x, y, n, nm in xi]


def live_drawer(tab, body):
    tabs_ = tabs(["Substituições", "Tática", "Funções"], tab)
    return Box(row(label("Editar time · jogo pausado", ACC), hsp(), btn("Fechar e voltar ao jogo", "ghost", "Esc", size=11, h=28), w="fill"), tabs_, *body,
               d="v", w=640, h=H - SCORE_Y, pad=22, gap=14, fill=SURF, stroke=BORDER, r=12)


def with_drawer(base, drawer):
    return Abs(W, H, [(0, 0, base), (0, SCORE_Y, Shape("rect", W, H - SCORE_Y, "#00000080")), (W - 640 - 8, SCORE_Y, drawer)])


@scr("37-ao-vivo-substituicao")
def ao_vivo_sub():
    # minicampo da gaveta: todo titular com nome, condição e força (pedido do usuário, 16/12/2026; antes só o escolhido)
    P = live_tokens({"Tivel": "pendurado"})
    mini = pitch_v(MINI_W, MINI_H, P)

    def cnd(c):
        return row(bar(c, ACC if c > .8 else (AMBER if c > .65 else RED), 30, 6), Text(f"{round(c*100)}%", 11, 600, TEXT), gap=5)
    out = table([("Sai", 40, "l"), ("", None, "l"), ("Cond.", 70, "l")],
                [[pos_chip(p), T(n, 12, 600), cnd(c)] for p, n, c in
                 [("MC", "Dassu Rilura", .58), ("ZAG", "Tivel Rovelra", .81), ("VOL", "Ravixi Virim", .7), ("CA", "Canto Brimdal", .66)]], sel=0, row_h=30)
    inn = table([("Entra · 1 clique", 40, "l"), ("", None, "l"), ("For.", 34, "c")],
                [[pos_chip(p), T(n, 12, 600), force(f)] for p, n, f in [("MC", "Jonas Prado", 58), ("ZAG", "Henrique Lomba", 58), ("ATA", "Igor Sabre", 57)]], row_h=30)
    queue = card(row(label("Fila de trocas"), hsp(), M("entram na próxima bola parada", 11), w="fill"),
                 row(chip("1", ACC, True), T("Dassu Rilura", 13, 600), Text("→", 14, 700, ACC), T("Jonas Prado", 13, 600), M("MC", 11), hsp(), Text("Desfazer", 12, 700, ACC), Text("✕", 12, 700, MUTED), gap=8, w="fill"),
                 row(chip("✓", MUTED, True), M("34' · Velres Mixi → Gorlan Vixe (lesão)", 12), gap=8), gap=10, fill=SURF2, pad=14)
    body = [M("Aberta pelo aviso “Trocar” de Dassu: quem sai já vem escolhido. Clicar em quem entra põe a troca na fila.", 12),
            row(mini, col(out, inn, gap=10, w="fill"), gap=14, w="fill", align="start"),
            row(stat("Trocas", "2 de 5", "contando a da fila", w="fill"), stat("Janelas", "1 de 3", "intervalo não conta", w="fill"), gap=10, w="fill"),
            queue, vsp(), row(M("Esc fecha e mantém a fila. Sem botão de confirmar.", 12), hsp(), w="fill")]
    return with_drawer(live_base("71'", ("2", "1")), live_drawer(0, body))


@scr("38-ao-vivo-tatica")
def ao_vivo_tatica():
    def grp(t, node, sub=None):
        return col(row(label(t), hsp(), M(sub, 11) if sub else None, w="fill"), node, gap=8, w="fill")
    body = [grp("Formação", seg(["4-3-3", "4-4-2", "4-2-3-1", "3-5-2", "5-3-2", "4-5-1"], 0, 12), "atual 4-3-3 · F abre"),
            grp("Postura", seg(["Retranca", "Defensiva", "Equilibrada", "Ofensiva", "Ataque"], 3, 12, keys=list("QWERY")), "muda já, sem gastar janela"),
            grp("Estilo", row(toggle_chip("Marcação alta"), toggle_chip("Toque curto", False), toggle_chip("Contra-ataque"), toggle_chip("Pelas laterais", False), toggle_chip("Bola longa", False), gap=6)),
            card(row(label("O que muda"), w="fill"), row(M("Ataque", 12, w=70), bar(.68, ACC, 200, 6), T("64 → 68", 12, 700, ACC), gap=10), row(M("Defesa", 12, w=70), bar(.6, AMBER, 200, 6), T("65 → 60", 12, 700, AMBER), gap=10),
                 row(M("Desgaste", 12, w=70), bar(.75, AMBER, 200, 6), T("+15%", 12, 700, AMBER), gap=10), gap=10, fill=SURF2, pad=14),
            Box(row(Shape("circle", 8, 8, AMBER), M("Perdendo por 1 aos 75'. Sugestão: Ofensiva + marcação alta.", 12), gap=8), d="v", w="fill", pad=12, fill=dim(AMBER, .1), stroke=dim(AMBER, .35), r=8),
            vsp(), row(btn("Voltar ao que estava", "ghost"), hsp(), btn("Aplicar", "pri", "Enter"), gap=10, w="fill")]
    return with_drawer(live_base("75'", ("1", "2")), live_drawer(1, body))


@scr("39-ao-vivo-avisos")
def ao_vivo_avisos():
    # aviso: faixa sob o placar, um por vez, some em 6 s; nunca cobre o campo nem a narração (P6)
    strip = Box(row(Shape("rect", 4, 26, AMBER, r=2), Box(Text("FÍSICO", 11, 800, BG), d="h", pad=(1, 6), fill=AMBER, r=4),
                    T("Dassu Rilura (MC) cansado · condição 58%", 13, 700), M("rende menos e corre risco de lesão", 12), hsp(),
                    btn("Trocar", "sec", "T", size=12, h=28), M("+3 na fila · some em 6 s", 11), Text("✕", 12, 700, MUTED), gap=10, w="fill"),
                d="v", w="fill", pad=(8, 12), fill=SURF2, stroke=dim(AMBER, .5), r=10)
    fila = Box(col(label("Fila de avisos · Tab abre"),
                   *[row(Box(Text(t, 11, 800, BG), d="h", pad=(1, 6), fill=c, r=4), T(x, 12), gap=8) for t, c, x in
                     [("GOL", BLUE, "Outro jogo: Grêmio Maxi 1 × 0 Mominto"), ("AMARELO", AMBER, "Zimres (ZAG) · 3º amarelo, fora do próximo"), ("LESÃO LEVE", RED, "Ravixi sentiu o tornozelo · pode seguir")]], gap=8),
               d="v", pad=12, fill=SURF2, stroke=BORDER, r=10, shadow=True)
    base = live_base("44'", ("1", "0"), notice=strip)
    return Abs(W, H, [(0, 0, base), (W - 22 - 390, SCORE_Y + 52, Box(fila, d="v", w=390))])


# ============================================================ 40 Estados de interação (P2)
def bstate(txt, kind, st):
    base = {"pri": (ACC, "#6ee7a0", "#22c55e", BG), "sec": (SURF3, "#2f4236", SURF2, TEXT), "ghost": (None, SURF2, SURF, MUTED), "danger": (dim(RED, .15), dim(RED, .28), dim(RED, .08), RED_T)}[kind]
    fill = {"repouso": base[0], "hover": base[1], "pressionado": base[2], "foco": base[0], "desabilitado": base[0]}[st]
    b = Box(Text(txt, 13, 700, base[3]), d="h", pad=(0, 14), h=34, fill=fill, stroke=BORDER if kind == "ghost" else (dim(RED, .4) if kind == "danger" else None), r=7, align="center",
            op=0.4 if st == "desabilitado" else None)
    if st == "foco":
        return Box(b, d="h", pad=2, stroke=ACC, sw=2, r=9)
    if st == "pressionado":
        return Box(Box(h=1), b, d="v")
    return b


@scr("40-estados")
def estados():
    sts = ["repouso", "hover", "pressionado", "foco", "desabilitado"]
    head = row(Box(w=110), *[Box(label(s_), w=150, d="h") for s_ in sts], gap=12)
    brows = [row(M(k, 12, w=110), *[Box(bstate(t, k, s_), w=150, d="h") for s_ in sts], gap=12) for k, t in [("pri", "Avançar"), ("sec", "Escalar"), ("ghost", "Voltar"), ("danger", "Recusar")]]
    rules = col(*[row(Text(a, 12, 700, TEXT, w=110), M(b, 12), gap=12) for a, b in [
        ("Hover", "fundo sobe um nível e cursor de mão; só com mouse"),
        ("Pressionado", "fundo desce um nível e o botão desce 1 px"),
        ("Foco", "anel de 2 px ACC com 2 px de afastamento; aparece só com teclado ou controle"),
        ("Desabilitado", "40% de opacidade e o motivo numa dica ao passar o mouse ou focar")]], gap=8)
    tip = Box(T("Escalação inválida", 12, 700), M("Velres está lesionado entre os titulares", 11), d="v", gap=2, pad=(6, 10), fill=SURF3, stroke=BORDER, r=6, shadow=True)
    btns = card(head, *brows, row(Box(w=110), Box(w=150 * 4 + 12 * 4), tip, gap=0), rules, title="Botões", gap=14)

    def trow(st):
        fill = {"repouso": None, "hover": dim("#ffffff", .05), "selecionada": dim(ACC, .13), "foco": None}[st]
        r_ = row(pos_chip("ZAG"), T("Tivel Rovelra", 13, 600, w="fill"), force(64), gap=12, h=36, pad=(0, 10), w=250, fill=fill, r=6, stroke=dim(ACC, .4) if st == "selecionada" else None)
        return row(M(st, 12, w=90), Box(r_, d="h", pad=2, stroke=ACC, sw=2, r=8) if st == "foco" else r_, gap=10)

    def mitem(st):
        on = st == "ativo"
        it = Box(icon("Elenco", ACC if on else (TEXT if st == "hover" else MUTED)), Text("Elenco", 13, 600 if on else 400, TEXT if on or st == "hover" else MUTED), hsp(), Text("E", 11, 600, MUTED),
                 d="h", gap=7, w=190, h=28, pad=(0, 8), align="center", fill=dim(ACC, .13) if on else (SURF2 if st == "hover" else None), r=6, sides="l" if on else None, stroke=ACC if on else None)
        return row(M(st, 12, w=90), Box(it, d="h", pad=2, stroke=ACC, sw=2, r=8) if st == "foco" else it, gap=10)
    rows_ = card(*[trow(x) for x in ["repouso", "hover", "selecionada", "foco"]], title="Linha de tabela", gap=8)
    menu = card(*[mitem(x) for x in ["repouso", "hover", "ativo", "foco"]], title="Item do menu", gap=8)
    chips = card(row(M("liga/desliga", 12, w=90), toggle_chip("Gol"), toggle_chip("Notícia", False), gap=8),
                 row(M("segmentado", 12, w=90), seg(["Leve", "Normal", "Forte"], 1), gap=8),
                 row(M("carregando", 12, w=90), Box(Shape("circle", 14, 14, None, ACC, 2), M("Carregando 1.204 atletas…", 12), d="h", gap=8, align="center"), gap=8),
                 row(M("esqueleto", 12, w=90), col(*[Box(w=w_, h=10, fill=SURF3, r=5) for w_ in (260, 200, 230)], gap=8), gap=8),
                 title="Outros", gap=12)
    toasts = card(row(toast("Renovação enviada a Madores", "R$ 14,7 mil/mês por 2 anos · resposta em 3 dias"),
                      toast("Não deu para salvar", "Disco cheio em ~/.local/share/uaifoot", "erro", undo=False), gap=14),
                  M("Toasts: canto inferior direito, acima de qualquer modal; somem em 5 s, ou ficam enquanto o mouse estiver em cima.", 12), title="Retorno de ação (toast)", gap=10, w="fill")
    body = col(btns, row(rows_, menu, chips, gap=18, w="fill", align="start"), toasts, gap=18, w="fill")
    return screen(None, body, title="Estados de interação", sub="Prancha de referência para todos os componentes: o Bevy implementa estes cinco estados em cada um.", h=1180)


# ============================================================ 41 Proposta de contratação
def proposta_modal(w=640):
    """Modal de proposta de contratação (41); o compacto (141) usa o mesmo."""
    def stepper(v, sub):
        return col(row(Box(Text("−", 14, 700, TEXT, w=10, align="c"), d="h", pad=(6, 9), fill=SURF3, r=6), Text(v, 16, 800, TEXT, w=130, align="c"),
                       Box(Text("+", 14, 700, TEXT, w=10, align="c"), d="h", pad=(6, 9), fill=SURF3, r=6), gap=8), M(sub, 11), gap=4)
    modal = Box(row(pos_chip("ZAG"), col(Text("Propor a Mozerim Gorseres", 20, 800), M("20 anos · força 71▲ · EC Bruquassu · contrato até 2029", 13), gap=2), gap=12),
                row(card(label("Ao clube"), stepper("R$ 480 mil", "pedido: R$ 480 mil"), row(M("Pagamento", 12), seg(["À vista", "3×", "6×"], 1, 11), gap=10), gap=12, fill=SURF2, pad=16),
                    card(label("Ao jogador"), stepper("R$ 18 mil/mês", "ganha hoje R$ 15 mil"), row(M("Contrato", 12), seg(["2 anos", "3 anos", "4 anos"], 1, 11), gap=10), gap=12, fill=SURF2, pad=16), gap=12, w="fill"),
                card(row(label("Chance de aceitar"), hsp(), T("Clube: alta · Jogador: média", 12, 700), w="fill"), bar(.62, ACC, 520, 8),
                     row(M("Folha passa de R$ 382 mil para R$ 400 mil (100% do teto)", 12), hsp(), chip("no limite", AMBER), w="fill"), gap=10, fill=SURF2, pad=16),
                Box(row(Shape("circle", 8, 8, AMBER), M("Janela fechada: se aceitarem, ele chega em 05/01.", 12), gap=8), d="v", w="fill", pad=10, fill=dim(AMBER, .1), stroke=dim(AMBER, .35), r=8),
                row(btn("Cancelar", "ghost", "Esc"), hsp(), btn("Enviar proposta", "pri", "Enter"), gap=10, w="fill"),
                d="v", w=w, pad=26, gap=16, fill=SURF, stroke=BORDER, r=14, shadow=True)
    return modal


@scr("41-proposta-contratacao")
def proposta_contratacao():
    return over(contratacoes(), proposta_modal())


# ============================================================ 42 Busca Ctrl+K
def busca_paleta(w=620):
    """Paleta do Ctrl+K (42); o compacto (142) usa a mesma."""
    def res(ic, t, sub, k=None, sel=False):
        return row(ic, col(T(t, 13, 600), M(sub, 11), gap=0, w="fill"), M(k, 11) if k else None, gap=12, w="fill", h=44, pad=(0, 12), r=8, fill=dim(ACC, .13) if sel else None)

    def grp(n, *items):
        return col(label(n), *items, gap=2, w="fill")
    pal = Box(row(icon("Buscar", MUTED, 18), Text("mozer", 16, 600, TEXT), Box(w=2, h=20, fill=ACC), hsp(), kbd("Esc"), gap=10, w="fill", h=48, pad=(0, 14), sides="b", stroke=BORDER),
              grp("Jogadores", res(pos_chip("ZAG"), "Mozerim Gorseres", "EC Bruquassu · 20 anos · força 71", "Enter abre", True), res(pos_chip("MEI"), "Mozer Talin", "Sem clube · 29 anos · força 58")),
              grp("Clubes", res(crest("#b91c1c", "#fff", 22, "MO"), "Mozerra FC", "Série C · Estádio Mozerrão")),
              grp("Telas e ações", res(icon("Contratações"), "Contratações", "abrir a tela", "J"), res(icon("Partidas"), "Avançar até o próximo jogo", "ação", "Espaço")),
              row(M("↑ ↓ escolhe · Enter abre · Tab troca de grupo", 11), hsp(), M("Ctrl+K em qualquer tela", 11), w="fill", pad=(4, 4)),
              d="v", w=w, pad=12, gap=12, fill=SURF, stroke=BORDER, r=14, shadow=True)
    return pal


@scr("42-busca")
def busca():
    return over(inicio(False), busca_paleta(), y=120)


# ============================================================ 43 Atalhos ("?")
@scr("43-atalhos")
def atalhos():
    base = inicio(False)

    def sc(k, t):
        return row(kbd(k), M(t, 12), gap=10)

    def grp(n, *items):
        return col(label(n), *items, gap=8, w="fill")
    nav = grp("Telas", *[sc(k, n) for g, items in NAV for n, k in items][:9])
    nav2 = grp("", *[sc(k, n) for g, items in NAV for n, k in items][9:])
    act = grp("Ações", sc("Espaço", "botão principal (Avançar, Apito, Continuar)"), sc("D", "+1 dia"), sc("F5", "salvar"), sc("Ctrl+K", "buscar qualquer nome"), sc("Esc", "voltar ou fechar"), sc("X", "comparar jogadores"), sc("Ctrl+Q", "sair ao título"))
    live = grp("Ao vivo", sc("Q W E R Y", "postura"), sc("Espaço", "pausar"), sc("1 2 3", "velocidade"), sc("T", "substituir"), sc("F", "outras formações"), sc("S", "pular para o fim"), sc("Tab", "fila de avisos"))
    modal = Box(row(Text("Atalhos", 22, 800), hsp(), kbd("Esc"), w="fill"), row(nav, nav2, act, live, gap=24, w="fill", align="start"),
                Box(M("Com um modal aberto, só os atalhos dele valem (ex.: 1 2 3 na preleção). Os atalhos podem ser trocados em Configurações.", 12), d="v", w="fill", pad=12, fill=SURF2, r=8),
                d="v", w=1060, pad=26, gap=18, fill=SURF, stroke=BORDER, r=14, shadow=True)
    return over(base, modal)


# ============================================================ 44 Estado vazio
@scr("44-estado-vazio")
def estado_vazio():
    empty = card(Box(Abs(72, 72, [(0, 0, Shape("circle", 72, 72, dim(ACC, .1), dim(ACC, .35), 1.5)), (22, 22, icon("Buscar", ACC, 28))]), d="h", w="fill", justify="center"),
                 Text("Você ainda não observa ninguém", 18, 800, TEXT, w="fill", align="c"),
                 M("Observe jogadores na Busca para acompanhar força, pedido e contrato sem procurar de novo.", 13, w="fill", align="c"),
                 Box(btn("Ir para a Busca", "pri", "J"), d="h", w="fill", justify="center"), gap=14, pad=40, h="fill", justify="center")
    return screen("Contratações", tabs(["Busca", "Observados 0", "Propostas 0", "Contratos", "Leilão 0"], 1), empty, title="Contratações", gap=14)


# ============================================================ 50+ Compacto (1000×620): trilho de ícones
CW, CH = 1000, 620


def rail(active):
    kids = [Box(Text("U", 18, 800, ACC, w=20, align="c"), d="h", w=44, h=36, justify="center", align="center")]
    # trilho: só as telas do dia a dia; o resto fica em "Mais" (nome na dica, atalho no foco)
    rail_items = [["Início", "Caixa de entrada", "Calendário"], ["Elenco", "Tática", "Partidas", "Finanças", "Contratações"], ["Competições", "Mais"]]
    for items in rail_items:
        kids.append(Box(w=28, h=1, fill=BORDER))
        for name in items:
            on = name == active
            it = [(12, 10, icon(name, ACC if on else MUTED, 20))]
            if name == "Caixa de entrada":
                it.append((26, 2, chip(str(INBOX_PENDING), AMBER, True)))
            kids.append(Abs(44, 40, it, fill=dim(ACC, .13) if on else None, r=8))
    kids += [vsp(), Abs(44, 36, [(12, 8, icon("Saves", MUTED, 20))]), Abs(44, 36, [(12, 8, icon("Sair", MUTED, 20))])]
    return Box(*kids, d="v", w=60, h="fill", pad=(10, 8), gap=1, fill=SURF, sides="r", stroke=BORDER, align="center")


def topbar_c(adv="Avançar", adv_off=False):
    return row(btn("‹", "ghost", size=13, h=30), crest(HOME, "#fff", 26, "GB"), col(B("Grêmio Bagadal", 13), M("Sex, 02/01/2027", 11), gap=0), hsp(),
               btn("+1 dia", "sec", "D", size=12, h=30, off=adv != "Avançar"), btn(adv, "pri", "Espaço", size=12, h=30, off=adv_off), Box(Text("?", 12, 700, MUTED, w=10, align="c"), d="h", pad=(7, 8), r=7, stroke=BORDER),
               gap=10, w="fill", h=52, pad=(0, 16), fill=SURF, sides="b", stroke=BORDER)


def screen_c(active, *content, title=None, right=None, adv="Avançar", gap=14, scroll=False, adv_off=False):
    head = row(Text(title, 20, 800), hsp(), right, w="fill") if title else None
    main = Box(head, *content, d="v", w="fill", h="fill", pad=(16, 18), gap=gap)
    sh = Box(rail(active), Box(topbar_c(adv, adv_off), main, d="v", w="fill", h="fill"), d="h", w=CW, h=CH)
    if not scroll:
        return Abs(CW, CH, [(0, 0, sh)])
    track = Box(Box(w=5, h=200, fill=MUTED, r=3), d="v", w=5, h=CH - 60, fill=SURF3, r=3)
    return Abs(CW, CH, [(0, 0, sh), (60, CH - 30, Shape("fade", CW - 60, 30, BG)), (CW - 8, 56, track)])


@scr("50-c-inicio")
def c_inicio():
    decs = card(row(B("Decisões pendentes", 14), chip(str(INBOX_PENDING), AMBER, True), hsp(), Text("Caixa ›", 12, 600, ACC), gap=8, w="fill"),
                row(col(T("4 propostas de patrocínio · até 16/01", 13, 600), M("Melhor: Pequi Telecom, R$ 40 mil/mês"), gap=2, w="fill"), btn("Aceitar a melhor", "warn", size=12, h=30), gap=10, w="fill", pad=10, fill=dim(AMBER, .14), r=8),
                row(col(T("Madores (GOL) quer renovar · até 31/01", 13, 600), M("Pede R$ 14,7 mil/mês por 2 anos"), gap=2, w="fill"), btn("Renovar", "sec", size=12, h=30), gap=10, w="fill", pad=10, fill=SURF2, r=8), gap=8, pad=14)
    nxt = card(row(label("Próximo jogo · dom, 11/01 · 16h", ACC), hsp(), M("Estadual RR · rodada 1"), w="fill"),
               row(crest(HOME, "#fff", 40, "GB"), col(B("Grêmio Bagadal", 14), M("força 63 · 4º"), gap=0), Text("×", 22, 300, MUTED), crest(AWAY, "#111", 40, "UZ"), col(B("União Zanto", 14), M("força 74 · 3º"), gap=0), hsp(),
                   btn("Ajustar tática", "sec", "A", size=12, h=30), gap=12, w="fill"), fill=SURF2, accent=dim(ACC, .45), gap=12, pad=14)
    nums = row(stat("Diretoria", "60 ▲", "boa"), stat("Torcida", "48 ▼", "dividida", AMBER), stat("Metas", "1 de 3", "1 em risco", AMBER), gap=10, w="fill")
    comps = card(*[row(Shape("rect", 4, 26, c, r=2), col(T(n, 13, 600), M(s), gap=0, w="fill"), chip(t, c), gap=10, w="fill", h=42) for c, n, s, t in
                   [(ACC, "Campeonato Estadual RR", "Próx.: União Zanto (C) · 11/01", "4º de 8"), (BLUE, "Série D", "Começa 10/04", "1ª fase")]], title="Competições", gap=4, pad=14)
    return screen_c("Início", decs, nxt, nums, comps, title="Início", scroll=True)


@scr("51-c-caixa")
def c_caixa():
    items = [("PATROCÍNIO", AMBER, "Master · Pequi Telecom", "R$ 40 mil/mês · 24 m", True), ("PATROCÍNIO", AMBER, "Material · Pequi Fut", "R$ 20 mil/mês · 36 m", False),
             ("PATROCÍNIO", AMBER, "Secundária · Pequi Energia", "R$ 7,5 mil/mês · 12 m", False), ("PATROCÍNIO", AMBER, "Naming · Pequi Center", "R$ 12,5 mil/mês · 60 m", False),
             ("CONTRATO", BLUE, "Madores (GOL) quer renovar", "Pede R$ 14,7 mil/mês", False)]
    lst = card(seg([f"Pendentes {INBOX_PENDING}", "Todas 6"], 0, 11), *[Box(chip(t, c), T(n, 13, 600), M(s_, 11), d="v", gap=3, w="fill", pad=10, fill=SURF2 if sel else None, stroke=dim(ACC, .5) if sel else None, r=8) for t, c, n, s_, sel in items],
               w=300, h="fill", gap=4, pad=10)

    def term(k, v):
        return card(label(k), B(v, 15), gap=3, pad=10, fill=SURF2)
    det = card(row(chip("PATROCÍNIO MASTER", AMBER), hsp(), M("até 16/01 · 14 dias"), w="fill"), Text("Pequi Telecom", 20, 800),
               row(term("Valor", "R$ 40 mil/mês"), term("Duração", "24 meses"), gap=8, w="fill"), row(term("Bônus", "R$ 240 mil"), term("Multa", "R$ 120 mil"), gap=8, w="fill"),
               row(M("É a maior das 4 ofertas (2× a segunda).", 12), w="fill"), vsp(),
               row(btn("Recusar", "danger", size=12, h=30), hsp(), btn("Contrapropor ▾", "sec", size=12, h=30), btn("Aceitar", "pri", "Enter", size=12, h=30), gap=8, w="fill"), h="fill", gap=12, pad=16)
    return screen_c("Caixa de entrada", row(lst, det, gap=14, w="fill", h="fill"), title="Caixa de entrada")


@scr("52-c-elenco")
def c_elenco():
    rows = []
    for p, n, a, f, cond, mor, sal, ct, st, tags in SQUAD[:10]:
        ic = {"lesao": Text("+", 13, 800, RED_T), "pendurado": Shape("rect", 8, 12, AMBER, r=2), "acaba": Text("⏳", 12, 700, AMBER)}.get(st, Text("", 11))
        rows.append([pos_chip(p), row(T(n, 13, 600), *[tag(t, AMBER if t == "C" else BLUE) for t in tags], gap=6), str(a), force(f), row(bar(cond, ACC if cond > .85 else AMBER, 30, 6), Text(f"{int(cond*100)}", 11, 600), gap=5), ic])
    tbl = card(table([("Pos", 36, "l"), ("Jogador", None, "l"), ("Id.", 28, "c"), ("For.", 34, "c"), ("Cond.", 56, "l"), ("", 18, "c")], rows, sel=0, row_h=36, sort=3, scroll=(10, 23)), h="fill", pad=(6, 10), gap=0)
    page = screen_c("Elenco", row(seg(["Todas", "GOL", "DEF", "MEI", "ATA"], 0, 11), hsp(), M("situação: + lesão · ▮ pendurado · ⏳ contrato", 11), w="fill"), tbl, title="Elenco · 23", right=btn("Comparar", "ghost", "X", size=12, h=30))
    drawer = Box(row(label("Ficha", ACC), hsp(), btn("Fechar", "ghost", "Esc", size=11, h=26), w="fill"),
                 row(Abs(48, 48, [(0, 0, Shape("circle", 48, 48, SURF3)), (0, 14, Text("TR", 17, 800, MUTED, w=48, align="c", h=22))]), col(row(Text("Timassu Rubadal", 17, 800), force(59), gap=8), M("GOL · 21 anos · camisa 2", 12), gap=3), gap=12),
                 row(stat("Valor", "R$ 1,1 mi"), stat("Salário", "R$ 11 mil"), gap=8, w="fill"),
                 card(*[row(M(k, 12, w=90), bar(v, ACC if v > .7 else AMBER, 150, 6), T(f"{int(v*100)}%", 12, 700), gap=10) for k, v in [("Condição", 1), ("Moral", .57), ("Forma", .55)]], gap=8, fill=SURF2, pad=12),
                 vsp(), row(btn("Pôr à venda", "ghost", size=12, h=30), hsp(), btn("Renovar · R$ 14,7 mil", "pri", size=12, h=30), gap=8, w="fill"),
                 d="v", w=480, h=CH - 52, pad=16, gap=12, fill=SURF, sides="l", stroke=BORDER, shadow=True)
    return Abs(CW, CH, [(0, 0, page), (CW - 480, 52, drawer)])


@scr("53-c-tatica")
def c_tatica():
    P = [(.5, .9, player_token(1, "Timassu", gk=True, s=30, tw=80, stats=ST["Timassu"])), (.15, .74, player_token(3, "Laxi", s=30, tw=80, stats=ST["Laxi"])), (.38, .78, player_token(4, "Tivel", badges=("C",), s=30, tw=80, stats=ST["Tivel"])),
         (.62, .78, player_token(5, "Zimres", status="pendurado", s=30, tw=80, stats=ST["Zimres"])), (.85, .74, player_token(2, "Brubassu", s=30, tw=80, stats=ST["Brubassu"])), (.5, .6, player_token(8, "Ravixi", s=30, tw=80, stats=ST["Ravixi"])),
         (.27, .47, player_token(6, "Dassu", badges=("F",), sel=True, s=30, tw=80, stats=ST["Dassu"])), (.73, .47, player_token(10, "Mivel", s=30, tw=80, stats=ST["Mivel"])),
         (.15, .26, player_token(11, "Gorlan", s=30, tw=80, stats=ST["Gorlan"])), (.5, .2, player_token(9, "Canto", badges=("P",), s=30, tw=80, stats=ST["Canto"])), (.85, .26, player_token(7, "Brimnara", s=30, tw=80, stats=ST["Brimnara"]))]
    field = Box(pitch_v(330, 470, P), d="v", pad=8, fill=SURF, stroke=BORDER, r=10)
    res = table([("Pos", 36, "l"), ("Reservas para MC", None, "l"), ("For.", 34, "c"), ("Cond.", 50, "c")],
                [[pos_chip(p), T(n, 13, 600), force(f), Text("100%", 11, 600)] for p, n, f in [("MC", "Jonas Prado", 58), ("VOL", "Faro Quintel", 56), ("MEI", "Ruan Pexil", 55), ("ZAG", "Henrique Lomba", 58)]], row_h=34)
    right = card(tabs(["Titulares", "Reservas", "Funções"], 1), M("Dassu (MC) escolhido no campo: clique num reserva para trocar.", 12), res, h="fill", gap=10, pad=14)
    head = row(seg(["4-3-3", "4-4-2", "4-2-3-1"], 0, 11), btn("⋯", "sec", size=12, h=30), row(*[Box(shirt(c, 16, s_, 1), d="h", pad=(4, 6), stroke=ACC if i == 0 else BORDER, r=6) for i, (c, s_) in enumerate([(HOME, "#fff"), ("#f2f6f3", HOME), ("#111", ACC)])], gap=3), gap=8)
    return screen_c("Tática", row(field, right, gap=14, w="fill", h="fill", align="start"), title="Tática", right=head)


@scr("54-c-pre-jogo")
def c_pre_jogo():
    cmp_ = card(row(col(crest(HOME, "#fff", 36, "GB"), B("63", 18), gap=2, align="center"), col(*[row(M(k, 12, w=50), T(a, 12, 700, w=22), bar(fa, HOME, 90, 6), bar(fb, AWAY, 90, 6), T(b, 12, 700, w=22, align="r"), gap=6) for k, a, b, fa, fb in
                                                                                             [("Defesa", "65", "73", .65, .73), ("Meio", "65", "74", .65, .74), ("Ataque", "64", "75", .64, .75)]], gap=6),
                    col(crest(AWAY, "#111", 36, "UZ"), B("72", 18), gap=2, align="center"), hsp(), col(M("Chance pelo motor", 11), row(B("22%", 14, ACC), B("26%", 14), B("52%", 14, RED_T), gap=12), M("vitória · empate · derrota", 11), gap=3), gap=18, w="fill"), pad=14)
    home = [("GOL", "Timassu Rubadal", 59), ("LE", "Laxi Tidranxi", 64), ("ZAG", "Tivel Rovelra", 64), ("ZAG", "Zimres Gadarim", 62), ("LD", "Brubassu Pevel", 55), ("VOL", "Ravixi Virim", 65), ("MC", "Dassu Rilura", 62)]
    team = card(tabs(["Grêmio Bagadal (você)", "União Zanto"], 0), table([("", 36, "l"), ("", None, "l"), ("", 34, "c")], [[pos_chip(p), row(shirt(HOME, 13, "#fff", 1), T(n, 13, 600), gap=8), force(f)] for p, n, f in home], head=False, row_h=30, scroll=(7, 18)), h="fill", gap=8, pad=14)
    return screen_c("Início", cmp_, team, title="Dia de jogo · Estadual RR", adv="Apito inicial", right=btn("Simular", "ghost", "S", size=12, h=30))


def live_c(tab=0):
    pl = [(x, y, disc(HOME, "#fff", 22, n, gk_of=HOME if n == 1 else None)) for x, y, n in live_xy(True)]
    pl += [(x, y, disc(AWAY, "#111", 22, n, BG, gk_of=AWAY if n == 1 else None)) for x, y, n in live_xy(False)]
    score = row(M("Estadual RR", 11), hsp(), chip("Você", ACC), B("Bagadal", 14), crest(HOME, "#fff", 26, "GB"), Box(Text("1 × 0", 22, 800), d="h", pad=(2, 12), fill=BG, r=6), crest(AWAY, "#111", 26, "UZ"), B("Zanto", 14), hsp(),
                Text("21'", 15, 800, ACC), seg(["❚❚", "1×", "2×", "4×"], 1, 11), gap=10, w="fill", h=56, pad=(0, 16), fill=SURF, sides="b", stroke=BORDER)
    field = pitch_h(CW - 32, 300, pl)
    ctl = row(seg(["Retranca", "Defensiva", "Equilibrada", "Ofensiva", "Ataque"], 2, 11, keys=list("QWERY")), hsp(), btn("Formação F", "ghost", size=12, h=30), btn("Substituir", "pri", "T", size=12, h=30), gap=10, w="fill")
    lances = card(tabs(["Lance a lance", "Jogos agora", "Classificação", "Estatísticas"], tab),
                  *[row(T(m, 12, 800, MUTED, w=26), T(t, 12, 600 if i == 0 else 400, TEXT if i == 0 else MUTED), gap=8) for i, (m, t) in enumerate([("18'", "GOL! Canto Brimdal de cabeça."), ("14'", "Nexi Jone finaliza por cima"), ("6'", "Amarelo para Tivel Rovelra")])],
                  gap=6, pad=12, h="fill")
    return Box(score, Box(field, ctl, lances, d="v", w="fill", h="fill", pad=16, gap=10), d="v", w=CW, h=CH)


@scr("55-c-ao-vivo")
def c_ao_vivo():
    return live_c()


@scr("56-c-avanco")
def c_avanco():
    base = c_inicio()
    modal = Box(row(label("Avançando", ACC), hsp(), M("Ritmo: Normal", 12), w="fill"), row(Text("Sábado, 10/01", 24, 800), hsp(), col(M("falta 1 dia para o jogo", 11), bar(.85, ACC, 150, 6), gap=4, align="end"), w="fill", align="end"),
                *[row(B(d, 13, w=44), chip(t, c), T(x, 12), gap=10, w="fill", h=36, sides="b", stroke=SOFT) for d, t, c, x in [("09/01", "LESÃO", RED, "Velres Mixi (PE) fora 2 semanas"), ("08/01", "TREINO", ACC, "Técnico · condição 99%"), ("07/01", "MERCADO", BLUE, "Atlético Ferjone sonda Tivel")]],
                row(hsp(), btn("Parar", "ghost", "Esc", size=12, h=30), btn("Ir para o jogo", "pri", "Enter", size=12, h=30), gap=8, w="fill"),
                d="v", w=560, pad=20, gap=10, fill=SURF, stroke=BORDER, r=12, shadow=True)
    nw, nh = size_of(modal)
    return Abs(CW, CH, [(0, 0, base), (0, 0, Shape("rect", CW, CH, "#000000a6")), ((CW - nw) / 2, (CH - nh) / 2, modal)])


# ============================================================ 60+ Celular (360×640): barra inferior
MW, MH = 360, 640


def bottom_nav(active):
    items = [("Início", "Início"), ("Caixa", "Caixa de entrada"), ("Elenco", "Elenco"), ("Tática", "Tática"), ("Mais", "Mais")]
    kids = []
    for lbl, key in items:
        on = key == active
        it = [(14, 6, icon(key, ACC if on else MUTED, 22)), (0, 32, Text(lbl, 11, 700 if on else 500, ACC if on else MUTED, w=50, align="c", h=14))]
        if key == "Caixa de entrada":
            it.append((30, 0, chip(str(INBOX_PENDING), AMBER, True)))
        kids.append(Abs(50, 50, it))
    return Box(*kids, d="h", w=MW, h=60, pad=(5, 10), justify="between", fill=SURF, sides="t", stroke=BORDER)


def topbar_m(title):
    return row(crest(HOME, "#fff", 26, "GB"), col(B(title, 14), M("Sex, 02/01/2027", 11), gap=0), hsp(), Box(Text("?", 13, 700, MUTED, w=12, align="c"), d="h", pad=(10, 12), r=8, stroke=BORDER), gap=10, w=MW, h=52, pad=(0, 14), fill=SURF, sides="b", stroke=BORDER)


def screen_m(active, title, *content, cta=("Avançar", "até o jogo · 11/01"), scroll=True, cta_off=False):
    """cta_off: botão principal desabilitado (40%), com o motivo no próprio subtítulo do botão."""
    body = Box(*content, d="v", w=MW, h="fill", pad=(12, 12), gap=10)
    cta_b = Box(Text(cta[0], 15, 800, BG), Text(cta[1], 11, 600, dim(BG, .8)) if cta[1] else None, d="v", w=MW - 24, h=48, fill=ACC, r=10, align="center", justify="center",
                op=0.4 if cta_off else None)
    page = Box(topbar_m(title), body, d="v", w=MW, h=MH)
    items = [(0, 0, page)]
    if scroll:
        items += [(0, MH - 60 - 60 - 26, Shape("fade", MW, 26, BG)), (MW - 5, 56, Box(w=3, h=120, fill=MUTED, r=2))]
    items += [(0, MH - 60 - 60, Box(cta_b, d="v", w=MW, h=60, pad=(6, 12), fill=BG)), (0, MH - 60, bottom_nav(active))]
    return Abs(MW, MH, items)


@scr("60-m-inicio")
def m_inicio():
    decs = card(row(B("Decisões pendentes", 14), chip(str(INBOX_PENDING), AMBER, True), gap=8),
                Box(T("4 propostas de patrocínio", 13, 600), M("Melhor: R$ 40 mil/mês · até 16/01"), row(btn("Aceitar a melhor", "warn", size=12, h=44), btn("Ver", "ghost", size=12, h=44), gap=8), d="v", gap=6, w="fill", pad=10, fill=dim(AMBER, .14), r=8),
                Box(row(col(T("Madores quer renovar", 13, 600), M("R$ 14,7 mil/mês · 2 anos"), gap=2, w="fill"), btn("Renovar", "sec", size=12, h=44), gap=8, w="fill"), d="v", w="fill", pad=10, fill=SURF2, r=8), gap=8, pad=12)
    nxt = card(label("Próximo jogo · dom 11/01 · 16h", ACC), row(crest(HOME, "#fff", 34, "GB"), B("Bagadal", 14), Text("×", 18, 300, MUTED), B("Zanto", 14), crest(AWAY, "#111", 34, "UZ"), gap=10, w="fill", justify="center"),
               M("Estadual RR · rodada 1 · em casa", 11, w="fill", align="c"), fill=SURF2, accent=dim(ACC, .45), gap=10, pad=12)
    nums = row(stat("Diretoria", "60▲"), stat("Torcida", "48▼", None, AMBER), gap=8, w="fill")
    return screen_m("Início", "Grêmio Bagadal", decs, nxt, nums)


@scr("61-m-caixa")
def m_caixa():
    items = [("PATROCÍNIO", AMBER, "Master · Pequi Telecom", "R$ 40 mil/mês · 24 meses", "até 16/01"), ("PATROCÍNIO", AMBER, "Material · Pequi Fut", "R$ 20 mil/mês · 36 meses", "até 16/01"),
             ("PATROCÍNIO", AMBER, "Secundária · Pequi Energia", "R$ 7,5 mil/mês · 12 meses", "até 16/01"), ("PATROCÍNIO", AMBER, "Naming · Pequi Center", "R$ 12,5 mil/mês", "até 16/01"),
             ("CONTRATO", BLUE, "Madores (GOL) quer renovar", "Pede R$ 14,7 mil/mês", "até 31/01")]
    rows = [row(col(row(chip(t, c), hsp(), M(d, 11), w="fill"), T(n, 13, 600), M(s_, 12), gap=3, w="fill"), Text("›", 18, 400, MUTED), gap=8, w="fill", h=74, pad=(0, 12), fill=SURF, r=8, stroke=BORDER) for t, c, n, s_, d in items]
    return screen_m("Caixa de entrada", "Caixa de entrada", seg([f"Pendentes {INBOX_PENDING}", "Todas 6"], 0, 12), *rows, cta=("Avançar", "1 urgente trava o avanço"))


@scr("62-m-elenco")
def m_elenco():
    def pc(p, n, f, a, cond, mor, st):
        extra = {"lesao": chip("lesão", RED), "pendurado": chip("pendurado", AMBER)}.get(st)
        return Box(row(pos_chip(p), T(n, 14, 600, w="fill"), extra, force(f), Text("⋯", 16, 700, MUTED), gap=8, w="fill"),
                   M(f"{a} anos · cond. {int(cond*100)}% · moral {int(mor*100)}%", 12), d="v", gap=4, w="fill", pad=(10, 12), fill=SURF, stroke=BORDER, r=8)
    cards_ = [pc(p, n, f, a, cond, mor, st) for p, n, a, f, cond, mor, sal, ct, st, tags in SQUAD[:6]]
    return screen_m("Elenco", "Elenco · 23", Box(seg(["Todas", "GOL", "DEF", "MEI", "ATA"], 0, 12), d="h", w="fill"), *cards_)


@scr("63-m-tatica")
def m_tatica():
    # nome, condição e força em todas as camisas (pedido do usuário, 16/12/2026); antes só o escolhido tinha nome
    P = [(.5, .9, player_token(1, "Timassu", gk=True, s=28, tw=74, stats=ST["Timassu"])), (.15, .74, player_token(3, "Laxi", s=28, tw=74, stats=ST["Laxi"])), (.38, .78, player_token(4, "Tivel", badges=("C",), s=28, tw=74, stats=ST["Tivel"])),
         (.62, .78, player_token(5, "Zimres", status="pendurado", s=28, tw=74, stats=ST["Zimres"])), (.85, .74, player_token(2, "Brubassu", s=28, tw=74, stats=ST["Brubassu"])), (.5, .6, player_token(8, "Ravixi", s=28, tw=74, stats=ST["Ravixi"])),
         (.27, .47, player_token(6, "Dassu", sel=True, s=28, tw=74, stats=ST["Dassu"])), (.73, .47, player_token(10, "Mivel", s=28, tw=74, stats=ST["Mivel"])),
         (.15, .26, player_token(11, "Gorlan", s=28, tw=74, stats=ST["Gorlan"])), (.5, .2, player_token(9, "Canto", badges=("P",), s=28, tw=74, stats=ST["Canto"])), (.85, .26, player_token(7, "Brimnara", s=28, tw=74, stats=ST["Brimnara"]))]
    field = pitch_v(MW - 24, 430, P)
    page = screen_m("Tática", "Tática · 4-3-3", field, cta=("Avançar", None), scroll=False)
    sheet = Box(Box(w=40, h=4, fill=MUTED, r=2), row(B("Trocar Dassu (MC)", 15), hsp(), M("cond. 80%", 12), w="fill"),
                *[row(pos_chip(p), T(n, 14, 600, w="fill"), force(f), btn("Entrar", "sec", size=12, h=44), gap=10, w="fill") for p, n, f in [("MC", "Jonas Prado", 58), ("VOL", "Faro Quintel", 56), ("MEI", "Ruan Pexil", 55)]],
                d="v", w=MW, pad=(10, 14, 16, 14), gap=10, fill=SURF2, r=16, stroke=BORDER, shadow=True, align="center")
    nw, nh = size_of(sheet)
    return Abs(MW, MH, [(0, 0, page), (0, 0, Shape("rect", MW, MH, "#00000066")), (0, MH - nh, sheet)])


@scr("64-m-ao-vivo")
def m_ao_vivo():
    pl = [(x, y, disc(HOME, "#fff", 26, n, gk_of=HOME if n == 1 else None)) for x, y, n in live_xy(True, True)]
    pl += [(x, y, disc(AWAY, "#111", 26, n, BG, gk_of=AWAY if n == 1 else None)) for x, y, n in live_xy(False, True)]
    field = pitch_v(MW - 24, 300, pl)
    score = row(crest(HOME, "#fff", 24, "GB"), B("1 × 0", 18), crest(AWAY, "#111", 24, "UZ"), hsp(), Text("21'", 15, 800, ACC), Box(Text("❚❚", 12, 700, TEXT, w=14, align="c"), d="h", pad=(12, 14), fill=SURF3, r=8), gap=10, w=MW, h=52, pad=(0, 14), fill=SURF, sides="b", stroke=BORDER)
    notice = Box(row(Box(Text("FÍSICO", 11, 800, BG), d="h", pad=(1, 6), fill=AMBER, r=4), T("Dassu cansado · 58%", 12, 600, w="fill"), Text("Trocar", 12, 700, ACC), gap=8, w="fill"), d="v", w=MW - 24, pad=(8, 10), fill=SURF2, stroke=dim(AMBER, .5), r=8)
    post = row(*[Box(Text(p, 12, 700 if i == 2 else 500, BG if i == 2 else MUTED), d="h", h=44, pad=(0, 12), fill=ACC if i == 2 else SURF, r=8, align="center", stroke=None if i == 2 else BORDER) for i, p in enumerate(["Retranca", "Defensiva", "Equilibrada", "Ofensiva", "Ataque"])], gap=6)
    lances = col(tabs(["Lances", "Estatísticas", "Tabela"], 0), row(T("18'", 12, 800, ACC, w=26), T("GOL! Canto Brimdal de cabeça.", 12, 600), gap=8), gap=8, w="fill")
    body = Box(notice, field, Box(post, d="h", w="fill"), lances, d="v", w=MW, h="fill", pad=12, gap=10)
    page = Box(score, body, d="v", w=MW, h=MH)
    sub = Box(Box(Text("Substituir", 15, 800, BG), d="v", w=MW - 24, h=48, fill=ACC, r=10, align="center", justify="center"), d="v", w=MW, h=64, pad=(8, 12), fill=SURF, sides="t", stroke=BORDER)
    return Abs(MW, MH, [(0, 0, page), (MW - 20, 400, Text("→", 13, 700, MUTED)), (0, MH - 64, sub)])


@scr("65-m-pre-jogo")
def m_pre_jogo():
    cmp_ = card(row(crest(HOME, "#fff", 30, "GB"), B("63", 18), hsp(), M("força dos titulares", 11), hsp(), B("72", 18), crest(AWAY, "#111", 30, "UZ"), gap=8, w="fill"),
                row(B("22%", 13, ACC), M("vitória", 11), hsp(), B("26%", 13), M("empate", 11), hsp(), B("52%", 13, RED_T), M("derrota", 11), gap=4, w="fill"), gap=10, pad=12)
    rows = [Box(row(pos_chip(p), shirt(HOME, 13, "#fff", 1), T(n, 14, 600, w="fill"), force(f), gap=8, w="fill"), d="v", w="fill", pad=(8, 10), fill=SURF, r=8) for p, n, f in
            [("GOL", "Timassu Rubadal", 59), ("LE", "Laxi Tidranxi", 64), ("ZAG", "Tivel Rovelra", 64), ("ZAG", "Zimres Gadarim", 62), ("LD", "Brubassu Pevel", 55), ("VOL", "Ravixi Virim", 65)]]
    return screen_m("Início", "Dia de jogo", cmp_, tabs(["Bagadal (você)", "Zanto"], 0), *rows, cta=("Apito inicial", "Estadual RR · rodada 1"))


@scr("66-m-avanco")
def m_avanco():
    base = m_inicio()
    sheet = Box(Box(w=40, h=4, fill=MUTED, r=2), row(label("Avançando", ACC), hsp(), M("falta 1 dia", 12), w="fill"), Text("Sábado, 10/01", 22, 800, w="fill"), bar(.85, ACC, MW - 28, 6),
                *[row(B(d, 12, w=40), chip(t, c), T(x, 12, w="fill"), gap=8, w="fill", h=40, sides="b", stroke=SOFT) for d, t, c, x in [("09/01", "LESÃO", RED, "Velres fora 2 semanas"), ("08/01", "TREINO", ACC, "Técnico · cond. 99%")]],
                row(btn("Parar", "ghost", size=13, h=48, w="fill"), btn("Ir para o jogo", "pri", size=13, h=48, w="fill"), gap=10, w="fill"),
                d="v", w=MW, pad=(10, 14, 18, 14), gap=10, fill=SURF2, r=16, stroke=BORDER, shadow=True, align="center")
    nw, nh = size_of(sheet)
    return Abs(MW, MH, [(0, 0, base), (0, 0, Shape("rect", MW, MH, "#000000a6")), (0, MH - nh, sheet)])


# ============================================================ 45-46 Sala de troféus (clube e técnico)
def trophy(color, n, s_=56):
    return Abs(s_, s_, [(0, 0, Shape("circle", s_, s_, dim(color, .14), dim(color, .5), 1.5)), (s_ * .22, s_ * .18, icon("Competições", color, s_ * .56)),
                        (s_ - 22, s_ - 20, Box(Text(f"{n}×", 11, 800, BG), d="h", pad=(1, 5), fill=color, r=8))])


def shelf(color, comp, n, years, last=None):
    return card(row(trophy(color, n), col(B(comp, 15), M(f"{n} título" + ("s" if n > 1 else ""), 12), gap=2), gap=14),
                row(*[chip(y, color) for y in years[:6]], M(f"+{len(years) - 6}", 11) if len(years) > 6 else None, gap=5),
                M(last, 11) if last else None, gap=10, w="fill", pad=16, fill=SURF2)


GOLD, SILVER = "#f5b841", "#cbd5e1"


@scr("45-trofeus-clube")
def trofeus_clube():
    head = card(row(crest(AWAY, "#111", 56, "UZ"), col(Text("União Zanto", 22, 800), M("Estadual RR · fundado em 1921", 13), gap=2), hsp(),
                    row(stat("Títulos", "13", "em 106 anos", GOLD, w=130), stat("Vices", "11", "", w=130), stat("Último", "2026", "Estadual RR", w=130), gap=10), gap=14, w="fill"), pad=18)
    shelves = col(row(shelf(GOLD, "Campeonato Estadual RR", 9, ["2026", "2021", "2019", "2014", "2008", "1999", "1987", "1975", "1962"], "Maior campeão do estado"),
                      shelf(GOLD, "Copa Norte", 2, ["2017", "2003"], "Técnico em 2017: Vaxi Dorral"), gap=14, w="fill"),
                  row(shelf(GOLD, "Série D", 1, ["2012"], "Acesso à Série C no mesmo ano"), shelf(SILVER, "Taça Cidade de Zanto", 1, ["1998"], "Torneio amistoso"), gap=14, w="fill"), gap=14, w="fill")
    tl = card(*[row(M(y, 12, w=40), Shape("circle", 10, 10, c), col(T(t, 13, 600), M(sub, 11), gap=0, w="fill"), gap=10, w="fill", h=44, sides="b", stroke=SOFT) for y, c, t, sub in
                [("2026", GOLD, "Campeão estadual", "Final 2 × 1 Grêmio Bagadal · técnico Vaxi Dorral"), ("2025", SILVER, "Vice estadual", "Perdeu a final nos pênaltis"),
                 ("2021", GOLD, "Campeão estadual", "Invicto · artilheiro Rurim Nerora (14)"), ("2017", GOLD, "Campeão da Copa Norte", "Primeiro título regional"),
                 ("2012", GOLD, "Campeão da Série D", "Subiu para a Série C")]],
              title="Linha do tempo", action=seg(["Títulos", "Tudo"], 0, 11), gap=0, w=420, h="fill")
    return screen("Clubes", head, tabs(["Visão geral", "Elenco", "Sala de troféus", "Histórico"], 2), row(shelves, tl, gap=18, w="fill", h="fill", align="start"),
                  title=None, crumb=["Clubes", "União Zanto", "Sala de troféus"], gap=14)


@scr("46-trofeus-tecnico")
def trofeus_tecnico():
    head = card(row(Abs(56, 56, [(0, 0, Shape("circle", 56, 56, SURF3, BORDER, 1)), (0, 16, Text("FZ", 20, 800, MUTED, w=56, align="c", h=24))]),
                    col(Text("Finto Zabrimne", 22, 800), M("Técnico · 48 anos · 1º no ranking", 13), gap=2), hsp(),
                    row(stat("Títulos", "6", "em 4 clubes", GOLD, w=130), stat("Prêmios", "3", "individuais", w=130), stat("Acessos", "2", "", w=130), gap=10), gap=14, w="fill"), pad=18)

    def club_block(c, cs, t, n, years, titles):
        return card(row(crest(c, cs, 36, t), col(B(n, 14), M(years, 11), gap=0, w="fill"), Text(f"{len(titles)}", 18, 800, GOLD), icon("Competições", GOLD, 18), gap=10, w="fill"),
                    row(*[chip(x, GOLD) for x in titles], gap=6) if titles else M("Sem títulos", 12), gap=10, fill=SURF2, pad=14, w="fill")
    clubs = col(label("Títulos por clube"), row(club_block("#ca8a04", "#fff", "AM", "Atlético Mirim", "2025 – hoje · Série A", ["Paulista 2026", "Paulista 2025"]),
                                                club_block("#2563eb", "#fff", "CC", "Clube Cassu", "2022 – 2024 · Série B", ["Série B 2024", "Copa Norte 2023"]), gap=14, w="fill"),
                row(club_block("#16a34a", "#fff", "EB", "EC Bruquassu", "2019 – 2021 · Série C", ["Série C 2021", "Goiano 2020"]), club_block("#64748b", "#fff", "UT", "União Tires", "2016 – 2018 · Série D", []), gap=14, w="fill"), gap=10, w="fill")
    awards = card(*[row(trophy(c, 1, 40), col(T(t, 13, 700), M(sub, 11), gap=0, w="fill"), gap=12, w="fill") for c, t, sub in
                    [(GOLD, "Técnico do ano 2026", "Série A · Atlético Mirim"), (SILVER, "Técnico do ano 2024", "Série B · Clube Cassu"), (SILVER, "Melhor campanha 2021", "Série C · 81% de aproveitamento")]],
                  title="Prêmios individuais", gap=12, w=400)
    return screen("Técnicos", head, row(clubs, awards, gap=18, w="fill", h="fill", align="start"), title=None, crumb=["Técnicos", "Finto Zabrimne", "Sala de troféus"], gap=14)


# ============================================================ 47-49 Encaixe de posição e escalação inválida
# Classes da matriz de Docs/regras-posicoes-taticas.md §3.1: Natural 0 · Boa 1-10% · Aceitável 11-25% · Ruim 26-59% · Emergência 60%.
# A força mostrada é a efetiva (já com a perda); a original fica ao lado, em cinza.
FIT_LEGEND = "Natural 0 · Boa até −10% · Aceitável até −25% · Ruim até −59% · Emergência −60%"


def eff_force(base, loss):
    """Força efetiva com a original riscada ao lado: "50 de 63"."""
    if not loss:
        return force(base)
    return row(force(base - base * loss // 100), M(f"de {base}", 11), gap=4)


# titulares do cenário: (vaga, nome, natural, força, classe, perda, status, marcas)
FIT_XI = [("GOL", "Timassu Rubadal", "GOL", 59, "natural", 0, None, ()), ("LE", "Laxi Tidranxi", "LE", 64, "natural", 0, None, ()),
          ("ZAG", "Tivel Rovelra", "ZAG", 64, "natural", 0, None, ("C",)), ("ZAG", "Zimres Gadarim", "ZAG", 62, "natural", 0, "pendurado", ()),
          ("LD", "Henrique Lomba", "ZAG", 58, "aceitavel", 15, None, ()), ("VOL", "Ravixi Virim", "VOL", 65, "natural", 0, None, ()),
          ("MC", "Mivel Davadal", "MEI", 63, "boa", 10, None, ()), ("MC", "Brubassu Pevel", "LD", 55, "ruim", 30, None, ()),
          ("PE", "Velres Mixi", "PE", 61, "natural", 0, "lesao", ("E",)), ("CA", "Canto Brimdal", "CA", 61, "natural", 0, None, ("P",)),
          ("PD", "Brimnara Josedal", "PD", 57, "natural", 0, None, ())]
FIT_POS = {"GOL": (.5, .9), "LE": (.15, .74), "ZAG": (.38, .78), "ZAG2": (.62, .78), "LD": (.85, .74), "VOL": (.5, .6), "MC": (.27, .47),
           "MC2": (.73, .47), "PE": (.15, .26), "CA": (.5, .2), "PD": (.85, .26)}
# a vaga escolhida no cenário: o MC da direita, onde Brubassu (LD) joga fora de posição (4-3-3 clássico desde a frente F)
FIT_SEL = "MC2"


def fit_tokens(s=40, tw=None):
    """Camisas do cenário de encaixe: nome, "condição · força efetiva" e a perda (−N%) de quem joga fora da posição."""
    out = []
    seen = set()
    for i, (v, n, nat, f, cls, loss, st, tags) in enumerate(FIT_XI):
        key = v + "2" if v in seen else v
        seen.add(v)
        x, y = FIT_POS[key]
        first = n.split()[0]
        out.append((x, y, player_token(i + 1, first, gk=v == "GOL", badges=tags, status=st, sel=key == FIT_SEL, s=s, tw=tw,
                                       fit=(cls, loss), stats=(ST.get(first, (100, f))[0], f - f * loss // 100))))
    return out


def fit_row(v, n, nat, f, cls, loss, st, tags, mini=False):
    name = row(T(n, 13, 600, color=RED_T if st == "lesao" else TEXT), *[tag(t, AMBER if t == "C" else BLUE) for t in tags],
               Shape("rect", 8, 12, AMBER, r=2) if st == "pendurado" else None, chip("lesionado", RED) if st == "lesao" else None, gap=6)
    nm = col(name, M(f"natural: {nat}", 11), gap=0) if nat != v and not mini else name
    enc = M("—", 12) if cls == "natural" else fit_chip(cls, loss)
    return [pos_chip(v), nm, enc, eff_force(f, loss)]


@scr("47-tatica-encaixe")
def tatica_encaixe():
    field = card(pitch_v(470, 680, fit_tokens()), M("92% · 74 condição · força efetiva · −N% perda fora da posição · C F P E funções · ▮ pendurado · + lesionado", 11), gap=8, pad=14, align="center")
    tit = table([("Vaga", 40, "l"), ("Titulares", None, "l"), ("Encaixe", 130, "l"), ("Força", 86, "l")],
                [fit_row(*p) for p in FIT_XI], sel=7, row_h=33)
    res = table([("Pos", 40, "l"), ("Reservas para o MC", None, "l"), ("Encaixe", 130, "l"), ("Força", 86, "l")],
                [[pos_chip("MC"), row(T("Dassu Rilura", 13, 600), chip("sugerido", ACC), gap=8), M("Natural", 12), eff_force(62, 0)],
                 [pos_chip("VOL"), T("Faro Quintel", 13, 600), fit_chip("boa", 10), eff_force(56, 10)],
                 [pos_chip("ATA"), T("Igor Sabre", 13, 600), fit_chip("aceitavel", 25), eff_force(57, 25)]], row_h=34)
    lineup = card(tit, h="fill", gap=0, pad=(8, 14))
    invalid = notice_box("Escalação inválida", "Velres Mixi (PE) está lesionado: o Apito inicial fica travado.",
                         btn("Trocar por Gorlan (PE)", "sec", size=12, h=30))
    fitw = aux_card("Brubassu fora de posição (−30%)",
                    [("Sai", "LD", "Henrique Lomba", fit_chip("aceitavel", 15)), ("Muda", "LD", "Brubassu Pevel, do MC para o LD", M("Natural", 12)),
                     ("Entra", "MC", "Dassu Rilura, no lugar de Brubassu", M("Natural", 12))],
                    "Força 59 → 62 · os três ficam na posição natural")
    right = col(invalid, fitw, lineup, M(FIT_LEGEND, 11), gap=10, w="fill", h="fill")
    head_right = row(seg(["4-3-3", "4-4-2", "4-2-3-1", "3-5-2"]), btn("Escalar melhores", "sec"), btn("⋯", "sec"), gap=10)
    page = screen("Tática", row(field, right, gap=18, w="fill", h="fill", align="start"), title="Tática",
                  sub="Força 59 (63 sem as perdas de encaixe) · defesa 62 · meio 58 · ataque 62", right=head_right,
                  adv="Apito inicial", adv_off=True, date="Dom, 11/01/2027", next_txt="Hoje: Casa vs União Zanto · 16h")
    # dia de jogo: o Apito inicial travado mostra o motivo na dica (hover ou foco), não em texto fixo sob o botão
    t = tip("Escalação inválida", "Velres Mixi (PE) está lesionado entre os titulares")
    tw, _ = size_of(t)
    return Abs(W, H, [(0, 0, page), (W - 24 - 46 - tw + 60, 58, t)])


@scr("48-pre-jogo-invalido")
def pre_jogo_invalido():
    xi = [(v, n, nat, f, cls, loss, st) for v, n, nat, f, cls, loss, st, _ in FIT_XI]

    def prow(v, n, nat, f, cls, loss, st):
        nm = row(shirt(HOME, 14, "#fff", 1), T(n, 13, 600, color=RED_T if st == "lesao" else TEXT), chip("lesionado", RED) if st == "lesao" else None,
                 fit_badge(cls, loss) if cls != "natural" else None, gap=8)
        return [pos_chip(v), nm, eff_force(f, loss)]
    mine = card(row(crest(HOME, "#fff", 44, "GB"), col(row(B("Grêmio Bagadal", 16), chip("Você", ACC), gap=8), M("4-3-3 · força dos titulares 59"), gap=2), gap=12, w="fill"),
                table([("", 32, "l"), ("", None, "l"), ("", 86, "l")], [prow(*p) for p in xi], head=False, row_h=30, zebra=True),
                row(M("−N% = fora da posição natural · passe o mouse para ver a classe", 11), w="fill"), w="fill", gap=10)
    away = [("GOL", "Darim Cares", 76), ("LE", "Dovirim Ferxi", 63), ("ZAG", "Cabrulia Ronto", 75), ("ZAG", "Nexi Jone", 74), ("LD", "Torbrimdal Velpalia", 61), ("VOL", "Dabavel Lanto", 76),
            ("MC", "Gagorra Danto", 74), ("MEI", "Luxi Nelcane", 73), ("PE", "Cares Quaquassu", 74), ("CA", "Rurim Nerora", 76), ("PD", "Gornto Brulixi", 73)]
    theirs = card(row(crest(AWAY, "#111", 44, "UZ"), col(B("União Zanto", 16), M("4-3-3 · força dos titulares 72"), gap=2), gap=12, w="fill"),
                  table([("", 32, "l"), ("", None, "l"), ("", 40, "c")], [[pos_chip(p), row(shirt(AWAY, 14, "#111", 1), T(n, 13, 600), gap=8), force(f)] for p, n, f in away], head=False, row_h=30, zebra=True),
                  w="fill", gap=10)
    mid = col(card(Text("59 × 72", 26, 800, TEXT, w="fill", align="c"), M("força dos titulares", 11, w="fill", align="c"), Box(w="fill", h=1, fill=BORDER),
                   *[col(row(M(k, 12), hsp(), w="fill"), row(T(a, 12, 700, w=30), bar(fa, HOME, 70, 6), bar(fb, AWAY, 70, 6), T(b, 12, 700, w=30, align="r"), gap=6), gap=4) for k, a, b, fa, fb in
                     [("Defesa", "62", "73", .62, .73), ("Meio", "58", "74", .58, .74), ("Ataque", "62", "75", .62, .75)]], gap=10, pad=14),
              card(M("Perda de encaixe", 11), row(T("Brubassu", 12, 600), hsp(), fit_chip("ruim", 30), w="fill"), row(T("Henrique", 12, 600), hsp(), fit_chip("aceitavel", 15), w="fill"),
                   row(T("Mivel", 12, 600), hsp(), fit_chip("boa", 10), w="fill"), gap=8, pad=14),
              gap=14, w=250)
    banner = notice_box("Não dá para começar com esta escalação", "Velres Mixi (PE) está lesionado e é titular. Apito inicial e Simular direto ficam travados até corrigir.",
                        btn("Trocar por Gorlan Vixe (PE, natural)", "sec", size=12, h=30), btn("Corrigir na Tática", "ghost", "A", size=12, h=30))
    page = screen("Início", banner, row(mine, mid, theirs, gap=16, w="fill", h="fill", align="start"), gap=14,
                  title="Dia de jogo", sub="Campeonato Estadual RR · rodada 1 · Estádio Donto · público estimado 7.657",
                  right=row(btn("Simular direto", "ghost", "S", off=True), btn("Ajustar tática", "sec", "A"), gap=10), adv="Apito inicial", adv_off=True,
                  date="Dom, 11/01/2027", next_txt="Hoje: Casa vs União Zanto · 16h")
    t = tip("Escalação inválida", "Velres Mixi está lesionado entre os titulares · A corrige")
    tw, _ = size_of(t)
    return Abs(W, H, [(0, 0, page), (W - 24 - 46 - tw + 60, 58, t)])


@scr("49-ao-vivo-sub-encaixe")
def ao_vivo_sub_encaixe():
    P = live_tokens(fits={"Henrique": ("aceitavel", 15), "Mivel": ("boa", 10)}, lb="Henrique")
    mini = pitch_v(MINI_W, MINI_H, P)
    # o minicampo cresceu (camisas com condição e força): o encaixe desce para baixo do nome, na mesma célula
    def who(n, enc):
        return col(T(n, 12, 600), enc, gap=2)
    inn = table([("", 40, "l"), ("Entra no MC · encaixe", None, "l"), ("For.", 34, "c")],
                [[pos_chip("MC"), who("Jonas Prado", M("Natural", 11)), force(58)],
                 [pos_chip("VOL"), who("Faro Quintel", fit_chip("boa", 10)), force(50)],
                 [pos_chip("ATA"), who("Igor Sabre", fit_chip("ruim", 30)), force(40)]], sel=2, row_h=46)
    # troca travada (LiveSwapBlockDto): a linha fica a 40% e sem clique; o motivo fica abaixo, legível (não herda a opacidade)
    locked = col(Box(row(pos_chip("GOL"), who("Madores Fine", fit_chip("emergencia", 60)), hsp(), M("—", 12, w=34, align="c"), gap=12, w="fill", h=46, pad=(0, 10)), d="v", w="fill", op=0.4),
                 row(Text("!", 12, 800, RED_T), M("Troca travada: goleiro escalado na linha", 11), gap=6, pad=(0, 10)), gap=0, w="fill")
    warn = notice_box("Igor Sabre perde 30% como MC (Ruim)", "Entra com força 40. Jonas Prado é natural na vaga.",
                      btn("Pôr Jonas", "sec", size=12, h=28), btn("Manter Igor", "ghost", size=12, h=28), color=AMBER, mark="▲")
    gk = locked
    body = [M("Quem sai: Dassu Rilura (MC, cond. 58%). A coluna Encaixe diz quanto cada reserva perde na vaga dele.", 12),
            row(mini, col(inn, gk, gap=8, w="fill"), gap=14, w="fill", align="start"),
            warn,
            aux_card("Dassu cansado (58%)", [("Sai", "MC", "Dassu Rilura", None), ("Entra", "MC", "Jonas Prado", M("Natural · cond. 100%", 12))],
                     "Vai para a fila: entra na próxima bola parada", key="T"),
            row(M("Trocas 1 de 5 · janelas 1 de 3 · o intervalo não conta", 12), w="fill"),
            vsp()]
    return with_drawer(live_base("71'", ("2", "1")), live_drawer(0, body))


# ---- encaixe no compacto (1000×620) e no celular (360×640): variações das telas 53, 54, 63 e 65
@scr("53b-c-tatica-encaixe")
def c_tatica_encaixe():
    field = Box(pitch_v(330, 470, fit_tokens(s=30, tw=80)), d="v", pad=8, fill=SURF, stroke=BORDER, r=10)
    res = table([("Pos", 36, "l"), ("Reservas para o MC", None, "l"), ("Encaixe", 116, "l"), ("For.", 34, "c")],
                [[pos_chip("MC"), T("Dassu Rilura", 13, 600), M("Natural", 12), force(62)], [pos_chip("VOL"), T("Faro Quintel", 13, 600), fit_chip("boa", 10), force(51)],
                 [pos_chip("ATA"), T("Igor Sabre", 13, 600), fit_chip("aceitavel", 25), force(43)]], row_h=34)
    right = card(notice_box("Escalação inválida", "Velres (PE) lesionado é titular.", btn("Trocar", "sec", size=12, h=28)),
                 tabs(["Titulares", "Reservas", "Funções"], 1), M("Brubassu (LD) no MC: Ruim, −30%. Escolha quem entra.", 12), res,
                 vsp(), M(FIT_LEGEND, 11), h="fill", gap=10, pad=14)
    head = row(seg(["4-3-3", "4-4-2", "4-2-3-1"], 0, 11), btn("⋯", "sec", size=12, h=30), gap=8)
    return screen_c("Tática", row(field, right, gap=14, w="fill", h="fill", align="start"), title="Tática · força 59", right=head)


@scr("54b-c-pre-jogo-invalido")
def c_pre_jogo_invalido():
    xi = [(v, n, f, cls, loss, st) for v, n, nat, f, cls, loss, st, _ in FIT_XI]
    rows = [[pos_chip(v), row(shirt(HOME, 13, "#fff", 1), T(n, 13, 600, color=RED_T if st == "lesao" else TEXT), chip("lesionado", RED) if st == "lesao" else None,
                              fit_badge(cls, loss) if cls != "natural" else None, gap=8), eff_force(f, loss)] for v, n, f, cls, loss, st in xi[4:11]]
    team = card(tabs(["Grêmio Bagadal (você)", "União Zanto"], 0), table([("", 36, "l"), ("", None, "l"), ("", 80, "l")], rows, head=False, row_h=30, scroll=(7, 18)), h="fill", gap=8, pad=14)
    banner = notice_box("Escalação inválida: Velres Mixi (PE) lesionado", "Apito inicial e Simular travados até corrigir.",
                        btn("Trocar por Gorlan", "sec", size=12, h=28), btn("Tática", "ghost", "A", size=12, h=28))
    page = screen_c("Início", banner, team, title="Dia de jogo · Estadual RR", adv="Apito inicial", adv_off=True, right=btn("Simular", "ghost", "S", size=12, h=30, off=True))
    t = tip("Escalação inválida", "Velres está lesionado entre os titulares")
    tw, _ = size_of(t)
    return Abs(CW, CH, [(0, 0, page), (CW - tw - 16, 50, t)])


@scr("63b-m-tatica-encaixe")
def m_tatica_encaixe():
    field = pitch_v(MW - 24, 430, fit_tokens(s=28, tw=74))
    page = screen_m("Tática", "Tática · força 59", field, cta=("Avançar", None), scroll=False)

    def opt(p, n, cls, loss, f, rec=False):
        return row(pos_chip(p), col(row(T(n, 14, 600), chip("sugerido", ACC) if rec else None, gap=6), fit_chip(cls, loss), gap=4, w="fill"), force(f),
                   btn("Entrar", "pri" if rec else "sec", size=12, h=44), gap=10, w="fill")
    sheet = Box(Box(w=40, h=4, fill=MUTED, r=2), row(B("Trocar Brubassu (MC)", 15), hsp(), fit_chip("ruim", 30), w="fill"),
                opt("MC", "Dassu Rilura", "natural", 0, 62, True), opt("VOL", "Faro Quintel", "boa", 10, 51), opt("ATA", "Igor Sabre", "aceitavel", 25, 43),
                M("−N% = perda por jogar fora da posição natural", 11, w="fill"),
                d="v", w=MW, pad=(10, 14, 16, 14), gap=10, fill=SURF2, r=16, stroke=BORDER, shadow=True, align="center")
    nw, nh = size_of(sheet)
    return Abs(MW, MH, [(0, 0, page), (0, 0, Shape("rect", MW, MH, "#00000066")), (0, MH - nh, sheet)])


@scr("65b-m-pre-jogo-invalido")
def m_pre_jogo_invalido():
    warn = Box(row(Text("!", 14, 800, RED_T, w=10, align="c"), col(T("Escalação inválida", 13, 700), M("Velres (PE) lesionado é titular.\nO Apito inicial fica travado.", 12), gap=2, w="fill"), gap=10, w="fill"),
               row(btn("Trocar por Gorlan", "sec", size=12, h=44, w="fill"), btn("Tática", "ghost", size=12, h=44), gap=8, w="fill"),
               d="v", gap=10, w="fill", pad=(10, 12), fill=dim(RED, .1), stroke=dim(RED, .4), r=8)
    rows = [Box(row(pos_chip(v), T(n, 14, 600, w="fill", color=RED_T if st == "lesao" else TEXT), chip("lesão", RED) if st == "lesao" else None,
                    fit_badge(cls, loss) if cls != "natural" else None, force(f - f * loss // 100), gap=8, w="fill"), d="v", w="fill", pad=(8, 10), fill=SURF, r=8)
            for v, n, nat, f, cls, loss, st, _ in FIT_XI[4:9]]
    return screen_m("Início", "Dia de jogo", warn, tabs(["Bagadal (você)", "Zanto"], 0), *rows, cta=("Apito inicial", "corrija a escalação"), cta_off=True)


# ============================================================ 70-73 Confirmações
# Mesmo molde do "Excluir save" (22) e da proposta (41): o que acontece em números, o que não dá para desfazer,
# Cancelar · Esc à esquerda e a ação no botão da direita com o verbo e o valor. Ação destrutiva: borda e botão danger.
def confirm_modal(lbl, title, sub, *body, color=ACC, actions=(), w=600):
    mark = "!" if color in (RED, AMBER) else "?"
    tc = RED_T if color == RED else color
    head = row(Abs(48, 48, [(0, 0, Shape("circle", 48, 48, dim(color, .15), dim(color, .5), 1.5)), (0, 11, Text(mark, 22, 800, tc, w=48, align="c", h=26))]),
               col(label(lbl, tc), Text(title, 20, 800), M(sub, 13) if sub else None, gap=3), gap=14)
    return Box(head, *body, row(*actions, gap=10, w="fill"), d="v", w=w, pad=26, gap=16, fill=SURF,
               stroke=dim(RED, .5) if color == RED else BORDER, sw=1.5 if color == RED else 1, r=14, shadow=True)


def terms(*kvs):
    """Cartão de termos: pares rótulo/valor/sub em colunas (mesmo "term" da Caixa)."""
    return row(*[card(label(k), B(v, 16, c), M(s_) if s_ else None, gap=4, pad=14, fill=SURF2) for k, v, s_, c in kvs], gap=10, w="fill")


@scr("70-confirmar-renovar")
def confirmar_renovar():
    def stepper(v, sub):
        return col(row(Box(Text("−", 14, 700, TEXT, w=10, align="c"), d="h", pad=(6, 9), fill=SURF3, r=6), Text(v, 16, 800, TEXT, w=130, align="c"),
                       Box(Text("+", 14, 700, TEXT, w=10, align="c"), d="h", pad=(6, 9), fill=SURF3, r=6), gap=8), M(sub, 11), gap=4)
    m = confirm_modal("Renovar contrato", "Renovar com Madores Fine (GOL)", "19 anos · força 58 · contrato atual acaba em 31/12/2027",
                      row(card(label("Salário"), stepper("R$ 14,7 mil/mês", "pede R$ 14,7 mil · ganha hoje R$ 10 mil"), gap=12, fill=SURF2, pad=16),
                          card(label("Duração"), seg(["1 ano", "2 anos", "3 anos"], 1, 12), M("até 31/12/2029", 11), gap=12, fill=SURF2, pad=16), gap=12, w="fill"),
                      card(row(label("Chance de aceitar"), hsp(), T("Alta: é o que ele pediu", 12, 700, ACC), w="fill"), bar(.85, ACC, 548, 8),
                           row(M("Folha passa de R$ 382 mil para R$ 386,7 mil (97% do teto)", 12), hsp(), chip("cabe", ACC), w="fill"), gap=10, fill=SURF2, pad=16),
                      Box(row(Shape("circle", 8, 8, AMBER), M("Se ele recusar, só volta a negociar daqui a 30 dias.", 12), gap=8), d="v", w="fill", pad=10, fill=dim(AMBER, .1), stroke=dim(AMBER, .35), r=8),
                      actions=(btn("Cancelar", "ghost", "Esc"), hsp(), btn("Renovar · R$ 14,7 mil/mês", "pri", "Enter")), w=620)
    return over(elenco(), m)


@scr("71-confirmar-demissao")
def confirmar_demissao():
    m = confirm_modal("Carreira", "Pedir demissão do Grêmio Bagadal?", "Você sai hoje e fica sem clube.",
                      terms(("Multa", "R$ 67,6 mil", "sai do seu bolso", RED_T), ("Reputação", "1,7 → 1,5", "saída no meio do contrato", RED_T), ("Salário", "R$ 0", "até achar outro clube", TEXT)),
                      Box(col(T("O que acontece depois", 13, 700), M("· Novas propostas chegam pela Caixa conforme a sua reputação.\n· O save continua: o mundo segue sem você no Bagadal.\n· Não dá para desfazer.", 12), gap=6), d="v", w="fill", pad=12, fill=dim(RED, .08), stroke=dim(RED, .35), r=8),
                      color=RED, actions=(btn("Cancelar", "ghost", "Esc"), hsp(), btn("Pedir demissão · pagar R$ 67,6 mil", "danger")))
    return over(carreira(), m)


@scr("72-confirmar-emprestimo")
def confirmar_emprestimo():
    m = confirm_modal("Empréstimo bancário", "Pegar R$ 690 mil emprestados?", "Juros de 24% ao ano · 12 parcelas · teto do banco R$ 1,3 mi",
                      terms(("Entra no saldo", "R$ 690 mil", "hoje", ACC), ("Parcela", "R$ 71,3 mil", "por mês, a partir de 01/02", OUT_), ("Total a pagar", "R$ 855,6 mil", "R$ 165,6 mil de juros", TEXT)),
                      card(row(label("Mês corrente com a parcela"), w="fill"), kv("Resultado de janeiro", "− R$ 144 mil", RED_T), kv("Resultado com a parcela (fev.)", "− R$ 215,3 mil", RED_T),
                           row(M("Saldo de R$ 727 mil vai a R$ 1,4 mi hoje", 12), hsp(), chip("diretoria vê", AMBER), w="fill"), gap=10, fill=SURF2, pad=16),
                      Box(row(Shape("circle", 8, 8, AMBER), M("Atrasar parcela derruba a confiança da diretoria. Quitar antes não tem multa.", 12), gap=8), d="v", w="fill", pad=10, fill=dim(AMBER, .1), stroke=dim(AMBER, .35), r=8),
                      color=AMBER, actions=(btn("Cancelar", "ghost", "Esc"), hsp(), btn("Pegar R$ 690 mil", "warn", "Enter")), w=640)
    return over(financas(), m)


@scr("73-confirmar-recusar-patrocinio")
def confirmar_recusar_patrocinio():
    m = confirm_modal("Patrocínio master", "Recusar a Pequi Telecom?", "R$ 40 mil/mês por 24 meses · a maior das 4 ofertas",
                      terms(("Você deixa de ganhar", "R$ 960 mil", "no contrato inteiro", RED_T), ("Ofertas que ficam", "3", "melhor: R$ 20 mil/mês", TEXT)),
                      Box(col(T("Depois de recusar", 13, 700), M("· A oferta sai da Caixa e a marca não volta nesta temporada.\n· Sem master até 16/01, vale a política padrão: a diretoria aceita a melhor.", 12), gap=6),
                          d="v", w="fill", pad=12, fill=dim(RED, .08), stroke=dim(RED, .35), r=8),
                      color=RED, actions=(btn("Cancelar", "ghost", "Esc"), hsp(), btn("Contrapropor", "sec"), btn("Recusar", "danger")))
    return over(caixa().items[0][2], m)  # a Caixa sem o toast da tela 04


# ============================================================ 74-76 Ao vivo: disputa de pênaltis, VAR e aba Funções
def kick(res, s=26):
    """Uma cobrança na disputa: ✓ convertida, ✕ perdida, vazio = ainda não bateu, anel = a próxima."""
    if res == "ok":
        return Abs(s, s, [(0, 0, Shape("circle", s, s, dim(ACC, .2), ACC, 1.5)), (0, s * .2, Text("✓", 12, 800, ACC, w=s, align="c", h=s * .6))])
    if res == "x":
        return Abs(s, s, [(0, 0, Shape("circle", s, s, dim(RED, .2), RED, 1.5)), (0, s * .2, Text("✕", 12, 800, RED_T, w=s, align="c", h=s * .6))])
    if res == "next":
        return Abs(s, s, [(-3, -3, Shape("circle", s + 6, s + 6, None, ACC, 2)), (0, 0, Shape("circle", s, s, SURF3))])
    return Abs(s, s, [(0, 0, Shape("circle", s, s, SURF3, BORDER, 1))])


@scr("74-ao-vivo-penaltis")
def ao_vivo_penaltis():
    def team(c, cs, t, n, marks, total, you=False):
        return row(crest(c, cs, 36, t), col(row(B(n, 15), chip("Você", ACC) if you else None, gap=8), gap=0, w=210), row(*[kick(m) for m in marks], gap=10),
                   hsp(), Text(str(total), 30, 800), gap=14, w="fill", h=52)
    order = [("CA", "Canto Brimdal", "ok"), ("MEI", "Mivel Davadal", "ok"), ("MC", "Dassu Rilura", "x"), ("PE", "Gorlan Vixe", "ok"), ("PD", "Brimnara Josedal", "next")]
    lst = card(row(label("Ordem dos batedores"), hsp(), M("vem da Tática › Funções", 11), w="fill"),
               *[row(Text(str(i + 1), 12, 700, MUTED, w=12), pos_chip(p), T(n, 13, 600, w="fill"),
                     {"ok": chip("convertido", ACC), "x": chip("perdeu", RED), "next": chip("bate agora", ACC, True)}[r], gap=10, w="fill", h=30) for i, (p, n, r) in enumerate(order)],
               gap=4, fill=SURF2, pad=14)
    modal = Box(row(label("Disputa de pênaltis · 2 × 2 no tempo normal", ACC), hsp(), M("5ª cobrança", 12), w="fill"),
                team(HOME, "#fff", "GB", "Grêmio Bagadal", ["ok", "ok", "x", "ok", "next"], 3, True),
                team(AWAY, "#111", "UZ", "União Zanto", ["ok", "x", "ok", "ok", "ok"], 4),
                Box(row(Abs(52, 48, [(0, 0, shirt(HOME, 48, "#fff", 2)), (0, 15, Text("7", 18, 800, "#fff", w=52, align="c", h=22))]),
                        col(B("Brimnara Josedal precisa marcar", 17), M("Se perder, o União Zanto passa. Goleiro: Darim Cares · defendeu 3 de 11.", 13), gap=4, w="fill"), gap=14, w="fill"),
                    d="v", w="fill", pad=14, fill=dim(AMBER, .1), stroke=dim(AMBER, .4), r=10),
                lst,
                col(row(chip("Pausa curta", BLUE), M("bate em 2 s · cada cobrança espera 2 s", 12), gap=8, w="fill"), bar(.6, BLUE, 588, 4), gap=8, w="fill"),
                row(M("Se empatar: alternadas.", 12), hsp(), btn("Pular para o fim", "ghost", "S"), btn("Cobrar", "pri", "Espaço"), gap=10, w="fill"),
                d="v", w=640, pad=26, gap=14, fill=SURF, stroke=dim(ACC, .5), sw=1.5, r=16, shadow=True)
    return over(live_base("Pênaltis", ("2", "2")), modal)


def var_scene(w=548, h=150, tag="linha do penúltimo defensor"):
    """Quadro do lance revisado: faixa do gramado, linha de impedimento tracejada e os dois discos."""
    it = [(0, 0, Shape("rect", w, h, PITCH, r=8))]
    for i in range(0, 6, 2):
        it.append((w * i / 6, 0, Shape("rect", w / 6, h, STRIPE)))
    it += [(w * .62, 8, Shape("rect", 2, h - 16, AMBER)), (w * .62 + 6, 8, Box(Text(tag, 11, 700, BG), d="h", pad=(1, 6), fill=AMBER, r=4)),
           (w * .6 - 13, h * .55, disc(AWAY, "#111", 26, 4, BG)), (w * .64 - 13, h * .4, disc(HOME, "#fff", 26, 9)),
           (w * .64 + 18, h * .4 + 2, Box(Text("Canto", 11, 700, BG), d="h", pad=(1, 6), fill=ACC, r=8)),
           (w * .22, h * .62, disc(HOME, "#fff", 26, 7)), (w * .22 - 4, h * .62 + 30, M("lançamento de Brimnara", 11))]
    return Abs(w, h, it)


@scr("75-ao-vivo-var")
def ao_vivo_var():
    modal = Box(row(Abs(48, 48, [(0, 0, Shape("circle", 48, 48, dim(BLUE, .15), dim(BLUE, .5), 1.5)), (0, 13, Text("VAR", 14, 800, BLUE, w=48, align="c", h=22))]),
                    col(label("Revisão do VAR · 63'", BLUE), Text("Gol do Bagadal em revisão", 20, 800), M("Possível impedimento de Canto Brimdal no lançamento", 13), gap=3), gap=14),
                var_scene(),
                row(card(label("Se confirmar"), B("Gol · 2 × 1", 16, ACC), M("Canto Brimdal, 2º gol no jogo"), gap=4, pad=14, fill=SURF2),
                    card(label("Se anular"), B("Segue 1 × 1", 16), M("tiro livre indireto para o Zanto"), gap=4, pad=14, fill=SURF2), gap=10, w="fill"),
                col(row(chip("Pausa curta", BLUE), M("o árbitro decide · você só acompanha", 12), hsp(), M("até 20 s", 11), gap=8, w="fill"), bar(.45, BLUE, 548, 4), gap=8, w="fill"),
                row(M("A decisão vai para a faixa de avisos.", 12), hsp(), btn("Ver lance no campo", "ghost"), btn("Esperar", "sec", "Esc"), gap=10, w="fill"),
                d="v", w=600, pad=26, gap=16, fill=SURF, stroke=dim(BLUE, .5), sw=1.5, r=16, shadow=True)
    return over(live_base("63'", ("2", "1")), modal)


@scr("75b-ao-vivo-var-decisao")
def ao_vivo_var_decisao():
    # depois da revisão: a decisão vira aviso na faixa sob o placar (some em 6 s), e o placar já mostra o resultado
    strip = Box(row(Shape("rect", 4, 26, BLUE, r=2), Box(Text("VAR", 11, 800, BG), d="h", pad=(1, 6), fill=BLUE, r=4),
                    T("Gol anulado: Canto Brimdal estava impedido", 13, 700), M("63' · tiro livre indireto para o União Zanto", 12), hsp(),
                    M("some em 6 s", 11), Text("✕", 12, 700, MUTED), gap=10, w="fill"),
                d="v", w="fill", pad=(8, 12), fill=SURF2, stroke=dim(BLUE, .5), r=10)
    return live_base("64'", ("1", "1"), notice=strip)


@scr("76-ao-vivo-funcoes")
def ao_vivo_funcoes():
    def role(k, p, n, sub=None, warn=False):
        pick = Box(Text("trocar ▾", 12, 600, ACC), d="h", pad=(5, 10), stroke=BORDER, r=6)
        return row(M(k, 13, w=90), pos_chip(p), col(T(n, 13, 600, color=AMBER if warn else TEXT), M(sub, 11) if sub else None, gap=0, w="fill"), pick, gap=10, w="fill",
                   h=46, pad=(0, 12), fill=dim(AMBER, .1) if warn else SURF2, stroke=dim(AMBER, .4) if warn else None, r=8)
    order = [("CA", "Canto Brimdal", "4 de 5 na carreira"), ("MEI", "Mivel Davadal", "2 de 3"), ("MC", "Jonas Prado", "entrou no lugar de Dassu"), ("PE", "Gorlan Vixe", "1 de 1"), ("PD", "Brimnara Josedal", "0 de 0")]
    pens = card(row(label("Ordem dos pênaltis"), hsp(), M("arraste ou use Alt+↑ ↓", 11), w="fill"),
                *[row(Text("⋮⋮", 12, 700, MUTED), Box(Text(str(i + 1), 11, 800, BG, w=8, align="c"), d="h", pad=(1, 4), fill=BLUE, r=8), pos_chip(p), T(n, 13, 600, w="fill"), M(s_, 11),
                      gap=10, w="fill", h=32, pad=(0, 8), r=6, fill=SURF3 if i == 2 else None) for i, (p, n, s_) in enumerate(order)],
                gap=2, fill=SURF2, pad=14)
    body = [M("Funções valem na hora e não gastam janela. Quem sai de campo perde a função.", 12),
            role("Capitão", "ZAG", "Tivel Rovelra", "braçadeira desde o início"),
            role("Faltas", "MC", "Jonas Prado", "herdou de Dassu Rilura (substituído aos 71')"),
            role("Escanteios", "PE", "Gorlan Vixe", "Velres saiu lesionado · sugestão do auxiliar", warn=True),
            pens,
            vsp(), row(btn("Voltar ao que estava", "ghost"), hsp(), M("já aplicado", 12), gap=10, w="fill")]
    return with_drawer(live_base("74'", ("2", "1")), live_drawer(2, body))


@scr("39b-ao-vivo-aviso-sugestao")
def ao_vivo_aviso_sugestao():
    # aviso com a sugestão do auxiliar já montada: "Trocar" põe a troca na fila num clique (sem abrir a gaveta).
    # Com remanejamento, o texto diz os dois movimentos e o "Trocar" aplica os dois.
    strip = Box(row(Shape("rect", 4, 26, AMBER, r=2), Box(Text("FÍSICO", 11, 800, BG), d="h", pad=(1, 6), fill=AMBER, r=4),
                    T("Dassu Rilura (MC) cansado · 58%", 13, 700), Text("Auxiliar:", 12, 700, ACC), M("Mivel vai para o MC e Gorlan entra no MEI", 12), hsp(),
                    btn("Trocar", "pri", "T", size=12, h=28), btn("Ver opções", "ghost", size=12, h=28), M("some em 6 s", 11), Text("✕", 12, 700, MUTED), gap=10, w="fill"),
                d="v", w="fill", pad=(8, 12), fill=SURF2, stroke=dim(AMBER, .5), r=10)
    return live_base("67'", ("2", "1"), notice=strip)


# ============================================================ 77-79 Novo jogo, passos 2 a 4
# Mesma moldura do passo 1 (tela 01): 860×760, stepper no topo, rodapé com Voltar · Esc e o próximo passo · Enter.
# Passo feito ganha ✓ verde e continua clicável para voltar.
NG_STEPS = ["Mundo", "Técnico", "Clube", "Resumo"]


def wizard(step, title, sub, *content, next_lbl):
    def dot(i):
        if i < step:
            return Box(Text("✓", 12, 800, ACC, w=14, align="c"), d="h", pad=(4, 5), fill=dim(ACC, .18), r=12)
        return Box(Text(str(i + 1), 12, 800, BG if i == step else MUTED, w=14, align="c"), d="h", pad=(4, 5), fill=ACC if i == step else SURF3, r=12)
    stepper = row(*[row(dot(i), Text(s_, 13, 700 if i == step else 500, TEXT if i <= step else MUTED), gap=8) for i, s_ in enumerate(NG_STEPS)], gap=34)
    wiz = Box(col(label("Novo jogo", ACC), stepper, gap=14), Box(w="fill", h=1, fill=BORDER),
              col(Text(title, 22, 800, TEXT), M(sub, 13), gap=4), *content, vsp(),
              row(btn("Voltar", "ghost", "Esc"), hsp(), M(f"Passo {step + 1} de 4", 12), btn(next_lbl, "pri", "Enter"), gap=12, w="fill"),
              d="v", w=860, h=760, pad=28, gap=22, fill=SURF, stroke=BORDER, r=12, shadow=True)
    return Box(wiz, d="v", w=W, h=H, align="center", justify="center")


def field_(k, v, w="fill", hint=None, focus=False):
    box = Box(Text(v, 14, 600, TEXT), Box(w=2, h=18, fill=ACC) if focus else None, d="h", w="fill", h=38, pad=(0, 12), align="center", stroke=ACC if focus else BORDER, sw=2 if focus else 1, r=7, fill=BG)
    return col(label(k), box, M(hint, 11) if hint else None, gap=6, w=w)


@scr("77-novo-jogo-tecnico")
def novo_jogo_tecnico(shell=None):
    # PackDoAssistente::limites_da_ficha (frente S): idade de 18 a 80, cada atributo de 1 a 20 e a soma exata dos seis
    # (30 no pack padrão). Começa em 5 em tudo; o técnico tira de um para pôr em outro, sem pontos sobrando.
    def step(sym, on=True):
        return Box(Text(sym, 13, 800, TEXT if on else MUTED, w=10, align="c"), d="h", pad=(3, 6), fill=SURF3 if on else None, stroke=None if on else BORDER, r=6)
    ident = row(Abs(72, 72, [(0, 0, Shape("circle", 72, 72, dim(ACC, .15), dim(ACC, .5), 1.5)), (0, 22, Text("S", 24, 800, ACC, w=72, align="c", h=28))]),
                col(row(field_("Nome do técnico", "Samuel", focus=True), field_("Nacionalidade", "Brasil ▾", w=200), gap=12, w="fill"),
                    row(field_("Idade", "38 anos", w=200, hint="entre 18 e 80"), field_("Formação preferida", "4-3-3 ▾", w=200, hint="o auxiliar escala nela"), gap=12, w="fill"), gap=12, w="fill"),
                gap=18, w="fill", align="start")

    def attr(k, v):
        d = v - 5
        tag_ = Text(f"{d:+d}".replace("-", "−"), 12, 800, ACC if d > 0 else RED_T) if d else Box(w=18)
        return row(M(k, 12, w=124), step("−", v > 1), bar(v / 20, ACC, 100, 6), T(f"{v}", 12, 700, w=16, align="r"), step("+", v < 20), tag_, gap=8)
    attrs = card(row(*[col(*[attr(k, v) for k, v in grp], gap=12) for grp in
                       [[("Tática", 7), ("Leitura de jogo", 5), ("Motivação", 6)], [("Gestão de elenco", 4), ("Desenvolvimento", 4), ("Negociação", 4)]]], gap=40),
                 M("Cada atributo vai de 1 a 20 e a soma fica sempre em 30: tire de um para pôr em outro.\nJogos e títulos dão mais pontos depois, na virada da temporada.", 12),
                 title="Atributos iniciais", action=chip("soma 30 de 30", ACC), gap=14, fill=SURF2)
    rep = row(chip("Reputação inicial 1,0", AMBER), M("começa sem nome: clubes pequenos chamam primeiro", 12), gap=10)
    return (shell or wizard)(1, "Técnico", "Quem é você no mundo do UaiFoot.", ident, attrs, rep, next_lbl="Próximo: clube")


@scr("78-novo-jogo-clube")
def novo_jogo_clube(shell=None):
    mode = row(seg(["Escolher um clube", "Começar sem clube"], 0), M("sem clube: as propostas de emprego chegam pela Caixa", 12), gap=12)
    filt = row(seg(["Série A", "Série B", "Série C", "Série D", "Sem divisão"], 3, 12), Box(Text("Buscar clube ou estado", 12, 400, MUTED), d="h", w="fill", h=34, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), gap=10, w="fill")
    diff = {"Fácil": ACC, "Médio": AMBER, "Difícil": RED}
    data = [("GB", HOME, "Grêmio Bagadal", "RR", 63, "R$ 727 mil", "Médio"), ("SR", "#7c3aed", "Sociedade Ruvinto", "RR", 58, "R$ 310 mil", "Difícil"),
            ("EB", "#16a34a", "EC Bruquassu", "GO", 66, "R$ 1,2 mi", "Fácil"), ("CC", "#2563eb", "Clube Cassu", "PA", 61, "R$ 540 mil", "Médio"), ("AN", "#ca8a04", "Atlético Nara", "SE", 60, "R$ 420 mil", "Médio")]
    rows = [[row(crest(c, "#fff", 24, t), T(n, 13, 600), gap=10), M(u, 12), force(f), M(s_, 12), chip(d, diff[d])] for t, c, n, u, f, s_, d in data]
    tbl = table([("Clube", None, "l"), ("UF", 30, "c"), ("Força", 44, "c"), ("Saldo", 80, "r"), ("Dificuldade", 84, "c")], rows, sel=0, row_h=40, sort=2, scroll=(5, 64))
    det = card(row(crest(HOME, "#fff", 40, "GB"), col(B("Grêmio Bagadal", 15), M("Série D · Estadual RR"), gap=2), gap=10),
               kv("Estádio", "26,7 mil"), kv("Folha", "R$ 382 mil"), kv("Teto", "R$ 400 mil"), kv("1º jogo", "11/01 · União Zanto"),
               col(label("Meta da diretoria"), T("Estadual: semifinal", 13, 600), T("Série D: 1ª fase", 13, 600), gap=4), gap=10, w=240, fill=SURF2)
    return (shell or wizard)(2, "Clube", "Onde a carreira começa. A dificuldade junta força, saldo e meta.", mode, filt, row(col(tbl, w="fill"), det, gap=16, w="fill", align="start"), next_lbl="Próximo: resumo")


@scr("79-novo-jogo-resumo")
def novo_jogo_resumo(shell=None):
    def blk(t, *kvs):
        return card(row(B(t, 15), hsp(), Text("Editar", 12, 600, ACC), w="fill"), *[kv(k, v) for k, v in kvs], gap=8, fill=SURF2, w="fill")
    grid = col(row(blk("Mundo", ("Pack", "Brasfoot BRA 2027"), ("Seed", "138904477"), ("Liga simulada", "Brasil"), ("Competições", "todas menos seleções")),
                   blk("Técnico", ("Nome", "Samuel · 38 anos"), ("Formação", "4-3-3"), ("Atributos", "Tática 7 · Motivação 6"), ("Reputação", "1,0")), gap=14, w="fill"),
               row(blk("Clube", ("Clube", "Grêmio Bagadal"), ("Divisão", "Série D"), ("Dificuldade", "Médio"), ("1º jogo", "11/01 · União Zanto")),
                   card(row(B("Save", 15), w="fill"), field_("Nome do save", "Grêmio Bagadal · Samuel"), row(M("Autosave", 12), seg(["Todo dia", "Semana", "Desligado"], 1, 11), gap=10),
                        gap=10, fill=SURF2, w="fill"), gap=14, w="fill"), gap=14, w="fill")
    note = Box(row(Shape("circle", 8, 8, ACC), M("Mesmo pack + mesma seed + mesmas decisões = o mesmo mundo. Gerar leva uns 3 s.", 12), gap=8), d="v", w="fill", pad=10, fill=dim(ACC, .08), stroke=dim(ACC, .3), r=8)
    return (shell or wizard)(3, "Resumo", "Confira antes de gerar o mundo. Cada bloco volta ao passo dele.", grid, note, next_lbl="Começar carreira")


# ============================================================ 80 Comparar jogadores (X)
def comparar_modal(w=960, lab=150, barw=120, row_h=30, empty_w=200, empty_h=420, pad=26):
    """Modal do Comparar (X). Os padrões dão a 80; o compacto (180) passa medidas menores."""
    ps = [("TR", "Timassu Rubadal", "GOL", 21, 59, "R$ 1,1 mi", "R$ 11 mil", "2029", [14, 12, 9, 11, 8, 13, 10, 6]),
          ("MF", "Madores Fine", "GOL", 19, 58, "R$ 900 mil", "R$ 10 mil", "2027", [12, 13, 11, 9, 10, 12, 9, 8])]
    attrs = ["Reflexos", "Posicionamento", "Saída do gol", "Jogo aéreo", "Velocidade", "Resistência", "Decisão", "Liderança"]

    def head(ini, n, p, a, f):
        return col(row(Abs(44, 44, [(0, 0, Shape("circle", 44, 44, SURF3, BORDER, 1)), (0, 12, Text(ini, 15, 800, MUTED, w=44, align="c", h=20))]),
                       col(row(B(n, 15), force(f), gap=8), row(pos_chip(p), M(f"{a} anos", 12), gap=6), gap=3), gap=10), gap=0, w="fill")

    def cell(v, best, maxv=20, fmt=None):
        c = ACC if best else TEXT
        return row(bar(v / maxv, ACC if best else MUTED, barw, 6), Text((fmt or str)(v) + (" ▲" if best else ""), 12, 800 if best else 600, c), gap=8, w="fill")
    empty = Box(Text("+", 18, 700, MUTED), M("Escolha mais um no Elenco\ne aperte X", 12, align="c"), d="v", gap=4, w="fill", h="fill", align="center", justify="center", stroke=BORDER, dash=True, r=10)
    lines = [row(Box(w=lab), *[head(i, n, p, a, f) for i, n, p, a, f, *_ in ps], gap=16, w="fill")]
    for k, i in [("Valor", 5), ("Salário", 6), ("Contrato até", 7)]:
        lines.append(row(M(k, 13, w=lab), *[T(p_[i], 13, 600, w="fill") for p_ in ps], gap=16, w="fill", h=row_h, sides="b", stroke=SOFT))
    for j, a in enumerate(attrs):
        va, vb = ps[0][8][j], ps[1][8][j]
        lines.append(row(M(a, 13, w=lab), cell(va, va > vb), cell(vb, vb > va), gap=16, w="fill", h=row_h))
    table_ = col(*lines, gap=4, w="fill")
    modal = Box(row(Text("Comparar jogadores", 22, 800), chip("2 de 3", MUTED), hsp(), btn("Limpar", "ghost", size=12, h=30), kbd("Esc"), gap=10, w="fill"),
                row(table_, Box(empty, d="v", w=empty_w, h=empty_h), gap=16, w="fill", align="start"),
                row(M("▲ verde = melhor entre os comparados. X na Ficha ou no Elenco adiciona o jogador; até 3.", 12), hsp(), btn("Abrir ficha de Madores", "sec"), gap=10, w="fill"),
                d="v", w=w, pad=pad, gap=18, fill=SURF, stroke=BORDER, r=14, shadow=True)
    return modal


@scr("80-comparar")
def comparar():
    return over(elenco(), comparar_modal())


# ============================================================ 81-82 Fases e chaves (Liga dos Campeões)
LC_CRUMB = ["Competições", "Liga dos Campeões"]
LC_TABS = ["Grupos", "Mata-mata"]  # duas vistas: a chave mostra todas as fases de uma vez


@scr("81-ficha-competicao-grupos")
def ficha_comp_grupos():
    def group(n, clubs):
        rows = []
        for i, (c, nm, j, sg, p) in enumerate(clubs):
            zone = ACC if i < 2 else (AMBER if i == 2 else "#00000000")
            rows.append([row(Shape("rect", 3, 20, zone, r=2), T(str(i + 1), 13, 700, ACC if i < 2 else MUTED), gap=6), row(crest(c, "#fff", 18), T(nm, 13, 700 if nm == "Atlético Mirim" else 500), gap=8),
                         str(j), sg, B(str(p))])
        return card(table([("#", 26, "l"), ("Clube", None, "l"), ("J", 22, "c"), ("SG", 30, "c"), ("P", 24, "c")], rows, row_h=32, zebra=False, highlight=0 if n == "Grupo C" else None),
                    title=n, action=M("rodada 4 de 6", 11), gap=6, pad=(14, 14))
    G = {"Grupo A": [("#dc2626", "Real Iberia", 4, "+6", 10), ("#2563eb", "Porto Lusitano", 4, "+2", 7), ("#16a34a", "Celtic Alba", 4, "−3", 4), ("#64748b", "Dínamo Varsa", 4, "−5", 2)],
         "Grupo B": [("#7c3aed", "Bávaro FC", 4, "+8", 12), ("#ca8a04", "Argental Juniors", 4, "+1", 6), ("#0891b2", "Ajax Batavo", 4, "0", 5), ("#b91c1c", "Galata Istan", 4, "−9", 0)],
         "Grupo C": [("#ca8a04", "Atlético Mirim", 4, "+4", 9), ("#111827", "Juventa Turim", 4, "+3", 8), ("#1d4ed8", "Paris Sena", 4, "−1", 4), ("#15803d", "Sporting Lisa", 4, "−6", 1)],
         "Grupo D": [("#dc2626", "Mancúnia Red", 4, "+5", 10), ("#0e7490", "Inter Milão", 4, "+2", 7), ("#9333ea", "Fiorentia", 4, "−2", 4), ("#64748b", "Basel Suíço", 4, "−5", 1)]}
    body = col(tabs(LC_TABS, 0), row(group("Grupo A", G["Grupo A"]), group("Grupo B", G["Grupo B"]), gap=16, w="fill"),
               row(group("Grupo C", G["Grupo C"]), group("Grupo D", G["Grupo D"]), gap=16, w="fill"),
               row(chip("Oitavas", ACC), M("os 2 primeiros", 12), chip("Liga Europa", AMBER), M("o 3º", 12), hsp(), M("Mostrando 4 de 8 grupos", 11), Text("Ver os 8 grupos ↓", 12, 600, ACC), gap=8, w="fill"),
               gap=16, w="fill")
    side = col(card(*[kv(k, v) for k, v in [("Formato", "32 clubes · 8 grupos de 4"), ("Classificam", "2 por grupo"), ("Mata-mata", "ida e volta; final única"), ("Final", "29/05/2027")]], title="Sobre", gap=8),
               card(row(crest("#ca8a04", "#fff", 28, "AM"), col(B("Atlético Mirim", 13), M("único brasileiro vivo", 11), gap=0), gap=10), kv("Grupo C", "1º · 9 pontos"), kv("Próximo", "Juventa Turim · 03/11"),
                    title="Seu país", gap=8), gap=18, w=320)
    return screen("Competições", row(body, side, gap=18, w="fill", h="fill", align="start"), title="Liga dos Campeões", sub="Fase de grupos · rodada 4 de 6",
                  crumb=LC_CRUMB)


def tie(a, b, ga=None, gb=None, win=None, sub=None, w=230):
    """Um confronto da chave: dois clubes, placar agregado e quem passou (borda e nome em destaque)."""
    def side(c, n, g, won):
        return row(crest(c, "#fff", 18) if c else Shape("circle", 18, 18, SURF3), T(n, 12, 700 if won else 500, TEXT if (won or win is None) else MUTED, w="fill"),
                   T(g if g is not None else "", 13, 800 if won else 600, ACC if won else TEXT), gap=8, w="fill", h=22)
    return Box(side(*a, ga, win == 0), side(*b, gb, win == 1), M(sub, 11) if sub else None, d="v", w=w, pad=(6, 10), gap=2, fill=SURF2,
               stroke=dim(ACC, .45) if win is not None else BORDER, r=8)


@scr("82-ficha-competicao-chaves")
def ficha_comp_chaves():
    TBD = (None, "A definir")
    R16 = [(("#7c3aed", "Bávaro FC"), ("#0e7490", "Inter Milão"), "4", "2", 0), (("#ca8a04", "Atlético Mirim"), ("#ca8a04", "Argental Juniors"), "3 (4)", "3 (3)", 0),
           (("#dc2626", "Real Iberia"), ("#9333ea", "Fiorentia"), "5", "1", 0), (("#111827", "Juventa Turim"), ("#2563eb", "Porto Lusitano"), "2", "1", 0),
           (("#dc2626", "Mancúnia Red"), ("#16a34a", "Celtic Alba"), "3", "0", 0), (("#1d4ed8", "Paris Sena"), ("#0891b2", "Ajax Batavo"), "1", "2", 1),
           (("#15803d", "Sporting Lisa"), ("#b91c1c", "Galata Istan"), "2", "4", 1), (("#64748b", "Basel Suíço"), ("#64748b", "Dínamo Varsa"), "1", "1", None)]
    QF = [(("#7c3aed", "Bávaro FC"), ("#ca8a04", "Atlético Mirim"), "1", "2", None), (("#dc2626", "Real Iberia"), ("#111827", "Juventa Turim"), None, None, None),
          (("#dc2626", "Mancúnia Red"), ("#0891b2", "Ajax Batavo"), None, None, None), (("#b91c1c", "Galata Istan"), TBD, None, None, None)]
    colw, gapx, top, step = 230, 62, 32, 68
    items = []
    heads = [("Oitavas", "ida 18/02 · volta 11/03"), ("Quartas", "ida 08/04 · volta 15/04"), ("Semifinal", "29/04 e 06/05"), ("Final", "29/05 · jogo único")]
    for k, (h, s_) in enumerate(heads):
        items.append((k * (colw + gapx), 0, row(Text(h, 13, 800), M(s_, 11), gap=8)))

    def ys(n):
        span = step * 8 / n
        return [top + span * i + (span - step) / 2 for i in range(n)]
    for k, (data, n) in enumerate([(R16, 8), (QF, 4), (None, 2), (None, 1)]):
        x = k * (colw + gapx)
        for i, y in enumerate(ys(n)):
            if data:
                a, b, ga, gb, win = data[i]
                node = tie(a, b, ga, gb, win, None, colw)
            else:
                node = tie(TBD, TBD, w=colw)
            items.append((x, y, node))
            if k < 3:  # conector até o confronto da fase seguinte
                ny = ys(n // 2)[i // 2]
                items.append((x + colw, y + 29, Shape("rect", gapx / 2, 1.5, BORDER)))
                if i % 2 == 0:
                    items.append((x + colw + gapx / 2, y + 29, Shape("rect", 1.5, step * 8 / n, BORDER)))
                    items.append((x + colw + gapx / 2, ny + 29, Shape("rect", gapx / 2, 1.5, BORDER)))
    bracket = Abs(4 * colw + 3 * gapx, top + step * 8, items)
    legend = row(Box(w=14, h=10, stroke=dim(ACC, .45), r=3), M("passou de fase", 12), M("·  placar agregado; (n) = pênaltis; quartas: placar da ida  ·  clique para ver os jogos", 12), hsp(),
                 M("Atlético Mirim é o único brasileiro vivo", 12), gap=8, w="fill")
    return screen("Competições", tabs(LC_TABS, 1), card(bracket, legend, gap=14, h="fill"), title="Liga dos Campeões", sub="Quartas de final · ida em 08/04", crumb=LC_CRUMB, gap=14)


# ============================================================ 57 e 67 Menu "Mais" aberto (compacto e celular)
MORE_ITEMS = [("Treinos & Base", "R"), ("Meu clube", "M"), ("Clubes", "B"), ("Feed", "N"), ("Técnicos", "O"), ("Seleção", "L"), ("Carreira", "K"),
              ("Saves", "V"), ("Configurações", "G")]


@scr("57-c-mais")
def c_mais():
    base = c_inicio()
    pop = Box(row(label("Mais telas"), hsp(), kbd("Esc"), w="fill", pad=(2, 4)),
              *[Box(icon(n, MUTED), Text(n, 13, 500, TEXT), hsp(), Text(k, 11, 600, MUTED), d="h", gap=8, w="fill", h=32, pad=(0, 10), align="center", r=6,
                    fill=SURF3 if i == 0 else None) for i, (n, k) in enumerate(MORE_ITEMS)],
              Box(w="fill", h=1, fill=BORDER), row(M("↑ ↓ escolhe · Enter abre · a letra abre direto", 11), pad=(2, 4)),
              d="v", w=260, pad=8, gap=2, fill=SURF2, stroke=BORDER, r=10, shadow=True)
    _, ph = size_of(pop)
    rail_on = rail("Mais")
    return Abs(CW, CH, [(0, 0, base), (60, 0, Shape("rect", CW - 60, CH, "#00000066")), (0, 0, Box(rail_on, d="v", w=60, h=CH)), (68, min(CH - ph - 8, 300), pop)])


@scr("67-m-mais")
def m_mais():
    base = m_inicio()
    tiles = [Box(Abs(24, 24, [(0, 0, icon(n, TEXT, 24))]), Text(n.replace(" & Base", ""), 12, 600, TEXT, w=96, align="c"), d="v", gap=6, w=104, h=74, pad=(12, 4), align="center", fill=SURF, stroke=BORDER, r=10)
             for n, _ in MORE_ITEMS]
    grid = col(*[row(*tiles[i:i + 3], gap=8) for i in range(0, 9, 3)], gap=8)
    sheet = Box(Box(w=40, h=4, fill=MUTED, r=2), row(B("Mais telas", 15), hsp(), M("arraste para baixo fecha", 11), w="fill"), grid,
                d="v", w=MW, pad=(10, 14, 14, 14), gap=12, fill=SURF2, r=16, stroke=BORDER, shadow=True, align="center")
    _, nh = size_of(sheet)
    return Abs(MW, MH, [(0, 0, base), (0, 0, Shape("rect", MW, MH, "#000000a6")), (0, MH - 60 - nh + 8, sheet), (0, MH - 60, bottom_nav("Mais"))])


# ============================================================ 83 Configurações: troca de atalhos
@scr("83-config-atalhos")
def config_atalhos():
    def sc_row(act, key, st=None):
        if st == "capturando":
            k = Box(Text("Aperte a nova tecla…", 12, 700, ACC), d="h", pad=(4, 10), stroke=ACC, sw=2, r=6)
            right = M("Esc cancela", 11)
        elif st == "conflito":
            k = Box(Text("M", 12, 700, AMBER), d="h", pad=(2, 8), stroke=AMBER, r=4)
            right = Text("em conflito", 11, 700, AMBER)
        else:
            k = kbd(key)
            right = Text("Trocar", 12, 600, ACC) if st != "fixo" else M("fixa", 11)
        return row(T(act, 13, w="fill"), k, Box(right, d="h", w=110, justify="end"), gap=12, w="fill", h=40, pad=(0, 12), r=6,
                   fill=dim(ACC, .08) if st == "capturando" else (dim(AMBER, .08) if st == "conflito" else None), sides=None if st else "b", stroke=SOFT if not st else None)

    def grp(n, *rs):
        return col(label(n), *rs, gap=0, w="fill")
    telas = grp("Telas", sc_row("Início", "H"), sc_row("Caixa de entrada", "I"), sc_row("Elenco", "E"), sc_row("Tática", "A"), sc_row("Comparar jogadores", "X"),
                sc_row("Contratações", "J", "conflito"))
    conflict = notice_box("M já abre Meu clube", "Trocar os dois: Contratações fica com M e Meu clube com J?",
                          btn("Trocar os dois", "sec", size=12, h=28), btn("Cancelar", "ghost", size=12, h=28), color=AMBER, mark="▲")
    acoes = grp("Ações", sc_row("Avançar · botão principal", "Espaço", "fixo"), sc_row("Voltar ou fechar", "Esc", "fixo"), sc_row("+1 dia", "D", "capturando"), sc_row("Salvar", "F5"), sc_row("Buscar", "Ctrl+K"))
    vivo = grp("Ao vivo", sc_row("Postura", "Q W E R Y"), sc_row("Velocidade", "1 2 3"), sc_row("Substituir", "T"), sc_row("Fila de avisos", "Tab", "fixo"))
    left = card(row(Box(Text("Filtrar ação ou tecla", 12, 400, MUTED), d="h", w=280, h=34, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), hsp(), btn("Restaurar padrões", "ghost", size=12, h=30), gap=10, w="fill"),
                telas, conflict, col(sc_row("Meu clube", "M"), sc_row("Calendário", "C"), sc_row("Partidas", "P"), gap=0, w="fill"),
                row(M("mostrando 9 de 16 telas", 11), hsp(), M("role para ver mais ↓", 11), w="fill"), gap=12, w="fill", h="fill")
    right = col(card(acoes, gap=0), card(vivo, gap=0), card(M("· Espaço, Esc e Tab são fixos: o jogo depende deles.\n· Com um modal aberto, só os atalhos dele valem.\n· Atalhos ficam no aparelho, fora do save.", 12), title="Regras", gap=8), gap=18, w=460)
    # aberta pelo "Trocar atalhos" das Configurações e pelo rodapé do "?" (43); rastro como nas fichas
    return screen("Configurações", row(left, right, gap=18, w="fill", h="fill", align="start"), title="Atalhos do teclado",
                  sub="Clique em Trocar e aperte a nova tecla. Vale na hora.", crumb=["Configurações", "Atalhos do teclado"], gap=14)


# ============================================================ 84-85 Erros de save: autosave e carregamento
@scr("84-erro-autosave")
def erro_autosave():
    page = inicio(False)
    err = Box(row(Abs(22, 22, [(0, 0, Shape("circle", 22, 22, dim(RED, .2), RED, 1.5)), (0, 3, Text("!", 12, 800, RED_T, w=22, align="c", h=16))]),
                  col(T("O autosave falhou", 14, 700), M("Disco cheio em ~/.local/share/uaifoot/saves", 12), gap=2, w="fill"), gap=10, w="fill"),
              Box(row(M("Último save bom", 12), hsp(), T("Qui, 01/01 · 1 dia de jogo atrás", 12, 600), w="fill"), d="v", w="fill", pad=(8, 10), fill=SURF2, r=6),
              M("Avançar continua, mas o que aconteceu depois de 01/01\nsó fica na memória até um save dar certo.", 12),
              row(btn("Salvar em outro lugar…", "ghost", size=12, h=30), hsp(), btn("Tentar de novo", "pri", "F5", size=12, h=30), gap=8, w="fill"),
              d="v", w=420, pad=(14, 16), gap=10, fill=SURF3, stroke=dim(RED, .5), r=10, shadow=True)
    # fica até resolver (não some em 5 s como os toasts comuns), no canto dos toasts e acima de qualquer modal
    _, eh = size_of(err)
    return Abs(W, H, [(0, 0, page), (W - 420 - 24, H - eh - 24, err)])


@scr("85-erro-carregar-save")
def erro_carregar_save():
    # os outros motivos usam o mesmo modal, trocando o Motivo e a ação principal: formato mais novo que o jogo
    # ("Atualize o UaiFoot", sem .bak) ou pack diferente do save ("Apontar o pack…", com o seletor do sistema)
    m = confirm_modal("Saves", "Não deu para abrir o save", "Grêmio Bagadal · Série D · 02/01/2027",
                      Box(row(M("Motivo", 12, w=80), T("o arquivo está danificado (a conferência do conteúdo não bate)", 12, 600, w="fill"), gap=10, w="fill"), d="v", w="fill", pad=(10, 12), fill=dim(RED, .08), stroke=dim(RED, .35), r=8),
                      card(row(crest(HOME, "#fff", 36, "GB"), col(B("Cópia .bak", 14), M("01/01/2027 · 1 dia de jogo antes · confere", 12), gap=2, w="fill"), chip("íntegra", ACC), gap=12, w="fill"),
                           M("Abrir a cópia perde só o que aconteceu em 02/01.", 12), gap=10, fill=SURF2, pad=14),
                      color=RED, actions=(btn("Cancelar", "ghost", "Esc"), btn("Abrir pasta", "ghost"), hsp(), btn("Abrir a cópia .bak", "pri", "Enter")), w=620)
    return over(saves(), m)


@scr("85b-carregando-save")
def carregando_save():
    steps = [("Lendo o save", "4,2 MB", "ok"), ("Conferindo o pack", "Brasfoot BRA 2027 · 34 MB", "ok"), ("Montando o mundo", "830 clubes · 27.181 jogadores", "now"), ("Abrindo o Início", "", "todo")]

    def st(n, sub, s_):
        mark = {"ok": Text("✓", 13, 800, ACC, w=16, align="c"), "now": Shape("circle", 14, 14, None, ACC, 2), "todo": Shape("circle", 14, 14, None, BORDER, 1.5)}[s_]
        return row(Box(mark, d="h", w=18, justify="center"), T(n, 13, 600 if s_ != "todo" else 400, color=TEXT if s_ != "todo" else MUTED), M(sub, 12), gap=10, h=28)
    box = Box(row(crest(HOME, "#fff", 44, "GB"), col(B("Abrindo Grêmio Bagadal", 17), M("Série D · 02/01/2027 · Samuel", 12), gap=2), gap=12),
              bar(.62, ACC, 432, 8), *[st(*x) for x in steps],
              row(M("Leva uns 3 s. Esc volta ao título sem abrir.", 12), hsp(), btn("Cancelar", "ghost", "Esc", size=12, h=30), w="fill"),
              d="v", w=480, pad=24, gap=12, fill=SURF, stroke=BORDER, r=14, shadow=True)
    return over(titulo(), box)


# ============================================================ 90-93 Compacto e 94-97 celular das telas mais usadas
# Mesmo conteúdo das telas 13, 05, 16 e 11, cortado ao que ajuda a decidir em cada tamanho (P: mostrar melhor, não mais).
MKT = [("ZAG", "Mozerim Gorseres", "EC Bruquassu", 20, 71, 64, "R$ 480 mil"), ("MEI", "Lupe Danvira", "Sem clube", 27, 66, 63, "livre"),
       ("ATA", "Rumalia Jozimrim", "União Zezera", 21, 69, 61, "R$ 450 mil"), ("LD", "Teco Brandal", "Clube Cassu", 24, 64, 55, "R$ 300 mil"),
       ("GOL", "Tanto Torrim", "União Jofidal", 33, 68, 59, "R$ 200 mil"), ("VOL", "Faro Quintel", "Sem clube", 30, 62, 65, "livre"),
       ("PE", "Diel Marrano", "Atlético Nara", 19, 63, 61, "R$ 420 mil")]
CAL = [("11/01", "Dom", "C", "União Zanto", "Estadual · rodada 1", "16h"), ("14/01", "Qua", "F", "Grêmio Maxi", "Estadual · rodada 2", "19h"),
       ("17/01", "Sáb", "C", "Esporte Clube Nessu", "Estadual · rodada 3", "16h"), ("20/01", "Ter", "F", "Grêmio Vafilia", "Estadual · rodada 4", "21h"),
       ("23/01", "Sex", "C", "União Malures", "Estadual · rodada 5", "16h"), ("26/01", "Seg", "F", "Grêmio Mominto", "Estadual · rodada 6", "16h")]
TAB = [("Grêmio Maxi", "#16a34a", 2, 2, 0, 0, "+4", 6), ("União Zanto", AWAY, 2, 1, 1, 0, "+2", 4), ("Grêmio Bagadal", HOME, 2, 1, 0, 1, "+1", 3),
       ("Grêmio Mominto", "#0891b2", 2, 1, 0, 1, "0", 3), ("União Malures", "#b91c1c", 2, 0, 2, 0, "0", 2), ("EC Nessu", "#64748b", 2, 0, 1, 1, "−1", 1),
       ("Sociedade Saxi", "#7c3aed", 2, 0, 1, 1, "−2", 1), ("Grêmio Vafilia", "#ea580c", 2, 0, 1, 1, "−4", 1)]


def window_note(short=False):
    t = "Janela fechada até 05/01 · verba R$ 0" if short else "Janela fechada — abre em 05/01. Dá para observar e negociar. Verba: R$ 0"
    return Box(row(Shape("circle", 8, 8, AMBER), M(t, 12), gap=8), d="v", w="fill", pad=(8, 12), fill=dim(AMBER, .1), stroke=dim(AMBER, .35), r=8)


@scr("90-c-contratacoes")
def c_contratacoes():
    rows = [[pos_chip(p), col(T(n, 13, 600), M(c, 11), gap=0), str(a), force(f, f > st), M(v, 12), btn("Propor", "sec", size=11, h=26)] for p, n, c, a, f, st, v in MKT[:6]]
    tbl = card(row(Box(Text("Buscar nome ou clube", 12, 400, MUTED), d="h", w=220, h=32, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), seg(["Todas", "GOL", "DEF", "MEI", "ATA"], 0, 11),
                   hsp(), btn("Filtros · 1", "ghost", size=12, h=30), gap=10, w="fill"),
               table([("Pos", 36, "l"), ("Jogador", None, "l"), ("Id.", 28, "c"), ("For.", 40, "c"), ("Pedido", 80, "l"), ("", 70, "r")], rows, row_h=40, sort=3, scroll=(50, 1204)),
               h="fill", gap=10, pad=(10, 14))
    return screen_c("Contratações", tabs(["Busca", "Observados 2", "Propostas 0", "Contratos", "Leilão 0"]), window_note(), tbl, title="Contratações", gap=10)


@scr("91-c-calendario")
def c_calendario():
    games = {11: ACC, 14: BLUE, 17: ACC, 20: BLUE, 23: ACC, 26: BLUE, 29: ACC}
    head = row(*[Text(d, 11, 700, MUTED, w=40, align="c") for d in "DSTQQSS"], gap=4)
    weeks, day = [], -4
    for _ in range(5):
        cells = []
        for _ in range(7):
            day += 1
            if day < 1 or day > 31:
                cells.append(Box(w=40, h=40)); continue
            g = games.get(day)
            today = day == 2
            cells.append(Box(Text(str(day), 12, 700 if today else 500, ACC if today else TEXT, w=36, align="c"), Shape("circle", 6, 6, g) if g else (Box(w=14, h=3, fill=AMBER, r=1) if day in (27, 28) else None),
                             d="v", w=40, h=40, gap=3, align="center", justify="center", fill=dim(ACC, .1) if today else SURF2, stroke=ACC if today else None, r=6))
        weeks.append(row(*cells, gap=4))
    grid = card(row(Text("Janeiro 2027", 15, 800), hsp(), btn("‹", "ghost", size=12, h=26), btn("›", "ghost", size=12, h=26), gap=6, w="fill"), head, *weeks,
                row(Shape("circle", 6, 6, ACC), M("casa", 11), Shape("circle", 6, 6, BLUE), M("fora", 11), Box(w=14, h=3, fill=AMBER, r=1), M("Data FIFA", 11), gap=6), gap=6, w=330, pad=14)
    agenda = card(*[row(col(B(d, 13), M(wd, 11), gap=0, w=44), chip(h, ACC if h == "C" else BLUE), col(T(o, 13, 600), M(c, 11), gap=0, w="fill"), M(t, 12), gap=10, w="fill", h=44, sides="b", stroke=SOFT)
                    for d, wd, h, o, c, t in CAL], title="Agenda", action=M("hoje: treino tático", 12), gap=0, h="fill", pad=(14, 16, 6, 16))
    return screen_c("Calendário", row(grid, agenda, gap=14, w="fill", h="fill", align="start"), title="Calendário")


@scr("92-c-classificacao")
def c_classificacao():
    rows = [[row(Shape("rect", 3, 18, ACC if i < 4 else "#00000000", r=2), T(str(i + 1), 13, 700, ACC if i < 4 else MUTED), gap=6), row(crest(c, "#fff", 20), T(n, 13, 700 if n == "Grêmio Bagadal" else 500), gap=8),
             str(j), str(v), str(e), str(d), sg, B(str(p))] for i, (n, c, j, v, e, d, sg, p) in enumerate(TAB)]
    tbl = card(row(B("Campeonato Estadual RR", 14), chip("rodada 2 de 7", MUTED), hsp(), btn("Fases e chaves", "ghost", size=11, h=26), gap=8, w="fill"),
               table([("#", 34, "l"), ("Clube", None, "l"), ("J", 24, "c"), ("V", 24, "c"), ("E", 24, "c"), ("D", 24, "c"), ("SG", 30, "c"), ("P", 26, "c")], rows, highlight=2, row_h=34, sort=7),
               row(chip("Semifinal", ACC), M("os 4 primeiros", 11), gap=8), h="fill", gap=8, pad=(12, 14))
    return screen_c("Competições", tabs(["Estadual RR", "Série D", "Copa do Brasil"], 0), tbl, title="Competições", gap=10)


@scr("93-c-financas")
def c_financas():
    kpis = row(stat("Saldo", "R$ 727 mil", "▲ R$ 38 mil no mês", ACC), stat("Folha mensal", "R$ 382 mil", "96% do teto", AMBER), stat("Verba", "R$ 0", "libera em 05/01", MUTED), gap=10, w="fill")
    inc = [.62, .55, .7, .66, .74, .6, .58, .8, .72, .69, .77, .7]; exp = [.58, .6, .61, .64, .6, .62, .66, .63, .65, .64, .66, .62]
    bars = [col(Abs(26, 120, [(2, 120 - 120 * a, Shape("rect", 10, 120 * a, BLUE, r=2)), (13, 120 - 120 * b, Shape("rect", 10, 120 * b, OUT_, r=2))]), M(m[0], 11), gap=4, align="center")
            for m, a, b in zip(["Jan", "Fev", "Mar", "Abr", "Mai", "Jun", "Jul", "Ago", "Set", "Out", "Nov", "Dez"], inc, exp)]
    chart = card(row(*bars, gap=0, w="fill", justify="between"), row(Shape("rect", 10, 10, BLUE, r=2), M("Receitas", 11), Shape("rect", 10, 10, OUT_, r=2), M("Despesas", 11), hsp(), M("toque numa barra para ver os valores", 11), gap=6, w="fill"),
                 title="Últimos 12 meses", gap=10, w="fill", pad=14)
    month = card(*[kv(k, v, c) for k, v, c in [("Cota de TV", "+ R$ 230 mil", ACC), ("Bilheteria", "+ R$ 48 mil", ACC), ("Folha", "− R$ 382 mil", RED_T), ("Estádio", "− R$ 40 mil", RED_T)]],
                 Box(w="fill", h=1, fill=BORDER), kv("Resultado", "− R$ 144 mil", RED_T), title="Janeiro", gap=8, w=300, pad=14)
    return screen_c("Finanças", kpis, row(chart, month, gap=14, w="fill", align="start"), title="Finanças", right=btn("Empréstimo…", "ghost", size=12, h=30), scroll=True)


@scr("94-m-contratacoes")
def m_contratacoes():
    def pc(p, n, c, a, f, st, v):
        return Box(row(pos_chip(p), col(T(n, 14, 600), M(f"{c} · {a} anos", 12), gap=1, w="fill"), force(f, f > st), gap=8, w="fill"),
                   row(M(f"Pedido: {v}", 12), hsp(), btn("Propor", "sec", size=12, h=44), gap=8, w="fill"), d="v", gap=6, w="fill", pad=(10, 12), fill=SURF, stroke=BORDER, r=8)
    search = row(Box(Text("Buscar nome ou clube", 13, 400, MUTED), d="h", w="fill", h=44, pad=(0, 12), align="center", stroke=BORDER, r=8, fill=BG),
                 Box(Text("Filtros", 13, 600, TEXT), d="h", h=44, pad=(0, 12), align="center", stroke=BORDER, r=8), gap=8, w="fill")
    return screen_m("Mais", "Contratações", search, window_note(True), *[pc(*x) for x in MKT[:3]])


@scr("95-m-calendario")
def m_calendario():
    week = row(*[Box(M(d, 11, align="c", w=38), Text(str(n), 14, 800 if n == 2 else 500, ACC if n == 2 else TEXT, w=38, align="c"), Shape("circle", 5, 5, "#00000000"),
                     d="v", w=42, gap=2, pad=(6, 2), align="center", fill=dim(ACC, .12) if n == 2 else None, stroke=ACC if n == 2 else None, r=8)
                 for d, n in zip("QSSDSTQ", [1, 2, 3, 4, 5, 6, 7])], gap=4, w="fill", justify="between")

    def item(d, wd, h, o, c, t):
        return Box(row(col(B(d, 14), M(wd, 11), gap=0, w=46), Shape("rect", 3, 34, ACC if h == "C" else BLUE, r=2), col(T(o, 14, 600), M(f"{c} · {t} · {'casa' if h == 'C' else 'fora'}", 12), gap=1, w="fill"), gap=10, w="fill"),
                   d="v", w="fill", pad=(10, 12), fill=SURF, r=8)
    today = Box(row(label("Hoje · sex 02/01", ACC), hsp(), M("treino tático", 12), w="fill"), d="v", w="fill", pad=(8, 12), fill=dim(ACC, .1), stroke=dim(ACC, .35), r=8)
    return screen_m("Mais", "Calendário", row(Text("Janeiro 2027", 15, 800), hsp(), M("‹  semana  ›", 12), w="fill"), week, today, *[item(*x) for x in CAL[:4]])


@scr("96-m-classificacao")
def m_classificacao():
    comps = row(*[Box(Text(t, 12, 700 if i == 0 else 500, BG if i == 0 else MUTED), d="h", h=36, pad=(0, 12), align="center", fill=ACC if i == 0 else SURF, stroke=None if i == 0 else BORDER, r=18)
                  for i, t in enumerate(["Estadual RR", "Série D", "Copa do Brasil"])], gap=6)
    rows = [[T(str(i + 1), 13, 700, ACC if i < 4 else MUTED), row(crest(c, "#fff", 18), T(n, 13, 700 if n == "Grêmio Bagadal" else 500), gap=8), str(j), sg, B(str(p))] for i, (n, c, j, v, e, d, sg, p) in enumerate(TAB)]
    tbl = table([("#", 20, "l"), ("Clube", None, "l"), ("J", 18, "c"), ("SG", 26, "c"), ("P", 20, "c")], rows, highlight=2, row_h=36, sort=4)
    return screen_m("Mais", "Classificação", comps, tbl, row(chip("Semifinal", ACC), M("os 4 primeiros", 12), gap=8))


@scr("97-m-financas")
def m_financas():
    saldo = card(label("Saldo"), Text("R$ 727 mil", 28, 800, ACC), M("▲ R$ 38 mil no mês · verba para reforços R$ 0", 12), gap=4, pad=14)
    nums = row(stat("Folha", "R$ 382 mil", "96% do teto", AMBER), stat("Receita 12 m", "R$ 2,9 mi"), gap=8, w="fill")
    month = card(*[kv(k, v, c) for k, v, c in [("Cota de TV", "+ R$ 230 mil", ACC), ("Bilheteria", "+ R$ 48 mil", ACC), ("Folha", "− R$ 382 mil", RED_T), ("Estádio", "− R$ 40 mil", RED_T)]],
                 Box(w="fill", h=1, fill=BORDER), kv("Resultado", "− R$ 144 mil", RED_T), title="Janeiro", gap=8, pad=14)
    return screen_m("Mais", "Finanças", saldo, nums, month)


# ============================================================ 86-88 Tema claro (proposta para decisão)
@scr("86-tema-claro-tokens")
def tema_claro_tokens():
    names = [("BG", BG, "fundo da janela"), ("SURF", SURF, "cartões e barras"), ("SURF2", SURF2, "cartão dentro de cartão"), ("SURF3", SURF3, "botão secundário, trilhos"),
             ("BORDER", BORDER, "bordas"), ("TEXT", TEXT, "texto"), ("MUTED", MUTED, "texto secundário"), ("ACC", ACC, "ação principal, sucesso"),
             ("AMBER", AMBER, "atenção"), ("RED_T", RED_T, "erro em texto"), ("BLUE", BLUE, "informação, fora de casa"), ("PURPLE", PURPLE, "finanças no Feed")]

    def sw(c):
        return Box(w=44, h=24, fill=c, r=5, stroke=MUTED)  # contorno: o swatch escuro some no cartão escuro e vice-versa
    rows = [row(T(n, 13, 700, w=80), M(u, 12, w="fill"), sw(c), M(c, 12, w=70), sw(LIGHT[c]), M(LIGHT[c], 12, w=70), gap=12, w="fill", h=36, sides="b", stroke=SOFT) for n, c, u in names]
    tokens = card(row(T("Token", 11, 700, MUTED, w=80), M("Uso", 11, w="fill"), Text("ESCURO (ATUAL)", 11, 700, MUTED, w=126), Text("CLARO (PROPOSTA)", 11, 700, MUTED, w=126), gap=12, w="fill"), *rows,
                  title="Tokens", gap=0, w="fill")
    pairs = [("Texto no fundo", TEXT, BG), ("Texto no cartão", TEXT, SURF), ("Secundário no cartão", MUTED, SURF), ("Verde em texto", ACC, SURF), ("Texto no botão verde", BG, ACC),
             ("Âmbar em texto", AMBER, SURF), ("Erro em texto", RED_T, SURF2)]

    def ratio(a, b):
        r_ = contrast(a, b)
        return row(Text(f"{r_:.1f}:1".replace(".", ","), 13, 700, ACC if r_ >= 4.5 else AMBER, w=56), chip("passa" if r_ >= 4.5 else "só texto grande", ACC if r_ >= 4.5 else AMBER), gap=6, w=170)
    crows = [row(M(n, 12, w="fill"), ratio(a, b), ratio(LIGHT.get(a, a), LIGHT.get(b, b)), gap=12, w="fill", h=36, sides="b", stroke=SOFT) for n, a, b in pairs]
    contr = card(row(M("Par", 11, w="fill"), Text("ESCURO", 11, 700, MUTED, w=170), Text("CLARO", 11, 700, MUTED, w=170), gap=12, w="fill"), *crows,
                 M("Piso: 4,5:1 para texto (NFR-5). Calculado pelo gerador (contrast()).", 11), title="Contraste", gap=0, w=520)
    rules = card(M("· Mesmos componentes e espaçamentos; só os tokens mudam.\n· Gramado, camisas e escudos ficam iguais nos dois temas.\n· Sombras mais leves (10% em vez de 35%).\n"
                   "· Verde, âmbar e vermelho escurecem para passar 4,5:1 sobre branco.\n· Configurações › Tema: Escuro, Claro, Sistema.", 12), title="Regras", gap=8, w=520)
    return screen(None, row(tokens, col(contr, rules, gap=18), gap=18, w="fill", align="start"), title="Tema claro · proposta",
                  sub="Para decidir: amostras nas telas 87 (Início) e 88 (Tática). O tema escuro continua o padrão.")


@scr("87-tema-claro-inicio")
def tema_claro_inicio():
    return Recolor(inicio())


@scr("88-tema-claro-tatica")
def tema_claro_tatica():
    return Recolor(tatica())


# as outras telas-chave no claro (frente D3): mesma troca de tokens, nada redesenhado
@scr("89-tema-claro-caixa")
def tema_claro_caixa():
    return Recolor(caixa())


@scr("89b-tema-claro-elenco")
def tema_claro_elenco():
    return Recolor(elenco())


@scr("89c-tema-claro-pre-jogo")
def tema_claro_pre_jogo():
    return Recolor(pre_jogo())


@scr("89d-tema-claro-ao-vivo")
def tema_claro_ao_vivo():
    return Recolor(ao_vivo())


@scr("89e-tema-claro-avanco")
def tema_claro_avanco():
    return Recolor(avanco())


# ============================================================ 70b-73b Outras confirmações (frente D3)
# Ações destrutivas ou caras do motor que ainda não tinham desenho (PedidoMercado, PedidoClube, UserCommand):
# vender já (80% do valor), aposentar um veterano, rescindir patrocínio (multa), iniciar obra (sai do caixa no dia),
# inscrever no curso de licença (patrimônio), aceitar emprego com contrato vigente e sair ao título sem salvar.
# Mesmo molde das 70 a 73. Cada uma vira um CONF, para o compacto e o celular saírem do mesmo texto.
def note_box(title, text, color=RED):
    return Box(col(T(title, 13, 700), M(text, 12), gap=6), d="v", w="fill", pad=12, fill=dim(color, .08), stroke=dim(color, .35), r=8)


def warn_line(text):
    return Box(row(Shape("circle", 8, 8, AMBER), M(text, 12), gap=8), d="v", w="fill", pad=10, fill=dim(AMBER, .1), stroke=dim(AMBER, .35), r=8)


# chave: (base, rótulo, título, sub, termos [(k, v, sub, cor)], nota (título, texto) ou None, aviso âmbar ou None, cor, ações [(texto, tipo, tecla)])
CONF = {
    "70b-confirmar-vender-agora": (lambda: elenco(), "Mercado", "Vender Zimres Gadarim (ZAG) agora?", "Ao clube da IA que mais paga · 80% do valor de mercado",
        [("Entra no saldo", "R$ 344 mil", "hoje, de uma vez", ACC), ("Abaixo do valor", "R$ 86 mil", "valor de mercado R$ 430 mil", RED_T), ("Folha", "− R$ 17,2 mil", "por mês", TEXT)],
        ("O que acontece", "· Ele sai do elenco hoje; quem fica na posição é Henrique Lomba (58).\n· Pôr à venda espera propostas pelo valor cheio.\n· Não dá para desfazer."), None, RED,
        [("Cancelar", "ghost", "Esc"), None, ("Pôr à venda", "sec", None), ("Vender por R$ 344 mil", "danger", None)]),
    "70c-confirmar-aposentar": (lambda: elenco(), "Elenco", "Encerrar a carreira de Jorvan Saldi (ZAG)?", "35 anos · força 54 · contrato até 2028 · pode se aposentar a partir dos 33",
        [("Folha", "− R$ 9 mil", "por mês, a partir de hoje", ACC), ("Sucessor", "Toni Vadral", "ZAG, 17 anos · +20 de moral", TEXT), ("Depois", "vira técnico", "técnico da IA no mundo", TEXT)],
        ("Não dá para desfazer", "· Ele sai do elenco e não volta a jogar.\n· O sucessor precisa ter até 21 anos; troque na lista do Elenco."), None, RED,
        [("Cancelar", "ghost", "Esc"), None, ("Trocar sucessor", "sec", None), ("Aposentar Jorvan", "danger", None)]),
    "71b-confirmar-aceitar-emprego": (lambda: caixa().items[0][2], "Proposta de emprego", "Trocar o Grêmio Bagadal pelo Clube Cassu?", "Série B · meta: meio de tabela · contrato de 2 anos",
        [("Salário", "R$ 45 mil/mês", "hoje R$ 22,6 mil · +99%", ACC), ("Multa ao Bagadal", "R$ 67,6 mil", "o Clube Cassu paga", TEXT), ("Reputação", "1,7 → 1,9", "subir de divisão", ACC)],
        ("O que acontece", "· Você sai do Bagadal hoje e assume o Cassu amanhã.\n· O Bagadal fica com o auxiliar até contratar outro técnico.\n· Não dá para voltar atrás."), None, AMBER,
        [("Cancelar", "ghost", "Esc"), None, ("Contrapropor", "sec", None), ("Aceitar o Clube Cassu", "warn", "Enter")]),
    "71c-confirmar-curso": (lambda: carreira(), "Licença de técnico", "Inscrever no curso da Licença B?", "Do nível C para o B · 3 meses · taxa anual passa a R$ 1,5 mil",
        [("Custo", "R$ 15 mil", "sai do seu patrimônio hoje", OUT_), ("Ao concluir", "+1 em tudo", "cada atributo do técnico", ACC), ("Ausências", "1 jogo por mês", "o auxiliar comanda", AMBER)],
        None, "Seu patrimônio: R$ 41,3 mil → R$ 26,3 mil. Licença B abre propostas da Série C.", AMBER,
        [("Cancelar", "ghost", "Esc"), None, ("Inscrever · R$ 15 mil", "warn", "Enter")]),
    "71d-confirmar-sair-sem-salvar": (lambda: inicio(False), "Sair ao título", "Sair sem salvar?", "O último save é de quinta, 01/01 · 1 dia de jogo atrás",
        [("Perde", "1 dia de jogo", "o que aconteceu em 02/01", RED_T), ("Autosave", "toda semana", "muda em Configurações", TEXT)],
        None, None, AMBER,
        [("Cancelar", "ghost", "Esc"), None, ("Sair sem salvar", "danger", None), ("Salvar e sair", "pri", "Enter")]),
    "72b-confirmar-obra": (lambda: meu_clube(), "Obras", "Iniciar Melhorar CT (nível 1)?", "90 dias de obra · termina em 02/04/2027",
        [("Custo", "R$ 600 mil", "sai do caixa hoje", OUT_), ("Saldo depois", "R$ 127 mil", "hoje R$ 727 mil", AMBER), ("Ao terminar", "CT 1/3", "treinos rendem mais", ACC)],
        None, "Saldo baixo deixa a diretoria em alerta. A obra não pode ser cancelada depois de começar.", AMBER,
        [("Cancelar", "ghost", "Esc"), None, ("Iniciar · R$ 600 mil", "warn", "Enter")]),
    "73b-confirmar-rescindir-patrocinio": (lambda: financas(), "Patrocínio master", "Rescindir com a Pequi Telecom?", "R$ 40 mil/mês até 01/2029 · 22 meses restantes",
        [("Multa", "R$ 120 mil", "3 meses de contrato, hoje", RED_T), ("Deixa de receber", "R$ 880 mil", "no resto do contrato", RED_T), ("Cota vaga", "novas ofertas", "no dia 1 do mês", TEXT)],
        ("Depois de rescindir", "· A Pequi Telecom não volta nesta temporada.\n· A diretoria vê a multa no balanço do mês.\n· Não dá para desfazer."), None, RED,
        [("Cancelar", "ghost", "Esc"), None, ("Rescindir · pagar R$ 120 mil", "danger", None)]),
}


def conf_actions(acts, size=13, h=34):
    return [hsp() if a is None else btn(a[0], a[1], a[2], size=size, h=h) for a in acts]


def conf_desktop(key):
    base, lbl, title, sub, kvs, note, warn, color, acts = CONF[key]
    body = [terms(*kvs)]
    if note:
        body.append(note_box(*note, color=color))
    if warn:
        body.append(warn_line(warn))
    return over(base(), confirm_modal(lbl, title, sub, *body, color=color, actions=conf_actions(acts), w=640))


for _k in CONF:
    scr(_k)(lambda _k=_k: conf_desktop(_k))


# ============================================================ 04b Caixa: várias ofertas por cota (modelo da frente S)
@scr("04b-caixa-ofertas-patrocinio")
def caixa_ofertas():
    # InboxView::patrocinios: de 2 a 4 ofertas por cota vaga, a melhor primeiro (melhor_da_cota); a resposta vale para a
    # oferta escolhida, não só para a melhor. Pede a marca no PedidoClube::ResponderPatrocinio (pendente no motor).
    # Mesma duração, meta, bônus (6 meses) e multa nas ofertas de uma cota; só a marca e o valor mudam (RegrasPatrocinio).
    cotas = [("Master", "3 ofertas · melhor R$ 40 mil/mês", True), ("Material esportivo", "2 ofertas · melhor R$ 20 mil/mês", False),
             ("Secundária", "4 ofertas · melhor R$ 7,5 mil/mês", False), ("Naming rights", "2 ofertas · melhor R$ 12,5 mil/mês", False)]
    lst = [Box(row(chip("PATROCÍNIO", AMBER, size=10), hsp(), M("até 16/01", 11), w="fill"), T(n, 14, 600), M(sb), d="v", gap=5, w="fill", pad=14,
               fill=SURF2 if on else None, stroke=dim(ACC, .5) if on else None, r=8, sides=None if on else "b") for n, sb, on in cotas]
    lst.append(Box(row(chip("CONTRATO", BLUE, size=10), hsp(), M("até 31/01", 11), w="fill"), T("Madores (GOL) quer renovar", 14, 600), M("Pede R$ 14,7 mil/mês"), d="v", gap=5, w="fill", pad=14, sides="b"))
    left = card(row(seg([f"Pendentes {INBOX_PENDING}", "Urgentes 0", "Todas 6"]), w="fill"), *lst, vsp(), M("Uma linha por cota; as ofertas ficam no detalhe.", 11), w=430, h="fill", gap=6, pad=14)
    offer = patro_offer
    detail = card(row(chip("PATROCÍNIO MASTER", AMBER), M("3 ofertas para a mesma cota · escolha uma", 12), hsp(), M("Responder até 16/01/2027 · faltam 14 dias"), gap=10, w="fill"),
                  *[offer(*o) for o in PATRO_OFFERS], patro_note(), h="fill", gap=14, pad=24)
    return screen("Caixa de entrada", row(left, detail, gap=18, w="fill", h="fill"), title="Caixa de entrada",
                  sub="Itens urgentes travam o Avançar. Sem resposta no prazo, vale a política padrão.")


PATRO_OFFERS = [("PT", "#7c3aed", "Pequi Telecom", "R$ 40 mil/mês", "R$ 960 mil no total", "24 meses", "R$ 240 mil", True, False),
                ("BV", "#0891b2", "Banco Vixe", "R$ 28 mil/mês", "R$ 672 mil no total", "24 meses", "R$ 168 mil", False, True),
                ("MG", "#ea580c", "Mercado Gorlan", "R$ 20 mil/mês", "R$ 480 mil no total", "24 meses", "R$ 120 mil", False, False)]


def patro_note():
    return Box(row(Shape("circle", 8, 8, BLUE), M("Aceitar uma oferta fecha a cota: as outras saem da Caixa.\nRecusar tira só aquela marca, que não volta nesta temporada.\nSem resposta até 16/01, a diretoria assina a melhor da cota.", 12), gap=8),
               d="v", w="fill", pad=10, fill=dim(BLUE, .08), stroke=dim(BLUE, .3), r=8)


def patro_offer(ini, c, marca, val, total, dur, bonus, best=False, sel=False):
    """Uma oferta de patrocínio no detalhe da cota (04b): marca, valor, total, bônus e as três respostas."""
    return Box(row(Box(Text(ini, 14, 800, "#fff", w=28, align="c"), d="h", pad=(10, 6), fill=c, r=8), col(row(B(marca, 15), chip("melhor da cota", ACC) if best else None, gap=8), M(f"{dur} · bônus {bonus}", 12), gap=2, w="fill"),
                   col(B(val, 16, ACC if best else TEXT), M(total, 11), gap=0, align="end"), gap=12, w="fill"),
               row(Text("Recusar", 12, 600, RED_T), hsp(), btn("Contrapropor", "ghost", size=12, h=30), btn("Aceitar", "pri" if sel else "sec", "Enter" if sel else None, size=12, h=30), gap=8, w="fill"),
               d="v", gap=10, w="fill", pad=14, fill=SURF2, stroke=dim(ACC, .5) if sel else BORDER, sw=1.5 if sel else 1, r=10)


# ============================================================ 1xx compacto e 2xx celular das demais telas (frente D3)
# Número = 100 (compacto, 1000×620) ou 200 (celular, 360×640) + o número da tela de 1440. Mesmo conteúdo, cortado ao
# que ajuda a decidir em cada tamanho (P: mostrar melhor, não mais). Sem desenho próprio, de propósito:
# 107 (a ficha no compacto é a gaveta da 52), 132/232 e 283 (editor e troca de atalhos só com teclado, a partir de 1000 px),
# 243 (atalhos: o celular não tem teclado) e as pranchas 40 e 86.
def crumb_c(*parts):
    return row(*sum([[Text(c, 12, 600, MUTED if i < len(parts) - 1 else TEXT), Text("›", 12, 600, MUTED) if i < len(parts) - 1 else None] for i, c in enumerate(parts)], []), gap=6)


def back_m(to):
    return row(Text("‹", 18, 400, ACC), Text(to, 13, 600, ACC), gap=6, h=32)


def over_c(base, node, dimc="#000000a6"):
    nw, nh = size_of(node)
    return Abs(CW, CH, [(0, 0, base), (0, 0, Shape("rect", CW, CH, dimc)), ((CW - nw) / 2, (CH - nh) / 2, node)])


def modal_c(*kids, w=560, color=None, gap=12):
    return Box(*kids, d="v", w=w, pad=20, gap=gap, fill=SURF, stroke=dim(color, .5) if color else BORDER, sw=1.5 if color else 1, r=12, shadow=True)


def sheet_m(base, *kids, over_nav=False, dimc="#000000a6", gap=10):
    """Folha que sobe de baixo (padrão das 63 e 66): alça, conteúdo e ações de 44+ px."""
    sh = Box(Box(w=40, h=4, fill=MUTED, r=2), *kids, d="v", w=MW, pad=(10, 14, 16, 14), gap=gap, fill=SURF2, r=16, stroke=BORDER, shadow=True, align="center")
    _, nh = size_of(sh)
    items = [(0, 0, base), (0, 0, Shape("rect", MW, MH, dimc)), (0, MH - nh - (60 if over_nav else 0) + (8 if over_nav else 0), sh)]
    if over_nav:
        items.append((0, MH - 60, bottom_nav("Mais")))
    return Abs(MW, MH, items)


def mbtn(s_, kind="sec", w="fill"):
    return btn(s_, kind, size=13, h=44, w=w)


def mcard(*kids, gap=6, pad=(10, 12), fill=SURF, accent=None):
    return Box(*kids, d="v", gap=gap, w="fill", pad=pad, fill=fill, stroke=accent or BORDER, r=8)


def blank_m(*content, top=None):
    """Tela de celular sem a barra do jogo (título, novo jogo, saves antes de abrir)."""
    return Box(top, *content, d="v", w=MW, h=MH, pad=(16, 14), gap=12)


# ---- 100/200 Título
@scr("100-c-titulo")
def c_titulo():
    left = col(chip("Motor em Rust · 100% offline", AMBER), row(Text("UaiFoot", 40, 800), Text("1.0", 40, 800, ACC), gap=10, align="end"),
               M("Futebol brasileiro em que o mundo vive sozinho.", 13), sp(h=6),
               Box(row(crest(HOME, "#fff", 34, "GB"), col(B("Continuar carreira", 14, BG), Text("Grêmio Bagadal · 02/01/2027", 11, 500, BG), gap=1), hsp(), Box(Text("Enter", 11, 700, BG), d="h", pad=(1, 5), stroke=dim(BG, .4), r=4), gap=10, w="fill"),
                   d="v", w=360, pad=(12, 14), fill=ACC, r=10),
               btn("Novo jogo", "sec", "N", w=360, h=40), btn("Carregar jogo", "sec", "L", w=360, h=40),
               row(btn("Editor de packs", "ghost", "E", w="fill", h=36, size=12), btn("Configurações", "ghost", "G", w="fill", h=36, size=12), w=360), gap=10, w=380)
    saves_ = card(*[row(crest(c, "#fff", 28, t), col(B(n, 13), M(d, 11), gap=1), hsp(), M(when, 11), gap=10, w="fill", pad=(8, 10), fill=SURF2 if i == 0 else None, r=8)
                    for i, (c, t, n, d, when) in enumerate([(HOME, "GB", "Grêmio Bagadal", "Série D · 02/01/2027", "há 5 min"), ("#b91c1c", "FM", "Ferroviária MG", "Série B · 14/08/2029", "ontem"),
                                                          ("#7c3aed", "AN", "Atlético Nara", "Série A · 03/03/2031", "12/12")])], title="Saves recentes", action=Text("Ver todos ›", 12, 600, ACC), w=380, gap=4, pad=14)
    return Box(row(left, saves_, gap=48, align="center", h="fill", justify="center", w="fill"), row(M("Espaço avança · letras abrem as telas · ? atalhos", 11), justify="center", w="fill", pad=(0, 0, 14, 0)), d="v", w=CW, h=CH)


@scr("200-m-titulo")
def m_titulo():
    cont = Box(row(crest(HOME, "#fff", 34, "GB"), col(B("Continuar carreira", 15, BG), Text("Grêmio Bagadal · 02/01/2027", 11, 500, BG), gap=1), gap=10, w="fill"), d="v", w="fill", pad=(12, 14), fill=ACC, r=10)
    recent = [mcard(row(crest(c, "#fff", 26, t), col(B(n, 13), M(d, 11), gap=0, w="fill"), M(when, 11), gap=10, w="fill")) for c, t, n, d, when in
              [("#b91c1c", "FM", "Ferroviária MG", "Série B · 14/08/2029", "ontem"), ("#7c3aed", "AN", "Atlético Nara", "Série A · 03/03/2031", "12/12")]]
    return blank_m(sp(h=30), row(Text("UaiFoot", 34, 800), Text("1.0", 34, 800, ACC), gap=8, align="end"), M("Futebol brasileiro em que o mundo vive sozinho.", 13), sp(h=10),
                   cont, mbtn("Novo jogo"), mbtn("Carregar jogo"), mbtn("Configurações", "ghost"), sp(h=6), label("Saves recentes"), *recent)


# ---- 102/202 Propostas de emprego (sem clube)
OFFERS = [("#7c3aed", "SR", "Sociedade Ruvinto", "Série D · Estadual RR", "Escapar do rebaixamento", "R$ 18 mil/mês", "1 ano", .35, "−10% da média"),
          (HOME, "GB", "Grêmio Bagadal", "Série D · Estadual RR", "Meio de tabela no estadual", "R$ 22 mil/mês", "2 anos", .55, "+10% da média"),
          ("#0891b2", "EL", "Esporte Clube Lidal", "Sem divisão · Estadual RR", "Brigar pelo acesso", "R$ 12 mil/mês", "1 ano", .2, "−40% da média")]


def avg_chip(avg):
    # E25: salário contra a média da divisão, com selo de cor e texto (nunca só a cor)
    return chip(avg, ACC if avg.startswith("+") else AMBER)


@scr("102-c-propostas")
def c_propostas():
    def oc(c, t, n, d, meta, sal, dur, f, avg, best=False):
        return card(row(crest(c, "#fff", 36, t), col(B(n, 14), M(d, 11), gap=1), gap=10), chip("★ melhor para a sua reputação", ACC) if best else Box(h=21),
                    col(label("Meta da diretoria"), T(meta, 13, 600), gap=3), row(col(label("Salário"), B(sal, 14), avg_chip(avg), gap=4), col(label("Contrato"), B(dur, 14), gap=4), gap=22, align="start"),
                    col(row(label("Força do elenco"), hsp(), M(f"{int(f*100)}", 11), w="fill"), bar(f, ACC if f > .4 else AMBER, 250, 6), gap=5),
                    vsp(), row(btn("Ver clube", "ghost", size=12, h=30), hsp(), btn("Aceitar", "pri", size=12, h=30), w="fill"), h="fill", gap=12, pad=16)
    tip_ = card(row(M("Sem clube: novas propostas chegam pela Caixa conforme a reputação (1,7 de 10).", 12), hsp(), btn("Avançar 7 dias", "sec", size=12, h=30), w="fill"), pad=12)
    return screen_c(None, row(*[oc(*o, best=i == 1) for i, o in enumerate(OFFERS)], gap=12, w="fill", h="fill"), tip_, title="Propostas de emprego · até 09/01")


@scr("202-m-propostas")
def m_propostas():
    def oc(c, t, n, d, meta, sal, dur, f, avg, best=False):
        return mcard(row(crest(c, "#fff", 30, t), col(B(n, 14), M(d, 11), gap=0, w="fill"), chip("★ melhor", ACC) if best else None, gap=10, w="fill"),
                     M(f"Meta: {meta}", 12), row(B(sal, 14), avg_chip(avg), hsp(), M(dur, 12), gap=8, w="fill"), row(mbtn("Ver clube", "ghost"), mbtn("Aceitar", "pri"), gap=8, w="fill"), gap=8, accent=dim(ACC, .5) if best else None)
    return screen_m("Início", "Propostas · 3", *[oc(*o, best=i == 1) for i, o in enumerate(OFFERS)], cta=("Avançar 7 dias", "chegam mais pela Caixa"))


# ---- 109/209 Partidas
UPC = [("11/01", "Estadual", "C", "União Zanto", "16h"), ("14/01", "Estadual", "F", "Grêmio Maxi", "19h"), ("17/01", "Estadual", "C", "Esporte Clube Nessu", "16h"),
       ("20/01", "Estadual", "F", "Grêmio Vafilia", "21h"), ("23/01", "Estadual", "C", "União Malures", "16h"), ("10/04", "Série D", "F", "Grêmio Sabrimssu", "16h")]


def res_chip_(r):
    return Box(Text(r, 11, 800, BG, w=12, align="c"), d="h", pad=(3, 5), fill={"V": ACC, "E": MUTED, "D": RED}[r], r=5)


@scr("109-c-partidas")
def c_partidas():
    rows = [[M(d, 12), chip(c, BLUE if c == "Série D" else ACC), chip(h, ACC if h == "C" else BLUE), T(o, 13, 600), M(t, 12)] for d, c, h, o, t in UPC]
    left = card(tabs(["Resultados 0", "Próximos 14", "Todos 14"], 1), table([("Data", 44, "l"), ("Comp.", 70, "l"), ("", 24, "c"), ("Adversário", None, "l"), ("Hora", 40, "c")], rows, highlight=0, row_h=38, scroll=(6, 14)), h="fill", gap=8, pad=14)
    form = card(row(*[res_chip_(r) for r in "VED"], gap=6), M("Últimos 3 de 2026 · 4 de 9 pontos", 12), row(stat("Marcados", "3"), stat("Sofridos", "3"), gap=8, w="fill"), title="Forma", gap=10, w=280, pad=14)
    return screen_c("Partidas", row(left, form, gap=14, w="fill", h="fill", align="start"), title="Partidas")


@scr("209-m-partidas")
def m_partidas():
    items = [mcard(row(col(B(d, 14), M(c, 11), gap=0, w=60), Shape("rect", 3, 30, ACC if h == "C" else BLUE, r=2), col(T(o, 14, 600), M(f"{t} · {'casa' if h == 'C' else 'fora'}", 12), gap=1, w="fill"), Text("›", 18, 400, MUTED), gap=10, w="fill"))
             for d, c, h, o, t in UPC[:5]]
    return screen_m("Mais", "Partidas", seg(["Próximos 14", "Resultados 0"], 0, 12), row(label("Forma"), *[res_chip_(r) for r in "VED"], M("4 de 9", 12), gap=8), *items)


# ---- 110/210 Treinos & Base
KINDS = {"Físico": RED, "Tático": ACC, "Técnico": BLUE, "Bolas paradas": PURPLE, "Recuperação": AMBER}
PLAN = list(zip(["Seg 05", "Ter 06", "Qua 07", "Qui 08", "Sex 09", "Sáb 10", "Dom 11"], ["Recuperação", "Físico", "Tático", "Técnico", "Bolas paradas", "Tático", "Jogo"]))


def plan_chip(p, w="fill"):
    if p == "Jogo":
        return Box(Text("JOGO", 11, 800, BG), d="h", w=w, pad=(5, 0), fill=ACC, r=6, justify="center")
    c = KINDS[p]
    return Box(Text(p, 11, 700, RED_T if c == RED else c), d="h", w=w, pad=(5, 0), fill=dim(c, .15), r=6, justify="center")


@scr("110-c-treinos")
def c_treinos():
    week = card(row(seg(["Leve", "Normal", "Forte"], 1, 11), btn("Delegar ao auxiliar", "ghost", size=12, h=30), hsp(), M("clique num dia para trocar", 11), gap=8, w="fill"),
                row(*[Box(M(d, 11), plan_chip(p), d="v", w="fill", gap=8, pad=8, fill=SURF2 if p != "Jogo" else dim(ACC, .1), stroke=ACC if p == "Jogo" else None, r=8) for d, p in PLAN], gap=6, w="fill"),
                title="Semana · 05 a 11/01", gap=10, pad=14)
    eff = row(stat("Condição no jogo", "98%", "prevista para 11/01"), stat("Moral", "+3", "", ACC), stat("Risco de lesão", "Baixo", "", ACC), gap=10, w="fill")
    base = card(table([("Pos", 36, "l"), ("Base sub-21", None, "l"), ("Id.", 28, "c"), ("For.", 40, "c"), ("Potencial", 80, "l"), ("", 90, "r")],
                      [[pos_chip(p), T(n, 13, 600), str(a), force(f), bar(pt, ACC, 70, 6), btn("Promover", "sec", size=11, h=26)] for p, n, a, f, pt in
                       [("MEI", "Ruan Pexil", 19, 55, .9), ("ATA", "Kelvin Duro", 18, 52, .6)]], row_h=36), gap=6, pad=(10, 14), h="fill")
    return screen_c("Mais", week, eff, base, title="Treinos & Base", gap=10)


@scr("210-m-treinos")
def m_treinos():
    days = [mcard(row(M(d, 12, w=54), plan_chip(p, w="fill"), Text("trocar ▾", 12, 600, ACC) if p != "Jogo" else M("dia fixo", 11), gap=10, w="fill"), pad=(8, 12)) for d, p in PLAN]
    return screen_m("Mais", "Treinos · semana", row(seg(["Leve", "Normal", "Forte"], 1, 12), hsp(), M("cond. 98%", 12), w="fill"), *days)


# ---- 112/212 Meu clube
@scr("112-c-meu-clube")
def c_meu_clube():
    kpis = row(stat("Público projetado", "6.513", "24% do estádio"), stat("Renda por jogo", "R$ 124 mil"), stat("Fator casa", "+2,9%", "", ACC), gap=10, w="fill")
    sect = card(table([("Setor", None, "l"), ("Lugares", 60, "r"), ("Ocup.", 50, "r"), ("Preço", 110, "c")],
                      [[T(s_, 13, 600), l, M(o, 12), row(btn("−", "ghost", size=12, h=24), T(pr, 12, 700, w=40, align="c"), btn("+", "ghost", size=12, h=24), gap=4)] for s_, l, o, pr in
                       [("Arquibancada", "16.020", "23%", "R$ 12"), ("Cadeiras", "6.675", "23%", "R$ 27"), ("Camarotes", "1.335", "20%", "R$ 90"), ("Visitante", "2.670", "30%", "R$ 18")]], row_h=38),
                title="Estádio Donto · próximo jogo", gap=8, pad=14, w="fill")
    obras = card(*[row(col(T(n, 13, 600), M(c, 11), gap=0, w="fill"), btn("Iniciar", "sec", size=11, h=26) if ok else chip("sem saldo", MUTED), gap=8, w="fill", h=42, sides="b", stroke=SOFT) for n, c, ok in
                   [("Ampliar arquibancada", "R$ 9,5 mi · 180 dias", False), ("Novos camarotes", "R$ 5,0 mi · 120 dias", False), ("Melhorar CT (nível 1)", "R$ 600 mil · 90 dias", True)]],
                 title="Obras", gap=0, w=300, pad=14)
    return screen_c("Mais", kpis, row(sect, obras, gap=14, w="fill", align="start"), title="Meu clube", scroll=True)


@scr("212-m-meu-clube")
def m_meu_clube():
    sect = [mcard(row(T(s_, 14, 600, w="fill"), btn("−", "ghost", size=13, h=44), T(pr, 13, 700, w=44, align="c"), btn("+", "ghost", size=13, h=44), gap=6, w="fill"), M(f"{l} lugares · ocupação {o}", 12), gap=4) for s_, l, o, pr in
            [("Arquibancada", "16.020", "23%", "R$ 12"), ("Cadeiras", "6.675", "23%", "R$ 27"), ("Camarotes", "1.335", "20%", "R$ 90")]]
    return screen_m("Mais", "Meu clube", row(stat("Público", "6.513"), stat("Renda", "R$ 124 mil"), gap=8, w="fill"), label("Preços · próximo jogo"), *sect)


# ---- 114/214 Clubes e 131/231 ficha do clube
CLUBS = [("AF", "#dc2626", "Atlético Ferfernto", "BA", 72), ("AM", "#ca8a04", "Atlético Mirim", "SP", 73), ("AN", "#7c3aed", "Atlético Nara", "SE", 70), ("CC", "#2563eb", "Clube Cassu", "PA", 72),
         ("EB", "#16a34a", "EC Bruquassu", "GO", 75), ("EN", "#0891b2", "EC Nane", "AM", 71), ("EZ", "#b91c1c", "EC Zimtires", "RJ", 75), ("GQ", "#9333ea", "Grêmio Quarim", "RS", 71)]


@scr("114-c-clubes")
def c_clubes():
    rows = [[row(crest(c, "#fff", 22, t), T(n, 13, 600), gap=10), M(u, 12), force(f), Text("›", 16, 400, MUTED)] for t, c, n, u, f in CLUBS]
    return screen_c("Mais", row(seg(["Série A", "Série B", "Série C", "Série D", "Todas"], 0, 11), Box(Text("Filtrar clube ou técnico", 12, 400, MUTED), d="h", w=240, h=32, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG), gap=10),
                    card(table([("Clube", None, "l"), ("UF", 34, "c"), ("Força", 44, "c"), ("", 16, "c")], rows, row_h=38, sort=2, scroll=(8, 20)), h="fill", pad=(6, 14), gap=0), title="Clubes")


@scr("214-m-clubes")
def m_clubes():
    items = [mcard(row(crest(c, "#fff", 28, t), col(T(n, 14, 600), M(f"{u} · Série A", 12), gap=0, w="fill"), force(f), Text("›", 18, 400, MUTED), gap=10, w="fill"), pad=(8, 12)) for t, c, n, u, f in CLUBS[:6]]
    return screen_m("Mais", "Clubes", Box(Text("Buscar clube ou técnico", 13, 400, MUTED), d="h", w="fill", h=44, pad=(0, 12), align="center", stroke=BORDER, r=8, fill=BG), seg(["A", "B", "C", "D", "Todas"], 0, 12), *items)


@scr("131-c-ficha-clube")
def c_ficha_clube():
    head = card(row(crest(AWAY, "#111", 52, "UZ"), col(Text("União Zanto", 20, 800), M("Estadual RR · fundado em 1921", 12), row(chip("3º no estadual", ACC), chip("Técnico: Vaxi Dorral", BLUE), gap=6), gap=3), hsp(),
                    stat("Força", "74", "", ACC, w=110), stat("Saldo", "R$ 1,9 mi", "", w=130), gap=14, w="fill"), pad=14)
    squad = card(table([("Pos", 36, "l"), ("Jogador", None, "l"), ("Id.", 28, "c"), ("For.", 40, "c"), ("", 130, "r")],
                       [[pos_chip(p), T(n, 13, 600), str(a), force(f), row(btn("Observar", "ghost", size=11, h=26), btn("Propor", "sec", size=11, h=26), gap=6)] for p, n, a, f in
                        [("GOL", "Darim Cares", 28, 76), ("ZAG", "Cabrulia Ronto", 26, 75), ("VOL", "Dabavel Lanto", 24, 76), ("CA", "Rurim Nerora", 29, 76)]], row_h=38),
                 tabs(["Visão geral", "Elenco", "Sala de troféus", "Histórico"], 1), h="fill", gap=8, pad=14)
    squad.children = squad.children[::-1]
    return screen_c("Mais", crumb_c("Clubes", "União Zanto"), head, squad, gap=10)


@scr("231-m-ficha-clube")
def m_ficha_clube():
    head = mcard(row(crest(AWAY, "#111", 44, "UZ"), col(B("União Zanto", 17), M("Estadual RR · 1921", 12), gap=1, w="fill"), force(74), gap=10, w="fill"), row(chip("3º no estadual", ACC), chip("Vaxi Dorral", BLUE), gap=6), gap=8)
    sq = [mcard(row(pos_chip(p), T(n, 14, 600, w="fill"), force(f), btn("Propor", "sec", size=12, h=44), gap=8, w="fill"), pad=(6, 12)) for p, n, f in [("GOL", "Darim Cares", 76), ("ZAG", "Cabrulia Ronto", 75), ("CA", "Rurim Nerora", 76)]]
    return screen_m("Mais", "Ficha do clube", back_m("Clubes"), head, seg(["Geral", "Elenco", "Troféus"], 1, 12), *sq)


# ---- 115/215 Feed
FEED = [("CLUBE", ACC, "Diretoria aprova o orçamento da temporada", "Teto da folha em R$ 400 mil.", "Hoje"), ("PATROCÍNIO", AMBER, "Quatro marcas querem o Bagadal", "Pequi Telecom lidera com R$ 40 mil/mês.", "Ontem"),
        ("MERCADO", BLUE, "Atlético Ferjone compra Litinto Neltine", "R$ 540 mil ao Clube Dovel.", "Ontem"), ("FINANÇAS", PURPLE, "Balanço de dezembro fechado", "+R$ 38 mil no mês.", "Ontem")]


def feed_item(t, c, s_, sub, size=13):
    return row(Shape("rect", 3, 36, c, r=2), col(row(Box(Text(t, 11, 800, c), d="h", pad=(1, 6), fill=dim(c, .15), r=4), T(s_, size, 600), gap=8), M(sub, 12), gap=3, w="fill"), gap=10, w="fill", pad=(10, 12), fill=SURF2, r=8)


@scr("115-c-feed")
def c_feed():
    return screen_c("Mais", row(seg(["Todos os clubes", "Meu clube"], 0, 11), Box(Text("Tipo: todos ▾", 12, 600), d="h", pad=(7, 10), stroke=BORDER, r=7), hsp(), M("6 eventos", 12), gap=10, w="fill"),
                    card(label("Hoje · 02/01"), feed_item(*FEED[0][:4]), label("Ontem · 01/01"), *[feed_item(*f[:4]) for f in FEED[1:]], gap=8, pad=14, h="fill"), title="Feed do mundo")


@scr("215-m-feed")
def m_feed():
    items = [mcard(row(Box(Text(t, 11, 800, c), d="h", pad=(1, 6), fill=dim(c, .15), r=4), hsp(), M(d, 11), w="fill"), T(s_, 14, 600), M(sub, 12), gap=4) for t, c, s_, sub, d in FEED]
    return screen_m("Mais", "Feed", seg(["Todos", "Meu clube"], 0, 12), *items)


# ---- 117/217 ficha da competição (fase de grupos), 181/281 grupos, 182/282 chave
def mini_group(n, clubs, hl=None, w="fill"):
    return card(*[row(T(str(i + 1), 12, 700, ACC if i < 2 else MUTED, w=12), T(c, 12, 700 if c == hl else 500, w="fill"), M(p, 12), gap=8, w="fill", h=26) for i, (c, p) in enumerate(clubs)], title=n, gap=2, pad=12, w=w)


GROUPS_D = [("Grupo A", [("Sociedade Ruvinto", "0"), ("EC Jozelia", "0"), ("Grêmio Velnene", "0"), ("Sociedade Gornelia", "0")]),
            ("Grupo B", [("EC Dranvel", "0"), ("EC Lidal", "0"), ("Atlético Mores", "0"), ("Grêmio Nelssu", "0")]),
            ("Grupo C", [("Grêmio Bagadal", "0"), ("União Lires", "0"), ("EC Baladal", "0"), ("Clube Rixi", "0")]),
            ("Grupo D", [("Sociedade Brimlira", "0"), ("União Toral", "0"), ("Grêmio Peixal", "0"), ("EC Vanor", "0")])]
GROUPS_LC = [("Grupo A", [("Real Iberia", "10"), ("Porto Lusitano", "7"), ("Celtic Alba", "4"), ("Dínamo Varsa", "2")]),
             ("Grupo B", [("Bávaro FC", "12"), ("Argental Juniors", "6"), ("Ajax Batavo", "5"), ("Galata Istan", "0")]),
             ("Grupo C", [("Atlético Mirim", "9"), ("Juventa Turim", "8"), ("Paris Sena", "4"), ("Sporting Lisa", "1")]),
             ("Grupo D", [("Mancúnia Red", "10"), ("Inter Milão", "7"), ("Fiorentia", "4"), ("Basel Suíço", "1")])]


@scr("117-c-ficha-competicao")
def c_ficha_comp():
    g = [mini_group(n, c, "Grêmio Bagadal") for n, c in GROUPS_D]
    return screen_c("Competições", crumb_c("Competições", "Série D"), tabs(["Grupos", "16 avos", "Oitavas", "Quartas", "Semifinal", "Final"], 0),
                    row(g[0], g[1], gap=12, w="fill"), row(g[2], g[3], gap=12, w="fill"), row(M("Fase 1 · começa em 10/04 · 4 sobem para a Série C", 11), hsp(), M("Mostrando 4 de 16 grupos", 11), w="fill"), gap=10, scroll=True)


@scr("217-m-ficha-competicao")
def m_ficha_comp():
    return screen_m("Mais", "Série D", back_m("Competições"), seg(["Grupos", "Mata-mata"], 0, 12), mini_group(*GROUPS_D[2], hl="Grêmio Bagadal"), mini_group(*GROUPS_D[0]),
                    M("Começa em 10/04 · os 2 primeiros passam", 12))


@scr("181-c-ficha-competicao-grupos")
def c_ficha_comp_grupos():
    g = [mini_group(n, c, "Atlético Mirim") for n, c in GROUPS_LC]
    return screen_c("Competições", crumb_c("Competições", "Liga dos Campeões"), tabs(LC_TABS, 0), row(g[0], g[1], gap=12, w="fill"), row(g[2], g[3], gap=12, w="fill"),
                    row(chip("Oitavas", ACC), M("os 2 primeiros", 11), chip("Liga Europa", AMBER), M("o 3º", 11), hsp(), M("rodada 4 de 6 · 4 de 8 grupos", 11), gap=8, w="fill"), gap=10, scroll=True)


@scr("281-m-ficha-competicao-grupos")
def m_ficha_comp_grupos():
    return screen_m("Mais", "Liga dos Campeões", back_m("Competições"), seg(LC_TABS, 0, 12), mini_group(*GROUPS_LC[2], hl="Atlético Mirim"), mini_group(*GROUPS_LC[0]),
                    row(chip("Oitavas", ACC), M("os 2 primeiros · rodada 4 de 6", 12), gap=8))


@scr("182-c-ficha-competicao-chaves")
def c_ficha_comp_chaves():
    # no compacto a chave mostra duas fases por vez (a atual e a seguinte), com setas para as outras
    QF = [(("#7c3aed", "Bávaro FC"), ("#ca8a04", "Atlético Mirim"), "1", "2"), (("#dc2626", "Real Iberia"), ("#111827", "Juventa Turim"), None, None),
          (("#dc2626", "Mancúnia Red"), ("#0891b2", "Ajax Batavo"), None, None), (("#b91c1c", "Galata Istan"), (None, "A definir"), None, None)]
    left = col(row(Text("Quartas", 13, 800), M("ida 08/04 · volta 15/04", 11), gap=8), *[tie(a, b, ga, gb, None, None, 300) for a, b, ga, gb in QF], gap=10)
    right = col(row(Text("Semifinal", 13, 800), M("29/04 e 06/05", 11), gap=8), sp(h=30), tie((None, "A definir"), (None, "A definir"), w=300), sp(h=70), tie((None, "A definir"), (None, "A definir"), w=300),
                row(Text("Final", 13, 800), M("29/05 · jogo único", 11), gap=8), tie((None, "A definir"), (None, "A definir"), w=300), gap=10)
    nav = row(btn("‹ Oitavas", "ghost", size=12, h=28), hsp(), M("quartas: placar da ida · datas das fases já marcadas", 11), hsp(), btn("Final ›", "ghost", size=12, h=28), w="fill")
    return screen_c("Competições", crumb_c("Competições", "Liga dos Campeões"), tabs(LC_TABS, 1), card(nav, row(left, right, gap=60, w="fill", align="start"), gap=12, pad=14, h="fill"), gap=10)


@scr("282-m-ficha-competicao-chaves")
def m_ficha_comp_chaves():
    phases = row(*[Box(Text(t, 12, 700 if i == 1 else 500, BG if i == 1 else MUTED), d="h", h=36, pad=(0, 12), align="center", fill=ACC if i == 1 else SURF, stroke=None if i == 1 else BORDER, r=18)
                   for i, t in enumerate(["Oitavas", "Quartas", "Semi", "Final"])], gap=6)
    ties = [tie(("#7c3aed", "Bávaro FC"), ("#ca8a04", "Atlético Mirim"), "1", "2", None, "volta 15/04", w=MW - 24), tie(("#dc2626", "Real Iberia"), ("#111827", "Juventa Turim"), None, None, None, "ida 08/04", w=MW - 24),
            tie(("#dc2626", "Mancúnia Red"), ("#0891b2", "Ajax Batavo"), None, None, None, "ida 08/04", w=MW - 24)]
    return screen_m("Mais", "Liga dos Campeões", back_m("Competições"), seg(LC_TABS, 1, 12), phases, *ties)


# ---- 118/218 Técnicos e 119/219 ficha do técnico
COACHES = [("Finto Zabrimne", "Atlético Mirim", 8.2), ("Lirara Mozimra", "EC Zimtires", 7.9), ("Nelbrimlia Tane", "União Nadal", 7.6), ("Tilia Dojora", "Grêmio Quarim", 7.4)]


def avatar(ini, s_=28, you=False):
    return Abs(s_, s_, [(0, 0, Shape("circle", s_, s_, dim(ACC, .2) if you else SURF3, ACC if you else None, 1.5)), (0, s_ * .25, Text(ini, 11, 800, ACC if you else MUTED, w=s_, align="c", h=s_ * .5))])


@scr("118-c-tecnicos")
def c_tecnicos():
    rows = [[T(str(i + 1), 13, 700, ACC if i < 3 else MUTED), row(avatar(n[0] + n.split()[1][0]), T(n, 13, 600), gap=10), M(c, 12), row(bar(r / 10, ACC, 70, 6), T(f"{r:.1f}".replace(".", ","), 12, 700), gap=8)] for i, (n, c, r) in enumerate(COACHES)]
    rows.append([M("⋯", 14), M("209 técnicos", 12), "", ""])
    rows.append([T("214", 13, 700, ACC), row(avatar("SC", you=True), T("Samuel (você)", 13, 700), gap=10), M("Grêmio Bagadal", 12), row(bar(.17, AMBER, 70, 6), T("1,7", 12, 700), gap=8)])
    return screen_c("Mais", card(table([("#", 36, "l"), ("Técnico", None, "l"), ("Clube", 170, "l"), ("Reputação", 110, "l")], rows, highlight=5, row_h=40), h="fill", pad=(6, 14), gap=0), title="Técnicos · ranking nacional")


@scr("218-m-tecnicos")
def m_tecnicos():
    items = [mcard(row(T(str(i + 1), 14, 700, ACC, w=20), avatar(n[0] + n.split()[1][0]), col(T(n, 14, 600), M(c, 12), gap=0, w="fill"), B(f"{r:.1f}".replace(".", ","), 14), gap=10, w="fill"), pad=(8, 12)) for i, (n, c, r) in enumerate(COACHES)]
    me = mcard(row(T("214", 14, 700, ACC, w=30), avatar("SC", you=True), col(T("Samuel (você)", 14, 700), M("Grêmio Bagadal", 12), gap=0, w="fill"), B("1,7", 14, AMBER), gap=10, w="fill"), pad=(8, 12), fill=dim(ACC, .1), accent=dim(ACC, .4))
    return screen_m("Mais", "Técnicos", *items, M("⋯ 209 técnicos", 12), me)


@scr("119-c-ficha-tecnico")
def c_ficha_tecnico():
    head = card(row(avatar("FZ", 56), col(Text("Finto Zabrimne", 20, 800), M("Brasil · 48 anos · Atlético Mirim", 12), chip("1º no ranking", ACC), gap=3), hsp(), stat("Reputação", "8,2", "de 10", ACC, w=120), stat("Títulos", "4", "", w=100), gap=14, w="fill"), pad=14)
    hist = card(table([("Ano", 44, "l"), ("Clube", None, "l"), ("Div.", 60, "l"), ("Pos.", 40, "c")], [["2026", "Atlético Mirim", "Série A", "2º"], ["2025", "Atlético Mirim", "Série A", "5º"], ["2024", "Clube Cassu", "Série B", "1º"]], row_h=34), title="Carreira", gap=6, pad=14, h="fill")
    attrs = card(*[row(M(k, 12, w=110), bar(v / 20, ACC if v >= 12 else AMBER, 100, 6), T(str(v), 12, 700), gap=8) for k, v in [("Tática", 14), ("Leitura de jogo", 13), ("Motivação", 15), ("Gestão de elenco", 12), ("Negociação", 11)]],
                 title="Atributos", gap=8, w=300, pad=14)
    return screen_c("Mais", crumb_c("Técnicos", "Finto Zabrimne"), head, row(hist, attrs, gap=14, w="fill", h="fill", align="start"), gap=10)


@scr("219-m-ficha-tecnico")
def m_ficha_tecnico():
    head = mcard(row(avatar("FZ", 48), col(B("Finto Zabrimne", 17), M("48 anos · Atlético Mirim", 12), gap=1), gap=12), row(stat("Reputação", "8,2", None, ACC), stat("Títulos", "4"), gap=8, w="fill"), gap=10)
    attrs = mcard(*[row(M(k, 12, w=110), bar(v / 20, ACC if v >= 12 else AMBER, 130, 6), T(str(v), 12, 700), gap=8) for k, v in [("Tática", 14), ("Leitura de jogo", 13), ("Motivação", 15), ("Negociação", 11)]], gap=8)
    return screen_m("Mais", "Técnico", back_m("Técnicos"), head, label("Atributos"), attrs, row(Text("Carreira e troféus ›", 13, 600, ACC), w="fill"))


# ---- 120/220 Seleção
@scr("120-c-selecao")
def c_selecao():
    empty = card(row(Abs(48, 48, [(0, 0, Shape("circle", 48, 48, dim(ACC, .12), dim(ACC, .4), 1.5)), (0, 13, Text("BR", 16, 800, ACC, w=48, align="c", h=22))]),
                     col(B("Você ainda não treina uma seleção", 15), M("Convites chegam pela Caixa com reputação acima de 6,0. Hoje: 1,7.", 12), bar(.28, AMBER, 300, 6), gap=5), gap=14), pad=14)
    data = [("Brasil", 800), ("Franconia", 790), ("Argental", 780), ("Germania", 770), ("Iberia", 740), ("Estadana", 700)]
    tbl = card(table([("#", 30, "l"), ("Seleção", None, "l"), ("Pontos", 200, "l")], [[T(str(i + 1), 13, 700, ACC if i < 3 else MUTED), T(n, 13, 600), row(bar(p / 800, ACC, 140, 6), T(str(p), 12, 700), gap=8)] for i, (n, p) in enumerate(data)], row_h=36),
               title="Ranking mundial", gap=6, pad=14, h="fill")
    return screen_c("Mais", empty, tbl, title="Seleção", gap=10)


@scr("220-m-selecao")
def m_selecao():
    empty = mcard(B("Sem seleção por enquanto", 15), M("Convites chegam pela Caixa com reputação\nacima de 6,0. Hoje: 1,7.", 12), bar(.28, AMBER, 300, 6), gap=8, pad=14)
    rows = [mcard(row(T(str(i + 1), 14, 700, ACC if i < 3 else MUTED, w=20), T(n, 14, 600, w="fill"), B(str(p), 13), gap=10, w="fill"), pad=(10, 12)) for i, (n, p) in enumerate([("Brasil", 800), ("Franconia", 790), ("Argental", 780), ("Germania", 770)])]
    return screen_m("Mais", "Seleção", empty, label("Ranking mundial"), *rows)


# ---- 121/221 Carreira
def coach_attr(k, v, add, w=110):
    plus = Box(Text("+", 13, 800, BG, w=10, align="c"), d="h", pad=(3, 6), fill=ACC, r=6)
    return row(M(k, 12, w=w), bar(v / 20, ACC, 90, 6), T(f"{v}/20", 12, 700, ACC if add else TEXT), Text(f"+{add}", 12, 800, ACC) if add else Box(w=18), plus, gap=8)


@scr("121-c-carreira")
def c_carreira():
    rep = card(row(Text("1,7", 34, 800, AMBER), M("de 10", 13), gap=6, align="end"), bar(.17, AMBER, 260, 8), title="Reputação", gap=8, w=300, pad=14)
    ct = card(row(crest(HOME, "#fff", 32, "GB"), col(B("Grêmio Bagadal", 14), M("até 31/12/2028 · R$ 22,6 mil/mês", 12), gap=1), gap=10), row(btn("Pedir +10%", "sec", size=12, h=30), hsp(), btn("Pedir demissão", "danger", size=12, h=30), gap=8, w="fill"),
              title="Contrato", gap=10, w="fill", pad=14)
    attrs = card(row(col(coach_attr("Tática", 6, 1), coach_attr("Leitura de jogo", 5, 0), coach_attr("Motivação", 5, 0), gap=10), col(coach_attr("Gestão de elenco", 5, 0), coach_attr("Desenvolvimento", 5, 0), coach_attr("Negociação", 5, 0), gap=10), gap=24),
                 row(hsp(), btn("Desfazer", "ghost", size=12, h=30), btn("Aplicar 1 ponto", "pri", size=12, h=30), gap=8, w="fill"), title="Atributos do técnico", action=chip("2 de 3 pontos restantes", ACC), gap=12, pad=14)
    return screen_c("Mais", row(rep, ct, gap=14, w="fill", align="start"), attrs, title="Carreira", gap=12)


@scr("221-m-carreira")
def m_carreira():
    rep = mcard(row(label("Reputação"), hsp(), Text("1,7", 22, 800, AMBER), M("de 10", 12), gap=6, w="fill"), bar(.17, AMBER, 308, 8), gap=8, pad=12)
    attrs = mcard(row(B("Atributos", 14), hsp(), chip("2 pontos", ACC), w="fill"), *[coach_attr(k, v, a, w=96) for k, v, a in [("Tática", 6, 1), ("Motivação", 5, 0), ("Negociação", 5, 0)]], M("+ 3 atributos ↓", 11), gap=10, pad=12)
    ct = mcard(row(crest(HOME, "#fff", 28, "GB"), col(B("Grêmio Bagadal", 14), M("até 2028 · R$ 22,6 mil/mês", 12), gap=0, w="fill"), gap=10, w="fill"), row(mbtn("Pedir +10%"), mbtn("Demissão", "danger"), gap=8, w="fill"), gap=10)
    return screen_m("Mais", "Carreira", rep, attrs, ct, cta=("Aplicar 1 ponto", "Desfazer no ⋯"))


# ---- 21b/221b Carreira: cursos e auxiliar (frente UM, desenho no figcraft em um-desenhos.figcraft)
CURSOS = [
    ("Licença B", "R$ 15 mil · 90 dias · abre propostas da Série C", "pri", "Inscrever · R$ 15 mil", None),
    ("Exterior", "R$ 30 mil · 90 dias · treinar clubes de outro país", "feito", "✓ Inscrito · começa amanhã", None),
    ("Seleções", "R$ 60 mil · 120 dias · convites de seleção", "sec", "Inscrever", ("Exige a licença A", AMBER)),
    ("Tática +2", "R$ 10 mil · 60 dias · repetível", "andamento", "Em andamento até 03/03", None),
    ("Liderança +2", "R$ 10 mil · 60 dias · amortece a moral nas derrotas", "sec", "Inscrever", ("Faltam R$ 8,7 mil", RED_T)),
    ("Leitura de jogo +2", "concluído 2× · 20 de 20", "sec", "Inscrever", ("Já no teto", MUTED)),
    ("Auxiliar · nível 2", "R$ 24 mil · 45 dias", "sec", "Inscrever", ("Contrate um auxiliar", AMBER)),
]
AUXILIARES = [
    ("Motivador", "Forte: +1 de moral na vitória (do nível 3, também na derrota)", "Fraco: entrosamento cresce 20% mais devagar", "pri", "Contratar · R$ 20 mil"),
    ("Estrategista", "Forte: entrosamento cresce 15% mais rápido (+5% por nível)", "Fraco: a derrota pesa 1 ponto a mais na moral", "seu", "✓ Seu auxiliar · nível 1"),
    ("Disciplinador", "Forte: a derrota pesa 1 ponto a menos; entrosamento +3%", "Fraco: a vitória anima 1 ponto a menos", "sec", "Trocar · R$ 20 mil"),
]


def curso_btn(kind, s_, h=34):
    if kind == "feito":
        return Box(Text(s_, 13, 700, ACC), d="h", pad=(0, 14), h=h, stroke=ACC, fill=dim(ACC, .12), r=7, align="center")
    if kind == "andamento":
        return Box(Text(s_, 13, 700, BLUE), d="h", pad=(0, 14), h=h, stroke=BLUE, fill=dim(BLUE, .12), r=7, align="center")
    if kind == "seu":
        return Box(Text(s_, 13, 700, ACC), d="h", pad=(0, 12), h=h, stroke=ACC, r=7, align="center")
    return btn(s_, kind, size=13, h=h)


def curso_linha(nome, sub, kind, s_, aviso, m=False):
    acao = col(curso_btn(kind, s_, 40 if m else 30), T(aviso[0], 12, 500, aviso[1]) if aviso else None, gap=6, align="start" if m else "end")
    texto = col(B(nome, 14), M(sub, 12), gap=2)
    if m:
        return col(texto, acao, gap=8, w="fill")
    return row(texto, hsp(), acao, gap=12, w="fill", align="start")


def auxiliar(nome, forte, fraco, kind, s_, m=False):
    return Box(B(nome, 14), T(forte, 12, 500, ACC), T(fraco, 12, 500, RED_T), row(curso_btn(kind, s_, 40 if m else 30)), d="v", gap=4, w="fill", pad=(10, 12),
               fill=SURF2, stroke=ACC if kind == "seu" else BORDER, r=8)


def entrosamento(w, linhas):
    return col(B("Entrosamento do time", 15), row(Text("62", 30, 800, ACC), M("de 100 · acima do neutro (50)", 12), gap=8, align="end"), bar(.62, ACC, w, 8),
               col(*[M(l, 12) for l in linhas], gap=2), gap=8, w="fill")


@scr("21b-carreira-cursos")
def carreira_cursos():
    cursos = card(M("Pagos do seu patrimônio, nunca do caixa do clube. Pode fazer vários ao mesmo tempo.", 12), *[curso_linha(*c) for c in CURSOS],
                  title="Cursos do técnico", action=M("Patrimônio R$ 41,3 mil", 12), gap=16, w="fill", align="start")
    aux = card(M("Três perfis, cada um com um ponto forte e um fraco no controle do time.", 12), *[auxiliar(*a) for a in AUXILIARES], entrosamento(480, ["+3 por jogo com a mesma escalação, −2 por titular novo. Vale até ±3% na", "força em campo e ±1 de moral."]),
               title="Auxiliar técnico", gap=12, w="fill", align="start")
    return screen("Carreira", row(cursos, aux, gap=18, w="fill", align="start"), title="Carreira")


@scr("221b-m-carreira-cursos")
def m_carreira_cursos():
    cursos = mcard(B("Cursos do técnico", 15), M("Patrimônio R$ 41,3 mil", 12), M("Pagos do seu patrimônio, nunca do caixa do", 12), M("clube. Pode fazer vários ao mesmo tempo.", 12),
                   *[curso_linha(*c, m=True) for c in CURSOS], gap=12, pad=12)
    aux = mcard(B("Auxiliar técnico", 15), M("Três perfis, cada um com um ponto forte e um", 12), M("fraco no controle do time.", 12), *[auxiliar(*a, m=True) for a in AUXILIARES],
                entrosamento(290, ["+3 por jogo com a mesma escalação, −2 por", "titular novo. Vale até ±3% na força em", "campo e ±1 de moral."]), gap=10, pad=12)
    return screen_m("Mais", "Carreira", cursos, aux, cta=("Avançar", "até o jogo · 11/01"))


# ---- 122/222 Saves
def save_row(c, t, n, d, when, auto=False):
    return row(crest(c, "#fff", 32, t), col(B(n, 13), M(f"{d} · {when}", 11), gap=1, w="fill"), chip("autosave", MUTED) if auto else None, gap=10, w="fill")


@scr("122-c-saves")
def c_saves():
    sv = [(HOME, "GB", "Grêmio Bagadal", "Série D · 02/01/2027", "há 5 min"), (HOME, "GB", "Grêmio Bagadal", "Série D · 01/01/2027", "há 12 min", True), ("#7c3aed", "AN", "Atlético Nara", "Série A · 03/03/2031", "12/12")]
    lst = card(*[Box(save_row(*x), row(btn("Carregar", "pri", size=12, h=28), btn("Exportar…", "ghost", size=12, h=28), hsp(), btn("Excluir", "danger", size=12, h=28), gap=8, w="fill"), d="v", gap=10, w="fill", pad=12, fill=SURF2, r=8) for x in sv], gap=8, pad=12, h="fill")
    info = Box(row(M("~/.local/share/uaifoot/saves · cada save guarda um .bak", 12), hsp(), Text("Abrir pasta", 12, 600, ACC), w="fill"), d="v", w="fill", pad=(8, 12), fill=SURF, stroke=BORDER, r=8)
    return screen_c("Saves", info, lst, title="Saves · 4", right=btn("Importar…", "sec", size=12, h=30), gap=10)


@scr("222-m-saves")
def m_saves():
    sv = [(HOME, "GB", "Grêmio Bagadal", "02/01/2027", "há 5 min"), (HOME, "GB", "Grêmio Bagadal", "01/01/2027", "há 12 min", True), ("#7c3aed", "AN", "Atlético Nara", "03/03/2031", "12/12")]
    items = [mcard(save_row(*x), row(mbtn("Carregar", "pri"), mbtn("⋯", "ghost", w=56), gap=8, w="fill"), gap=10) for x in sv]
    return screen_m("Mais", "Saves", *items, M("Exportar e excluir ficam no ⋯.\nNa web os saves ficam no navegador.", 12), cta=("Salvar agora", "último: há 5 min"))


# ---- 123/223 Configurações
def setting_c(n, sub, ctl):
    return row(col(T(n, 13, 600), M(sub, 11) if sub else None, gap=1, w="fill"), ctl, gap=12, w="fill", h=48, sides="b", stroke=SOFT)


@scr("123-c-config")
def c_config():
    a = card(setting_c("Tema", None, seg(["Escuro", "Claro", "Sistema"], 0, 11)), setting_c("Tamanho da fonte", None, seg(["P", "Normal", "G", "GG"], 1, 11)), setting_c("Movimento", None, seg(["Normal", "Reduzido"], 0, 11)),
             setting_c("Sons da interface", None, seg(["Desl.", "Baixo", "Médio", "Alto"], 2, 11)), title="Aparência e som", gap=0, w="fill", pad=14)
    b = card(setting_c("Ritmo do avanço", None, seg(["Lento", "Normal", "Rápido", "Instant."], 1, 11)), setting_c("Pausar a partida em", None, row(toggle_chip("Gol"), toggle_chip("Expulsão"), gap=6)),
             setting_c("Velocidade do ao vivo", None, seg(["1×", "2×", "4×"], 0, 11)), setting_c("Atalhos do teclado", "trocar teclas", Text("Abrir ›", 12, 600, ACC)), title="Jogo", gap=0, w="fill", pad=14)
    return screen_c("Mais", row(a, b, gap=14, w="fill", align="start"), row(M("UaiFoot 1.0.0 · formato do save 61 · 18 de 24 threads", 11), w="fill"), title="Configurações")


@scr("223-m-config")
def m_config():
    def st_(n, ctl):
        return mcard(T(n, 13, 600), ctl, gap=8, pad=(10, 12))
    return screen_m("Mais", "Configurações", st_("Tema", seg(["Escuro", "Claro", "Sistema"], 0, 12)), st_("Tamanho da fonte", seg(["P", "Normal", "G", "GG"], 1, 12)),
                    st_("Ritmo do avanço", seg(["Lento", "Normal", "Rápido"], 1, 12)), st_("Pausar a partida em", row(toggle_chip("Gol"), toggle_chip("Expulsão"), gap=6)),
                    M("Sem teclado no celular: a troca de atalhos\nfica no computador.", 12))


# ---- 144/244 estado vazio e 145-146/245-246 troféus
@scr("144-c-estado-vazio")
def c_estado_vazio():
    box = Box(Abs(56, 56, [(0, 0, Shape("circle", 56, 56, SURF3)), (16, 16, icon("Contratações", MUTED, 24))]), B("Nenhum jogador observado", 16), M("Marque jogadores na Busca para acompanhar valor e situação.", 12),
              btn("Ir para a Busca", "sec", size=12, h=30), d="v", gap=10, w="fill", h="fill", align="center", justify="center", fill=SURF, stroke=BORDER, r=10)
    return screen_c("Contratações", tabs(["Busca", "Observados 0", "Propostas 0", "Contratos", "Leilão 0"], 1), box, title="Contratações")


@scr("244-m-estado-vazio")
def m_estado_vazio():
    box = Box(Abs(56, 56, [(0, 0, Shape("circle", 56, 56, SURF3)), (16, 16, icon("Contratações", MUTED, 24))]), B("Nenhum jogador observado", 15), M("Marque jogadores na Busca\npara acompanhar valor e situação.", 12, align="c"),
              mbtn("Ir para a Busca", w=200), d="v", gap=10, w="fill", h=360, align="center", justify="center")
    return screen_m("Mais", "Observados", seg(["Busca", "Observados 0", "Propostas"], 1, 12), box, scroll=False)


@scr("145-c-trofeus-clube")
def c_trofeus_clube():
    shelves = col(row(shelf(GOLD, "Estadual RR", 9, ["2026", "2021", "2019", "2014", "2008", "1999", "1987"]), shelf(GOLD, "Copa Norte", 2, ["2017", "2003"]), gap=12, w="fill"),
                  row(shelf(GOLD, "Série D", 1, ["2012"]), shelf(SILVER, "Taça Cidade de Zanto", 1, ["1998"]), gap=12, w="fill"), gap=12, w="fill")
    return screen_c("Mais", crumb_c("Clubes", "União Zanto", "Sala de troféus"), row(crest(AWAY, "#111", 36, "UZ"), B("União Zanto", 16), chip("13 títulos", GOLD), chip("11 vices", MUTED), gap=10), shelves, gap=10, scroll=True)


@scr("245-m-trofeus-clube")
def m_trofeus_clube():
    items = [mcard(row(trophy(c, n, 44), col(B(comp, 14), M(f"{n}× · último {y}", 12), gap=1, w="fill"), gap=12, w="fill"), pad=(8, 12)) for c, comp, n, y in
             [(GOLD, "Estadual RR", 9, "2026"), (GOLD, "Copa Norte", 2, "2017"), (GOLD, "Série D", 1, "2012"), (SILVER, "Taça Cidade de Zanto", 1, "1998")]]
    return screen_m("Mais", "Troféus", back_m("União Zanto"), row(chip("13 títulos", GOLD), chip("11 vices", MUTED), gap=6), *items)


@scr("146-c-trofeus-tecnico")
def c_trofeus_tecnico():
    def cb(c, t, n, years, titles):
        return card(row(crest(c, "#fff", 30, t), col(B(n, 13), M(years, 11), gap=0, w="fill"), Text(str(len(titles)), 16, 800, GOLD), gap=8, w="fill"), row(*[chip(x, GOLD) for x in titles], gap=5) if titles else M("Sem títulos", 12), gap=8, pad=12, fill=SURF2)
    return screen_c("Mais", crumb_c("Técnicos", "Finto Zabrimne", "Sala de troféus"), row(avatar("FZ", 36), B("Finto Zabrimne", 16), chip("6 títulos", GOLD), chip("3 prêmios", MUTED), gap=10),
                    row(cb("#ca8a04", "AM", "Atlético Mirim", "2025 – hoje", ["Paulista 2026", "Paulista 2025"]), cb("#2563eb", "CC", "Clube Cassu", "2022 – 2024", ["Série B 2024", "Copa Norte 2023"]), gap=12, w="fill"),
                    row(cb("#16a34a", "EB", "EC Bruquassu", "2019 – 2021", ["Série C 2021", "Goiano 2020"]), cb("#64748b", "UT", "União Tires", "2016 – 2018", []), gap=12, w="fill"), gap=10)


@scr("246-m-trofeus-tecnico")
def m_trofeus_tecnico():
    items = [mcard(row(crest(c, "#fff", 30, t), col(B(n, 14), M(" · ".join(ti) if ti else "sem títulos", 12), gap=1, w="fill"), Text(str(len(ti)), 16, 800, GOLD), gap=10, w="fill"), pad=(8, 12)) for c, t, n, ti in
             [("#ca8a04", "AM", "Atlético Mirim", ["Paulista 26", "Paulista 25"]), ("#2563eb", "CC", "Clube Cassu", ["Série B 24", "Copa Norte 23"]), ("#16a34a", "EB", "EC Bruquassu", ["Série C 21", "Goiano 20"])]]
    return screen_m("Mais", "Troféus", back_m("Finto Zabrimne"), row(chip("6 títulos", GOLD), chip("3 prêmios", MUTED), gap=6), *items)


# ---- 207/m ficha do jogador (no compacto ela é a gaveta da 52)
@scr("207-m-ficha-jogador")
def m_ficha_jogador():
    head = mcard(row(avatar("TR", 48), col(row(B("Timassu Rubadal", 16), force(59), gap=8), M("GOL · 21 anos · camisa 2", 12), gap=2), gap=12), row(chip("Apto", ACC), chip("Observado por 2", BLUE), gap=6), gap=10)
    est = mcard(*[row(M(k, 12, w=80), bar(v, ACC if v > .7 else AMBER, 170, 6), T(f"{round(v*100)}%", 12, 700), gap=10) for k, v in [("Condição", 1), ("Moral", .57), ("Forma", .55)]], gap=8)
    attrs = mcard(*[row(M(k, 12, w=110), bar(v / 20, ACC if v >= 15 else TEXT, 140, 6), T(str(v), 12, 700), gap=8) for k, v in [("Reflexos", 14), ("Posicionamento", 12), ("Saída do gol", 9)]], gap=8)
    return screen_m("Elenco", "Ficha", back_m("Elenco"), head, row(stat("Valor", "R$ 1,1 mi"), stat("Contrato", "2029"), gap=8, w="fill"), est, attrs, cta=("Renovar · R$ 14,7 mil/mês", "⋯ emprestar, vender, comparar"))

# ---- 127-139b, 149 e 174-176: partida (compacto sobre o live_c, celular sobre a 64)
def live_m():
    return m_ao_vivo()


def score_line(a="1", b_="0", size=36):
    return row(crest(HOME, "#fff", size, "GB"), Box(Text(a, size * .9, 800), Text("×", size * .5, 400, MUTED), Text(b_, size * .9, 800), d="h", gap=10, align="center"), crest(AWAY, "#111", size, "UZ"), gap=16, w="fill", justify="center")


def countdown_c(txt, w=520, frac=.6):
    return col(row(chip("Pausa curta", BLUE), M(txt, 12), gap=8), bar(frac, BLUE, w, 4), gap=6, w="fill")


@scr("127-c-intervalo")
def c_intervalo():
    m = modal_c(label("Intervalo", ACC), Text("Grêmio Bagadal 1 × 0 União Zanto", 18, 800), M("Na frente, mas o adversário cresceu nos últimos 15 minutos.", 12), label("Preleção · escolha uma"),
                row(btn("Elogiar", "sec", "1", w="fill", h=36, size=12), btn("Cobrar intensidade", "sec", "2", w="fill", h=36, size=12), btn("Pedir calma", "sec", "3", w="fill", h=36, size=12), gap=8, w="fill"),
                row(hsp(), btn("Substituir", "ghost", "T", size=12, h=30), btn("Começar 2º tempo", "pri", "Enter", size=12, h=30), gap=8, w="fill"))
    return over_c(live_c(), m)


@scr("227-m-intervalo")
def m_intervalo():
    return sheet_m(live_m(), row(label("Intervalo", ACC), hsp(), B("1 × 0", 15), w="fill"), M("Na frente, mas o adversário cresceu no fim.", 12, w="fill"), label("Preleção"),
                   *[mbtn(t) for t in ["Elogiar", "Cobrar intensidade", "Pedir calma"]], row(mbtn("Substituir", "ghost"), mbtn("2º tempo", "pri"), gap=8, w="fill"))


@scr("128-c-pos-jogo")
def c_pos_jogo():
    head = card(row(hsp(), col(crest(HOME, "#fff", 40, "GB"), B("Grêmio Bagadal", 13), gap=4, align="center"), col(Text("2 × 1", 34, 800), chip("VITÓRIA", ACC, True), gap=4, align="center"),
                    col(crest(AWAY, "#111", 40, "UZ"), B("União Zanto", 13), gap=4, align="center"), hsp(), gap=36, w="fill", align="center"), M("18' Canto · 63' Mivel  ·  71' Rurim", 12, w="fill", align="c"), gap=8, pad=14, fill=SURF2, accent=dim(ACC, .4))
    notes = card(table([("", 32, "l"), ("Jogador", None, "l"), ("Nota", 44, "c")], [[pos_chip(p), row(T(n, 13, 600), chip("Craque", AMBER) if n == "Canto Brimdal" else None, gap=8), Box(Text(v, 12, 800, BG), d="h", pad=(2, 6), fill=c, r=4)] for p, n, v, c in
                                                                           [("CA", "Canto Brimdal", "8,4", ACC), ("MEI", "Mivel Davadal", "7,6", ACC), ("ZAG", "Tivel Rovelra", "7,0", ACC), ("LD", "Brubassu Pevel", "5,6", RED)]], row_h=34),
                 title="Notas", action=Text("Ver todas ›", 12, 600, ACC), gap=6, pad=14, h="fill")
    eff = card(kv("Torcida", "▲ +4", ACC), kv("Diretoria", "▲ +2", ACC), kv("Bilheteria", "R$ 124 mil", ACC), kv("Lesões", "nenhuma"), title="Efeitos", gap=8, w=280, pad=14)
    return screen_c("Início", head, row(notes, eff, gap=14, w="fill", h="fill", align="start"), adv="Continuar", gap=10)


@scr("228-m-pos-jogo")
def m_pos_jogo():
    head = mcard(score_line("2", "1", 34), row(hsp(), chip("VITÓRIA", ACC, True), hsp(), w="fill"), M("18' Canto · 63' Mivel · 71' Rurim", 12, w="fill", align="c"), gap=8, pad=12, fill=SURF2, accent=dim(ACC, .4))
    notes = mcard(*[row(pos_chip(p), T(n, 13, 600, w="fill"), Box(Text(v, 12, 800, BG), d="h", pad=(2, 6), fill=c, r=4), gap=8, w="fill", h=28) for p, n, v, c in
                    [("CA", "Canto Brimdal", "8,4", ACC), ("MEI", "Mivel Davadal", "7,6", ACC), ("LD", "Brubassu Pevel", "5,6", RED)]], gap=2)
    eff = row(stat("Torcida", "▲ 4", None, ACC), stat("Diretoria", "▲ 2", None, ACC), gap=8, w="fill")
    return screen_m("Início", "Fim de jogo", head, label("Notas"), notes, eff, cta=("Continuar", "próximo: Grêmio Maxi · 14/01"))


@scr("129-c-fim-temporada")
def c_fim_temporada():
    head = card(row(col(label("Temporada 2027 encerrada", ACC), Text("Acesso à Série C!", 24, 800), M("3º na Série D", 12), gap=4), hsp(), stat("Série D", "3º", "acesso", ACC, w=120), stat("Estadual", "Vice", "", AMBER, w=120), gap=10, w="fill", align="center"), pad=16, fill=SURF2, accent=dim(ACC, .4))
    goals = card(*[row(Shape("circle", 9, 9, c), T(m, 13, w="fill"), Text(r, 12, 700, c), w="fill") for m, r, c in [("Estadual: semifinal", "cumprida", ACC), ("Série D: 1ª fase", "superada", ACC), ("Folha ≤ R$ 400 mil", "falhou", RED_T)]],
                 kv("Reputação", "1,7 → 2,9", ACC), title="Metas", gap=8, w="fill", pad=14)
    nxt = card(*[kv(k, v) for k, v in [("Contratos que acabam", "5"), ("Aposentadorias", "Tivel (31)"), ("Orçamento 2028", "R$ 4,1 mi")]], title="Antes da próxima", gap=8, w="fill", pad=14)
    return screen_c("Início", head, row(goals, nxt, gap=14, w="fill", align="start"), title="Fim de temporada", adv="Começar 2028", gap=10)


@scr("229-m-fim-temporada")
def m_fim_temporada():
    head = mcard(label("Temporada 2027 encerrada", ACC), Text("Acesso à Série C!", 22, 800), row(chip("Série D 3º", ACC), chip("Estadual vice", AMBER), gap=6), gap=6, pad=14, fill=SURF2, accent=dim(ACC, .4))
    goals = mcard(*[row(Shape("circle", 9, 9, c), T(m, 13, w="fill"), Text(r, 12, 700, c), w="fill", h=26) for m, r, c in [("Estadual: semifinal", "cumprida", ACC), ("Série D: 1ª fase", "superada", ACC), ("Folha ≤ R$ 400 mil", "falhou", RED_T)]], gap=2)
    return screen_m("Início", "Fim de temporada", head, label("Metas"), goals, row(stat("Reputação", "2,9", "era 1,7", ACC), stat("Pontos", "+3", "de atributo", ACC), gap=8, w="fill"),
                    cta=("Começar 2028", "5 contratos acabam"))


@scr("130-c-demissao")
def c_demissao():
    m = modal_c(row(Abs(40, 40, [(0, 0, Shape("circle", 40, 40, dim(RED, .15), dim(RED, .5), 1.5)), (0, 9, Text("!", 18, 800, RED, w=40, align="c", h=22))]), col(label("Diretoria", RED_T), Text("Você foi demitido", 20, 800), gap=2), gap=12),
                M("Cinco derrotas seguidas e a confiança da diretoria abaixo de 20%.", 12), row(stat("Jogos", "24", "8V 4E 12D"), stat("Multa recebida", "R$ 67 mil"), stat("Reputação", "2,9 → 2,4", None, RED_T), gap=8, w="fill"),
                row(btn("Ver carreira", "ghost", size=12, h=30), hsp(), btn("Procurar clube", "pri", "Enter", size=12, h=30), gap=8, w="fill"), color=RED)
    return over_c(c_inicio(), m, "#000000b3")


@scr("230-m-demissao")
def m_demissao():
    return sheet_m(m_inicio(), row(label("Diretoria", RED_T), w="fill"), Text("Você foi demitido", 20, 800, w="fill"), M("Cinco derrotas seguidas e a confiança\nda diretoria abaixo de 20%.", 12, w="fill"),
                   row(stat("Multa", "R$ 67 mil"), stat("Reputação", "2,4", "era 2,9", RED_T), gap=8, w="fill"), row(mbtn("Ver carreira", "ghost"), mbtn("Procurar clube", "pri"), gap=8, w="fill"), dimc="#000000b3")


# alertas ao vivo
def goal_c(ours=True):
    acc = ACC if ours else AWAY
    who = ("Canto Brimdal", "18' · de cabeça · assistência de Brimnara") if ours else ("Rurim Nerora", "52' · chute de fora da área")
    m = modal_c(Text("GOL!" if ours else "GOL do União Zanto", 44 if ours else 30, 800, acc, w="fill", align="c"), score_line("1", "0" if ours else "1"),
                row(Abs(46, 42, [(0, 0, shirt(HOME if ours else AWAY, 42, "#fff" if ours else "#111", 2)), (0, 13, Text("9", 16, 800, "#fff" if ours else BG, w=46, align="c", h=20))]), col(B(who[0], 16), M(who[1], 12), gap=2), gap=12, w="fill", pad=12, fill=SURF2, r=10),
                countdown_c("o jogo continua em 3 s"),
                row(btn("Esperar", "ghost", "Esc", size=12, h=30), hsp(), btn("Substituir" if ours else "Ajustar tática", "sec", "T" if ours else "A", size=12, h=30), btn("Continuar", "pri", "Espaço", size=12, h=30), gap=8, w="fill"),
                color=acc, w=520)
    return over_c(live_c(), m)


def goal_m(ours=True):
    acc = ACC if ours else AWAY
    who = ("Canto Brimdal", "18' · de cabeça") if ours else ("Rurim Nerora", "52' · de fora da área")
    return sheet_m(live_m(), Text("GOL!" if ours else "GOL do União Zanto", 30 if ours else 22, 800, acc, w="fill", align="c"), score_line("1", "0" if ours else "1", 30),
                   row(B(who[0], 15), M(who[1], 12), gap=8, w="fill", justify="center"), countdown_c("continua em 3 s", MW - 28), row(mbtn("Esperar", "ghost"), mbtn("Continuar", "pri"), gap=8, w="fill"))


scr("133-c-ao-vivo-gol")(lambda: goal_c(True))
scr("133b-c-ao-vivo-gol-adversario")(lambda: goal_c(False))
scr("233-m-ao-vivo-gol")(lambda: goal_m(True))
scr("233b-m-ao-vivo-gol-adversario")(lambda: goal_m(False))


def pick_row(p, n, sub, right, on=False, size=13, h=None):
    return row(pos_chip(p), col(T(n, size, 600), M(sub, 11), gap=0, w="fill"), right, gap=10, w="fill", h=h, pad=(8, 10), fill=dim(ACC, .1) if on else SURF2, r=8, stroke=dim(ACC, .4) if on else None)


@scr("134-c-ao-vivo-lesao")
def c_ao_vivo_lesao():
    m = modal_c(row(Text("+", 22, 800, RED_T, w=20, align="c"), col(label("Lesão · 34'", RED_T), Text("Velres Mixi não pode continuar", 17, 800), M("previsão: 2 semanas fora", 12), gap=2), gap=12), paused(),
                pick_row("PE", "Gorlan Vixe", "mesma posição · 100% · 60", btn("Entrar", "pri", "Enter", size=12, h=28), True), pick_row("ATA", "Igor Sabre", "muda para 4-4-2 · 100% · 57", btn("Entrar", "sec", size=12, h=28)),
                row(btn("Decidir depois (fica com 10)", "ghost", "Esc", size=12, h=30), hsp(), btn("Ver todo o banco", "sec", "T", size=12, h=30), gap=8, w="fill"), color=RED)
    return over_c(live_c(), m)


@scr("234-m-ao-vivo-lesao")
def m_ao_vivo_lesao():
    return sheet_m(live_m(), row(label("Lesão · 34'", RED_T), hsp(), chip("⏸ pausado", AMBER), w="fill"), Text("Velres Mixi não pode continuar", 16, 800, w="fill"),
                   pick_row("PE", "Gorlan Vixe", "mesma posição · 100% · 60", btn("Entrar", "pri", size=12, h=44), True), pick_row("ATA", "Igor Sabre", "muda para 4-4-2 · 100% · 57", btn("Entrar", "sec", size=12, h=44)),
                   row(mbtn("Decidir depois", "ghost"), mbtn("Ver banco"), gap=8, w="fill"))


@scr("135-c-ao-vivo-penalti")
def c_ao_vivo_penalti():
    rows = [pick_row(p, n, s_, Text(str(i + 1), 12, 700, MUTED), on) for i, (p, n, s_, on) in enumerate([("CA", "Canto Brimdal", "1º da ordem · 95% · 61", True), ("MEI", "Mivel Davadal", "2º da ordem · 100% · 63", False), ("MC", "Dassu Rilura", "3º da ordem · 80% · 62", False)])]
    m = modal_c(row(label("Pênalti · 57'", ACC), hsp(), w="fill"), Text("Pênalti para o Grêmio Bagadal!", 18, 800), countdown_c("bate o 1º da ordem em 5 s"), label("Quem bate? · teclas 1 2 3"), *rows,
                row(hsp(), btn("Esperar", "ghost", "Esc", size=12, h=30), btn("Cobrar", "pri", "Enter", size=12, h=30), gap=8, w="fill"), color=ACC)
    return over_c(live_c(), m)


@scr("235-m-ao-vivo-penalti")
def m_ao_vivo_penalti():
    return sheet_m(live_m(), row(label("Pênalti · 57'", ACC), hsp(), w="fill"), Text("Pênalti para o Bagadal!", 17, 800, w="fill"), countdown_c("bate o 1º em 5 s", MW - 28),
                   *[pick_row(p, n, s_, Text("●" if on else "○", 14, 700, ACC if on else MUTED), on, h=52) for p, n, s_, on in [("CA", "Canto Brimdal", "1º · 95% · 61", True), ("MEI", "Mivel Davadal", "2º · 100% · 63", False)]],
                   row(mbtn("Esperar", "ghost"), mbtn("Cobrar", "pri"), gap=8, w="fill"))


EXP_OPTS = [("Manter a formação", "4-3-2 · Brimnara recua", False), ("Recompor a defesa", "Sai Mivel, entra Henrique · 4-4-1", True), ("Ir para o ataque", "3-4-3 arriscado", False)]


@scr("136-c-ao-vivo-expulsao")
def c_ao_vivo_expulsao():
    rows = [row(Text("●" if on else "○", 14, 700, ACC if on else MUTED), col(T(n, 13, 600), M(s_, 11), gap=0, w="fill"), chip("sugerido", ACC) if on else None, Text(str(i + 1), 12, 700, MUTED), gap=10, w="fill", pad=(8, 10),
                fill=dim(ACC, .1) if on else SURF2, r=8, stroke=dim(ACC, .4) if on else None) for i, (n, s_, on) in enumerate(EXP_OPTS)]
    m = modal_c(row(Shape("rect", 22, 30, RED, BG, 2, r=3), col(label("Expulsão · 62'", RED_T), Text("Tivel Rovelra (ZAG) expulso", 17, 800), gap=2), gap=12), paused(), *rows,
                row(btn("Decidir depois", "ghost", "Esc", size=12, h=30), hsp(), btn("Abrir tática", "sec", "A", size=12, h=30), btn("Aplicar", "pri", "Enter", size=12, h=30), gap=8, w="fill"), color=RED)
    return over_c(live_c(), m)


@scr("236-m-ao-vivo-expulsao")
def m_ao_vivo_expulsao():
    rows = [row(Text("●" if on else "○", 14, 700, ACC if on else MUTED), col(T(n, 13, 600), M(s_, 11), gap=0, w="fill"), gap=10, w="fill", h=52, pad=(0, 12), fill=dim(ACC, .1) if on else SURF, r=8, stroke=dim(ACC, .4) if on else BORDER) for n, s_, on in EXP_OPTS]
    return sheet_m(live_m(), row(label("Expulsão · 62'", RED_T), hsp(), chip("⏸ pausado", AMBER), w="fill"), Text("Tivel Rovelra (ZAG) expulso", 16, 800, w="fill"), *rows, row(mbtn("Depois", "ghost"), mbtn("Aplicar", "pri"), gap=8, w="fill"))


# gaveta "Editar time" no compacto: 620 px à direita, sob o placar; minicampo com nome, condição e força
def drawer_c(tab, body):
    d = Box(row(label("Editar time · pausado", ACC), hsp(), btn("Fechar", "ghost", "Esc", size=11, h=26), w="fill"), tabs(["Substituições", "Tática", "Funções"], tab), *body,
            d="v", w=620, h=CH - 60, pad=14, gap=10, fill=SURF, stroke=BORDER, r=10)
    return Abs(CW, CH, [(0, 0, live_c()), (0, 56, Shape("rect", CW, CH - 56, "#00000080")), (CW - 620 - 4, 56, d)])


@scr("137-c-ao-vivo-substituicao")
def c_ao_vivo_sub():
    mini = pitch_v(MINI_W, MINI_H, live_tokens({"Tivel": "pendurado"}))
    lst = col(table([("Entra no MC", 40, "l"), ("", None, "l"), ("For.", 34, "c")], [[pos_chip(p), T(n, 12, 600), force(f)] for p, n, f in [("MC", "Jonas Prado", 58), ("ZAG", "Henrique Lomba", 58), ("ATA", "Igor Sabre", 57)]], row_h=30),
              card(label("Fila de trocas"), row(chip("1", ACC, True), T("Dassu → Jonas", 12, 600), hsp(), Text("Desfazer", 12, 700, ACC), gap=6, w="fill"), M("entra na próxima bola parada", 11), gap=6, fill=SURF2, pad=10),
              row(stat("Trocas", "2 de 5"), stat("Janelas", "1 de 3"), gap=8, w="fill"), gap=10, w="fill")
    return drawer_c(0, [row(mini, lst, gap=12, w="fill", align="start")])


@scr("149-c-ao-vivo-sub-encaixe")
def c_ao_vivo_sub_encaixe():
    mini = pitch_v(MINI_W, MINI_H, live_tokens(fits={"Henrique": ("aceitavel", 15), "Mivel": ("boa", 10)}, lb="Henrique"))
    def who(n, enc):
        return col(T(n, 12, 600), enc, gap=2)
    lst = col(table([("", 40, "l"), ("Entra no MC · encaixe", None, "l"), ("For.", 34, "c")], [[pos_chip("MC"), who("Jonas Prado", M("Natural", 11)), force(58)], [pos_chip("VOL"), who("Faro Quintel", fit_chip("boa", 10)), force(50)],
                                                                                         [pos_chip("ATA"), who("Igor Sabre", fit_chip("ruim", 30)), force(40)]], sel=2, row_h=46),
              notice_box("Igor perde 30% como MC", "Jonas Prado é natural na vaga.", color=AMBER, mark="▲"), row(hsp(), btn("Pôr Jonas", "sec", size=12, h=28), gap=8, w="fill"), gap=10, w="fill")
    return drawer_c(0, [row(mini, lst, gap=12, w="fill", align="start")])


@scr("138-c-ao-vivo-tatica")
def c_ao_vivo_tatica():
    body = [col(label("Formação"), seg(["4-3-3", "4-4-2", "4-2-3-1", "3-5-2", "5-3-2"], 0, 11), gap=6), col(label("Postura · sem gastar janela"), seg(["Retranca", "Defensiva", "Equilibrada", "Ofensiva", "Ataque"], 3, 11, keys=list("QWERY")), gap=6),
            col(label("Estilo"), row(toggle_chip("Marcação alta"), toggle_chip("Toque curto", False), toggle_chip("Contra-ataque"), gap=6), gap=6),
            card(label("O que muda"), row(M("Ataque", 12, w=60), bar(.68, ACC, 200, 6), T("64 → 68", 12, 700, ACC), gap=10), row(M("Defesa", 12, w=60), bar(.6, AMBER, 200, 6), T("65 → 60", 12, 700, AMBER), gap=10), gap=8, fill=SURF2, pad=12),
            vsp(), row(btn("Voltar ao que estava", "ghost", size=12, h=30), hsp(), btn("Aplicar", "pri", "Enter", size=12, h=30), gap=8, w="fill")]
    return drawer_c(1, body)


@scr("176-c-ao-vivo-funcoes")
def c_ao_vivo_funcoes():
    def role(k, p, n, warn=False):
        return row(M(k, 12, w=80), pos_chip(p), T(n, 13, 600, w="fill", color=AMBER if warn else TEXT), Text("trocar ▾", 12, 600, ACC), gap=8, w="fill", h=38, pad=(0, 10), fill=dim(AMBER, .1) if warn else SURF2, r=8)
    pens = card(label("Ordem dos pênaltis"), *[row(Box(Text(str(i + 1), 11, 800, BG, w=8, align="c"), d="h", pad=(1, 4), fill=BLUE, r=8), pos_chip(p), T(n, 12, 600, w="fill"), M("⋮⋮", 12), gap=8, w="fill", h=26) for i, (p, n) in enumerate([("CA", "Canto Brimdal"), ("MEI", "Mivel Davadal"), ("MC", "Jonas Prado")])],
                gap=4, fill=SURF2, pad=10)
    body = [M("Valem na hora e não gastam janela.", 12), role("Capitão", "ZAG", "Tivel Rovelra"), role("Faltas", "MC", "Jonas Prado"), role("Escanteios", "PE", "Gorlan Vixe ⚠", True), pens]
    return drawer_c(2, body)


# celular: o mesmo campo da 63 com os 11 titulares do jogo (nome, condição e força) e a folha de quem entra
def m_live_field(**k):
    field = pitch_v(MW - 24, 420, live_tokens(s_=28, tw=74, **k))
    score = row(crest(HOME, "#fff", 24, "GB"), B("2 × 1", 18), crest(AWAY, "#111", 24, "UZ"), hsp(), Text("71'", 15, 800, ACC), chip("⏸ editar time", AMBER), gap=10, w=MW, h=52, pad=(0, 14), fill=SURF, sides="b", stroke=BORDER)
    return Box(score, Box(seg(["Substituições", "Tática", "Funções"], 0, 12), field, d="v", w=MW, pad=12, gap=10), d="v", w=MW, h=MH)


@scr("237-m-ao-vivo-substituicao")
def m_ao_vivo_sub():
    return sheet_m(m_live_field(status={"Tivel": "pendurado"}), row(B("Trocar Dassu (MC)", 15), hsp(), Text("58% · 62", 12, 700, RED_T), w="fill"),
                   *[row(pos_chip(p), T(n, 14, 600, w="fill"), M("100%", 12), force(f), btn("Entrar", "sec", size=12, h=44), gap=8, w="fill") for p, n, f in [("MC", "Jonas Prado", 58), ("ZAG", "Henrique Lomba", 58)]],
                   M("Entra na próxima bola parada · trocas 2 de 5", 12, w="fill"), dimc="#00000066")


@scr("249-m-ao-vivo-sub-encaixe")
def m_ao_vivo_sub_encaixe():
    return sheet_m(m_live_field(fits={"Henrique": ("aceitavel", 15), "Mivel": ("boa", 10)}, lb="Henrique"), row(B("Trocar Dassu (MC)", 15), hsp(), Text("58% · 62", 12, 700, RED_T), w="fill"),
                   *[row(pos_chip(p), col(T(n, 14, 600), enc, gap=2, w="fill"), force(f), btn("Entrar", "pri" if i == 0 else "sec", size=12, h=44), gap=8, w="fill") for i, (p, n, enc, f) in
                     enumerate([("MC", "Jonas Prado", M("Natural", 11), 58), ("ATA", "Igor Sabre", fit_chip("ruim", 30), 40)])], dimc="#00000066")


@scr("238-m-ao-vivo-tatica")
def m_ao_vivo_tatica():
    return sheet_m(live_m(), row(B("Tática ao vivo", 15), hsp(), M("sem gastar janela", 11), w="fill"), seg(["4-3-3", "4-4-2", "4-2-3-1"], 0, 12),
                   row(*[Box(Text(p, 12, 700 if i == 3 else 500, BG if i == 3 else MUTED), d="h", h=44, pad=(0, 10), fill=ACC if i == 3 else SURF, r=8, align="center", stroke=None if i == 3 else BORDER) for i, p in enumerate(["Retr.", "Def.", "Equil.", "Ofens.", "Ataq."])], gap=4),
                   card(row(M("Ataque", 12, w=60), bar(.68, ACC, 170, 6), T("64 → 68", 12, 700, ACC), gap=8), row(M("Defesa", 12, w=60), bar(.6, AMBER, 170, 6), T("65 → 60", 12, 700, AMBER), gap=8), gap=8, fill=SURF, pad=12),
                   row(mbtn("Voltar", "ghost"), mbtn("Aplicar", "pri"), gap=8, w="fill"))


@scr("276-m-ao-vivo-funcoes")
def m_ao_vivo_funcoes():
    rows = [row(M(k, 12, w=80), T(n, 14, 600, w="fill", color=AMBER if w_ else TEXT), Text("trocar ▾", 12, 600, ACC), gap=8, w="fill", h=48, pad=(0, 12), fill=dim(AMBER, .1) if w_ else SURF, r=8, stroke=None if w_ else BORDER)
            for k, n, w_ in [("Capitão", "Tivel Rovelra", False), ("Faltas", "Jonas Prado", False), ("Escanteios", "Gorlan Vixe ⚠", True), ("Pênaltis", "Canto, Mivel, Jonas", False)]]
    return sheet_m(live_m(), row(B("Funções", 15), hsp(), M("valem na hora", 11), w="fill"), *rows)


@scr("139-c-ao-vivo-avisos")
def c_ao_vivo_avisos():
    strip = Box(row(Box(Text("FÍSICO", 11, 800, BG), d="h", pad=(1, 6), fill=AMBER, r=4), T("Dassu Rilura (MC) cansado · 58%", 12, 700), hsp(), btn("Trocar", "sec", "T", size=11, h=26), M("+3 · Tab", 11), Text("✕", 12, 700, MUTED), gap=8, w="fill"),
                d="v", w=CW - 32, pad=(6, 10), fill=SURF2, stroke=dim(AMBER, .5), r=8)
    return Abs(CW, CH, [(0, 0, live_c()), (16, 60, strip)])


@scr("139b-c-ao-vivo-aviso-sugestao")
def c_ao_vivo_aviso_sugestao():
    strip = Box(row(Box(Text("FÍSICO", 11, 800, BG), d="h", pad=(1, 6), fill=AMBER, r=4), T("Dassu (MC) 58%", 12, 700), Text("Auxiliar:", 12, 700, ACC), M("Jonas entra no MC", 12), hsp(), btn("Trocar", "pri", "T", size=11, h=26), btn("Ver opções", "ghost", size=11, h=26), Text("✕", 12, 700, MUTED), gap=8, w="fill"),
                d="v", w=CW - 32, pad=(6, 10), fill=SURF2, stroke=dim(AMBER, .5), r=8)
    return Abs(CW, CH, [(0, 0, live_c()), (16, 60, strip)])


@scr("239b-m-ao-vivo-aviso-sugestao")
def m_ao_vivo_aviso_sugestao():
    # a faixa da 64 com a sugestão do auxiliar: Trocar põe na fila num toque
    n = Box(row(Box(Text("FÍSICO", 11, 800, BG), d="h", pad=(1, 6), fill=AMBER, r=4), T("Dassu 58%", 12, 600, w="fill"), btn("Trocar", "pri", size=12, h=36), gap=8, w="fill"), M("Auxiliar: Jonas Prado entra no MC (natural)", 11),
            d="v", gap=6, w=MW - 24, pad=(8, 10), fill=SURF2, stroke=dim(AMBER, .5), r=8)
    return Abs(MW, MH, [(0, 0, live_m()), (12, 62, n)])


@scr("174-c-ao-vivo-penaltis")
def c_ao_vivo_penaltis():
    def team(c, cs, t, marks, total):
        return row(crest(c, cs, 30, t), row(*[kick(k, 22) for k in marks], gap=8), hsp(), Text(str(total), 26, 800), gap=12, w="fill")
    m = modal_c(row(label("Disputa de pênaltis · 2 × 2", ACC), hsp(), M("5ª cobrança", 12), w="fill"), team(HOME, "#fff", "GB", ["ok", "ok", "x", "ok", "next"], 3), team(AWAY, "#111", "UZ", ["ok", "x", "ok", "ok", "ok"], 4),
                Box(row(B("Brimnara Josedal precisa marcar", 14), hsp(), Text("100% · 57", 12, 700, ACC), gap=8, w="fill"), M("Se perder, o União Zanto passa.", 12), d="v", gap=4, w="fill", pad=12, fill=dim(AMBER, .1), stroke=dim(AMBER, .4), r=8),
                countdown_c("bate em 2 s"), row(hsp(), btn("Pular para o fim", "ghost", "S", size=12, h=30), btn("Cobrar", "pri", "Espaço", size=12, h=30), gap=8, w="fill"), color=ACC)
    return over_c(live_c(), m)


@scr("274-m-ao-vivo-penaltis")
def m_ao_vivo_penaltis():
    def team(c, cs, t, marks, total):
        return row(crest(c, cs, 26, t), row(*[kick(k, 22) for k in marks], gap=6), hsp(), Text(str(total), 22, 800), gap=8, w="fill")
    return sheet_m(live_m(), row(label("Pênaltis · 2 × 2", ACC), hsp(), M("5ª cobrança", 12), w="fill"), team(HOME, "#fff", "GB", ["ok", "ok", "x", "ok", "next"], 3), team(AWAY, "#111", "UZ", ["ok", "x", "ok", "ok", "ok"], 4),
                   mcard(B("Brimnara precisa marcar", 14), M("100% · 57 · se perder, o Zanto passa", 12), gap=2, fill=dim(AMBER, .1), accent=dim(AMBER, .4)), row(mbtn("Pular", "ghost"), mbtn("Cobrar", "pri"), gap=8, w="fill"))


@scr("175-c-ao-vivo-var")
def c_ao_vivo_var():
    m = modal_c(row(label("Revisão do VAR · 63'", BLUE), hsp(), M("até 20 s", 11), w="fill"), Text("Gol do Bagadal em revisão", 18, 800), var_scene(480, 120),
                row(card(label("Se confirmar"), B("2 × 0", 15, ACC), gap=3, pad=10, fill=SURF2), card(label("Se anular"), B("Segue 1 × 0", 15), gap=3, pad=10, fill=SURF2), gap=8, w="fill"),
                countdown_c("o árbitro decide · você só acompanha", frac=.45), row(hsp(), btn("Esperar", "sec", "Esc", size=12, h=30), w="fill"), color=BLUE)
    return over_c(live_c(), m)


@scr("275-m-ao-vivo-var")
def m_ao_vivo_var():
    return sheet_m(live_m(), row(label("VAR · 63'", BLUE), hsp(), M("até 20 s", 11), w="fill"), Text("Gol do Bagadal em revisão", 16, 800, w="fill"), var_scene(MW - 28, 110, "linha do impedimento"),
                   row(stat("Confirma", "2 × 0", None, ACC), stat("Anula", "1 × 0"), gap=8, w="fill"), countdown_c("o árbitro decide", MW - 28, .45))


@scr("175b-c-ao-vivo-var-decisao")
def c_ao_vivo_var_decisao():
    strip = Box(row(Box(Text("VAR", 11, 800, BG), d="h", pad=(1, 6), fill=BLUE, r=4), T("Gol anulado: Canto estava impedido", 12, 700), M("tiro livre para o Zanto", 11), hsp(), M("some em 6 s", 11), Text("✕", 12, 700, MUTED), gap=8, w="fill"),
                d="v", w=CW - 32, pad=(6, 10), fill=SURF2, stroke=dim(BLUE, .5), r=8)
    return Abs(CW, CH, [(0, 0, live_c()), (16, 60, strip)])


@scr("275b-m-ao-vivo-var-decisao")
def m_ao_vivo_var_decisao():
    n = Box(row(Box(Text("VAR", 11, 800, BG), d="h", pad=(1, 6), fill=BLUE, r=4), T("Gol anulado: impedimento", 12, 600, w="fill"), Text("✕", 12, 700, MUTED), gap=8, w="fill"), d="v", w=MW - 24, pad=(8, 10), fill=SURF2, stroke=dim(BLUE, .5), r=8)
    return Abs(MW, MH, [(0, 0, live_m()), (12, 62, n)])


# ---- 170-173 e 170b-173b: confirmações no compacto (modal) e no celular (folha), do mesmo texto
import textwrap


def wrap_m(t, n=50):
    """Quebra o texto para a largura do celular (o gerador não quebra linha sozinho); bullets seguem recuados."""
    out = []
    for ln in t.split("\n"):
        ind = "  " if ln.startswith("· ") else ""
        out += textwrap.wrap(ln, n, subsequent_indent=ind) or [""]
    return "\n".join(out)


# as 70 a 73 resumidas no molde do CONF (no compacto e no celular os ajustes de valor ficam no −/+ dos termos)
CONF_BASE = {
    "70-confirmar-renovar": ("Renovar contrato", "Renovar com Madores Fine (GOL)?", "19 anos · força 58 · contrato atual acaba em 31/12/2027",
        [("Salário", "R$ 14,7 mil/mês", "pediu isso · hoje R$ 10 mil", TEXT), ("Duração", "2 anos", "até 31/12/2029", TEXT), ("Chance", "Alta", "folha a 97% do teto", ACC)],
        None, "Se ele recusar, só volta a negociar daqui a 30 dias.", ACC, [("Cancelar", "ghost", "Esc"), None, ("Renovar · R$ 14,7 mil/mês", "pri", "Enter")]),
    "71-confirmar-demissao": ("Carreira", "Pedir demissão do Grêmio Bagadal?", "Você sai hoje e fica sem clube.",
        [("Multa", "R$ 67,6 mil", "sai do seu bolso", RED_T), ("Reputação", "1,7 → 1,5", "saída no meio do contrato", RED_T), ("Salário", "R$ 0", "até achar outro clube", TEXT)],
        ("O que acontece depois", "· Novas propostas chegam pela Caixa conforme a sua reputação.\n· Não dá para desfazer."), None, RED,
        [("Cancelar", "ghost", "Esc"), None, ("Pedir demissão · R$ 67,6 mil", "danger", None)]),
    "72-confirmar-emprestimo": ("Empréstimo bancário", "Pegar R$ 690 mil emprestados?", "Juros de 24% ao ano · 12 parcelas",
        [("Entra no saldo", "R$ 690 mil", "hoje", ACC), ("Parcela", "R$ 71,3 mil", "por mês, a partir de 01/02", OUT_), ("Total", "R$ 855,6 mil", "R$ 165,6 mil de juros", TEXT)],
        None, "Atrasar parcela derruba a confiança da diretoria. Quitar antes não tem multa.", AMBER, [("Cancelar", "ghost", "Esc"), None, ("Pegar R$ 690 mil", "warn", "Enter")]),
    "73-confirmar-recusar-patrocinio": ("Patrocínio master", "Recusar a Pequi Telecom?", "R$ 40 mil/mês por 24 meses · a maior das ofertas",
        [("Deixa de ganhar", "R$ 960 mil", "no contrato inteiro", RED_T), ("Ofertas que ficam", "2", "melhor: R$ 28 mil/mês", TEXT)],
        ("Depois de recusar", "· A marca sai da Caixa e não volta nesta temporada.\n· Sem master até 16/01, a diretoria aceita a melhor."), None, RED,
        [("Cancelar", "ghost", "Esc"), None, ("Contrapropor", "sec", None), ("Recusar", "danger", None)]),
}
CONF_ALL = {**CONF_BASE, **{k: v[1:] for k, v in CONF.items()}}
# fundo de cada confirmação: (compacto, celular)
CONF_BG = {"70": (lambda: c_elenco(), lambda: m_elenco()), "71": (lambda: c_carreira(), lambda: m_carreira()), "72": (lambda: c_financas(), lambda: m_financas()),
           "73": (lambda: c_caixa(), lambda: m_caixa()), "70b": (lambda: c_elenco(), lambda: m_elenco()), "70c": (lambda: c_elenco(), lambda: m_elenco()),
           "71b": (lambda: c_caixa(), lambda: m_caixa()), "71c": (lambda: c_carreira(), lambda: m_carreira()), "71d": (lambda: c_inicio(), lambda: m_inicio()),
           "72b": (lambda: c_meu_clube(), lambda: m_meu_clube()), "73b": (lambda: c_financas(), lambda: m_financas())}


def conf_c(key):
    lbl, title, sub, kvs, note, warn, color, acts = CONF_ALL[key]
    body = [terms(*kvs), note_box(*note, color=color) if note else None, warn_line(warn) if warn else None]
    return over_c(CONF_BG[key.split("-")[0]][0](), confirm_modal(lbl, title, sub, *[b_ for b_ in body if b_], color=color, actions=conf_actions(acts, 12, 30), w=600))


def conf_m(key):
    lbl, title, sub, kvs, note, warn, color, acts = CONF_ALL[key]
    tc = RED_T if color == RED else color
    tl = [row(M(k, 12, w=118), col(B(v, 14, c), M(s_, 11) if s_ else None, gap=0, w="fill"), gap=8, w="fill") for k, v, s_, c in kvs]
    kids = [label(lbl, tc), Text(wrap_m(title, 32), 17, 800, w="fill"), M(wrap_m(sub, 50), 12, w="fill"), mcard(*tl, gap=8, fill=SURF)]
    if note:
        kids.append(Box(M(wrap_m(note[1], 48), 12), d="v", w="fill", pad=(8, 10), fill=dim(color, .08), stroke=dim(color, .35), r=8))
    if warn:
        kids.append(Box(M(wrap_m(warn, 48), 12), d="v", w="fill", pad=(8, 10), fill=dim(AMBER, .1), stroke=dim(AMBER, .35), r=8))
    a = [x for x in acts if x]
    main = btn(a[-1][0], a[-1][1], size=13, h=44, w="fill")
    rest = [mbtn(x[0], x[1]) for x in a[:-1]]
    # a ação principal sempre na largura toda (o verbo com o valor não cabe em meia largura); as outras embaixo
    kids += [main, row(*rest, gap=8, w="fill")]
    return sheet_m(CONF_BG[key.split("-")[0]][1](), *[Box(k_, d="v", w="fill") if i < 3 else k_ for i, k_ in enumerate(kids)], gap=8)


for _k in CONF_ALL:
    scr("1" + _k.replace("-", "-c-", 1))(lambda _k=_k: conf_c(_k))
    scr("2" + _k.replace("-", "-m-", 1))(lambda _k=_k: conf_m(_k))


# ---- 104b/204b Caixa: ofertas de patrocínio por cota
@scr("104b-c-caixa-ofertas-patrocinio")
def c_caixa_ofertas():
    cotas = [("Master", "3 ofertas · melhor R$ 40 mil", True), ("Material esportivo", "2 ofertas · R$ 20 mil", False), ("Secundária", "4 ofertas · R$ 7,5 mil", False)]
    lst = card(*[Box(T(n, 13, 600), M(sb, 11), d="v", gap=3, w="fill", pad=10, fill=SURF2 if on else None, stroke=dim(ACC, .5) if on else None, r=8, sides=None if on else "b") for n, sb, on in cotas],
               vsp(), M("Uma linha por cota.", 11), w=250, h="fill", gap=4, pad=12)
    det = card(row(chip("PATROCÍNIO MASTER", AMBER), M("escolha uma · até 16/01", 12), gap=10), *[patro_offer(*o) for o in PATRO_OFFERS], h="fill", gap=10, pad=14)
    return screen_c("Caixa", row(lst, det, gap=12, w="fill", h="fill"), title="Caixa de entrada", gap=10)


@scr("204b-m-caixa-ofertas-patrocinio")
def m_caixa_ofertas():
    def off(ini, c, marca, val, total, dur, bonus, best=False, sel=False):
        return mcard(row(Box(Text(ini, 13, 800, "#fff", w=24, align="c"), d="h", pad=(8, 5), fill=c, r=8), col(B(marca, 14), M(f"{total} · bônus {bonus}", 11), gap=0, w="fill"), B(val.replace("/mês", ""), 14, ACC if best else TEXT), gap=10, w="fill"),
                     chip("melhor da cota", ACC) if best else None, row(mbtn("Recusar", "ghost"), mbtn("Aceitar", "pri" if sel else "sec"), gap=8, w="fill"), gap=8, accent=dim(ACC, .5) if sel else None)
    return screen_m("Caixa", "Patrocínio master", back_m("Caixa"), M("3 ofertas · 24 meses · por mês · até 16/01", 12), *[off(*o) for o in PATRO_OFFERS],
                    M(wrap_m("Aceitar uma fecha a cota: as outras saem da Caixa. Contrapropor fica no ⋯ de cada oferta.", 50), 11))


# ---- 141/241 proposta, 142/242 busca, 143 atalhos (só compacto), 180/280 comparar
@scr("141-c-proposta-contratacao")
def c_proposta():
    return over_c(c_contratacoes(), proposta_modal())


@scr("241-m-proposta-contratacao")
def m_proposta():
    def stp(k, v, sub):
        return mcard(row(label(k), hsp(), M(sub, 11), w="fill"), row(btn("−", "sec", size=15, h=44, w=52), Text(v, 16, 800, w="fill", align="c"), btn("+", "sec", size=15, h=44, w=52), gap=8, w="fill"), gap=6)
    return sheet_m(m_contratacoes(), row(pos_chip("ZAG"), col(B("Propor a Mozerim Gorseres", 15), M("20 anos · força 71 · EC Bruquassu", 11), gap=0), gap=10, w="fill"),
                   stp("Ao clube", "R$ 480 mil", "à vista"), stp("Ao jogador", "R$ 18 mil/mês", "3 anos"),
                   row(label("Chance de aceitar"), hsp(), T("clube alta · jogador média", 11, 700), w="fill"), bar(.62, ACC, MW - 28, 6), M("Folha vai a 100% do teto · chega em 05/01", 11, w="fill"),
                   row(mbtn("Cancelar", "ghost"), mbtn("Enviar proposta", "pri"), gap=8, w="fill"))


@scr("142-c-busca")
def c_busca():
    pal = busca_paleta()
    nw, _ = size_of(pal)
    return Abs(CW, CH, [(0, 0, c_inicio()), (0, 0, Shape("rect", CW, CH, "#000000a6")), ((CW - nw) / 2, 70, pal)])


@scr("242-m-busca")
def m_busca():
    def res(ic, t, sub, sel=False):
        return row(ic, col(T(t, 14, 600), M(sub, 11), gap=0, w="fill"), gap=12, w="fill", h=52, pad=(0, 12), r=8, fill=dim(ACC, .13) if sel else None)
    top = row(Box(icon("Buscar", MUTED, 18), Text("mozer", 15, 600), Box(w=2, h=18, fill=ACC), d="h", gap=8, w="fill", h=44, pad=(0, 12), align="center", stroke=ACC, sw=2, r=8, fill=BG), Text("Cancelar", 13, 600, ACC), gap=10, w="fill")
    return Box(top, label("Jogadores"), res(pos_chip("ZAG"), "Mozerim Gorseres", "EC Bruquassu · 20 anos · força 71", True), res(pos_chip("MEI"), "Mozer Talin", "Sem clube · 29 anos · força 58"),
               label("Clubes"), res(crest("#b91c1c", "#fff", 24, "MO"), "Mozerra FC", "Série C"), label("Telas"), res(icon("Contratações"), "Contratações", "abrir a tela"),
               d="v", w=MW, h=MH, pad=(14, 12), gap=8)


@scr("143-c-atalhos")
def c_atalhos():
    def sc(k, t):
        return row(kbd(k), M(t, 12), gap=8)

    def grp(n, *items):
        return col(label(n), *items, gap=7, w="fill")
    flat = [(n, k) for g, items in NAV for n, k in items]
    nav = grp("Telas", *[sc(k, n) for n, k in flat[:9]])
    nav2 = grp("", *[sc(k, n) for n, k in flat[9:]])
    act = grp("Ações", sc("Espaço", "botão principal"), sc("D", "+1 dia"), sc("F5", "salvar"), sc("Ctrl+K", "buscar"), sc("Esc", "voltar ou fechar"), sc("X", "comparar"), sc("Ctrl+Q", "sair ao título"))
    live = grp("Ao vivo", sc("Q W E R Y", "postura"), sc("Espaço", "pausar"), sc("1 2 3", "velocidade"), sc("T", "substituir"), sc("F", "formações"), sc("S", "pular ao fim"), sc("Tab", "avisos"))
    m = modal_c(row(Text("Atalhos", 20, 800), hsp(), kbd("Esc"), w="fill"), row(nav, nav2, act, live, gap=18, w="fill", align="start"),
                Box(M("Com um modal aberto, só os atalhos dele valem. Troque as teclas em Configurações › Atalhos.", 12), d="v", w="fill", pad=10, fill=SURF2, r=8), w=900, gap=14)
    return over_c(c_inicio(), m)


@scr("180-c-comparar")
def c_comparar():
    return over_c(c_elenco(), comparar_modal(w=900, lab=120, barw=90, row_h=26, empty_w=150, empty_h=330, pad=18))


@scr("280-m-comparar")
def m_comparar():
    ps = [("TR", "Timassu", 59, [14, 12, 9, 11, 8, 13, 10, 6]), ("MF", "Madores", 58, [12, 13, 11, 9, 10, 12, 9, 8])]
    attrs = ["Reflexos", "Posicionamento", "Saída do gol", "Jogo aéreo", "Velocidade", "Resistência", "Decisão", "Liderança"]

    def v(x, best, right=False):
        return Text((("▲ " if best and right else "") + str(x) + (" ▲" if best and not right else "")), 14, 800 if best else 600, ACC if best else TEXT, w=60, align="r" if right else "l")
    head = row(*[col(avatar(i, 40), B(n, 14), force(f), gap=4, align="center", w="fill") for i, n, f, _ in ps], gap=8, w="fill")
    rows = [row(v(a, a > b_), M(k, 12, w="fill", align="c"), v(b_, b_ > a, True), gap=6, w="fill", h=30, sides="b", stroke=SOFT) for k, a, b_ in zip(attrs, ps[0][3], ps[1][3])]
    money = [row(T(a, 13, 600, w=90), M(k, 12, w="fill", align="c"), T(b_, 13, 600, w=90, align="r"), gap=6, w="fill", h=30, sides="b", stroke=SOFT) for k, a, b_ in [("Valor", "R$ 1,1 mi", "R$ 900 mil"), ("Contrato", "2029", "2027")]]
    return screen_m("Elenco", "Comparar · 2 de 3", head, mcard(*money, *rows, gap=0, pad=(4, 12)), cta=("Adicionar o 3º", "X na ficha de um jogador"))


# ---- 183 troca de atalhos (só compacto)
@scr("183-c-config-atalhos")
def c_config_atalhos():
    def sc_row(act, key, st=None):
        if st == "capturando":
            k, right = Box(Text("Aperte a nova tecla…", 12, 700, ACC), d="h", pad=(4, 10), stroke=ACC, sw=2, r=6), M("Esc cancela", 11)
        elif st == "conflito":
            k, right = Box(Text("M", 12, 700, AMBER), d="h", pad=(2, 8), stroke=AMBER, r=4), Text("em conflito", 11, 700, AMBER)
        else:
            k, right = kbd(key), (Text("Trocar", 12, 600, ACC) if st != "fixo" else M("fixa", 11))
        return row(T(act, 13, w="fill"), k, Box(right, d="h", w=90, justify="end"), gap=10, w="fill", h=36, pad=(0, 10), r=6,
                   fill=dim(ACC, .08) if st == "capturando" else (dim(AMBER, .08) if st == "conflito" else None), sides=None if st else "b", stroke=SOFT if not st else None)
    left = card(Box(Text("Filtrar ação ou tecla", 12, 400, MUTED), d="h", w="fill", h=32, pad=(0, 12), align="center", stroke=BORDER, r=7, fill=BG),
                label("Telas"), sc_row("Início", "H"), sc_row("Caixa de entrada", "I"), sc_row("Elenco", "E"), sc_row("Contratações", "J", "conflito"),
                notice_box("M já abre Meu clube", "Trocar os dois: Contratações com M, Meu clube com J?", btn("Trocar", "sec", size=12, h=28), color=AMBER, mark="▲"),
                sc_row("Comparar jogadores", "X"), row(M("mostrando 5 de 16 telas", 11), hsp(), M("role ↓", 11), w="fill"), gap=6, w="fill", h="fill", pad=14)
    right = card(label("Ações"), sc_row("Avançar · botão principal", "Espaço", "fixo"), sc_row("Voltar ou fechar", "Esc", "fixo"), sc_row("+1 dia", "D", "capturando"), sc_row("Salvar", "F5"),
                 label("Ao vivo"), sc_row("Postura", "Q W E R Y"), sc_row("Substituir", "T"), sc_row("Fila de avisos", "Tab", "fixo"), gap=4, w=420, h="fill", pad=14)
    return screen_c("Mais", crumb_c("Configurações", "Atalhos do teclado"), row(left, right, gap=12, w="fill", h="fill", align="start"),
                    right=btn("Restaurar padrões", "ghost", size=12, h=30), gap=10)


# ---- 184-185b erros e carregamento do save
def autosave_err(w=400, short=False):
    return Box(row(Abs(22, 22, [(0, 0, Shape("circle", 22, 22, dim(RED, .2), RED, 1.5)), (0, 3, Text("!", 12, 800, RED_T, w=22, align="c", h=16))]),
                   col(T("O autosave falhou", 14, 700), M("Disco cheio" if short else "Disco cheio em ~/.local/share/uaifoot/saves", 12), gap=2, w="fill"), gap=10, w="fill"),
               Box(row(M("Último save bom", 12), hsp(), T("01/01 · 1 dia atrás", 12, 600), w="fill"), d="v", w="fill", pad=(8, 10), fill=SURF2, r=6),
               M("Avançar continua, mas o que houve depois de 01/01\nsó fica na memória até um save dar certo.", 12),
               row(btn("Salvar em outro lugar…", "ghost", size=12, h=44 if short else 30, w="fill" if short else None), hsp() if not short else None, btn("Tentar de novo", "pri", None if short else "F5", size=12, h=44 if short else 30, w="fill" if short else None), gap=8, w="fill"),
               d="v", w=w, pad=(12, 14), gap=10, fill=SURF3, stroke=dim(RED, .5), r=10, shadow=True)


@scr("184-c-erro-autosave")
def c_erro_autosave():
    e = autosave_err()
    _, eh = size_of(e)
    return Abs(CW, CH, [(0, 0, c_inicio()), (CW - 400 - 16, CH - eh - 16, e)])


@scr("284-m-erro-autosave")
def m_erro_autosave():
    # no celular fica no topo, sob a barra, até resolver (a área de baixo é do botão principal)
    return Abs(MW, MH, [(0, 0, m_inicio()), (10, 58, autosave_err(MW - 20, True))])


def load_err_modal(w):
    return confirm_modal("Saves", "Não deu para abrir o save", "Grêmio Bagadal · Série D · 02/01/2027",
                         Box(row(M("Motivo", 12, w=60), T("o arquivo está danificado (a conferência não bate)", 12, 600, w="fill"), gap=10, w="fill"), d="v", w="fill", pad=(10, 12), fill=dim(RED, .08), stroke=dim(RED, .35), r=8),
                         card(row(crest(HOME, "#fff", 32, "GB"), col(B("Cópia .bak", 14), M("01/01/2027 · 1 dia antes · confere", 12), gap=2, w="fill"), chip("íntegra", ACC), gap=10, w="fill"),
                              M("Abrir a cópia perde só o que aconteceu em 02/01.", 12), gap=10, fill=SURF2, pad=12),
                         color=RED, actions=(btn("Cancelar", "ghost", "Esc", size=12, h=30), btn("Abrir pasta", "ghost", size=12, h=30), hsp(), btn("Abrir a cópia .bak", "pri", "Enter", size=12, h=30)), w=w)


@scr("185-c-erro-carregar-save")
def c_erro_carregar():
    return over_c(c_saves(), load_err_modal(600))


@scr("285-m-erro-carregar-save")
def m_erro_carregar():
    return sheet_m(m_saves(), label("Saves", RED_T), Text("Não deu para abrir o save", 17, 800, w="fill"), M("Motivo: o arquivo está danificado\n(a conferência do conteúdo não bate).", 12, w="fill"),
                   mcard(row(B("Cópia .bak", 14), hsp(), chip("íntegra", ACC), w="fill"), M("01/01/2027 · perde só o dia 02/01", 12), gap=4),
                   mbtn("Abrir a cópia .bak", "pri"), mbtn("Cancelar", "ghost"))


def loading_box(w):
    steps = [("Lendo o save", "4,2 MB", "ok"), ("Conferindo o pack", "34 MB", "ok"), ("Montando o mundo", "830 clubes", "now"), ("Abrindo o Início", "", "todo")]

    def st(n, sub, s_):
        mark = {"ok": Text("✓", 13, 800, ACC, w=16, align="c"), "now": Shape("circle", 14, 14, None, ACC, 2), "todo": Shape("circle", 14, 14, None, BORDER, 1.5)}[s_]
        return row(Box(mark, d="h", w=18, justify="center"), T(n, 13, 600 if s_ != "todo" else 400, color=TEXT if s_ != "todo" else MUTED), M(sub, 12), gap=10, h=26)
    return Box(row(crest(HOME, "#fff", 40, "GB"), col(B("Abrindo Grêmio Bagadal", 16), M("Série D · 02/01/2027", 12), gap=2), gap=12), bar(.62, ACC, w - 44, 8), *[st(*x) for x in steps],
               row(M("Leva uns 3 s.", 12), hsp(), btn("Cancelar", "ghost", size=12, h=36), w="fill"), d="v", w=w, pad=22, gap=10, fill=SURF, stroke=BORDER, r=14, shadow=True)


@scr("185b-c-carregando-save")
def c_carregando():
    return over_c(c_titulo(), loading_box(460))


@scr("285b-m-carregando-save")
def m_carregando():
    b_ = loading_box(320)
    _, bh = size_of(b_)
    return Abs(MW, MH, [(0, 0, m_titulo()), (0, 0, Shape("rect", MW, MH, "#000000a6")), (20, (MH - bh) / 2, b_)])


# ---- 101 e 177-179: Novo jogo no compacto (mesmo conteúdo, moldura menor); 201 e 277-279 no celular
def wizard_c(step, title, sub, *content, next_lbl):
    def dot(i):
        if i < step:
            return Box(Text("✓", 12, 800, ACC, w=14, align="c"), d="h", pad=(4, 5), fill=dim(ACC, .18), r=12)
        return Box(Text(str(i + 1), 12, 800, BG if i == step else MUTED, w=14, align="c"), d="h", pad=(4, 5), fill=ACC if i == step else SURF3, r=12)
    stepper = row(label("Novo jogo", ACC), *[row(dot(i), Text(s_, 13, 700 if i == step else 500, TEXT if i <= step else MUTED), gap=8) for i, s_ in enumerate(NG_STEPS)], gap=26)
    wiz = Box(stepper, Box(w="fill", h=1, fill=BORDER), col(Text(title, 20, 800), M(sub, 12), gap=3), *content, vsp(),
              row(btn("Voltar", "ghost", "Esc", size=12, h=32), hsp(), M(f"Passo {step + 1} de 4", 12), btn(next_lbl, "pri", "Enter", size=12, h=32), gap=12, w="fill"),
              d="v", w=CW - 40, h=CH - 24, pad=(14, 22), gap=10, fill=SURF, stroke=BORDER, r=12, shadow=True)
    return Box(wiz, d="v", w=CW, h=CH, align="center", justify="center")


scr("101-c-novo-jogo")(lambda: novo_jogo(wizard_c))
scr("177-c-novo-jogo-tecnico")(lambda: novo_jogo_tecnico(wizard_c))
scr("178-c-novo-jogo-clube")(lambda: novo_jogo_clube(wizard_c))
scr("179-c-novo-jogo-resumo")(lambda: novo_jogo_resumo(wizard_c))


def wizard_m(step, title, sub, *content, next_lbl):
    prog = row(*[Box(w="fill", h=4, fill=ACC if i <= step else SURF3, r=2) for i in range(4)], gap=6, w="fill")
    return Box(row(label("Novo jogo", ACC), hsp(), M(f"{step + 1} de 4 · {NG_STEPS[step]}", 12), w="fill"), prog, col(Text(title, 20, 800), M(sub, 12), gap=3), *content, vsp(),
               row(mbtn("Voltar", "ghost", w=96), mbtn(next_lbl, "pri"), gap=8, w="fill"), d="v", w=MW, h=MH, pad=(14, 14), gap=12)


def ng_toggle(n, on=True):
    return row(Abs(34, 20, [(0, 0, Shape("rect", 34, 20, ACC if on else SURF3, r=10)), (16 if on else 2, 2, Shape("circle", 16, 16, "#ffffff"))]), T(n, 13, 600), gap=10, w="fill", h=36)


@scr("201-m-novo-jogo")
def m_novo_jogo():
    pack = mcard(row(Box(Text("BR", 13, 800, ACC, w=26, align="c"), d="h", pad=(8, 4), fill=dim(ACC, .15), r=8), col(B("Brasfoot BRA 2027", 14), M("830 clubes · 27.181 jogadores", 11), gap=0, w="fill"), chip("Válido", ACC), gap=10, w="fill"),
                 Text("Trocar pack…", 13, 600, ACC), gap=8)
    seed = col(label("Seed do mundo"), row(Box(Text("138904477", 14, 600), d="h", w="fill", h=44, pad=(0, 12), align="center", stroke=BORDER, r=8, fill=BG), mbtn("Sortear", w=96), gap=8, w="fill"), gap=6, w="fill")
    paises = col(label("Ligas simuladas"), row(chip("Brasil · 216 clubes", ACC), chip("Argental", MUTED), chip("+ 14", MUTED), gap=6), gap=6)
    comps = mcard(row(ng_toggle("Estaduais"), ng_toggle("Continentais"), gap=8, w="fill"), row(ng_toggle("Copas regionais"), ng_toggle("Seleções", False), gap=8, w="fill"), gap=0)
    return wizard_m(0, "Mundo", "O pack de dados e como o mundo é gerado.", pack, seed, paises, label("Competições"), comps, next_lbl="Próximo: técnico")


@scr("277-m-novo-jogo-tecnico")
def m_novo_jogo_tecnico():
    def attr(k, v_):
        d = v_ - 5
        return row(M(k, 12, w="fill"), btn("−", "sec", size=14, h=36, w=40, off=v_ <= 1), T(str(v_), 14, 800, w=22, align="c"), btn("+", "sec", size=14, h=36, w=40, off=v_ >= 20),
                   Text(f"{d:+d}".replace("-", "−") if d else "", 12, 800, ACC if d > 0 else RED_T, w=22, align="r"), gap=8, w="fill")
    ident = row(field_("Nome", "Samuel", focus=True), field_("Idade", "38", w=80, hint="18 a 80"), gap=10, w="fill", align="start")
    attrs = mcard(row(B("Atributos", 14), hsp(), chip("soma 30 de 30", ACC), w="fill"), *[attr(k, v_) for k, v_ in [("Tática", 7), ("Leitura de jogo", 5), ("Motivação", 6), ("Gestão de elenco", 4), ("Desenvolvimento", 4), ("Negociação", 4)]],
                  M("Cada um de 1 a 20; tire de um para pôr em outro.", 11), gap=4)
    return wizard_m(1, "Técnico", "Quem é você no mundo do UaiFoot.", ident, attrs, next_lbl="Próximo: clube")


@scr("278-m-novo-jogo-clube")
def m_novo_jogo_clube():
    diff = {"Fácil": ACC, "Médio": AMBER, "Difícil": RED}
    data = [("GB", HOME, "Grêmio Bagadal", "RR", 63, "Médio", True), ("SR", "#7c3aed", "Sociedade Ruvinto", "RR", 58, "Difícil", False), ("EB", "#16a34a", "EC Bruquassu", "GO", 66, "Fácil", False)]
    items = [mcard(row(crest(c, "#fff", 28, t), col(T(n, 14, 600), M(f"{u} · força {f}", 11), gap=0, w="fill"), chip(d, diff[d]), gap=10, w="fill"),
                   M("Meta: Estadual semifinal · 1º jogo 11/01", 11) if on else None, gap=6, fill=dim(ACC, .08) if on else SURF, accent=dim(ACC, .5) if on else None, pad=(8, 12)) for t, c, n, u, f, d, on in data]
    return wizard_m(2, "Clube", "Onde a carreira começa.", seg(["Escolher clube", "Sem clube"], 0, 12), seg(["A", "B", "C", "D", "Sem div."], 3, 12), *items, next_lbl="Próximo: resumo")


@scr("279-m-novo-jogo-resumo")
def m_novo_jogo_resumo():
    def blk(t, *kvs):
        return mcard(row(B(t, 14), hsp(), Text("Editar", 12, 600, ACC), w="fill"), *[kv(k, v_) for k, v_ in kvs], gap=6)
    return wizard_m(3, "Resumo", "Confira antes de gerar o mundo.", blk("Mundo", ("Pack", "Brasfoot BRA 2027"), ("Seed", "138904477")),
                    blk("Técnico", ("Nome", "Samuel · 38 anos"), ("Atributos", "Tática 7 · Motivação 6")), blk("Clube", ("Clube", "Grêmio Bagadal"), ("1º jogo", "11/01 · União Zanto")),
                    row(M("Autosave", 12), seg(["Dia", "Semana", "Desl."], 1, 12), gap=10), next_lbl="Começar")

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    flt = sys.argv[1] if len(sys.argv) > 1 else ""
    for k, f in SCREENS.items():
        if flt in k:
            root = f()
            render(root, W, H, f"{OUT}/{k}.svg")
            print("ok", k)

#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Mede o pulo e confere se uma fase 2D em texto dá para terminar.

  uv run level2d.py jump --speed 6 --height 3 --rise 0.35
  uv run level2d.py check level.txt --speed 6 --height 3 --rise 0.35 [--view side|top]

Medidas em tiles e segundos. --height é o topo do pulo; --rise, o tempo até lá; --fall multiplica a gravidade na descida.
Sinais do mapa: # sólido, - atravessável, ^ perigo, H escada, S início, E saída, o coletável, K chave, D porta, C checkpoint, . vazio.
Personagem de 1 tile, sem pulo duplo nem na parede. Sai com código 1 se a fase tem problema.
"""
import argparse
import math
import pathlib
import sys

SINAIS = set("#-^HSEoKDC. ")
DT = 1 / 120


def voo(a, dh):
    """Tempo no ar para pousar dh tiles acima (negativo: abaixo)."""
    if dh > a.altura:
        return None
    g = 2 * a.altura / a.subida**2
    return a.subida + math.sqrt(2 * (a.altura - dh) / (g * a.queda))


def pulo(a):
    g = 2 * a.altura / a.subida**2
    print(f"Gravidade: {g:.1f} tiles/s² subindo" + (f", {g * a.queda:.1f} descendo" if a.queda != 1 else ""))
    print(f"Velocidade inicial do pulo: {g * a.subida:.2f} tiles/s | tempo no ar: {voo(a, 0):.2f} s\n")
    print("Vão entre plataformas, em tiles vazios (conta pelo centro do corpo, então há uma folga)")
    print(f"{'Destino':18}{'máximo':>8}{'desafio 80%':>13}{'conforto 60%':>14}")
    for dh in sorted({int(a.altura), 2, 1, 0, -2, -4}, reverse=True):
        t = voo(a, dh)
        if t is None:
            continue
        d = a.velocidade * t
        nome = "mesma altura" if dh == 0 else f"{abs(dh)} tile(s) {'acima' if dh > 0 else 'abaixo'}"
        print(f"{nome:18}{d:8.1f}{d * .8:13.1f}{d * .6:14.1f}")
    return 0


class Fase:
    def __init__(self, texto, a, fator=1.0):
        linhas = [l.rstrip("\r\n") for l in texto.splitlines() if l.strip()]
        self.w, self.h = max(map(len, linhas), default=0), len(linhas)
        self.m = [l.ljust(self.w, ".") for l in linhas]
        self.a, self.vx = a, a.velocidade * fator
        self.g = 2 * a.altura / a.subida**2
        self.aberta = False
        self.cache = {}

    def c(self, x, y):
        if x < 0 or x >= self.w:
            return "#"
        if y < 0:
            return "."
        return self.m[y][x] if y < self.h else "~"

    def solido(self, x, y):
        s = self.c(x, y)
        return s == "#" or (s == "D" and not self.aberta)

    def apoio(self, x, y):
        return self.solido(x, y + 1) or self.c(x, y + 1) in "-H" or self.c(x, y) == "H"

    def simular(self, x0, y0, vx, vy, espera, beira=0):
        """Segue o centro do personagem, saindo do meio ou da beira do tile. Devolve (células tocadas, pouso ou None)."""
        x, y, t, vistos = x0 + .5 + beira, y0 + .5, 0.0, []
        while True:
            t += DT
            vy += self.g * (self.a.queda if vy > 0 else 1) * DT
            if t >= espera and vx:
                nx = x + vx * DT
                if not self.solido(int(nx // 1), int(y // 1)):
                    x = nx
            ny = y + vy * DT
            cx, cy, ncy = int(x // 1), int(y // 1), int(ny // 1)
            if vy < 0 and self.solido(cx, ncy):
                vy = 0
                continue
            if vy > 0:
                pe_antes, pe = y + .5, ny + .5
                lin = int(pe // 1)
                if self.solido(cx, lin) or (self.c(cx, lin) == "-" and pe_antes <= lin + 1e-9):
                    p = (cx, lin - 1)
                    vistos.append(p)
                    return vistos, None if self.c(*p) == "^" else p
            y, cy = ny, int(ny // 1)
            s = self.c(cx, cy)
            if s in "^~" or t > 20:
                return vistos, None
            if not vistos or vistos[-1] != (cx, cy):
                vistos.append((cx, cy))
            if s == "H" and t > .1:
                return vistos, (cx, cy)

    def lado(self, p):
        x, y = p
        chave = (p, self.aberta)
        if chave in self.cache:
            return self.cache[chave]
        tocou, vai = {p}, set()
        for dx in (-1, 1):
            q = (x + dx, y)
            if not self.solido(*q) and self.c(*q) != "^" and self.apoio(*q):
                vai.add(q)
        if self.c(x, y) == "H" or self.c(x, y + 1) == "H":
            for q in ((x, y - 1), (x, y + 1)):
                if not self.solido(*q) and self.c(*q) not in "^~" and (self.c(*q) == "H" or self.apoio(*q)):
                    vai.add(q)
        v0 = -self.g * self.a.subida
        for f in (1, .85, .7, .5, 0):
            for k in (1, .8, .6, .4, .2, 0):
                for s in ((1, -1) if k else (0,)):
                    for esp in ((0, .5, .9) if f else (0,)):
                        if not f and not k:
                            continue
                        for beira in ((0, .49 * s) if s and not esp else (0,)):
                            v, pouso = self.simular(x, y, s * k * self.vx, v0 * f, esp * self.a.subida, beira)
                            if f or pouso:
                                # quem morre no pulo não leva a moeda. A saída vale, porque a fase acaba nela
                                tocou.update(v if pouso else [q for q in v if self.c(*q) == "E"])
                            if pouso and pouso != p:
                                vai.add(pouso)
        self.cache[chave] = (tocou, vai)
        return self.cache[chave]

    def cima(self, p):
        x, y = p
        return {p}, {q for q in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)) if 0 <= q[1] < self.h and not self.solido(*q) and self.c(*q) != "^"}

    def explorar(self, inicio):
        passo = self.lado if self.a.vista == "side" else self.cima
        while True:
            vistos, tocou, viz, fila = {inicio}, set(), {}, [inicio]
            while fila:
                p = fila.pop()
                t, vai = passo(p)
                tocou |= t
                viz[p] = (t, vai)
                for q in vai - vistos:
                    vistos.add(q)
                    fila.append(q)
            if self.aberta or not any(self.c(*c) == "K" for c in tocou):
                return vistos, tocou, viz
            self.aberta = True


def achar(f, s):
    return [(x, y) for y in range(f.h) for x in range(f.w) if f.m[y][x] == s]


def local(p):
    return f"coluna {p[0] + 1}, linha {p[1] + 1}"


def conferir(a):
    try:
        texto = pathlib.Path(a.mapa).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as e:
        sys.exit(f"Erro: não li {a.mapa}: {e}")
    f = Fase(texto, a)
    estranhos = sorted({s for l in f.m for s in l} - SINAIS)
    if estranhos:
        sys.exit(f"Erro: sinais desconhecidos: {' '.join(estranhos)}. Use: {' '.join(sorted(SINAIS - {' '}))}")
    ini, fim = achar(f, "S"), achar(f, "E")
    if len(ini) != 1 or not fim:
        sys.exit(f"Erro: a fase precisa de um S (achei {len(ini)}) e pelo menos um E (achei {len(fim)}).")
    s = ini[0]
    if a.vista == "side":
        while not f.apoio(*s) and f.c(s[0], s[1] + 1) not in "^~":
            s = (s[0], s[1] + 1)
        if not f.apoio(*s):
            sys.exit("Erro: o início cai em perigo ou para fora do mapa.")
    vistos, tocou, viz = f.explorar(s)
    print(f"Mapa de {f.w}x{f.h}, vista {'de lado' if a.vista == 'side' else 'de cima'}")
    prob = 0
    saida = any(e in tocou for e in fim)
    print("Saída: " + ("alcançável" if saida else "NÃO ALCANÇÁVEL"))
    prob += not saida
    for s_, nome in (("o", "coletável"), ("K", "chave"), ("C", "checkpoint")):
        todos = achar(f, s_)
        falta = [p for p in todos if p not in tocou]
        if todos:
            print(f"{nome.capitalize()}: {len(todos) - len(falta)} de {len(todos)}" + (f". Fora de alcance: {'; '.join(map(local, falta))}" if falta else ""))
        prob += len(falta)
    if not saida and vistos:
        print("Até onde se chega: " + local(max(vistos, key=lambda p: p[0])) + " (ponto mais à direita)")
    if saida:
        bons = {p for p, (t, _) in viz.items() if any(e in t for e in fim)}
        mudou = True
        while mudou:
            novos = {p for p, (_, vai) in viz.items() if p not in bons and vai & bons}
            bons |= novos
            mudou = bool(novos)
        presos = sorted(vistos - bons)
        if presos:
            prob += 1
            print(f"Sem volta: de {len(presos)} ponto(s) não se chega à saída, por exemplo {local(presos[0])}. Reinício ali é obrigatório")
        if a.vista == "side":
            for fator, nome in ((.6, "confortável: basta 60% da velocidade"), (.8, "desafio: exige entre 60% e 80%"), (.95, "duro: exige entre 80% e 95%")):
                g = Fase(texto, a, fator)
                if any(e in g.explorar(s)[1] for e in fim):
                    print("Caminho até a saída " + nome)
                    if fator == .95:
                        prob += 1
                        print("Essa faixa é só para segredo e caminho opcional: encurte o vão obrigatório")
                    break
            else:
                prob += 1
                print("Caminho até a saída NO LIMITE: exige mais de 95% da velocidade")
    print("\nNenhum problema" if not prob else f"\n{prob} problema(s)")
    return 1 if prob else 0


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("acao", choices=["jump", "check"])
    p.add_argument("mapa", nargs="?")
    p.add_argument("--speed", dest="velocidade", type=float, default=6)
    p.add_argument("--height", dest="altura", type=float, default=3)
    p.add_argument("--rise", dest="subida", type=float, default=.35)
    p.add_argument("--fall", dest="queda", type=float, default=1)
    p.add_argument("--view", dest="vista", choices=["side", "top"], default="side")
    a = p.parse_args()
    for n in ("velocidade", "altura", "subida", "queda"):
        if not getattr(a, n) > 0 or not math.isfinite(getattr(a, n)):
            p.error(f"--{n} precisa ser maior que zero")
    if a.acao == "check" and not a.mapa:
        p.error("diga o arquivo do mapa")
    sys.exit(pulo(a) if a.acao == "jump" else conferir(a))


if __name__ == "__main__":
    main()

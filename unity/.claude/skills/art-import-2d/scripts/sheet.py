#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow>=11"]
# ///
"""Confere PNG de jogo 2D, monta folha de sprites e acha emenda em tile.

  uv run sheet.py check frames/*.png [--pixel] [--colors 32] [--palette palette.hex]
  uv run sheet.py build frames/*.png --output sheet.png [--columns 8] [--spacing 2] [--ms 100]
  uv run sheet.py seam tiles.png --tile 32

Não altera as imagens de entrada. Sai com código 1 se achar problema.
"""
import argparse
import glob
import json
import pathlib
import re
import sys

from PIL import Image


def ordem(p):
    return [int(x) if x.isdigit() else x.lower() for x in re.split(r"(\d+)", p.name)]


def abrir(nomes):
    # no Windows, o terminal entrega o * sem trocar pelos nomes
    nomes = [m for n in nomes for m in ([n] if pathlib.Path(n).exists() else sorted(glob.glob(n)) or [n])]
    arqs = sorted({pathlib.Path(n) for n in nomes}, key=ordem)
    fora = []
    for p in arqs:
        try:
            with Image.open(p) as im:
                im.load()
                fora.append((p, im.convert("RGBA"), im.mode in ("RGBA", "LA", "PA") or "transparency" in im.info))
        except (OSError, ValueError) as e:
            sys.exit(f"Erro: não abri {p}: {e}")
    if not fora:
        sys.exit("Erro: nenhuma imagem.")
    return fora


def grupo(p):
    return re.sub(r"[_-]?\d+$", "", p.stem)


def conferir(a):
    total, tamanhos, paleta = 0, {}, None
    if a.paleta:
        try:
            linhas = pathlib.Path(a.paleta).read_text(encoding="utf-8").split()
        except (OSError, UnicodeDecodeError) as e:
            sys.exit(f"Erro: não li a paleta {a.paleta}: {e}")
        paleta = {tuple(bytes.fromhex(m)) for x in linhas for m in re.findall(r"^#?([0-9a-fA-F]{6})$", x)}
        if not paleta:
            sys.exit(f"Erro: {a.paleta} não tem cores no formato RRGGBB, uma por linha.")
    for p, im, tem_alfa in abrir(a.imagens):
        prob, nota = [], ""
        alfa = im.getchannel("A")
        hist = alfa.histogram()
        meio = sum(hist[1:255])
        caixa = alfa.getbbox()
        if not caixa:
            prob.append("imagem vazia")
        elif not tem_alfa or hist[255] == im.width * im.height:
            nota = "sem transparência: certo só em tile cheio e fundo"
        elif caixa[0] == 0 or caixa[1] == 0 or caixa[2] == im.width or caixa[3] == im.height:
            prob.append("desenho encosta na borda")
        if a.pixel and meio:
            prob.append(f"{meio} pixel(s) meio transparentes")
        if a.cores:
            cores = im.getcolors(im.width * im.height) or []
            n = len({c[:3] for _, c in cores if c[3]})
            if n > a.cores:
                prob.append(f"{n} cores (limite {a.cores})")
        if paleta:
            fora = {c[:3] for _, c in im.getcolors(im.width * im.height) or [] if c[3]} - paleta
            if fora:
                prob.append(f"{len(fora)} cor(es) fora da paleta: " + " ".join("#%02x%02x%02x" % c for c in sorted(fora)[:5]))
        if not re.fullmatch(r"[a-z0-9_-]+", p.stem):
            prob.append("nome com espaço, acento ou maiúscula")
        tamanhos.setdefault((p.parent, grupo(p)), {}).setdefault(im.size, []).append(p.name)
        total += len(prob)
        print(f"{'ATENÇÃO' if prob else 'ok':8} {p.name}  {im.width}x{im.height}" + (f"  {'; '.join(prob)}" if prob else "") + (f"  ({nota})" if nota else ""))
    for (_, g), ts in tamanhos.items():
        if len(ts) > 1:
            total += 1
            print(f"ATENÇÃO  animação '{g}' com tamanhos diferentes: " + "; ".join(f"{w}x{h} em {', '.join(n[:3])}" for (w, h), n in ts.items()))
    print(f"\n{total} ponto(s) de atenção" if total else "\nTudo certo")
    return 1 if total else 0


def montar(a):
    ims = abrir(a.imagens)
    w, h = ims[0][1].size
    dif = [p.name for p, im, _ in ims if im.size != (w, h)]
    if dif:
        sys.exit(f"Erro: quadros precisam ter o mesmo tamanho ({w}x{h}). Diferentes: {', '.join(dif[:5])}")
    saida = pathlib.Path(a.saida)
    if saida.resolve() in {p.resolve() for p, _, _ in ims}:
        sys.exit("Erro: a saída é uma das imagens de entrada.")
    if saida.exists() and not a.trocar:
        sys.exit(f"Erro: {saida} já existe. Use --replace para substituir.")
    col = min(a.colunas or len(ims), len(ims))
    lin = -(-len(ims) // col)
    e = a.espaco
    folha = Image.new("RGBA", (col * w + (col + 1) * e, lin * h + (lin + 1) * e))
    quadros = []
    for i, (p, im, _) in enumerate(ims):
        x, y = e + (i % col) * (w + e), e + (i // col) * (h + e)
        folha.paste(im, (x, y))
        quadros.append({"nome": p.stem, "x": x, "y": y, "w": w, "h": h, "ms": a.ms})
    if max(folha.size) > 4096:
        print(f"Aviso: folha de {folha.width}x{folha.height}. Acima de 4096 falha em celular antigo")
    folha.save(saida)
    js = saida.with_suffix(".json")
    js.write_text(json.dumps({"imagem": saida.name, "largura": folha.width, "altura": folha.height, "espaco": e, "quadros": quadros}, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"{saida}: {len(ims)} quadros de {w}x{h}, {col} por linha, {folha.width}x{folha.height}\n{js}: posições e tempos")
    return 0


def costura(a):
    ruins = 0
    for p, im, _ in abrir(a.imagens):
        t = a.tile or im.width
        if im.width % t or im.height % t:
            sys.exit(f"Erro: {p.name} ({im.width}x{im.height}) não é múltiplo de {t}. A folha tem espaço entre tiles?")
        for j in range(im.height // t):
            for i in range(im.width // t):
                b = im.crop((i * t, j * t, i * t + t, j * t + t))
                if not b.getchannel("A").getbbox():
                    continue
                px = b.load()
                dif = lambda c, d: sum(abs(m - n) for m, n in zip(c, d))
                h = [sum(dif(px[x, y], px[(x + 1) % t, y]) for y in range(t)) / t for x in range(t)]
                v = [sum(dif(px[x, y], px[x, (y + 1) % t]) for x in range(t)) / t for y in range(t)]
                for lado, d in (("esquerda com direita", h), ("cima com baixo", v)):
                    if d[-1] > 24 and d[-1] > 1.5 * max(d[:-1], default=0):
                        ruins += 1
                        print(f"ATENÇÃO  {p.name} tile ({i},{j}): emenda visível, {lado}")
    print(f"\n{ruins} emenda(s) suspeita(s). Monte 3x3 e olhe" if ruins else "Nenhuma emenda suspeita")
    return 1 if ruins else 0


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    c = s.add_parser("check")
    c.add_argument("--pixel", action="store_true", help="exige borda dura")
    c.add_argument("--colors", dest="cores", type=int, help="máximo de cores por imagem")
    c.add_argument("--palette", dest="paleta", help="arquivo .hex, uma cor RRGGBB por linha")
    m = s.add_parser("build")
    m.add_argument("--output", dest="saida", required=True)
    m.add_argument("--columns", dest="colunas", type=int)
    m.add_argument("--spacing", dest="espaco", type=int, default=2)
    m.add_argument("--ms", type=int, default=100)
    m.add_argument("--replace", dest="trocar", action="store_true")
    u = s.add_parser("seam")
    u.add_argument("--tile", type=int)
    for x in (c, m, u):
        x.add_argument("imagens", nargs="+")
    a = p.parse_args()
    for n in ("cores", "colunas", "ms", "tile"):
        if getattr(a, n, None) is not None and getattr(a, n) < 1:
            p.error(f"--{n} precisa ser 1 ou mais")
    if getattr(a, "espaco", 0) < 0:
        p.error("--spacing não pode ser negativo")
    sys.exit({"check": conferir, "build": montar, "seam": costura}[a.acao](a))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow>=11", "numpy>=2"]
# ///
"""Uma folha para julgar a arte 3D: a tela do jogo em cinza, borrada, em três tons, pequena e só a força da cor, com medidas.

  uv run screens.py TELA.png --out .skills-jogo/evidence/folha.png
  uv run screens.py TELA.png --out folha.png --spot inimigo=820,410,60 --spot chao=700,600,60     compara o claro e o escuro de dois pontos
  uv run screens.py TELA.png --out folha.png --spot inimigo=... --spot torre=... --spot chao=... --against chao     compara cada um só com o chão

--spot é NOME=X,Y,TAMANHO, em pixels da tela, e a caixa deve caber dentro da peça. Use a tela do jogo rodando, na câmera do jogo. Daltonismo e contraste de cores: color-check.
"""
import argparse
import itertools
import pathlib
import sys

PRETO, FORTE = 12, 0.14  # de 0 a 255, e croma em OKLCH. A saturação do HSV engana: terra escura parece cor forte
MISTURA = 30  # desvio de claro e escuro na caixa, acima do qual ela pegou mais de uma coisa
PERTO = 25  # diferença de claro e escuro, de 0 a 255, abaixo da qual uma peça some no fundo. Ponto de partida


def croma(im):
    """A força da cor que o olho percebe (OKLCH), ponto a ponto."""
    import numpy as np
    c = np.asarray(im, dtype=np.float32) / 255
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    lms = np.cbrt(c @ np.array([[0.4122215, 0.2119035, 0.0883025], [0.5363325, 0.6806995, 0.2817188], [0.0514460, 0.1073970, 0.6299787]], dtype=np.float32))
    ab = lms @ np.array([[1.9779985, 0.0259040], [-2.4285922, 0.7827718], [0.4505937, -0.8086758]], dtype=np.float32)
    return np.hypot(ab[..., 0], ab[..., 1])


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("tela")
    p.add_argument("--out", dest="saida", required=True)
    p.add_argument("--spot", dest="pontos", action="append", default=[])
    p.add_argument("--against", dest="contra", help="nome do ponto com que todos os outros são comparados")
    a = p.parse_args()
    import numpy as np
    from PIL import Image, ImageDraw, ImageFilter, ImageStat
    try:
        im = Image.open(a.tela).convert("RGB")
    except OSError:
        sys.exit(f"Erro: não consegui abrir {a.tela} como imagem.")
    if im.width > 1920:
        print(f"Aviso: a tela tem {im.width} de largura e foi reduzida para 1920. Os pontos são lidos no tamanho original")
    pontos = {}
    for t in a.pontos:
        try:
            nome, resto = t.split("=", 1)
            x, y, n = (int(v) for v in resto.split(","))
        except ValueError:
            sys.exit(f"Erro: --spot é NOME=X,Y,TAMANHO, e não '{t}'.")
        caixa = (max(0, x - n // 2), max(0, y - n // 2), min(im.width, x + n // 2), min(im.height, y + n // 2))
        if caixa[0] >= caixa[2] or caixa[1] >= caixa[3]:
            sys.exit(f"Erro: o ponto {nome} está fora da tela, que tem {im.width}x{im.height}.")
        corte = im.crop(caixa)
        e = ImageStat.Stat(corte.convert("L"))
        # a mediana ignora a borda e o brilho que entraram na caixa
        pontos[nome] = (e.median[0], float(np.median(croma(corte))), e.stddev[0])
    if a.contra and a.contra not in pontos:
        sys.exit(f"Erro: --against {a.contra} não é um dos pontos: {', '.join(pontos) or 'nenhum'}.")
    v = im.resize((min(im.width, 1920), round(im.height * min(im.width, 1920) / im.width)), Image.LANCZOS)
    cinza = v.convert("L")
    tons = cinza.filter(ImageFilter.GaussianBlur(v.width / 400)).point(lambda n: 45 if n < 85 else 128 if n < 170 else 225)
    pequena = Image.new("RGB", v.size, (60, 60, 60))
    q = v.resize((v.width // 4, v.height // 4), Image.LANCZOS)
    pequena.paste(q, ((v.width - q.width) // 2, (v.height - q.height) // 2))
    forca = croma(v)
    quadros = [("Original", v), ("Grayscale", cinza.convert("RGB")), ("Blur", v.filter(ImageFilter.GaussianBlur(v.width / 80))), ("Three tones", tons.convert("RGB")), ("Small, 1/4", pequena), ("Color strength", Image.fromarray((np.clip(forca / 0.25, 0, 1) * 255).astype("uint8")).convert("RGB"))]
    lado, alto, faixa = 800, round(800 * v.height / v.width), 26
    folha = Image.new("RGB", (lado * 2 + 30, (alto + faixa + 10) * 3 + 10), (30, 30, 30))
    d = ImageDraw.Draw(folha)
    for i, (nome, q) in enumerate(quadros):
        x, y = 10 + (i % 2) * (lado + 10), 10 + (i // 2) * (alto + faixa + 10)
        d.text((x, y + 6), nome, fill=(240, 240, 240))
        # a pequena fica no tamanho real, porque é o tamanho que ela testa
        if nome.startswith("Small") and v.width >= lado and v.height >= alto:
            q = q.crop(((v.width - lado) // 2, (v.height - alto) // 2, (v.width - lado) // 2 + lado, (v.height - alto) // 2 + alto))
        else:
            q = q.resize((lado, alto), Image.LANCZOS)
        folha.paste(q, (x, y + faixa))
    saida = pathlib.Path(a.saida)
    saida = saida if saida.suffix else saida.with_suffix(".png")
    saida.parent.mkdir(parents=True, exist_ok=True)
    folha.save(saida)
    total = v.width * v.height
    h = cinza.histogram()
    print(f"Folha em {saida}")
    print(f"Quase preto: {100 * sum(h[:PRETO]) / total:.0f}% da tela. Escuro, médio e claro: {100 * sum(h[:85]) / total:.0f}%, {100 * sum(h[85:170]) / total:.0f}% e {100 * sum(h[170:]) / total:.0f}%")
    print(f"Cor forte: {100 * float((forca > FORTE).mean()):.0f}% da tela. Ela devia estar no que importa")
    for nome, (claro, cor, desvio) in pontos.items():
        print(f"{nome}: claro {claro:.0f} em 255, força da cor {cor:.2f}" + (". A caixa pegou coisas diferentes: diminua ou mova" if desvio > MISTURA else ""))
    pares = [(n, a.contra) for n in pontos if n != a.contra] if a.contra else itertools.combinations(pontos, 2)
    for na, nb in pares:
        dif = abs(pontos[na][0] - pontos[nb][0])
        print(f"{na} e {nb}: diferença de claro e escuro de {dif:.0f} em 255" + (". Pouca: sem a cor, um some no outro" if dif < PERTO else ""))
    print("Os números só apontam onde olhar. Quem julga é o olho, na folha.")


if __name__ == "__main__":
    main()

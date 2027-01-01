#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Leva as cores do jogo para os programas de arte e pinta a textura de modelos prontos, com o TextureCraft.

  uv run textures.py palette --root .                        docs/design/art.md ou palette.json -> art/palette.gpl (Krita, GIMP, Inkscape)
  uv run textures.py paint pickup.glb --base "Contramão" --part Tire=#26242a --part Glass=skip --state used --root .
  uv run textures.py paint pickup.glb --name pickup_cacambeiros --base "#33323c" --state wrecked --hard --engine unity-urp --out texturas

A cor pode ser um hexadecimal ou o nome que está na tabela de cores. Não modela nada: só veste um modelo que já existe.
"""
import argparse
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unicodedata

PREDEFINICAO = {"unity-urp": "Unity URP Lit (Metallic Smoothness)", "unity-hdrp": "Unity HDRP (Mask Map)", "unity-standard": "Unity Standard (Metallic Smoothness)",
                "unreal": "Unreal Engine (Packed)", "godot": "Godot 4 (ORM)", "separate": "Separate maps"}
# (quanto a borda gasta, quanto de mancha, sujeira de baixo, ferrugem escorrida)
ESTADO = {"new": (0, 0, False, False), "used": (0.55, 0.5, True, False), "wrecked": (0.85, 0.9, True, True)}
HEX = r"#[0-9a-fA-F]{6}\b"


def simples(t):
    t = unicodedata.normalize("NFKD", t).encode("ascii", "ignore").decode().lower()
    return " ".join(re.findall(r"[a-z0-9]+", t))


def configuracao(raiz):
    tudo = {}
    for n in ("config.toml", "config.user.toml"):
        f = raiz / ".skills-jogo" / n
        if f.is_file():
            try:
                parte = tomllib.loads(f.read_text(encoding="utf-8-sig")).get("art", {})
            except tomllib.TOMLDecodeError:
                parte = None
            if not isinstance(parte, dict) or any(not isinstance(v, str) for v in parte.values()):
                sys.exit(f"Erro: a parte [art] de {f} está errada. Rode config.py check.")
            tudo |= parte
    return tudo


def ler_cores(f):
    t = f.read_text(encoding="utf-8-sig")
    if f.suffix == ".json":
        try:
            achadas = [(str(n), r["hex"]) for n, r in json.loads(t)["roles"].items()]
        except (json.JSONDecodeError, AttributeError, KeyError, TypeError):
            achadas = None
        if achadas is None or any(not isinstance(h, str) or not re.fullmatch(HEX, h) for _, h in achadas):
            sys.exit(f"Erro: {f} não tem o formato que a color-game escreve.")
        return achadas
    achadas = []
    for linha in t.splitlines():
        hexas = re.findall(HEX, linha)
        if not hexas:
            continue
        nome = linha.strip().strip("|").split("|")[0] if linha.lstrip().startswith("|") else linha.split(hexas[0])[0]
        nome = re.sub(r"[*_`#]|\(.*?\)", "", nome).strip(" -:.,") or "cor"
        achadas += [(nome[:40] + (f" {i + 1}" if i else ""), h) for i, h in enumerate(hexas)]
    return achadas


def cores(raiz, origem=None):
    """[(nome, hex)] do palette.json da color-game e das tabelas de docs/design/. O primeiro nome que aparece vale."""
    escolhas = [origem] if origem else [configuracao(raiz).get("palette") or "docs/design/art/palette.json", "docs/design/art.md", "docs/design/game.md"]
    lidos, todas, nomes = [], [], set()
    for e in escolhas:
        f = raiz / e
        if f.is_file() and not (e.endswith("game.md") and todas) and (achadas := ler_cores(f)):
            lidos.append(e)
            todas += [(n, h) for n, h in achadas if (simples(n), h.lower()) not in nomes]
            nomes |= {(simples(n), h.lower()) for n, h in achadas}
    if not todas:
        sys.exit("Erro: não achei cores em " + ", ".join(map(str, escolhas)) + ". Use a color-game, ou diga o arquivo com --from.")
    return " e ".join(map(str, lidos)), todas


def cor(valor, raiz):
    if re.fullmatch(HEX, valor):
        return valor
    f, todas = cores(raiz)
    alvo = simples(valor)
    if len(alvo) > 1:
        for teste in (lambda n: n == alvo, lambda n: n.startswith(alvo + " "), lambda n: alvo in n):
            # 'Contramão 2' é a sombra da mesma linha, e não outra cor de mesmo nome
            achadas = {h.lower(): n for n, h in todas if teste(simples(n)) and not re.search(r" \d$", n)}
            if len(achadas) > 1:
                sys.exit(f"Erro: '{valor}' serve para mais de uma cor: " + ", ".join(f"{n} {h}" for h, n in achadas.items()) + ". Escreva o nome inteiro ou o hexadecimal.")
            if achadas:
                return next(iter(achadas))
    sys.exit(f"Erro: '{valor}' não está em {f}. Há: {', '.join(n for n, _ in todas[:14])}")


def paleta(a, raiz):
    f, todas = cores(raiz, a.origem)
    saida = raiz / (a.out or pathlib.Path(configuracao(raiz).get("sources") or "art") / "palette.gpl")
    saida.parent.mkdir(parents=True, exist_ok=True)
    linhas = ["GIMP Palette", f"Name: {raiz.name}", "Columns: 4", "#"]
    linhas += [f"{int(h[1:3], 16):>3} {int(h[3:5], 16):>3} {int(h[5:7], 16):>3}\t{n}" for n, h in todas]
    saida.write_text("\n".join(linhas) + "\n", encoding="utf-8")
    print(f"{len(todas)} cores de {f} em {saida}")
    print("Krita: Configurações > Gerenciar recursos > Importar. GIMP e Inkscape: copie para a pasta 'palettes' do programa.")


def motor(raiz):
    for p in (raiz, *sorted(x for x in raiz.iterdir() if x.is_dir() and not x.name.startswith("."))):  # o projeto pode estar uma pasta abaixo
        if any(p.glob("*.uproject")):
            return "unreal"
        m = p / "Packages" / "manifest.json"
        if m.is_file():
            t = m.read_text(encoding="utf-8-sig")
            return "unity-hdrp" if "render-pipelines.high-definition" in t else "unity-urp" if "render-pipelines.universal" in t else "unity-standard"
    sys.exit("Erro: não achei o projeto da engine. Diga com --engine: " + ", ".join(PREDEFINICAO))


def receita(entrada, saida, a, tintas, ferrugem, poeira):
    """tintas: (cor, enferruja) por conjunto (material) do modelo, ou None para não mexer nele."""
    gasto, mancha, chao, escorre = ESTADO[a.state]
    passos = [{"id": "bake.run", "params": {"resolution": min(a.size, 1024), "ts": "all"}}]

    def camada(nome, cor, aspereza, *mascara):
        passos.append({"id": "layer.add.fill", "params": {"name": nome, "color": cor, "roughness": aspereza, "metallic": 0}})
        passos.extend(mascara)
        if mascara and a.hard:  # quadrinho: mancha de borda dura, e não degradê
            passos.append({"id": "effect.add.levels", "params": {"target": "mask", "inLow": 0.42, "inHigh": 0.5}})

    for n, tinta in enumerate(tintas):
        if not tinta:  # skip
            continue
        passos.append({"id": "textureSet.select", "params": {"ts": n}})  # a camada nasce só no conjunto ativo
        cor_da_parte, enferruja = tinta
        camada("paint", cor_da_parte, a.roughness)
        if gasto and enferruja:
            camada("rust", ferrugem, 0.9, {"id": "mask.add.black", "params": {}},
                   {"id": "effect.add.generator", "params": {"generator": "edgeWear", "wearLevel": gasto, "wearContrast": 0.9, "grungeAmount": mancha}})
        if escorre and enferruja:
            camada("rust leaks", ferrugem, 0.9, {"id": "mask.smart.apply", "params": {"name": "rust_leaks"}})
        if chao:
            camada("dust", poeira, 1, {"id": "mask.smart.apply", "params": {"name": "ground_dirt"}})
    return {"open": entrada, "steps": passos, "save": saida}


def rodar(cmd, raiz):
    r = subprocess.run([str(c) for c in cmd], capture_output=True, text=True, encoding="utf-8", errors="replace", cwd=raiz)
    return r.returncode, r.stdout.strip(), (r.stdout + r.stderr).strip()


def caminho(p, raiz):
    """Relativo ao projeto, para a receita servir em outra máquina."""
    return p.relative_to(raiz).as_posix() if p.is_relative_to(raiz) else str(p)


def pintar(a, raiz):
    prog = a.program or os.environ.get("TEXTURECRAFT_CLI") or "texturecraft-cli"
    prog = shutil.which(prog) or (str(pathlib.Path(prog).resolve()) if pathlib.Path(prog).is_file() else "")
    if not prog:
        sys.exit("Erro: não achei o texturecraft-cli. Instale pela página https://getartcraft.com/apps e diga onde ele está com --program ou na variável TEXTURECRAFT_CLI.")
    if a.name and len(a.models) > 1:
        sys.exit("Erro: --name serve para um modelo por vez.")
    base, ferrugem, poeira = cor(a.base, raiz), cor(a.rust, raiz), cor(a.dust, raiz)
    partes = {}
    for x in a.part:
        nome, igual, valor = x.partition("=")
        if not igual or not simples(nome):
            sys.exit(f"Erro: '{x}'. Escreva --part NOME=COR, ou --part NOME=skip para não pintar.")
        partes[simples(nome)] = None if valor.strip().lower() == "skip" else cor(valor.strip(), raiz)
    alvo = a.engine or motor(raiz)
    fontes = raiz / (configuracao(raiz).get("sources") or "art") / "textures"
    pasta = (raiz / a.out) if a.out else fontes / "export"
    trabalhos = {}
    for m in a.models:
        nome = re.sub(r"[^\w-]+", "_", a.name or pathlib.Path(m.removeprefix("builtin:")).stem) + f"_{a.state}"
        if nome in trabalhos:
            sys.exit(f"Erro: {trabalhos[nome]} e {m} dariam o mesmo nome, {nome}. Pinte um por vez, com --name.")
        trabalhos[nome] = m
    fontes.mkdir(parents=True, exist_ok=True)
    print(f"base {a.base} = {base}, ferrugem {ferrugem}, poeira {poeira}" + "".join(f", {n} {h or 'sem pintar'}" for n, h in partes.items()))
    falhas = 0
    for nome, m in trabalhos.items():
        projeto, novo, roteiro, destino = fontes / f"{nome}.tcraft", fontes / f"{nome}.new.tcraft", fontes / f"{nome}.json", pasta / nome
        erro = ""
        if not m.startswith("builtin:") and not pathlib.Path(m).is_file():
            erro = f"{m} não existe"
        elif projeto.exists() and not a.replace:
            erro = f"{projeto} já existe, e pode ter pintura feita à mão. Use --replace para refazer, --name para outra versão do mesmo modelo, ou abra no programa"
        entrada = m if m.startswith("builtin:") else caminho(pathlib.Path(m).resolve(), raiz)
        if not erro:
            cod, saida, dito = rodar([prog, "--no-prefs", "info", entrada], raiz)
            try:
                conjuntos = [] if cod else json.loads(saida)["textureSets"]
            except (json.JSONDecodeError, KeyError, TypeError):
                conjuntos = []
            if not conjuntos:
                erro = f"o programa não leu {m}: {dito[-300:]}"
            elif sobra := set(partes) - {simples(c) for c in conjuntos}:
                erro = f"{m} não tem a parte {', '.join(sorted(sobra))}. Há: {', '.join(conjuntos)}"
        if not erro:
            roteiro.write_text(json.dumps(receita(entrada, caminho(novo, raiz), a, [(base, True) if simples(c) not in partes else partes[simples(c)] and (partes[simples(c)], False) for c in conjuntos], ferrugem, poeira), ensure_ascii=False, indent=1), encoding="utf-8")
            novo.unlink(missing_ok=True)
            cod, _, dito = rodar([prog, "--no-prefs", "batch", roteiro], raiz)
            if cod or '"failed": null' not in dito or not novo.is_file():
                erro = f"{m}: {dito[-500:]}"
        if not erro:
            with tempfile.TemporaryDirectory() as tmp:
                cod, _, dito = rodar([prog, "--no-prefs", "export", novo, tmp, "--preset", PREDEFINICAO[alvo], "--format", "png", "--size", a.size], raiz)
                mapas = sorted(pathlib.Path(tmp).glob("*.png"))
                if cod or not mapas:
                    erro = f"{m}: {dito[-500:]}"
                else:  # só agora o que existia sai: uma falha no meio não apaga a pintura de ninguém
                    destino.mkdir(parents=True, exist_ok=True)
                    feitos = {x.name.replace(f"{nome}.new", nome) for x in mapas}
                    for velho in destino.glob("*.png"):
                        if velho.name not in feitos:
                            velho.unlink()
                    for x in mapas:
                        shutil.copyfile(x, destino / x.name.replace(f"{nome}.new", nome))
                    os.replace(novo, projeto)
        if erro:
            print(f"Erro: {erro}")
            novo.unlink(missing_ok=True)
            falhas += 1
            continue
        foto = fontes / f"{nome}.png"
        cod, *_ = rodar([prog, "--no-prefs", "render", projeto, foto, "--size", "900x700", "--view", "3d", "--yaw", "35", "--pitch", "30"], raiz)
        print(f"{nome}: {len(mapas)} mapas para {alvo} em {destino}" + ("" if cod else f". Olhe a imagem: {foto}"))
        if len(conjuntos) > 1 and not partes:
            print(f"  As {len(conjuntos)} partes receberam a mesma cor: {', '.join(conjuntos)}. Vidro, pneu e metal pedem --part NOME=COR ou NOME=skip")
    if falhas < len(trabalhos):
        print("Quem aprova olha no jogo, com a câmera do jogo. O arquivo .tcraft abre no programa para pintar por cima.")
    sys.exit(1 if falhas else 0)


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="cmd", required=True)
    q = s.add_parser("palette", help="cores do jogo para Krita, GIMP e Inkscape")
    q.add_argument("--from", dest="origem", help="arquivo com as cores: palette.json ou .md com tabela")
    q.add_argument("--out", help="padrão: art/palette.gpl")
    r = s.add_parser("paint", help="veste modelos prontos com tinta, ferrugem e poeira")
    r.add_argument("models", nargs="+", metavar="MODELO", help=".glb, .fbx, .obj ou builtin:crate para experimentar")
    r.add_argument("--base", required=True, metavar="COR")
    r.add_argument("--part", action="append", default=[], metavar="NOME=COR", help="cor de um material que não é a lataria (pneu, vidro): recebe poeira, e não ferrugem. NOME=skip não pinta")
    r.add_argument("--name", help="nome do resultado: o mesmo modelo para duas gangues")
    r.add_argument("--rust", default="#8a4b2a", metavar="COR")
    r.add_argument("--dust", default="#c9a97a", metavar="COR")
    r.add_argument("--state", choices=ESTADO, default="used")
    r.add_argument("--hard", action="store_true", help="manchas de borda dura, para estilo de quadrinho")
    r.add_argument("--roughness", type=float, default=0.55)
    r.add_argument("--size", type=int, default=1024, choices=[256, 512, 1024, 2048, 4096])
    r.add_argument("--engine", choices=PREDEFINICAO, help="padrão: a do projeto")
    r.add_argument("--out", help="pasta dos mapas. Padrão: art/textures/export")
    r.add_argument("--program", help="caminho do texturecraft-cli")
    r.add_argument("--replace", action="store_true", help="refaz o que já existe")
    for x in (q, r):
        x.add_argument("--root", default=".")
    a = p.parse_args()
    raiz = pathlib.Path(a.root).resolve()
    if not raiz.is_dir():
        sys.exit(f"Erro: {raiz} não existe.")
    (paleta if a.cmd == "palette" else pintar)(a, raiz)


if __name__ == "__main__":
    main()

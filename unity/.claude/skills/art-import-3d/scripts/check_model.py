#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# ///
"""Mede modelos glTF e GLB antes de importar: tamanho em metros, pivô, triângulos, materiais, texturas, normais, UV e esqueleto.

  uv run check_model.py carro.glb
  uv run check_model.py --origins art Assets/Art    de onde veio cada modelo do MeshMind, o que tem IA e o que falta para vender
  uv run check_model.py Modelos/*.glb --height 1.6 --max-triangles 6000 --max-materials 2 --max-texture 1024

Os limites são opcionais. Sai com 1 se algum arquivo tiver FALHA. FBX não é lido: peça uma cópia em GLB ou meça no editor.
"""
import argparse
import base64
import binascii
import hashlib
import json
import math
import pathlib
import re
import struct
import sys
import urllib.parse

FOLGA = 0.10  # diferença aceita na altura pedida
A_PARTE = re.compile(r"(UBX|UCX|USP|UCP)_|.*_LOD[1-9]", re.I)  # colisão e versões de longe não contam no limite
INTEIRO = {5120: 127, 5121: 255, 5122: 32767, 5123: 65535}  # componentType normalizado do glTF
Mat = list[list[float]]


def abre(p: pathlib.Path) -> tuple[dict, bytes]:
    """O JSON do modelo e o pedaço binário, se houver."""
    b = p.read_bytes()
    if b[:4] != b"glTF":
        return json.loads(b.decode("utf-8-sig")), b""
    if len(b) < 12 or len(b) < struct.unpack_from("<I", b, 8)[0]:
        raise ValueError("GLB incompleto")
    doc, extra, i = None, b"", 12
    while i + 8 <= len(b):
        n, tipo = struct.unpack_from("<II", b, i)
        parte = b[i + 8:i + 8 + n]
        if tipo == 0x4E4F534A:
            doc = json.loads(parte)
        elif tipo == 0x004E4942:
            extra = parte
        i += 8 + n
    if doc is None:
        raise ValueError("GLB sem a parte JSON")
    return doc, extra


def matriz(no: dict) -> Mat:
    if "matrix" in no:
        m = no["matrix"]
        return [[m[c * 4 + li] for c in range(4)] for li in range(4)]
    x, y, z, w = no.get("rotation", (0, 0, 0, 1))
    s, t = no.get("scale", (1, 1, 1)), no.get("translation", (0, 0, 0))
    r = [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]
    return [[r[li][c] * s[c] for c in range(3)] + [t[li]] for li in range(3)] + [[0, 0, 0, 1]]


def vezes(a: Mat, b: Mat) -> Mat:
    return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]


def lado(dado: bytes) -> tuple[int, int] | None:
    """Largura e altura de um PNG ou JPEG, sem abrir a imagem."""
    if dado[:8] == b"\x89PNG\r\n\x1a\n":
        return struct.unpack_from(">II", dado, 16)
    if dado[:2] == b"\xff\xd8":
        i = 2
        while i + 9 < len(dado) and dado[i] == 0xFF:
            if 0xC0 <= dado[i + 1] <= 0xCF and dado[i + 1] not in (0xC4, 0xC8, 0xCC):
                h, w = struct.unpack_from(">HH", dado, i + 5)
                return w, h
            i += 2 + struct.unpack_from(">H", dado, i + 2)[0]
    return None


def textura(img: dict, doc: dict, extra: bytes, pasta: pathlib.Path) -> tuple[int, int] | None:
    if "bufferView" in img:
        v = doc["bufferViews"][img["bufferView"]]
        # só o buffer embutido do GLB está em mãos
        return lado(extra[v.get("byteOffset", 0):][:v["byteLength"]]) if extra and v.get("buffer", 0) == 0 else None
    uri = img.get("uri", "")
    try:
        if uri.startswith("data:"):
            return lado(base64.b64decode(uri.split(",", 1)[1]))
        f = (pasta / urllib.parse.unquote(uri)).resolve()
        # o arquivo vem de fora: não segue caminho que saia da pasta dele
        return lado(f.read_bytes()) if uri and f.is_relative_to(pasta.resolve()) and f.is_file() else None
    except (binascii.Error, IndexError, OSError):
        return None


def origem(p: pathlib.Path) -> tuple[list[str], list[str], dict] | None:
    """(problemas, avisos, resumo) do registro que o MeshMind grava ao lado do modelo, ou None sem registro."""
    f = p.with_name(p.name + ".provenance.json")
    if not f.is_file():
        return None
    try:
        r = json.loads(f.read_text(encoding="utf-8-sig"))
        fontes = [s for s in r.get("sources") or [] if isinstance(s, dict)]
        r["commercial_safe"]
    except (OSError, ValueError, KeyError, AttributeError, TypeError):
        return ["não entendi o registro de origem (.provenance.json)"], [], {}
    # malha, esqueleto e movimento por IA trazem o nome do gerador
    ia = sorted({str(s.get("backend") or r.get("upstream_generator") or "gerador") for s in fontes if s.get("kind") == "neural" or s.get("backend")})
    problemas = [] if r["commercial_safe"] is True else ["sem licença confirmada para um jogo vendido (commercial_safe: false). Diga a licença de cada origem e exporte de novo"]
    avisos = []
    if p.is_file() and r.get("asset_sha256") and hashlib.sha256(p.read_bytes()).hexdigest() != r["asset_sha256"]:
        avisos.append("o arquivo mudou depois do registro de origem: exporte de novo")
    licencas = sorted({str(x) for x in [r.get("license"), *(s.get("license") for s in fontes)] if x})
    if any(x.lower().startswith(("cc-by", "cc by")) for x in licencas):
        avisos.append("licença CC BY: o nome do autor vai nos créditos")
    if {x.lower() for x in licencas} & {"mixamo", "fab-standard"}:
        avisos.append("Mixamo ou Fab: serve dentro do jogo, mas o arquivo não pode ir para um repositório público")
    return problemas, avisos, {"licencas": licencas, "ia": ia}


def origens(pastas: list[pathlib.Path]) -> int:
    """Lista a origem dos modelos exportados: para os créditos, a declaração de IA na loja e a venda."""
    vistos, com_ia, ruins = {}, [], 0
    for pasta in pastas:
        for f in sorted(pasta.rglob("*.provenance.json")):
            modelo = f.with_name(f.name.removesuffix(".provenance.json"))
            vistos[modelo] = origem(modelo)
    for m, (problemas, avisos, r) in vistos.items():
        print(f"{m.as_posix()}: {', '.join(r.get('licencas', [])) or 'sem licença'}" + (f". IA: {', '.join(r['ia'])}" if r.get("ia") else ""))
        for t in problemas:
            print(f"  FALHA: {t}")
        for t in avisos:
            print(f"  Aviso: {t}")
        ruins += bool(problemas)
        if r.get("ia"):
            com_ia.append(m.name)
    if not vistos:
        print("Nenhum registro de origem (.provenance.json) nestas pastas. Os modelos de fora do MeshMind ficam na tabela de art.md.")
        return 0
    print(f"\n{len(vistos)} arquivo(s) de modelo, {ruins} sem licença para vender.")
    print("Declarar na loja como feito com IA generativa: " + (", ".join(com_ia) if com_ia else "nenhum, pelos registros. Forma escrita por um agente não aparece aqui") + ".")
    return int(bool(ruins))


def mede(p: pathlib.Path, a) -> int:
    doc, extra = abre(p)
    nos, malhas, acc = doc.get("nodes", []), doc.get("meshes", []), doc.get("accessors", [])
    minimo, maximo = [math.inf] * 3, [-math.inf] * 3
    tri = 0
    avisos: list[str] = []
    falhas: list[str] = []
    sem: dict[str, set[str]] = {"normais": set(), "UV": set()}
    espelhado: set[str] = set()
    pesado: set[str] = set()
    usados: set[int] = set()
    outros: list[str] = []
    vistos: set[int] = set()
    for buf in doc.get("buffers", []):
        uri = buf.get("uri", "data:")
        if not uri.startswith("data:") and not (p.parent / urllib.parse.unquote(uri)).is_file():
            falhas.append(f"falta o arquivo {uri[:60]}, que vai junto do modelo")
    cenas = doc.get("scenes") or [{"nodes": list(range(len(nos)))}]
    pilha = [(n, [[float(i == j) for j in range(4)] for i in range(4)]) for n in cenas[doc.get("scene", 0)].get("nodes", [])]
    while pilha:
        i, pai = pilha.pop()
        if i in vistos:
            raise ValueError("um objeto aparece duas vezes na árvore")
        vistos.add(i)
        no = nos[i]
        m = vezes(pai, matriz(no))
        pilha += [(f, m) for f in no.get("children", [])]
        if "mesh" not in no:
            continue
        malha = malhas[no["mesh"]]
        nome = no.get("name") or malha.get("name") or f"objeto {i}"
        if A_PARTE.match(nome):
            outros.append(nome)
            continue
        if "skin" in no:  # o glTF manda ignorar a posição e a escala do objeto com esqueleto
            m = matriz({})
        det = sum(m[0][c] * (m[1][(c + 1) % 3] * m[2][(c + 2) % 3] - m[1][(c + 2) % 3] * m[2][(c + 1) % 3]) for c in range(3))
        if det < 0:
            espelhado.add(nome)
        for q in malha["primitives"]:
            at = q["attributes"]
            if "JOINTS_1" in at:
                pesado.add(nome)
            pos = acc[at["POSITION"]]
            n = acc[q["indices"]]["count"] if "indices" in q else pos["count"]
            tri += {4: n // 3, 5: max(0, n - 2), 6: max(0, n - 2)}.get(q.get("mode", 4), 0)
            if "NORMAL" not in at:
                sem["normais"].add(nome)
            if "TEXCOORD_0" not in at:
                sem["UV"].add(nome)
            if "material" in q:
                usados.add(q["material"])
            div = INTEIRO.get(pos.get("componentType"), 1) if pos.get("normalized") else 1
            for k in range(8):
                v = [pos["max" if k >> e & 1 else "min"][e] / div for e in range(3)] + [1]
                for e in range(3):
                    c = sum(m[e][j] * v[j] for j in range(4))
                    minimo[e], maximo[e] = min(minimo[e], c), max(maximo[e], c)
    print(f"\n{p.name}")
    if math.inf in minimo:
        print("  FALHA: nenhuma malha na cena")
        return 1
    x, y, z = (maximo[e] - minimo[e] for e in range(3))
    print(f"  Tamanho: {x:.2f} de largura, {y:.2f} de altura e {z:.2f} de fundo, em metros")
    if max(x, y, z) > 100 or max(x, y, z) < 0.05:
        avisos.append("tamanho estranho para uma peça: confira se saiu em centímetros ou milímetros")
    if a.height and abs(y - a.height) > a.height * FOLGA:
        falhas.append(f"altura de {y:.2f} m, e o pedido é {a.height:g} m")
    base, meio = minimo[1], ((minimo[0] + maximo[0]) / 2, (minimo[2] + maximo[2]) / 2)
    print(f"  Pivô: a base está a {base:+.2f} m dele, e o centro a {meio[0]:+.2f} e {meio[1]:+.2f} m")
    peles = max((len(s["joints"]) for s in doc.get("skins", [])), default=0)
    if abs(base) > 0.02 * max(y, 0.5) or not peles and max(map(abs, meio)) > 0.1 * max(x, z):  # a cauda puxa o centro de um personagem
        avisos.append("o pivô não está no centro da base. Certo só para porta, torre, peça de encaixe e o que gira")
    print(f"  Triângulos: {tri}. Materiais: {len(usados)}. Objetos com malha: {sum('mesh' in n for n in nos)}. Ossos: {peles}. Animações: {len(doc.get('animations', []))}")
    if peles:
        avisos.append("tem esqueleto: o tamanho acima é o da pose original da malha, confira no editor")
    if pesado:
        avisos.append(f"mais de 4 ossos por vértice, e a engine pode cortar os que sobram: {', '.join(sorted(pesado)[:5])}")
    if o := origem(p):
        falhas += o[0]
        avisos += o[1]
        if o[2]:
            print(f"  Origem: {', '.join(o[2]['licencas']) or 'sem licença'}" + (f". Feito com IA: {', '.join(o[2]['ia'])}" if o[2]["ia"] else ""))
    if outros:
        print(f"  Colisão e versões de longe, fora da conta: {', '.join(sorted(outros)[:8])}")
    if a.max_triangles and tri > a.max_triangles:
        falhas.append(f"{tri} triângulos, e o limite é {a.max_triangles}")
    if a.max_materials and len(usados) > a.max_materials:
        falhas.append(f"{len(usados)} materiais, e o limite é {a.max_materials}")
    for k, img in enumerate(doc.get("images", [])):
        nome, t = img.get("name") or img.get("uri", "")[:40] or f"imagem {k}", textura(img, doc, extra, p.parent)
        print(f"  Textura {nome}: " + (f"{t[0]}x{t[1]}" if t else "não consegui ler o tamanho"))
        if a.max_texture and not t:
            falhas.append(f"textura {nome}: tamanho não conferido, abra e veja")
        if t and a.max_texture and max(t) > a.max_texture:
            falhas.append(f"textura {nome} com {max(t)} px, e o limite é {a.max_texture}")
    for o, quais in sem.items():
        if quais:
            avisos.append(f"sem {o}: {', '.join(sorted(quais)[:5])}")
    if espelhado:
        avisos.append(f"escala negativa (espelhado), pode sair com a luz ao contrário: {', '.join(sorted(espelhado)[:5])}")
    for t in falhas:
        print(f"  FALHA: {t}")
    for t in avisos:
        print(f"  Aviso: {t}")
    if not falhas and not avisos:
        print("  Certo")
    return int(bool(falhas))


def main() -> None:
    for s in (sys.stdout, sys.stderr):
        s.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("modelos", nargs="*", type=pathlib.Path)
    p.add_argument("--origins", nargs="+", type=pathlib.Path, metavar="PASTA", help="em vez de medir, lista a origem e a licença dos modelos destas pastas")
    p.add_argument("--height", type=float, help="altura pedida, em metros")
    p.add_argument("--max-triangles", type=int)
    p.add_argument("--max-materials", type=int)
    p.add_argument("--max-texture", type=int, help="maior lado, em pixels")
    a = p.parse_args()
    if a.origins:
        sys.exit(origens(a.origins))
    if not a.modelos:
        p.error("diga o modelo, ou use --origins PASTA")
    ruim = 0
    for m in a.modelos:
        if m.suffix.lower() not in (".glb", ".gltf"):
            print(f"\n{m.name}\n  FALHA: só leio .glb e .gltf. Peça uma cópia em GLB ou meça no editor")
            ruim = 1
            continue
        try:
            ruim |= mede(m, a)
        except (OSError, ValueError, KeyError, IndexError, TypeError, AttributeError, RecursionError, struct.error) as e:
            print(f"\n{m.name}\n  FALHA: não consegui ler o arquivo ({type(e).__name__}: {e})")
            ruim = 1
    sys.exit(ruim)


if __name__ == "__main__":
    main()

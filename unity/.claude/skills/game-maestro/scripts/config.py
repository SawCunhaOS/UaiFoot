#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Lê e confere a configuração do projeto: idiomas, jeito de responder, código e equipe.

  uv run config.py show --root .     o que vale agora, com os dois arquivos somados
  uv run config.py check --root .    só diz se há erro
  uv run config.py create --root .       cria os arquivos que faltam e acrescenta partes novas; nunca muda o que está escrito

.skills-jogo/config.toml é do projeto e vai no git. .skills-jogo/config.user.toml é de cada pessoa e vence.
"""
import argparse
import json
import pathlib
import re
import sys
import tomllib

PROJETO, PESSOA = ".skills-jogo/config.toml", ".skills-jogo/config.user.toml"
IDIOMA = "Português (Brasil)"
# chave: (padrão, valores aceitos). None aceita qualquer texto; (a, b) numérico é um intervalo.
CHAVES = {
    "core.document_output_language": (IDIOMA, None),
    "code.identifier_language": ("English", None),
    "code.comment_language": ("English", None),
    "code.test_language": ("English", None),
    "code.diagram_language": ("English", None),
    "code.commit_language": ("English", None),
    "code.game_text_language": ("project", None),
    "code.comments": ("why", ["none", "why", "all-public"]),
    "code.diagrams": ("systems", ["none", "systems", "always"]),
    "team.max_programmers": (4, (1, 4)),
    "team.review_rounds": (3, (1, 5)),
    "team.test_rounds": (3, (1, 10)),
    "team.slow_tests_days": (1, (0, 30)),
    "team.lean_code": (True, bool),
    "skills.list": ("short", ["short", "full"]),
    "skills.partners": ("latest", ["latest", "checked"]),
    "audio.generative": ("ask", ["ask", "no", "effects", "yes"]),
    "art.models_3d": ("", None),
    "art.generative_3d": ("ask", ["ask", "no", "rig", "yes"]),
    "art.draw_2d": ("", None),
    "art.vector": ("", None),
    "art.textures_3d": ("", None),
    "art.materials": ("", None),
    "art.sources": ("art", None),
    "art.palette": ("docs/design/art/palette.json", None),
    "mcp.meshmind": (True, bool),
    "mcp.artcraft": ("texturecraft, materialcraft", None),
    "hooks.resume": (True, bool),
    "hooks.git": (True, bool),
    "hooks.publish": (True, bool),
    "hooks.check": (True, bool),
    "hooks.index": (True, bool),
    "hooks.team": (True, bool),
    "hooks.size": (True, bool),
    "hooks.models": (True, bool),
    "agents.game-researcher": ("Íris", None),
    "agents.game-planner": ("Otto", None),
    "agents.game-programmer": ("Bento", None),
    "agents.game-reviewer": ("Rita", None),
    "agents.game-tester": ("Téo", None),
    "agents.game-writer": ("Lia", None),
    "agents.game-story-editor": ("Dora", None),
    "agents.game-artist": ("Nina", None),
    "agents.game-art-reviewer": ("Gil", None),
    "core.user_name": ("", None),
    "core.communication_language": (IDIOMA, None),
    "core.user_skill_level": ("intermediate", ["beginner", "intermediate", "expert"]),
    "response.working_language": ("English", None),
    "response.length": ("short", ["short", "normal", "detailed"]),
    "response.show_code": ("excerpt", ["none", "excerpt", "full"]),
    "response.explain_code": ("why", ["none", "why", "step-by-step"]),
}

TEXTO_PROJETO = """# Configuração do projeto. Vale para todos e vai no git.
# O que é de cada pessoa fica em config.user.toml, que vence este arquivo.

[core]
document_output_language = {core.document_output_language}  # idioma dos arquivos em docs/

[code]
identifier_language = {code.identifier_language}  # nomes de classes, métodos e variáveis
comment_language = {code.comment_language}  # comentários no código
test_language = {code.test_language}  # nomes e mensagens dos testes
diagram_language = {code.diagram_language}  # textos dentro dos diagramas
commit_language = {code.commit_language}  # mensagens de commit
game_text_language = {code.game_text_language}  # textos que o jogador lê. project segue os idiomas do próprio jogo
comments = {code.comments}  # none, why (só o motivo que o código não mostra) ou all-public
diagrams = {code.diagrams}  # none, systems (quando há sistema ou fluxo novo) ou always

[team]
max_programmers = {team.max_programmers}  # quantos programam ao mesmo tempo, de 1 a 4
review_rounds = {team.review_rounds}  # idas e voltas com o revisor antes de rever o plano
test_rounds = {team.test_rounds}  # rodadas de teste seguidas sem passar antes de parar e perguntar, de 1 a 10
slow_tests_days = {team.slow_tests_days}  # de quantos em quantos dias repetir os testes demorados, de 0 (sempre) a 30
lean_code = {team.lean_code}  # usa a parceira ponytail, se instalada

[skills]
list = {skills.list}  # short gasta menos tokens; full mostra a descrição inteira. Depois de mudar, rode o instalador
partners = {skills.partners}  # skills de outros autores: latest pega a última publicada; checked, a que foi conferida

[audio]
generative = {audio.generative}  # som feito por IA. ask pergunta antes; no proíbe; effects só efeito e ambiente; yes tudo. Nos dois últimos, o instalador traz as skills da ElevenLabs

[art]  # os programas de arte deste projeto. Vazio: a IA pergunta uma vez e anota aqui
models_3d = {art.models_3d}  # quem faz os modelos 3D: meshmind, comprado, artista...
generative_3d = {art.generative_3d}  # 3D feito por IA. ask pergunta antes; no proíbe; rig só esqueleto e movimento; yes também o modelo a partir de imagem
draw_2d = {art.draw_2d}  # desenho e pintura: krita, pixelorama, photocraft...
vector = {art.vector}  # ícones e logo: inkscape, vectorcraft...
textures_3d = {art.textures_3d}  # pintar textura em modelo pronto: texturecraft, armorpaint...
materials = {art.materials}  # materiais que se repetem: materialcraft, material-maker...
sources = {art.sources}  # pasta dos arquivos editáveis. Só o exportado vai para a engine
palette = {art.palette}  # cores aprovadas, escritas pela color-game

[mcp]  # programas que o agente usa por ferramentas. O instalador liga; depois de mudar, rode ele de novo
meshmind = {mcp.meshmind}  # modelagem 3D, com o Blender 5.2
artcraft = {mcp.artcraft}  # os do ArtCraft que você usa, separados por vírgula: anicraft, photocraft, soundcraft... Vazio desliga

[hooks]  # o que roda sozinho no agente. false desliga
resume = {hooks.resume}  # mostra a situação do projeto ao abrir a conversa
git = {hooks.git}  # barra git perigoso nos subagentes e pergunta antes de push --force
publish = {hooks.publish}  # pergunta antes de publicar uma versão
check = {hooks.check}  # confere história e planos que mudaram
index = {hooks.index}  # mantém o docs/INDEX.md em dia
team = {hooks.team}  # avisa se falas, cenas, arte ou protótipo saíram sem outro agente conferir
size = {hooks.size}  # pergunta antes de pôr no git um arquivo de mais de 50 MB fora do LFS
models = {hooks.models}  # 3D por IA só como generative_3d permite, e um modelo de IA por vez na placa de vídeo

[agents]  # como cada agente se chama na conversa. Troque à vontade. Vazio usa a função: "o revisor"
game-researcher = {agents.game-researcher}  # pesquisa
game-planner = {agents.game-planner}  # escreve o plano
game-programmer = {agents.game-programmer}  # programa e monta no editor
game-reviewer = {agents.game-reviewer}  # procura defeito no que foi construído
game-tester = {agents.game-tester}  # joga e registra a prova
game-writer = {agents.game-writer}  # escreve a história e as falas
game-story-editor = {agents.game-story-editor}  # lê a história sem ter escrito
game-artist = {agents.game-artist}  # faz a arte
game-art-reviewer = {agents.game-art-reviewer}  # olha a arte sem ter feito
"""
TEXTO_PESSOA = """# As suas preferências. Este arquivo não vai para o git.
# Dá para repetir aqui qualquer chave de config.toml: a sua vence.

[core]
user_name = {core.user_name}
communication_language = {core.communication_language}  # idioma em que a IA fala com você
user_skill_level = {core.user_skill_level}  # beginner, intermediate ou expert

[response]
working_language = {response.working_language}  # idioma do raciocínio, das buscas e da conversa entre subagentes
length = {response.length}  # short, normal ou detailed
show_code = {response.show_code}  # none, excerpt (só o trecho que importa) ou full
explain_code = {response.explain_code}  # none, why (só o motivo) ou step-by-step
"""


NOMES_DE_OUTROS = {"user", "main"}  # no work.csv, a pessoa e a conversa principal


def achatar(d, antes=""):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from achatar(v, f"{antes}{k}.")
        else:
            yield antes + k, v


def erro_em(chave, v):
    if chave not in CHAVES:
        return "chave desconhecida"
    padrao, aceita = CHAVES[chave]
    if type(v) is not type(padrao):
        return f"deveria ser como {json.dumps(padrao, ensure_ascii=False)}"
    if isinstance(aceita, list) and v not in aceita:
        return "use " + ", ".join(aceita)
    if isinstance(aceita, tuple) and not aceita[0] <= v <= aceita[1]:
        return f"use de {aceita[0]} a {aceita[1]}"
    if chave.startswith("agents."):
        if v and not re.fullmatch(r"[^\W\d_][\w .'’-]{0,29}", v):
            return "um nome de até 30 letras, sem símbolos, ou vazio"
    elif aceita is None and chave not in ("core.user_name", "mcp.artcraft", "art.models_3d", "art.draw_2d", "art.vector", "art.textures_3d", "art.materials") and not v.strip():
        return "não pode ficar vazio"
    return None


def ler(raiz):
    """Devolve ({chave: valor}, [erros]). Valor errado é ignorado e fica o anterior."""
    vale, erros = {k: p for k, (p, _) in CHAVES.items()}, []
    for nome in (PROJETO, PESSOA):
        p = pathlib.Path(raiz) / nome
        if not p.is_file():
            continue
        try:
            d = tomllib.loads(p.read_text(encoding="utf-8-sig"))
        except (tomllib.TOMLDecodeError, UnicodeDecodeError) as e:
            erros.append(f"{nome}: não consegui ler ({e})")
            continue
        for k, v in achatar(d):
            if e := erro_em(k, v):
                erros.append(f"{nome}: {k} = {json.dumps(v, ensure_ascii=False, default=str)}: {e}")
            else:
                vale[k] = v
    vistos = {}
    for k in [k for k in vale if k.startswith("agents.") and vale[k]]:
        n = vale[k].casefold()
        if n in vistos or n in NOMES_DE_OUTROS:
            erros.append(f"{k} = {vale[k]}: " + (f"o mesmo nome de {vistos[n]}" if n in vistos else "já quer dizer outra coisa no registro de trabalho"))
            vale[k] = ""
        vistos[n] = k
    return vale, erros


def do_bmad(raiz):
    """Aproveita nome e idiomas de um projeto que já usa o BMAD."""
    achado, b = {}, pathlib.Path(raiz) / "_bmad"
    for nome in ("core/config.yaml", "bmm/config.yaml", "config.toml", "config.user.toml", "custom/config.toml", "custom/config.user.toml"):
        try:
            t = (b / nome).read_text(encoding="utf-8-sig")
        except (OSError, UnicodeDecodeError):
            continue
        for k, v in re.findall(r"^\s*(user_name|communication_language|document_output_language|user_skill_level)\s*[:=]\s*[\"']?([^\"'#\r\n]+)", t, re.M):
            if not erro_em(f"core.{k}", v.strip()):
                achado[f"core.{k}"] = v.strip()
    return achado


def textos(valores=None):
    v = {k: p for k, (p, _) in CHAVES.items()} | (valores or {})
    return {n: re.sub(r"\{([\w.-]+)\}", lambda m: json.dumps(v[m[1]], ensure_ascii=False), t) for n, t in ((PROJETO, TEXTO_PROJETO), (PESSOA, TEXTO_PESSOA))}


def partes_que_faltam(atual, modelo):
    """As partes [assim] do modelo que o arquivo não tem, para pôr no fim. O que já está escrito não muda."""
    tem = set(re.findall(r"(?m)^\s*\[([\w.-]+)\]", atual))
    novas = [p for p in re.split(r"(?m)^(?=\[)", modelo)[1:] if re.match(r"\[([\w.-]+)\]", p)[1] not in tem]
    return "\n" + "\n".join(p.strip() + "\n" for p in novas) if novas else ""


def main():
    for s in (sys.stdout, sys.stderr):
        s.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("acao", choices=["show", "check", "create"])
    p.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    raiz = pathlib.Path(a.raiz)
    if not raiz.is_dir():
        sys.exit(f"Erro: a pasta {raiz} não existe.")
    if a.acao == "create":
        for nome, t in textos(do_bmad(raiz)).items():
            if (raiz / nome).exists():
                faltam = partes_que_faltam((raiz / nome).read_text(encoding="utf-8-sig"), t)
                if faltam:
                    with (raiz / nome).open("a", encoding="utf-8", newline="\n") as f:
                        f.write(faltam)
                print(f"{'completado' if faltam else 'já existe '} {nome}")
                continue
            (raiz / nome).parent.mkdir(exist_ok=True)
            (raiz / nome).write_text(t, encoding="utf-8", newline="\n")
            print(f"criado     {nome}")
        print(f"Acrescente {PESSOA} ao .gitignore, se ainda não estiver.")
    vale, erros = ler(raiz)
    if a.acao == "show":
        for k, v in vale.items():
            print(f"{k} = {json.dumps(v, ensure_ascii=False)}")
    if erros:
        sys.exit("Erros, que foram ignorados:\n  " + "\n  ".join(erros))
    if a.acao == "check":
        print("Configuração certa.")


if __name__ == "__main__":
    main()

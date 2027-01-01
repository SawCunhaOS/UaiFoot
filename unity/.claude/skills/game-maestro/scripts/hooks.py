#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""O que o Claude Code, o Antigravity e o OpenCode rodam sozinhos. O instalador liga; ninguém precisa chamar à mão.

  hooks.py start    ao abrir, retomar ou compactar a conversa: mostra a situação do projeto
  hooks.py guard    antes de um comando: git perigoso, publicação e, no Antigravity e no OpenCode, arquivos protegidos
  hooks.py finish   no fim da resposta: refaz o índice e confere história e planos que mudaram

  --tool claude, agy ou opencode   muda o formato da entrada e da saída

Cada parte se desliga em [hooks], no .skills-jogo/config.toml. Se algo falha aqui dentro, o trabalho segue:
isto ajuda a lembrar, não é uma trava de segurança.
"""
import argparse
import contextlib
import fnmatch
import io
import json
import pathlib
import re
import shlex
import subprocess
import sys
import time

sys.dont_write_bytecode = True
import config  # noqa: E402
import docs as indice  # noqa: E402
import project  # noqa: E402

AQUI = pathlib.Path(__file__).resolve()
RAIZ = AQUI.parents[4]  # RAIZ/.claude/skills/game-maestro/scripts/hooks.py
ESTADO = ".skills-jogo/state.json"
CHAMADOS = ".skills-jogo/agents.log"
PESADO = 50 * 1024 * 1024  # o GitHub avisa a partir de 50 MB e recusa acima de 100
TETO = 4000  # letras da situação no contexto
# Formato do .gitignore, o mesmo das permissões do Claude Code
SEGREDOS = [".env", ".env.local", "*.keystore", "*.jks", "*.p12"]
MODELOS = ["*.blend", "*.glb", "*.fbx"]  # binários: quebram se editados como texto
PROTECAO = {
    "unity": {"deny": ["*.meta", "**/Library/**", *MODELOS, *SEGREDOS], "ask": ["*.unity", "*.prefab", "*.asset", "*.provenance.json"]},
    "unreal": {"deny": ["*.uasset", "*.umap", "**/Intermediate/**", "**/DerivedDataCache/**", *MODELOS, *SEGREDOS], "ask": ["*.provenance.json"]},
}
# Vários subagentes dividem a mesma pasta: um destes apaga ou mistura o trabalho dos outros
GIT_SO_DO_COORDENADOR = {"stash", "reset", "checkout", "switch", "restore", "clean", "commit", "rebase", "merge", "pull", "push", "cherry-pick", "revert"}


# tipo de arquivo: (quem faz, quem confere, a partir de quantos bytes mudados)
EQUIPE = {"lines": ("game-writer", "game-story-editor", 1500), "scenes": ("game-writer", "game-story-editor", 1500), "prototype": ("game-programmer", "game-tester", 3000), "art": ("game-artist", "game-art-reviewer", 20000)}
IMAGENS = {".png", ".jpg", ".jpeg", ".webp", ".gif", ".svg"}
CODIGO = {".html", ".js", ".ts", ".cs", ".cpp", ".h", ".py", ".gd", ".shader", ".hlsl"}


def comandos(texto):
    """As partes de um comando do terminal, cada uma como lista de palavras. Texto entre aspas não vira comando."""
    texto = texto.replace("\\\n", " ")
    try:
        x = shlex.shlex(texto, posix=True, punctuation_chars=";&|()`\n")
        x.whitespace, x.commenters = " \t\r", ""
        partes, atual = [], []
        for p in x:
            if p and set(p) <= set(";&|()`\n"):
                partes.append(atual)
                atual = []
            else:
                atual.append(p)
        partes.append(atual)
    except ValueError:  # aspas soltas, como as de um texto em heredoc
        partes = [p.split() for p in re.split(r"[;&|()`\n]+", texto)]
    for p in partes:
        while p and re.match(r"\w+=|(sudo|command|time|env|nohup)$", p[0]):
            p = p[1:]
        if not p:
            continue
        yield p
        if re.fullmatch(r"(ba|z|da)?sh|pwsh|powershell", nome(p[0])):
            for i, op in enumerate(p[:-1]):
                if re.fullmatch(r"-\w*c|-Command", op):
                    yield from comandos(p[i + 1])


def nome(p):
    return re.sub(r"\.exe$", "", re.split(r"[\\/]", p)[-1].lower())


def do_git(p):
    """(subcomando, o resto) de uma chamada do git, ou (None, [])."""
    if nome(p[0]) != "git":
        return None, []
    r = p[1:]
    while r and r[0].startswith("-"):
        r = r[2:] if r[0] in ("-C", "-c", "--git-dir", "--work-tree", "--namespace") else r[1:]
    return (r[0], r[1:]) if r else (None, [])


def grandes():
    """Arquivos que iriam para o git inteiros, fora do LFS, e que o servidor pode recusar."""
    g = lambda *a, **k: subprocess.run(["git", "-C", str(RAIZ), *a], capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=8, **k)
    try:
        mudou = [x[3:] for x in g("status", "--porcelain", "-z", "-uall", "--no-renames").stdout.split("\0") if len(x) > 3 and "D" not in x[:2]]
        topo = pathlib.Path(g("rev-parse", "--show-toplevel").stdout.strip())
        pesados = [f for f in mudou if (topo / f).is_file() and (topo / f).stat().st_size > PESADO]
        if not pesados:
            return []
        campos = g("check-attr", "-z", "--stdin", "filter", input="\0".join(str(topo / f) for f in pesados) + "\0").stdout.split("\0")
    except (OSError, subprocess.TimeoutExpired):
        return []  # projeto enorme ou sem git: não atrasa ninguém
    return [f for f, v in zip(pesados, campos[2::3]) if v != "lfs"]


# Programas que abrem um modelo de IA de 3D ou de movimento na placa de vídeo
IA_3D = re.compile(r"kimodo|unirig|partcrafter|trellis|triposr|triposg|pixal3d|hunyuan3d|stable-fast-3d|sf3d|generate_(skeleton|skin)\.sh$", re.I)
ESQUELETO = ("neural_rig_mesh", "neural_make_motion")


def abre_ia(p):
    """Um modelo de IA aberto à mão, sem esperar a vez na placa de vídeo. 'meshmind gpu run' espera."""
    n, resto = nome(p[0]), p[1:]
    if not re.match(r"python|uvx?$|(ba)?sh$|kimodo|unirig", n) or {"meshmind", "pip", "--help", "-h"} & set(resto):
        return False
    modulo = resto[resto.index("-m") + 1:][:1] if "-m" in resto else []
    return bool(IA_3D.search(n) or any(IA_3D.search(x) for x in [*[x for x in resto if x.endswith((".py", ".sh"))][:1], *modulo]))


def julgar_3d(ferramenta, args, vale):
    """(deny ou ask, motivo) para uma ferramenta do MeshMind que gera com IA, conforme art.generative_3d."""
    f = re.sub(r"^.*meshmind_+", "", ferramenta)
    if not vale["hooks.models"] or f not in ("neural_generate_asset", *ESQUELETO):
        return None
    pode = vale["art.generative_3d"]
    if pode == "no" or pode == "rig" and f not in ESQUELETO:
        return "deny", f'The project decided against this: art.generative_3d = "{pode}". Use the way without AI, or ask the user to change the decision in the configuration.'
    if args.get("accept_restricted_license"):
        return "ask", "This accepts a license that does not allow selling the asset. Did the user agree, knowing that?"
    if pode == "ask":
        return "ask", "This makes 3D content with generative AI, and the project has not decided yet. The store asks for it to be declared. Write the decision in art.generative_3d: no, rig (skeleton and movement only) or yes."
    return None


def julgar(texto, subagente, vale):
    """(deny ou ask, motivo) para um comando do terminal, ou None."""
    pergunta = None
    for p in comandos(texto):
        if vale["hooks.models"] and abre_ia(p):
            return "deny", "This opens an AI model without looking whether another one has the video card. Two at once run out of memory and can freeze the computer. Call the MeshMind tool gpu_status and put its run_prefix before this command: it waits for the other to end."
        sub, resto = do_git(p)
        if sub and subagente and vale["hooks.git"] and sub in GIT_SO_DO_COORDENADOR and not (sub == "stash" and resto[:1] in (["list"], ["show"])):
            return "deny", f"Subagents do not run 'git {sub}': others work in this same folder and it would erase or mix their changes. Finish your part and report; the coordinator handles git."
        if sub == "push":
            forca = [x for x in resto if x in ("-f", "--mirror") or x.startswith(("--force", "+")) or re.fullmatch(r"-[a-z]*f[a-z]*", x)]
            versao = [x for x in resto if x in ("--tags", "--follow-tags") or re.fullmatch(r"(refs/tags/)?v?\d+(\.\d+)+\S*", x)]
            if forca and vale["hooks.git"]:
                pergunta = pergunta or ("ask", "This push rewrites the history on the server and can erase other people's commits.")
            elif versao and vale["hooks.publish"]:
                pergunta = pergunta or ("ask", "This push sends a version tag, which may publish the game.")
        juntas = " ".join(p).lower()
        publica = (nome(p[0]) == "gh" and p[1:2] == ["release"] and p[2:3] and p[2] in ("create", "edit", "upload", "delete")
                   or nome(p[0]).startswith("steamcmd") and "app_build" in juntas or nome(p[0]) == "butler" and p[1:2] == ["push"]
                   or nome(p[0]).startswith("buildpatchtool"))
        if publica and vale["hooks.publish"]:
            pergunta = pergunta or ("ask", "This publishes a version. Has the release round passed, and did the user ask for it?")
    return pergunta


def protegido(caminho, engine):
    """O mesmo que as permissões do Claude Code fazem, para quem não as tem."""
    c = caminho.replace("\\", "/")
    for decisao in ("deny", "ask"):
        for g in PROTECAO[engine][decisao]:
            if f"/{g.strip('*/')}/" in f"/{c}" if "/" in g else fnmatch.fnmatch(c.rsplit("/", 1)[-1], g):
                return decisao, f"{g} is protected. " + ("It breaks when edited as text, is generated or holds a secret." if decisao == "deny" else "Change it through the editor. As text, a reference can break without any error.")
    return None


def fotografar():
    """{arquivo: marca} do que o fim da resposta confere."""
    f = {}
    d = RAIZ / "docs"
    pastas = [(d / "design/story", "story"), *((p, "plan") for p in d.glob("versions/*/plans"))]
    for pasta, tipo in pastas:
        for x in pasta.rglob("*") if pasta.is_dir() else []:
            if x.is_file() and x.suffix in (".md", ".csv"):
                s = x.stat()
                f[x.relative_to(RAIZ).as_posix()] = [tipo, s.st_mtime_ns, s.st_size]
    for x in (d / "design/art").rglob("*"):
        if x.is_file() and x.suffix.lower() in IMAGENS:
            s = x.stat()
            f[x.relative_to(RAIZ).as_posix()] = ["art", s.st_mtime_ns, s.st_size]
    for p in project.prototipos(RAIZ):
        for x in p["arquivo"].parent.rglob("*"):
            if x.is_file() and x.suffix in CODIGO and "node_modules" not in x.parts:
                s = x.stat()
                f[x.relative_to(RAIZ).as_posix()] = ["prototype", s.st_mtime_ns, s.st_size]
    return f


def estado():
    try:
        return json.loads((RAIZ / ESTADO).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def lembrar(foto, equipe=None):
    p = RAIZ / ESTADO
    if p.parent.is_dir():
        antes = estado()
        p.write_text(json.dumps({"seen": foto, "since": antes.get("since", time.time()), "team": equipe if equipe is not None else antes.get("team", {})}), encoding="utf-8")


def chamou(agente):
    """Anota que um subagente foi chamado. Uma linha por vez, porque vários saem na mesma mensagem."""
    if (RAIZ / CHAMADOS).parent.is_dir():
        with open(RAIZ / CHAMADOS, "a", encoding="utf-8") as f:
            f.write(f"{time.time():.6f} {str(agente).split(':')[-1]}\n")


def sozinha(antes, foto, desde, equipe):
    """O que cresceu muito sem um subagente para fazer ou para conferir."""
    mudou = {}
    for f in {*antes, *foto}:
        tipo = "lines" if f.endswith("lines.csv") else "scenes" if "/scenes/" in f and f.endswith(".md") else (foto.get(f) or antes[f])[0]
        if tipo in EQUIPE and antes.get(f) != foto.get(f):
            mudou.setdefault(tipo, []).append((f, abs((foto.get(f) or [0, 0, 0])[2] - (antes.get(f) or [0, 0, 0])[2])))
    try:
        log = [x.split(maxsplit=1) for x in (RAIZ / CHAMADOS).read_text(encoding="utf-8").splitlines()]
    except OSError:
        log = []
    ditos = []
    for tipo, fs in mudou.items():
        faz, confere, minimo = EQUIPE[tipo]
        if sum(n for _, n in fs) < minimo:
            continue
        vistos = {a for q, a in log if float(q) >= equipe.get(tipo, desde)}
        equipe[tipo] = round(time.time(), 6)
        if falta := [x for x in (faz, confere) if x not in vistos]:
            ditos.append(f"{', '.join(f for f, _ in fs[:3])}: no {' and no '.join(falta)} was called")
    return "\n".join(ditos)


def conferir(mudou):
    """Os erros dos conferidores para o que mudou desde a última vez."""
    skills, cmds = AQUI.parents[2], []
    h = RAIZ / "docs/design/story"
    if any(t == "story" for t, *_ in mudou.values()) and (h / "story.md").exists():
        cmds.append(["gd-story/scripts/story.py", "check", "--root", str(RAIZ)])
        if (h / "bible.md").exists() and any(h.glob("**/scenes/*.md")):
            cmds.append(["gd-story/scripts/book.py", "check", "--root", str(RAIZ)])
        if any(h.glob("**/lines.csv")):
            cmds.append(["gd-dialogue/scripts/lines.py", "check", "--root", str(RAIZ)])
    if planos := [str(RAIZ / f) for f, (t, *_) in mudou.items() if t == "plan"]:
        cmds.append(["game-maestro/scripts/plan.py", "check", *planos])
    ruins = []
    for c in cmds:
        r = subprocess.run([sys.executable, "-B", str(skills / c[0]), *c[1:]], capture_output=True, text=True, encoding="utf-8", timeout=25, cwd=RAIZ)
        if r.returncode:
            linhas = [x for x in (r.stdout + r.stderr).splitlines() if x.strip()]
            ruins.append(f"{pathlib.Path(c[0]).name}:\n" + "\n".join(linhas[:8]) + (f"\n(+{len(linhas) - 8})" if len(linhas) > 8 else ""))
    return "\n\n".join(ruins)


PROBLEMAS = "The checkers found problems in what changed. Fix what is an error of this work. If something is unfinished on purpose or needs the user's choice, say so and stop.\n\n"


def comecar(e, vale):
    lembrar(fotografar())
    if not vale["hooks.resume"] or not (RAIZ / "docs/STATUS.md").exists():
        return None
    s = io.StringIO()
    with contextlib.redirect_stdout(s):
        try:
            project.situacao(None, RAIZ)
        except SystemExit as x:
            print(x)
    t = s.getvalue().strip()
    return "Project status, already up to date (project.py status). Use it when the user wants to go on with the game; do not recite it.\n\n" + (t if len(t) <= TETO else t[:TETO] + "\n(cut: run project.py status)")


def ao_gravar(texto, r, vale):
    if r or not any(do_git(p)[0] in ("add", "commit") for p in comandos(texto)):
        return r
    if vale["hooks.index"]:
        indice.gravar(RAIZ)  # para o índice ir no mesmo commit que o documento
    if vale["hooks.size"] and (f := grandes()):
        return "ask", f"Over 50 MB and outside Git LFS: {', '.join(f[:3])}" + (f" and {len(f) - 3} more" if len(f) > 3 else "") + ". GitHub refuses files over 100 MB, and taking one out of the history later is hard. Put the type in LFS first: git lfs track."
    return None


def vigiar_opencode(e, vale):
    if e.get("agent"):
        return chamou(e["agent"])
    f = ficha()
    if "rules" not in f.get("fora", []):
        achados = [r for x in e.get("files", []) if (r := protegido(str(x), f["engine"]))]
        if achados:
            return max(achados)  # "deny" vence "ask"
    if r := julgar_3d(str(e.get("tool", "")), e.get("args") or {}, vale):
        return r
    texto = str(e.get("command", ""))
    return ao_gravar(texto, julgar(texto, bool(e.get("sub")), vale), vale)


def ficha():
    return json.loads((RAIZ / ".skills-jogo/install.json").read_text(encoding="utf-8"))


def vigiar(e, vale, agy):
    chamada = e.get("toolCall", {})
    args = chamada.get("args", {}) if agy else e.get("tool_input", {})
    if agy and chamada.get("name") in ("write_file", "edit_file"):
        f = ficha()
        return protegido(str(args.get("Path", "")), f["engine"]) if "rules" not in f.get("fora", []) else None
    if e.get("tool_name") in ("Agent", "Task"):
        return chamou(args.get("subagent_type") or "general-purpose")
    if r := julgar_3d(str(chamada.get("name") if agy else e.get("tool_name", "")), args if isinstance(args, dict) else {}, vale):
        return r
    texto = str(args.get("CommandLine" if agy else "command", ""))
    sub = e.get("conversationId") != e.get("rootConversationId") if agy else str(e.get("agent_type", "")).startswith("game-")
    return ao_gravar(texto, julgar(texto, sub, vale), vale)


def terminar(e, vale, agy):
    if vale["hooks.index"] and (RAIZ / "docs/STATUS.md").exists():
        indice.gravar(RAIZ)
    foto = fotografar()
    e_antes = estado()
    antes, equipe = e_antes.get("seen", {}), e_antes.get("team", {})
    if foto == antes:
        return None
    so = sozinha(antes, foto, e_antes.get("since", 0), equipe) if e_antes and vale["hooks.team"] and not agy else ""
    lembrar(foto, equipe)  # avisa uma vez por mudança: não prende a conversa até tudo passar
    if e.get("continuationActive" if agy else "stop_hook_active"):
        return None
    ruins = conferir({f: m for f, m in foto.items() if antes.get(f) != m}) if vale["hooks.check"] else ""
    if so:
        so = ("Large work done without the team:\n" + so + "\nWhoever made it does not check it. Call the one that checks now, or tell the user in one line that you did not and why. "
              "Then record it: work.py add. If this change came from git or from the user, ignore this.")
    return "\n\n".join(x for x in (ruins and PROBLEMAS + ruins, so) if x)


def main():
    for x in (sys.stdin, sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("quando", choices=["start", "guard", "finish"])
    p.add_argument("--tool", choices=["claude", "agy", "opencode"], default="claude")
    a = p.parse_args()
    e = json.loads(sys.stdin.read() or "{}")
    agy, vale, saida = a.tool == "agy", config.ler(RAIZ)[0], None
    if a.tool == "opencode":
        if "hooks" in ficha().get("fora", []):  # o plugin fica, por causa dos arquivos protegidos
            vale = {k: False if k.startswith("hooks.") else v for k, v in vale.items()}
        if a.quando == "guard":
            r = vigiar_opencode(e, vale)
            saida = r and {"decision": r[0], "reason": r[1]}
        elif t := comecar(e, vale) if a.quando == "start" else terminar(e, vale, False):
            saida = {"text": t}
    elif a.quando == "start":
        if t := comecar(e, vale):
            saida = {"injectSteps": [{"systemMessage": {"systemMessage": t}}]} if agy else {"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": t}}
    elif a.quando == "guard":
        if r := vigiar(e, vale, agy):
            saida = {"decision": r[0], "reason": r[1]} if agy else {"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": r[0], "permissionDecisionReason": r[1]}}
    elif t := terminar(e, vale, agy):
        saida = {"decision": "continue" if agy else "block", "reason": t}
    if saida:
        print(json.dumps(saida, ensure_ascii=False))


if __name__ == "__main__":
    try:
        main()
    except Exception as x:  # um defeito aqui não pode parar o trabalho de ninguém
        print(f"hooks.py: {type(x).__name__}: {x}", file=sys.stderr)

#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Analisa um projeto de jogo existente e cria a base de documentos das skills.

  uv run adopt.py analyze --root GAME_FOLDER
  uv run adopt.py apply   --root GAME_FOLDER [--track fast|full] [--phase build]

'analyze' só lê. 'apply' escreve apenas em docs/ e CHANGELOG.md e nunca sobrescreve.
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys

PULAR = {"Library", "Temp", "Logs", "obj", "Obj", "Build", "Builds", "Binaries", "Intermediate", "Saved",
         "DerivedDataCache", "node_modules", ".git", ".vs", ".idea", "UserSettings", "_bmad", ".claude", ".agents"}
TERCEIROS = {"Plugins", "ThirdParty", "Third Party", "TextMesh Pro", "Samples", "Packages", "PackageCache"}
CODIGO = {".cs", ".cpp", ".h", ".hpp"}
NOTA = re.compile(r"(?://|/\*|#).*?\b(TODO|FIXME|HACK|BUG)\b[:\s]*(.*)")
SALVAR = {"PlayerPrefs": "PlayerPrefs", "persistentDataPath": "file in persistentDataPath", "USaveGame": "SaveGame", "SaveGameToSlot": "SaveGame"}
ESTADOS = {"backlog": "backlog", "drafted": "ready", "ready-for-dev": "ready", "in-progress": "doing", "review": "review", "done": "done"}


def ler(p):
    try:
        return p.read_text(encoding="utf-8-sig", errors="ignore")
    except OSError:
        return ""


def achar_raiz(raiz):
    cand = [raiz, *sorted(p for p in raiz.glob("*") if p.is_dir() and p.name not in PULAR)]
    for c in cand:
        if (c / "ProjectSettings" / "ProjectVersion.txt").exists():
            return c, "unity"
        if list(c.glob("*.uproject")):
            return c, "unreal"
    for c in cand:
        if (c / "project.godot").exists():
            sys.exit("Projeto Godot: este conjunto cobre Unity e Unreal.")
    sys.exit("Não achei projeto Unity (ProjectSettings/ProjectVersion.txt) nem Unreal (*.uproject) nesta pasta ou um nível abaixo.")


def andar(raiz):
    for pasta, dirs, arqs in os.walk(raiz):
        dirs[:] = sorted(d for d in dirs if d not in PULAR and not d.startswith("."))
        for a in arqs:
            yield pathlib.Path(pasta) / a


def git(raiz, *args):
    try:
        r = subprocess.run(["git", "-C", str(raiz), *args], capture_output=True, text=True, timeout=60)
        return r.stdout.strip() if r.returncode == 0 else None
    except (OSError, subprocess.TimeoutExpired):
        return None


def coletar(raiz, engine):
    f = {"engine": engine, "versao": "?", "cenas": [], "pacotes": [], "notas": [], "docs": [], "salvar": set(), "testes": 0,
         "codigo": 0, "linhas": 0, "terceiros": 0, "maiores": [], "pastas": {}, "bmad": None, "cont": {}, "avisos": []}
    if engine == "unity":
        m = re.search(r"m_EditorVersion:\s*(\S+)", ler(raiz / "ProjectSettings" / "ProjectVersion.txt"))
        f["versao"] = m.group(1) if m else "?"
        try:
            deps = json.loads(ler(raiz / "Packages" / "manifest.json") or "{}").get("dependencies", {})
            f["pacotes"] = [f"{k} {v}" for k, v in sorted(deps.items()) if not k.startswith("com.unity.modules")]
        except json.JSONDecodeError:
            f["avisos"].append("Packages/manifest.json não foi lido")
        eb = ler(raiz / "ProjectSettings" / "EditorBuildSettings.asset")
        f["cenas"] = [c.strip() for lig, c in re.findall(r"enabled:\s*(\d)\s*\n\s*path:\s*(.+)", eb) if lig == "1"]
    else:
        up = sorted(raiz.glob("*.uproject"))[0]
        try:
            d = json.loads(ler(up))
        except json.JSONDecodeError:
            d = {}
            f["avisos"].append(f"{up.name} não foi lido")
        f["versao"] = d.get("EngineAssociation") or "código-fonte"
        f["pacotes"] = [p["Name"] for p in d.get("Plugins", []) if p.get("Enabled") and "Name" in p]
        m = re.search(r"^GameDefaultMap=(.+)$", ler(raiz / "Config" / "DefaultEngine.ini"), re.M)
        if m:
            f["cenas"].append(m.group(1).strip() + " (startup)")
    tamanhos = []
    for p in andar(raiz):
        rel = p.relative_to(raiz)
        ext = p.suffix.lower()
        f["cont"][ext] = f["cont"].get(ext, 0) + 1
        if ext == ".umap" and len(f["cenas"]) < 40:
            f["cenas"].append(str(rel))
        if ext in CODIGO:
            if TERCEIROS & set(rel.parts[:-1]):
                f["terceiros"] += 1
                continue
            t = ler(p)
            n = t.count("\n") + 1
            f["codigo"] += 1
            f["linhas"] += n
            tamanhos.append((n, str(rel)))
            chave = "/".join(rel.parts[:-1][:4]) or "."
            f["pastas"][chave] = f["pastas"].get(chave, 0) + 1
            f["salvar"] |= {v for k, v in SALVAR.items() if k in t}
            f["testes"] += bool(re.search(r"\[(Unity)?Test\]|IMPLEMENT_\w*AUTOMATION_TEST", t))
            for i, l in enumerate(t.splitlines(), 1):
                if (m := NOTA.search(l)):
                    f["notas"].append((m.group(1), f"{rel}:{i}", m.group(2).strip(" */")[:100]))
        elif ext in (".md", ".pdf", ".docx", ".txt") and not (TERCEIROS & set(rel.parts[:-1])) and p.stat().st_size > 200:
            if rel.parts[0] != "docs" or not (raiz / "docs" / "STATUS.md").exists():
                if not re.search(r"licen[cs]e|notice|manifest|projectversion|third", p.name, re.I):
                    f["docs"].append(str(rel))
        elif p.name == "sprint-status.yaml":
            f["bmad"] = p
    f["maiores"] = sorted(tamanhos, reverse=True)[:5]
    if git(raiz, "rev-parse", "--is-inside-work-tree") == "true":
        f["git"] = {
            "commits": int(git(raiz, "rev-list", "--count", "HEAD") or 0),
            "ultimo": git(raiz, "log", "-1", "--format=%cs") or "sem commits",
            "pessoas": len({x for x in (git(raiz, "log", "--format=%ae") or "").splitlines() if "bot" not in x}),
            "pendente": len((git(raiz, "status", "--porcelain") or "").splitlines()),
            "marcas": (git(raiz, "tag", "--sort=-creatordate") or "").splitlines()[:5],
        }
    else:
        f["git"] = None
    return f


def sugerir(f):
    g = f["git"] or {}
    motivos = []
    completa = g.get("pessoas", 1) > 1 or f["codigo"] > 80 or f["bmad"] is not None
    if g.get("pessoas", 1) > 1:
        motivos.append(f"{g['pessoas']} pessoas no histórico")
    if f["codigo"] > 80:
        motivos.append(f"{f['codigo']} arquivos de código")
    if f["bmad"]:
        motivos.append("planejamento do BMAD com épicos")
    if any(re.match(r"v?[1-9]\d*\.\d", m) for m in g.get("marcas", [])):
        fase = "live"
        motivos.append("há marca de versão publicada")
    elif f["codigo"] >= 5 and f["cenas"]:
        fase = "build"
        motivos.append("tem código e cenas, sem versão publicada")
    else:
        fase = "idea"
        motivos.append("pouco código ou nenhuma cena no build")
    return "full" if completa else "fast", fase, motivos


def parado(f):
    try:
        return (datetime.date.today() - datetime.date.fromisoformat(f["git"]["ultimo"])).days
    except (TypeError, ValueError):
        return 0


def resumo(f):
    g = f["git"]
    print(f"Engine: {f['engine'].capitalize()} {f['versao']}")
    print(f"Código: {f['codigo']} arquivos seus, {f['linhas']} linhas ({f['terceiros']} de terceiros à parte), {f['testes']} com teste")
    print(f"Cenas: {len(f['cenas'])} | Pacotes ou plugins: {len(f['pacotes'])} | Salvamento: {', '.join(sorted(f['salvar'])) or 'não encontrado'}")
    print(f"Git: {g['commits']} commits, {g['pessoas']} pessoa(s), último em {g['ultimo']}, {g['pendente']} mudança(s) sem commit" if g else "Git: NÃO HÁ. Resolva antes de aplicar")
    n = {k: sum(x[0] == k for x in f["notas"]) for k in ("TODO", "FIXME", "HACK", "BUG")}
    print("Anotações no código: " + (", ".join(f"{k} {v}" for k, v in n.items() if v) or "none"))
    print(f"Documentos soltos: {len(f['docs'])}" + (f" ({', '.join(f['docs'][:4])})" if f["docs"] else ""))
    if f["bmad"]:
        print(f"BMAD: {f['bmad'].name} encontrado, será convertido")
    if parado(f) > 365:
        print(f"Parado há {parado(f)} dias: pergunte se é para retomar ou encerrar")
    for a in f["avisos"]:
        print("Aviso: " + a)


def raio_x(f, nome):
    g = f["git"] or {}
    tab = lambda ls: "\n".join(ls) or "Nothing found."
    return f"""# Survey: {nome}

Generated on {datetime.date.today().isoformat()} by automatic reading. Whatever says "To complete" depends on someone reading the project.

## What the owner wants to do now
To complete

## In 5 lines
To complete

## Facts
- Engine: {f['engine'].capitalize()} {f['versao']}
- Own code: {f['codigo']} files, {f['linhas']} lines, {f['testes']} with tests
- Third-party code: {f['terceiros']} files
- Saving: {', '.join(sorted(f['salvar'])) or 'not found'}
- Git: {f"{g['commits']} commits, {g['pessoas']} person(s), last on {g['ultimo']}" if g else 'none'}

### Scenes or levels
{tab([f'- {c}' for c in f['cenas'][:40]])}

### Packages or plugins
{tab([f'- {c}' for c in f['pacotes']])}

### Where the code is
{tab([f'- {k}: {v}' for k, v in sorted(f['pastas'].items(), key=lambda x: -x[1])[:12]])}

### Largest files
{tab([f'- {n} lines: {c}' for n, c in f['maiores']])}

## How to run and build
To complete

## Path through the game
To complete: open, menu, match, end, saving, with files

## Systems
| System | Where | Depends on | State |
|---|---|---|---|
| To complete | | | |

## Game numbers
To complete

## Rules the code already follows
To complete

## Risks
| Risk | Where | What can break |
|---|---|---|
| To complete | | |

## Documents that already existed
{tab([f'- {c}' for c in f['docs'][:40]])}

## Notes in the code to sort
{tab([f'- {k} {onde}: {txt}' for k, onde, txt in f['notas'][:60]])}
{f"... and {len(f['notas']) - 60} more" if len(f['notas']) > 60 else ''}

## Deductions to confirm
To complete

## Not looked at
To complete
"""


# Linha em inglês: a mesma em português
SURVEY_PT = {
    "# Survey": "# Raio-x", "Generated on": "Gerado em", " by automatic reading. Whatever says \"To complete\" depends on someone reading the project.": " por leitura automática. O que está como \"A completar\" depende de alguém ler o projeto.",
    "What the owner wants to do now": "O que o dono quer fazer agora", "In 5 lines": "Em 5 linhas", "## Facts": "## Fatos", "- Own code:": "- Código próprio:", "- Third-party code:": "- Código de terceiros:", "- Saving:": "- Salvamento:",
    " files": " arquivos", " lines": " linhas", " with tests": " com teste", " person(s), last on ": " pessoa(s), último em ", "not found": "não encontrado", "- Git: none": "- Git: não há", "Nothing found.": "Nada encontrado.",
    "Scenes or levels": "Cenas ou níveis", "Packages or plugins": "Pacotes ou plugins", "Where the code is": "Onde está o código", "Largest files": "Arquivos maiores", "How to run and build": "Como rodar e gerar build",
    "Path through the game": "Caminho do jogo", ": open, menu, match, end, saving, with files": ": abre, menu, partida, fim, salvamento, com arquivos", "## Systems": "## Sistemas", "| System | Where | Depends on | State |": "| Sistema | Onde | Depende de | Situação |",
    "Game numbers": "Números do jogo", "Rules the code already follows": "Regras que o código já segue", "## Risks": "## Riscos", "| Risk | Where | What can break |": "| Risco | Onde | O que pode quebrar |",
    "Documents that already existed": "Documentos que já existiam", "Notes in the code to sort": "Anotações no código para triar", "Deductions to confirm": "Deduções a confirmar", "Not looked at": "Não olhei", "To complete": "A completar",
}


def em_portugues(t):
    """Só nas linhas do modelo: caminho e texto do projeto ficam como são."""
    linhas = []
    for x in t.splitlines():
        if not re.match(r"- (?!Own code|Third-party|Saving|Git|Engine)", x):
            for a, b in SURVEY_PT.items():
                x = x.replace(a, b)
        linhas.append(x)
    return "\n".join(linhas) + "\n"


def importar_bmad(f, raiz, projeto):
    itens, dentro = [], False
    for l in ler(f["bmad"]).splitlines():
        if re.match(r"development_status\s*:", l):
            dentro = True
        elif dentro and l and not l[0].isspace() and not l.startswith("#"):
            dentro = False
        elif dentro and (m := re.match(r"\s+([\w.-]+)\s*:\s*[\"']?([\w-]+)", l)):
            itens.append(m.groups())
    base, modelos = projeto.versao(raiz), projeto.texts.de(raiz)["models"]
    if any((base / "tasks").glob("T*.md")):
        print("mantido  tarefas que já existiam (BMAD não importado de novo)")
        return
    ent, n = {}, 0
    for chave, est in itens:
        if (m := re.fullmatch(r"epic-(\d+)", chave)):
            ident = f"E{int(m.group(1)):02d}"
            ent[m.group(1)] = ident
            estado = {"done": "done", "in-progress": "doing", "contexted": "doing"}.get(est, "backlog")
            projeto.escrever(base / "milestones" / f"{ident}-epic-{m.group(1)}.md",
                             f"---\nid: {ident}\nstatus: {estado}\n---\n# {ident} Epic {m.group(1)} (BMAD)\n\n" + modelos["milestone"])
    for chave, est in itens:
        m = re.match(r"(\d+)-(\d+)-(.+)", chave)
        if not m or chave.endswith("-retrospective"):
            continue
        n += 1
        estado = ESTADOS.get(est, "backlog")
        corpo = re.sub(r"^(## (?:Context|Contexto)\n)", rf"\g<1>BMAD: {chave}\n", modelos["task"], flags=re.M)
        if estado in ("ready", "doing", "review"):
            corpo = re.sub(r"^- \[ \] .*___.*$", f"- [ ] BMAD: {chave}", corpo, flags=re.M)
        if estado == "done":
            corpo = corpo.rstrip() + "\nBMAD: done.\n"
        projeto.escrever(base / "tasks" / f"T{n:03d}-{m.group(3)[:50]}.md",
                         f"---\nid: T{n:03d}\nstatus: {estado}\nmilestone: {ent.get(m.group(1), 'none')}\nskills: to choose\n---\n"
                         f"# T{n:03d} {m.group(3).replace('-', ' ').capitalize()}\n\n" + corpo)


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("acao", choices=["analyze", "apply"])
    p.add_argument("--root", dest="raiz", default=".")
    p.add_argument("--track", dest="trilha", choices=["fast", "full"])
    p.add_argument("--phase", dest="fase", choices=["idea", "plan", "build", "release", "live"])
    a = p.parse_args()
    inicio = pathlib.Path(a.raiz).resolve()
    if not inicio.is_dir():
        sys.exit(f"Erro: a pasta {inicio} não existe.")
    raiz, engine = achar_raiz(inicio)
    if raiz != inicio:
        print(f"Projeto achado em {raiz}")
    if (raiz / "docs" / "ESTADO.md").exists():
        sys.exit("Este docs/ usa os nomes de antes da versão 1.2.0. Rode 'project.py migrate --root .' da game-maestro.")
    ja = (raiz / "docs" / "STATUS.md").exists()
    f = coletar(raiz, engine)
    trilha, fase, motivos = sugerir(f)
    if a.acao == "analyze":
        resumo(f)
        print(f"\nSugestão: track {trilha}, phase {fase} ({'; '.join(motivos)})")
        if ja:
            print("Este projeto já tem docs/STATUS.md: use a game-maestro.")
        return
    if ja:
        sys.exit("Este projeto já foi adotado (docs/STATUS.md existe). Use a game-maestro.")
    if not f["git"]:
        sys.exit("Sem controle de versão. Rode 'git init' e faça um commit antes de aplicar.")
    pasta = pathlib.Path(__file__).resolve().parents[2] / "game-maestro" / "scripts"
    if not (pasta / "project.py").exists():
        sys.exit("Erro: a skill game-maestro precisa estar na mesma pasta que esta.")
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(pasta))
    import project as projeto
    trilha, fase = a.trilha or trilha, a.fase or fase
    marca = next((m for m in f["git"]["marcas"] if re.match(r"v?[1-9]\d*\.\d", m)), "none")
    n = re.match(r"v?(\d+\.\d+(?:\.\d+)?)", marca)
    proxima = projeto.seguinte("v" + (n[1] if n[1].count(".") == 2 else n[1] + ".0")) if n else "v0.1.0"
    textos = projeto.texts.de(raiz)
    projeto.iniciar(argparse.Namespace(trilha=trilha, engine=f"{engine.capitalize()} {f['versao']}", versao=proxima), raiz)
    e = raiz / "docs" / "STATUS.md"
    e.write_text(e.read_text(encoding="utf-8").replace("phase: idea", f"phase: {fase}", 1)
                 .replace("published_version: none", f"published_version: {marca}", 1)
                 .replace(textos["started"], textos["adopted"], 1), encoding="utf-8")
    projeto.escrever(raiz / "docs" / "technical" / "survey.md", em_portugues(raio_x(f, raiz.name)) if projeto.texts.em_portugues(raiz) else raio_x(f, raiz.name))
    if f["bmad"]:
        importar_bmad(f, raiz, projeto)
    print("\nFalta entender o projeto: complete docs/technical/survey.md e escreva docs/design/game.md.")


if __name__ == "__main__":
    main()

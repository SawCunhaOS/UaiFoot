#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Diz quais testes rodar agora e quais pular, para não repetir o que já passou e não mudou.

  uv run testruns.py due --moment wave|task|milestone|release --root .     o que rodar, adiar e pular, com o motivo
  uv run testruns.py report fast.xml play.xml --root .                     lê o relatório da Unity (XML) ou da Unreal (JSON), anota e aponta os pesados
  uv run testruns.py heavy --root .                                        os que mais demoram, pela mediana das últimas vezes
  uv run testruns.py record auto-fast pass --seconds 12 --root .           anota o resultado (pass ou fail)

  auto-fast   automáticos que não abrem o jogo  auto-slow   PlayMode, Functional Tests e os marcados como Slow
  V3          teste ao vivo do test-plan.md    (o rounds.py result anota sozinho)

Demorado é todo teste que roda o jogo, a interface ou uma tela: os ao vivo, sempre, e os automáticos acima.
Regra: sem mudança nos arquivos do teste desde que passou, pula. Mudou: o rápido roda; o demorado espera
team.slow_tests_days, o fim da entrega ou a publicação. O registro fica nesta máquina, fora do git.
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

sys.dont_write_bytecode = True
import config  # noqa: E402
import project  # noqa: E402

REGISTRO = ".skills-jogo/evidence/tests.json"
MOMENTOS = ["wave", "task", "milestone", "release"]
AUTO = ["auto-fast", "auto-slow"]
LENTO = 60  # segundos: o grupo dos rápidos inteiro não deve passar disso
PESADO, LEVE = 2, 0.5  # segundos de um teste automático: acima, a marca de rápido está errada; abaixo, a de demorado
VEZES = 5  # quantas medidas guardar. A mediana delas não muda por causa de uma execução ruim
# Mudar isto não muda o jogo
FORA = ["docs", ".skills-jogo", ".claude", ".agents", ".opencode", "*.md"]
# Em que tipo de rodada do plano cada momento procura os testes ao vivo
RODADAS = {"wave": [], "task": ["feature"], "milestone": ["feature", "regression"], "release": ["release"]}
DA_RODADA = {"smoke": "task", "feature": "task", "explore": "task", "regression": "milestone", "release": "release"}


def git(raiz, *a, **ambiente):
    try:
        r = subprocess.run(["git", "-c", "core.quotepath=off", *a], cwd=raiz, capture_output=True, text=True, encoding="utf-8", errors="replace", env={**os.environ, **ambiente})
    except OSError:
        return None
    return r.stdout.strip() if r.returncode == 0 else None


def foto(raiz):
    """Um retrato dos arquivos como estão agora, gravados ou não em commit. Usa um índice à parte: o do usuário não muda."""
    indice = git(raiz, "rev-parse", "--git-path", "index")
    if indice is None:
        return ""
    with tempfile.TemporaryDirectory() as t:
        copia = pathlib.Path(t) / "index"
        if (pathlib.Path(raiz) / indice).is_file():
            shutil.copy2(pathlib.Path(raiz) / indice, copia)
        if git(raiz, "add", "-A", "--", ".", GIT_INDEX_FILE=str(copia)) is None:
            return ""
        return git(raiz, "write-tree", GIT_INDEX_FILE=str(copia)) or ""


def mudou(raiz, antes, agora, onde=()):
    """Arquivos do jogo que mudaram entre dois retratos. None quando não dá para saber."""
    if not antes or not agora:
        return None
    if antes == agora:
        return []
    r = git(raiz, "diff", "--name-only", "--relative", antes, agora, "--", *(onde or ["."]), *(f":(exclude,glob)**/{x}" if "*" in x else f":(exclude){x}" for x in FORA))
    return None if r is None else r.splitlines()


def abrir(raiz):
    try:
        d = json.loads((pathlib.Path(raiz) / REGISTRO).read_text(encoding="utf-8"))
        return d if isinstance(d, dict) else {}
    except (OSError, ValueError):
        return {}


def medir(t, segundos):
    t["times"] = [*t.get("times", []), round(segundos, 3)][-VEZES:]


def tempo(t):
    return statistics.median(t["times"]) if t.get("times") else 0


def gravar(raiz, d):
    f = pathlib.Path(raiz) / REGISTRO
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(json.dumps(d, indent=1), encoding="utf-8", newline="\n")


def anotar(raiz, ident, resultado, segundos=None, momento=None):
    d = abrir(raiz)
    t = d.setdefault(ident, {})
    t["last"] = resultado
    if segundos:
        medir(t, segundos)
    if resultado == "pass":
        t["passed"] = {"tree": foto(raiz), "at": datetime.datetime.now().isoformat(timespec="seconds")}
        if momento == "release":
            t["released"] = t["passed"]["tree"]
    gravar(raiz, d)
    return t


def caminhos(v):
    return [x.strip().strip("`") for x in v.get("cobre", "").split(",") if x.strip().strip("`") not in ("", "-", "all")]


def do_plano(raiz):
    import rounds  # aqui dentro porque o rounds.py também usa este arquivo
    f = project.versao(raiz) / "test-plan.md"
    return rounds.linhas_do_plano(f.read_text(encoding="utf-8-sig")) if f.exists() else []


def tem_lentos(raiz, plano, d):
    return "auto-slow" in d or any(v["tipo"] == "automatic" and v["ritmo"] == "slow" for v in plano) \
        or bool(git(raiz, "ls-files", "--cached", "--others", "--exclude-standard", "--", "*PlayMode*.cs", "*PlayMode/*.cs")) \
        or bool(git(raiz, "grep", "--untracked", "-lE", r'Category\("Slow"\)|"[A-Za-z0-9_.]+\.Slow\.', "--", "*.cs", "*.cpp"))


def decidir(raiz, ident, momento, d, agora, v=None):
    """('run' | 'wait' | 'skip', motivo) para um teste."""
    t, onde = d.get(ident, {}), caminhos(v or {})
    passou = t.get("passed")
    lento = ident != "auto-fast"  # o que é ao vivo roda o jogo, então é sempre demorado
    if momento == "release" and v:
        # O jogo gerado é outro programa: passar no editor não vale por ele
        return ("skip", "já passou no jogo gerado com estes arquivos") if t.get("released") and mudou(raiz, t["released"], agora, onde) == [] else ("run", "antes de publicar")
    if t.get("last") == "fail":
        return "run", "falhou na última vez"
    if not passou:
        return "run", "nunca passou nesta máquina"
    lista = mudou(raiz, passou["tree"], agora, onde)
    if lista == []:
        return "skip", f"passou em {passou['at'][:16].replace('T', ' ')} e nada dele mudou"
    motivo = f"mudou {lista[0]}" + (f" e mais {len(lista) - 1}" if len(lista) > 1 else "") if lista else "não dá para saber o que mudou"
    if not lento or momento in ("milestone", "release"):
        return "run", motivo
    if v and onde and lista and v["risco"] == "high":
        return "run", motivo + ", que este teste de risco alto cobre"
    dias = config.ler(pathlib.Path(raiz))[0]["team.slow_tests_days"]
    vence = datetime.datetime.fromisoformat(passou["at"]) + datetime.timedelta(days=dias)
    if datetime.datetime.now() >= vence:
        return "run", f"{motivo}, e a última vez foi em {passou['at'][:10]}"
    return "wait", f"demorado, {motivo}. Fica para {vence:%d/%m %H:%M}, ou para o fim da entrega"


def lista(raiz, momento):
    d, agora, plano = abrir(raiz), foto(raiz), do_plano(raiz)
    saida = [("auto-fast", "testes automáticos rápidos", *decidir(raiz, "auto-fast", momento, d, agora))]
    if momento != "wave" and tem_lentos(raiz, plano, d):
        saida.append(("auto-slow", "testes automáticos demorados", *decidir(raiz, "auto-slow", momento, d, agora)))
    for v in plano:
        quando = [x.strip() for x in v["quando"].split(",")]
        if v["tipo"] == "live" and set(quando) & set(RODADAS[momento]):
            saida.append((v["teste"], v["o que"], *decidir(raiz, v["teste"], momento, d, agora, v)))
    return saida, d


def mostrar(a):
    raiz = pathlib.Path(a.raiz)
    itens, d = lista(raiz, a.momento)
    for etapa, titulo in (("run", "Rodar agora"), ("wait", "Deixar para depois"), ("skip", "Pular")):
        meus = [i for i in itens if i[2] == etapa]
        if meus:
            total = sum(tempo(d.get(i[0], {})) for i in meus)
            print(f"{titulo}" + (f" (cerca de {max(1, round(total / 60))} min)" if total else "") + ":")
            for i, nome, _, motivo in meus:
                print(f"  {i:<10} {nome}: {motivo}")
    if not [i for i in itens if i[2] == "run"]:
        print("Nada para rodar agora.")
    if not foto(raiz):
        print("Aviso: sem git nesta pasta, não dá para saber o que mudou, e tudo roda sempre.")


def guardar(a):
    raiz = pathlib.Path(a.raiz)
    if a.id not in AUTO and a.id not in {v["teste"] for v in do_plano(raiz)}:
        sys.exit(f"Erro: '{a.id}' não é {', '.join(AUTO)} nem um teste do test-plan.md desta versão.")
    t = anotar(raiz, a.id, a.resultado, a.segundos, a.momento)
    print(f"{a.id}: {a.resultado}")
    if a.id == "auto-fast" and tempo(t) > LENTO:
        print(f"Aviso: os rápidos levam {round(tempo(t))} s. Veja quais com 'report' ou 'heavy' e marque como Slow.")


def da_unity(no, plataforma="", marcas=()):
    """(nome, resultado, segundos, abre o jogo, marcado Slow) de cada teste. Plataforma e categoria valem para os de dentro."""
    for p in no.findall("properties/property"):
        if p.get("name") == "platform":
            plataforma = p.get("value", "")
        elif p.get("name") == "Category":
            marcas = (*marcas, p.get("value"))
    if no.tag == "test-case":
        yield no.get("fullname") or no.get("name"), {"Passed": "pass", "Failed": "fail"}.get((no.get("result") or "").split(":")[0]), float(no.get("duration") or 0), "PlayMode" in plataforma, "Slow" in marcas
    for x in no:
        if x.tag in ("test-suite", "test-case"):
            yield from da_unity(x, plataforma, marcas)


def da_unreal(d):
    for x in d.get("tests", []):
        nome = x.get("fullTestPath") or x.get("testDisplayName", "")
        yield nome, {"Success": "pass", "Fail": "fail"}.get(x.get("state")), float(x.get("duration") or 0), "Functional Tests" in nome, ".Slow." in nome


def ler_relatorio(caminho):
    try:
        dados = pathlib.Path(caminho).read_bytes()
        if caminho.lower().endswith(".json"):
            return list(da_unreal(json.loads(dados.decode("utf-16" if dados[:2] in (b"\xff\xfe", b"\xfe\xff") else "utf-8-sig"))))
        return list(da_unity(ET.fromstring(dados)))
    except (OSError, ValueError, ET.ParseError, AttributeError) as e:
        sys.exit(f"Erro: não consegui ler {caminho} ({type(e).__name__}: {e}).")


def relatorio(a):
    raiz = pathlib.Path(a.raiz)
    lidos = {}
    for f in a.arquivos:
        lidos.update({x[0]: x for x in ler_relatorio(f)})
    rodaram = {n: x for n, x in lidos.items() if x[1]}
    if not rodaram:
        sys.exit("Erro: nenhum teste rodou. Um filtro errado também dá zero testes e parece sucesso.")
    d = abrir(raiz)
    casos = d.setdefault("cases", {})
    if a.esquecer:
        for n in [n for n in casos if n not in lidos and casos[n]["group"] in {AUTO[x[3] or x[4]] for x in lidos.values()}]:
            del casos[n]
    for n, (_, _, s, tela, marca) in rodaram.items():
        c = casos.setdefault(n, {})
        c.update(group=AUTO[tela or marca], screen=tela)
        medir(c, s)
    gravar(raiz, d)
    for grupo in AUTO:
        meus = [x for x in rodaram.values() if AUTO[x[3] or x[4]] == grupo]
        if not meus:
            continue
        ruins, faltam = [x[0] for x in meus if x[1] == "fail"], [n for n, c in casos.items() if c["group"] == grupo and n not in lidos]
        total = sum(x[2] for x in meus)
        print(f"{grupo}: {len(meus)} teste(s) em {total:.1f} s, {len(ruins)} falha(s)")
        for n in ruins[:10]:
            print(f"  falhou: {n}")
        if ruins:
            anotar(raiz, grupo, "fail")
        elif faltam:
            # Rodar só uma parte não prova o grupo inteiro
            print(f"  Não anotei como aprovado: {len(faltam)} teste(s) conhecido(s) não rodaram, como {faltam[0]}. Rode o grupo todo, ou use --forget se foram apagados.")
        else:
            anotar(raiz, grupo, "pass", total)
    trocar(casos, rodaram)


def trocar(casos, nomes):
    """Onde a marca não combina com o tempo medido."""
    subir = sorted((n for n in nomes if casos[n]["group"] == "auto-fast" and tempo(casos[n]) >= PESADO), key=lambda n: -tempo(casos[n]))
    descer = [n for n in nomes if casos[n]["group"] == "auto-slow" and not casos[n]["screen"] and len(casos[n]["times"]) >= 3 and tempo(casos[n]) < LEVE]
    for titulo, quais in ((f"Marcar como Slow (levam {PESADO} s ou mais e rodam a cada onda)", subir), ("Podem perder a marca Slow (não abrem o jogo e são rápidos)", descer)):
        if quais:
            print(titulo + ":")
            for n in quais[:10]:
                print(f"  {tempo(casos[n]):6.1f} s  {n}")


def pesados(a):
    raiz = pathlib.Path(a.raiz)
    d = abrir(raiz)
    tudo = [(tempo(c), n, "abre o jogo" if c.get("screen") else c["group"]) for n, c in d.get("cases", {}).items()]
    tudo += [(tempo(d.get(v["teste"], {})), f"{v['teste']} {v['o que']}", "ao vivo") for v in do_plano(raiz) if v["tipo"] == "live"]
    tudo = sorted((x for x in tudo if x[0]), reverse=True)
    if not tudo:
        print("Nenhum tempo medido ainda. Use 'report' depois dos automáticos e --seconds nas rodadas.")
    for s, n, g in tudo[: a.n]:
        print(f"{s:7.1f} s  {g:<12} {n}")
    trocar(d.get("cases", {}), d.get("cases", {}))


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    du, re_, rl, pe = (s.add_parser(x) for x in ("due", "record", "report", "heavy"))
    rl.add_argument("arquivos", nargs="+", help="o XML do -testResults, ou o JSON do -ReportExportPath. Passe juntos os de um mesmo grupo")
    rl.add_argument("--forget", dest="esquecer", action="store_true", help="tira do registro os testes que não apareceram, porque foram apagados")
    pe.add_argument("--n", type=int, default=10)
    du.add_argument("--moment", dest="momento", choices=MOMENTOS, default="wave")
    re_.add_argument("id")
    re_.add_argument("resultado", choices=["pass", "fail"])
    re_.add_argument("--seconds", dest="segundos", type=float)
    re_.add_argument("--moment", dest="momento", choices=MOMENTOS)
    for x in (du, re_, rl, pe):
        x.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    {"due": mostrar, "record": guardar, "report": relatorio, "heavy": pesados}[a.acao](a)


if __name__ == "__main__":
    main()

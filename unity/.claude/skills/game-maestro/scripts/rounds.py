#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Cria o plano de testes da versão e cria, registra e fecha as rodadas com o jogo rodando.

  uv run rounds.py plan --root .                       cria docs/versions/vX.Y.Z/test-plan.md, com os testes da versão anterior
  uv run rounds.py check-plan --root .                 confere quem faz cada teste, quando, como e onde fica anotado
  uv run rounds.py new "First loop" --kind smoke|feature|regression|explore|release --build a1b2c3d --root . [--plan T012] [--test-plan [--all]]
  uv run rounds.py add R01 --who ai|human --from C003 --steps "..." --expected "..." --root .
  uv run rounds.py result R01 K2 pass|fail|blocked --evidence "..." [--fix C004] --root .
  uv run rounds.py check R01 --root .                  o que falta e o resultado até aqui
  uv run rounds.py next R01 --build b2c3d4e --root .   fecha e abre a seguinte, com o que não passou e os básicos rápidos
  uv run rounds.py close R01 --root .                  fecha, só se a rodada passou

Os casos ficam em docs/versions/vX.Y.Z/rounds/. Só usa a biblioteca padrão.
"""
import argparse
import datetime
import pathlib
import re
import sys

sys.dont_write_bytecode = True
import config  # noqa: E402
import project  # noqa: E402
import testruns  # noqa: E402
import texts  # noqa: E402

TIPOS = ["smoke", "feature", "regression", "explore", "release"]
RESULTADOS = ["pass", "fail", "blocked"]
COLUNAS = ["caso", "quem", "de", "passos", "esperado", "resultado", "prova", "conserto"]
# Do plano de testes: o tipo diz quem pode executar
QUEM = {"automatic": ["programmer"], "live": ["ai", "human"], "playtest": ["players"]}
QUANDO = ["commit", *TIPOS]
RISCOS = ["high", "medium", "low"]
COL_PLANO = ["teste", "o que", "risco", "tipo", "quem", "quando", "como", "esperado", "onde", "ritmo", "cobre", "tarefa"]
RITMOS = ["fast", "slow"]
COMPLETO = "smoke-full"  # básico demorado: não se repete a cada rodada
MAX_CASOS = 15  # acima disso ninguém confere com atenção: abra outra rodada
GRAVES = {"blocker", "high"}
# Não é prova: não diz o que foi visto
VAZIA = re.compile(r"(ok|pass(ed)?|works?|worked|fine|yes|sim|certo|funcion(a|ou)|passou|deu certo|tested|testado)[.! ]*", re.I)


def linha(c):
    return "| " + " | ".join(re.sub(r"\s+", " ", str(c.get(k, "") or "")).strip().replace("|", "/") for k in COLUNAS) + " |"


def ler(f):
    texto = f.read_text(encoding="utf-8-sig")
    casos = []
    for x in texto.splitlines():
        if re.match(r"\|\s*K\d+\s*\|", x):
            partes = [p.strip() for p in x.strip().strip("|").split("|")]
            casos.append(dict(zip(COLUNAS, partes + [""] * (len(COLUNAS) - len(partes)))))
    m = re.search(r"^# (.+)$", texto, re.M)
    return {"arquivo": f, "texto": texto, "casos": casos, "titulo": m[1] if m else f.stem, **{k: v for k, v in project.cabecalho(f).items() if k not in ("arquivo", "texto", "casos", "titulo")}}


def todas(raiz):
    return [ler(f) for f in project.arquivos(raiz, "round")]


def achar(raiz, ident):
    r = next((r for r in todas(raiz) if r.get("id") == ident), None)
    return r or sys.exit(f"Erro: não achei a rodada {ident} na versão atual.")


def consertos(raiz):
    return {c.get("id", f.stem): c for f in project.arquivos(raiz, "fix") for c in [project.cabecalho(f)]}


def gravar(r, casos=None, **campos):
    """Reescreve só a tabela de casos e as chaves pedidas. O resto do texto fica como está."""
    t = r["texto"]
    if casos is not None:
        linhas = t.splitlines()
        onde = [n for n, x in enumerate(linhas) if re.match(r"\|\s*K\d+\s*\|", x)]
        if onde:
            inicio = onde[0]
            linhas = [x for n, x in enumerate(linhas) if n not in onde]
        else:
            traco = next((n for n, x in enumerate(linhas) if re.fullmatch(r"\|(-+\|){8}", x)), None)
            inicio = len(linhas) if traco is None else traco + 1
        t = "\n".join(linhas[:inicio] + [linha(c) for c in casos] + linhas[inicio:]) + "\n"
    for k, v in campos.items():
        t = re.sub(rf"^{k}:.*$", f"{k}: {v}", t, count=1, flags=re.M) if re.search(rf"^{k}:", t.split("\n---", 1)[0], re.M) else t.replace("\n---\n", f"\n{k}: {v}\n---\n", 1)
    r["arquivo"].write_text(t, encoding="utf-8", newline="\n")


def do_plano(raiz, ident):
    """Os critérios que o plano manda conferir com o jogo rodando. Os automáticos já rodam sozinhos."""
    f = project.versao(raiz) / "plans" / f"{ident}.md"
    if not f.exists():
        sys.exit(f"Erro: não achei o plano {f}.")
    casos = []
    for x in project.secao(texts.padrao(f.read_text(encoding="utf-8-sig")), "How it will be tested").splitlines():
        p = [y.strip() for y in x.strip().strip("|").split("|")]
        if len(p) >= 4 and (m := re.match(r"A\d+", p[0])) and not p[1].lower().startswith("auto"):
            casos.append({"quem": "ai", "de": f"{ident}-{m[0]}", "passos": p[2], "esperado": p[3]})
    return casos


def linhas_do_plano(texto):
    return [dict(zip(COL_PLANO, p + [""] * (len(COL_PLANO) - len(p)))) for x in texto.splitlines() if re.match(r"\|\s*V\d+\s*\|", x)
            for p in [[y.strip() for y in x.strip().strip("|").split("|")]]]


def quando(v):
    return [x.strip() for x in v["quando"].split(",") if x.strip()]


def planejar(a, raiz):
    pasta = project.versao(raiz)
    f = pasta / "test-plan.md"
    if f.exists():
        sys.exit(f"Erro: {f} já existe. Edite esse arquivo.")
    num = lambda p: tuple(map(int, project.NUMERO.fullmatch(p.name).groups()))
    antes = sorted((p for p in (raiz / "docs/versions").iterdir() if project.NUMERO.fullmatch(p.name) and num(p) < num(pasta) and (p / "test-plan.md").exists()), key=num) if (raiz / "docs/versions").is_dir() else []
    velhas = [x for x in (antes[-1] / "test-plan.md").read_text(encoding="utf-8-sig").splitlines() if re.match(r"\|\s*V\d+\s*\|", x)] if antes else []
    project.escrever(f, texts.de(raiz)["test_plan"].format(versao=pasta.name, hoje=datetime.date.today().isoformat(), linhas="".join(x + "\n" for x in velhas)))
    print(f"{len(velhas)} teste(s) vieram da {antes[-1].name}. Tire o que não vale mais." if velhas else "Preencha a tabela e rode 'check-plan'.")


def conferir_plano(a, raiz):
    f = project.versao(raiz) / "test-plan.md"
    if not f.exists():
        sys.exit("Erro: não há test-plan.md nesta versão. Crie com 'rounds.py plan'.")
    linhas, erros, vistos = linhas_do_plano(f.read_text(encoding="utf-8-sig")), [], set()
    tarefas = {project.cabecalho(x).get("id") for t in ("task", "fix") for x in project.arquivos(raiz, t)}
    for v in linhas:
        i = v["teste"]
        if i in vistos:
            erros.append(f"{i}: número repetido")
        vistos.add(i)
        for campo in ("o que", "como", "esperado", "onde"):
            if not v[campo] or "___" in v[campo]:
                erros.append(f"{i}: falta '{campo}'")
        if v["risco"] not in RISCOS:
            erros.append(f"{i}: risco é {', '.join(RISCOS)}")
        if v["tipo"] not in QUEM:
            erros.append(f"{i}: tipo é {', '.join(QUEM)}")
        elif v["quem"] not in QUEM[v["tipo"]]:
            erros.append(f"{i}: um teste {v['tipo']} é feito por {' ou '.join(QUEM[v['tipo']])}, não por '{v['quem']}'")
        if not quando(v) or [x for x in quando(v) if x not in QUANDO]:
            erros.append(f"{i}: quando é {', '.join(QUANDO)}, separados por vírgula")
        if v["ritmo"] and v["ritmo"] not in RITMOS:
            erros.append(f"{i}: speed é {' ou '.join(RITMOS)}")
        if v["ritmo"] == "fast" and (v["tipo"] == "live" or re.search(r"PlayMode|Functional", v["onde"])):
            erros.append(f"{i}: roda o jogo ou uma tela, então speed é slow")
        for t in re.findall(r"[A-Z]\d+", v["tarefa"]):
            if t not in tarefas:
                erros.append(f"{i}: a tarefa {t} não existe nesta versão")
    if not linhas:
        erros.append("nenhum teste. A linha começa com '| V1 |'")
    if erros:
        sys.exit("Erros:\n" + "\n".join(f"  - {x}" for x in erros))
    print(f"Plano de testes certo: {len(linhas)} teste(s).")
    for q in dict.fromkeys(x for g in QUEM.values() for x in g):
        meus = [v for v in linhas if v["quem"] == q]
        if meus:
            print(f"  {q:<10} {len(meus):>2}: " + ", ".join(v["teste"] for v in meus))
    if sem := [v["teste"] for v in linhas if v["tipo"] == "automatic" and not v["ritmo"]]:
        print(f"Aviso: {', '.join(sem)} sem speed (fast ou slow).")
    if soltos := [v["teste"] for v in linhas if v["tipo"] == "live" and v["risco"] == "high" and not testruns.caminhos(v)]:
        print(f"Aviso: {', '.join(soltos)} têm risco alto e não dizem o que cobrem. Sem 'covers', esperam como os outros demorados.")
    if frageis := [v["teste"] for v in linhas if v["risco"] == "high" and "release" not in quando(v) and "commit" not in quando(v)]:
        print(f"Aviso: {', '.join(frageis)} têm risco alto e não são refeitos antes de publicar.")


def da_versao(raiz, tipo, tudo=False):
    """Os testes ao vivo que o plano da versão pede para este tipo de rodada, menos os que não precisam repetir."""
    f = project.versao(raiz) / "test-plan.md"
    if not f.exists():
        sys.exit("Erro: não há test-plan.md nesta versão. Crie com 'rounds.py plan'.")
    d, agora, casos = testruns.abrir(raiz), testruns.foto(raiz), []
    for v in linhas_do_plano(f.read_text(encoding="utf-8-sig")):
        if v["tipo"] != "live" or tipo not in quando(v):
            continue
        etapa, motivo = testruns.decidir(raiz, v["teste"], testruns.DA_RODADA[tipo], d, agora, v)
        if etapa != "run" and not tudo:
            print(f"Fora desta rodada: {v['teste']} {v['o que']}, {motivo}")
            continue
        casos.append({"quem": v["quem"], "de": v["teste"], "passos": v["como"], "esperado": v["esperado"]})
    return casos


def criar(raiz, nome, tipo, build, casos, depois=None):
    if len(casos) > MAX_CASOS:
        sys.exit(f"Erro: {len(casos)} casos, e o máximo é {MAX_CASOS}. Divida em rodadas menores.")
    numeros = [int(m[1]) for f in (raiz / "docs/versions").glob("*/rounds/*.md") if (m := re.match(r"R(\d+)", f.name))]
    ident = f"R{max(numeros, default=0) + 1:02d}"
    for n, c in enumerate(casos, 1):
        c["caso"] = f"K{n}"
    limpo = re.sub(r"[^a-z0-9]+", "-", project.sem_acento(nome)).strip("-")[:50].strip("-") or "unnamed"
    topo = [f"id: {ident}", "status: doing", f"kind: {tipo}", f"build: {build}"] + ([f"after: {depois}"] if depois else []) + [f"created: {datetime.date.today().isoformat()}"]
    texto = texts.de(raiz)["models"]["round"].replace("{casos}", "".join(linha(c) + "\n" for c in casos))
    project.escrever(project.pasta(raiz, "round") / f"{ident}-{limpo}.md", "---\n" + "\n".join(topo) + f"\n---\n# {ident} {nome}\n\n" + texto)
    return ident


def novo(a, raiz):
    project.versao(raiz)
    if aberta := next((r for r in todas(raiz) if r.get("status") == "doing"), None):
        sys.exit(f"Erro: {aberta['titulo']} ainda está aberta. Termine com check, next ou close.")
    if not a.nome.strip():
        sys.exit("Erro: dê um nome.")
    # O segundo joga até o fim: é o demorado dos quatro
    casos = [{"quem": "ai", "de": COMPLETO if n == 1 else "smoke", "passos": p, "esperado": e} for n, (p, e) in enumerate(texts.de(raiz)["smoke"])]
    for p in a.plano:
        casos += do_plano(raiz, p)
    if a.da_versao:
        casos += da_versao(raiz, a.tipo, a.tudo)
    ident = criar(raiz, a.nome.strip(), a.tipo, a.build, casos)
    print(f"{ident}: {len(casos)} caso(s), {len(texts.de(raiz)['smoke'])} deles básicos. Acrescente os outros com 'rounds.py add {ident}'.")


def aberta_ou_erro(r):
    if r.get("status") != "doing":
        sys.exit(f"Erro: {r['titulo']} já foi fechada. O que foi registrado não muda: abra outra rodada.")


def acrescentar(a, raiz):
    r = achar(raiz, a.id)
    aberta_ou_erro(r)
    if len(r["casos"]) >= MAX_CASOS:
        sys.exit(f"Erro: a rodada já tem {MAX_CASOS} casos. Deixe para a seguinte.")
    n = max((int(c["caso"][1:]) for c in r["casos"]), default=0) + 1
    gravar(r, r["casos"] + [{"caso": f"K{n}", "quem": a.quem, "de": a.origem, "passos": a.passos, "esperado": a.esperado}])
    print(f"{a.id} K{n} criado")


def registrar(a, raiz):
    r = achar(raiz, a.id)
    aberta_ou_erro(r)
    c = next((c for c in r["casos"] if c["caso"] == a.caso), None) or sys.exit(f"Erro: {a.id} não tem o caso {a.caso}.")
    prova = (a.prova or c["prova"]).strip()
    if not prova or VAZIA.fullmatch(prova):
        sys.exit("Erro: em --evidence, diga o que foi visto: valor lido, texto na tela, arquivo da imagem ou linha do log.")
    if a.conserto and a.conserto not in consertos(raiz):
        sys.exit(f"Erro: a ficha {a.conserto} não existe. Crie com 'project.py new fix'.")
    if a.conserto and a.resultado != "fail":
        sys.exit("Erro: --fix só vale para um caso que falhou.")
    c.update(resultado=a.resultado, prova=prova, conserto=a.conserto or (c["conserto"] if a.resultado == "fail" else ""))
    gravar(r, r["casos"])
    print(f"{a.id} {a.caso}: {a.resultado}")
    if a.resultado != "blocked" and (m := re.match(r"V\d+\b", c["de"])):
        testruns.anotar(raiz, m[0], a.resultado, a.segundos, testruns.DA_RODADA.get(r.get("kind")))
    if a.resultado == "fail" and not c["conserto"]:
        print("Falta a ficha do defeito: 'project.py new fix', depois repita com --fix.")
    if a.resultado == "pass" and (m := re.search(r"\bC\d+\b", c["de"])):
        print(f"{m[0]} passou no jogo. Já dá para fechar a ficha com esta prova.")


def estado(r, fichas):
    """(etapa, ids). Etapas: run, triage, fix, next, passed."""
    por = lambda *x: [c["caso"] for c in r["casos"] if c["resultado"] in x]
    falhas = [c for c in r["casos"] if c["resultado"] == "fail"]
    if sem := [c["caso"] for c in falhas if c["conserto"] not in fichas]:
        return "triage", sem
    abertas = [c["conserto"] for c in falhas if fichas[c["conserto"]].get("severity") in GRAVES and fichas[c["conserto"]].get("status") not in ("review", "done", "cancelled")]
    # Com um bloqueio, o resto da rodada espera: testar sobre um jogo quebrado gasta à toa
    if [i for i in abertas if fichas[i].get("severity") == "blocker"]:
        return "fix", list(dict.fromkeys(abertas))
    # Parou por um bloqueio ou por um caso básico, e já há conserto: o que não foi testado vai para a seguinte
    if [c for c in falhas if fichas[c["conserto"]].get("status") in ("review", "done") and (fichas[c["conserto"]].get("severity") == "blocker" or c["de"].startswith("smoke"))]:
        return "next", [c["caso"] for c in r["casos"] if c["resultado"] != "pass"]
    if faltam := [c["caso"] for c in r["casos"] if c["resultado"] not in RESULTADOS] or ([] if r["casos"] else ["nenhum caso"]):
        return "run", faltam
    if abertas:
        return "fix", list(dict.fromkeys(abertas))
    repetir = por("blocked") + [c["caso"] for c in falhas if fichas[c["conserto"]].get("severity") in GRAVES or fichas[c["conserto"]].get("status") in ("review", "done")]
    return ("next", repetir) if repetir else ("passed", por("fail"))


def corrente(raiz, r):
    """Quantas rodadas seguidas já houve, contando esta."""
    mapa, n = {x.get("id"): x for x in todas(raiz)}, 1
    while (r := mapa.get(r.get("after"))) and n < 99:
        n += 1
    return n


def passo(raiz, r):
    etapa, ids = estado(r, consertos(raiz))
    limite = config.ler(raiz)[0]["team.test_rounds"]
    if etapa == "next" and corrente(raiz, r) >= limite:
        return etapa, f"Já foram {limite} rodadas sem passar. Pare e decida com o usuário: rever o plano, cortar ou abrir mais uma ('next --more')"
    return etapa, {"run": f"Continuar a rodada {r['titulo']}: falta testar {', '.join(ids)}", "triage": f"Criar a ficha de {', '.join(ids)} da rodada {r['titulo']}",
                   "fix": f"Consertar {', '.join(ids)}, achado na rodada {r['titulo']}", "next": f"Abrir a rodada seguinte a {r['titulo']}, para repetir {', '.join(ids)}",
                   "passed": f"Fechar a rodada {r['titulo']}, que passou"}[etapa]


def conferir(a, raiz):
    r = achar(raiz, a.id)
    print(f"{r['titulo']} | {r.get('kind')} | build {r.get('build')} | rodada {corrente(raiz, r)} da série")
    print(", ".join(f"{x or 'falta'} {n}" for x in (*RESULTADOS, "") if (n := sum(c["resultado"] == x for c in r["casos"]))) or "sem casos")
    for c in r["casos"]:
        print(f"  {c['caso']:<4} {c['resultado'] or 'falta':<8} {c['quem']:<6} {c['passos'][:70]}" + (f"  -> {c['conserto']}" if c["conserto"] else ""))
    print("\nPróximo passo: " + (passo(raiz, r)[1] if r.get("status") == "doing" else f"nenhum, a rodada está fechada ({r.get('result', r.get('status'))})"))


def seguinte(a, raiz):
    r = achar(raiz, a.id)
    aberta_ou_erro(r)
    etapa, texto = passo(raiz, r)
    if etapa == "passed":
        sys.exit("Erro: esta rodada passou. Use 'close'.")
    if etapa != "next":
        sys.exit(f"Erro: ainda não dá para abrir a seguinte. {texto}.")
    if corrente(raiz, r) >= config.ler(raiz)[0]["team.test_rounds"] and not a.mais:
        sys.exit(f"Erro: {texto}.")
    fichas = consertos(raiz)
    repetir, casos = estado(r, fichas)[1], []
    # Jogar tudo de novo só vale a pena depois de um conserto grave, ou antes de publicar
    inteiro = r.get("kind") == "release" or any(fichas.get(c["conserto"], {}).get("severity") in GRAVES for c in r["casos"] if c["resultado"] == "fail")
    for c in r["casos"]:
        if c["caso"] in repetir or c["de"].startswith("smoke") and (inteiro or not c["de"].startswith(COMPLETO)):
            de = c["de"] if not c["conserto"] or c["conserto"] in c["de"] else f"{c['de']}, {c['conserto']}"
            casos.append({k: c[k] for k in ("quem", "passos", "esperado")} | {"de": de})
    nome = re.sub(r"^R\d+ ", "", r["titulo"])
    novo_ = criar(raiz, nome, r.get("kind", "feature"), a.build, casos, r["id"])
    gravar(r, status="done", result="failed")
    print(f"{novo_}: repete {', '.join(repetir)} e os básicos" + ("" if inteiro else " rápidos") + ". Acrescente o que fica perto do que foi consertado.")


def fechar(a, raiz):
    r = achar(raiz, a.id)
    aberta_ou_erro(r)
    etapa, texto = passo(raiz, r)
    if etapa != "passed":
        sys.exit(f"Erro: a rodada não passou. {texto}.")
    gravar(r, status="done", result="passed")
    ficou = estado(r, consertos(raiz))[1]
    print(f"{r['titulo']}: passou" + (f", com {', '.join(ficou)} para depois (gravidade média ou baixa)." if ficou else "."))


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    pl, cp = s.add_parser("plan"), s.add_parser("check-plan")
    n, ad, re_, ck, nx, cl = (s.add_parser(x) for x in ("new", "add", "result", "check", "next", "close"))
    n.add_argument("nome")
    n.add_argument("--kind", dest="tipo", choices=TIPOS, default="feature")
    n.add_argument("--plan", dest="plano", action="append", default=[])
    n.add_argument("--test-plan", dest="da_versao", action="store_true", help="traz os testes ao vivo do test-plan.md marcados para este tipo de rodada")
    n.add_argument("--all", dest="tudo", action="store_true", help="com --test-plan, traz também os que já passaram e não mudaram")
    re_.add_argument("--seconds", dest="segundos", type=float, help="quanto o caso levou, para estimar o tempo e achar os mais pesados")
    for x in (n, nx):
        x.add_argument("--build", required=True, help="commit ou número do jogo gerado que está sendo testado")
    for x in (ad, re_, ck, nx, cl):
        x.add_argument("id")
    ad.add_argument("--who", dest="quem", choices=["ai", "human"], default="ai")
    ad.add_argument("--from", dest="origem", default="explore", help="T012-A1, C003, smoke ou explore")
    ad.add_argument("--steps", dest="passos", required=True)
    ad.add_argument("--expected", dest="esperado", required=True)
    re_.add_argument("caso")
    re_.add_argument("resultado", choices=RESULTADOS)
    re_.add_argument("--evidence", dest="prova", default="")
    re_.add_argument("--fix", dest="conserto")
    nx.add_argument("--more", dest="mais", action="store_true", help="passa do limite team.test_rounds, só com o sim do usuário")
    for x in (pl, cp, n, ad, re_, ck, nx, cl):
        x.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    {"plan": planejar, "check-plan": conferir_plano, "new": novo, "add": acrescentar, "result": registrar, "check": conferir, "next": seguinte, "close": fechar}[a.acao](a, pathlib.Path(a.raiz))


if __name__ == "__main__":
    main()

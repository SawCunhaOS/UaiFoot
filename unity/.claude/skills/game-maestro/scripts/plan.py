#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Cria e confere o plano que divide uma tarefa entre vários programadores.

  uv run plan.py new T012 "Tower shoots the nearest" --root .
  uv run plan.py check docs/versions/v0.1.0/plans/T012.md [other.md ...] [--max 4]

'check' exige o quê, como, teste e critério de aceite, acha dois pacotes no mesmo arquivo e mostra as ondas: o que pode rodar ao
mesmo tempo. Recusa mais de 3 pacotes ou 10 critérios, porque uma tarefa é uma funcionalidade só. Sai com 1 se há erro.
Nunca sobrescreve um plano. Só usa a biblioteca padrão.
"""
import argparse
import datetime
import pathlib
import re
import sys

sys.dont_write_bytecode = True
import project  # noqa: E402
import route  # noqa: E402
import texts  # noqa: E402

SECOES = ["What will be developed", "Current state", "How it will be", "Packages", "How it will be tested", "Acceptance criteria", "Risks", "Out of the plan", "Questions"]
GUIAS = {x.strip() for t in (texts.EN, texts.EM_PT) for x in texts.padrao(t["plan"]).splitlines() if x.strip()}
VAGO = re.compile(r"\b(TBD|TODO|to be defined|to be decided|if needed|a definir|a decidir|ver depois|se necess[aá]rio)\b", re.I)
MAX_SKILLS = 2  # além das que o subagente já recebe: mais que isso e nenhuma é seguida direito
MAX_PACOTES, MAX_CRITERIOS = 3, 10  # acima disso não é uma funcionalidade só
NADA = {"", "none", "-", "no", "nenhum", "nenhuma", "não", "nao"}


def novo(a):
    if not re.fullmatch(r"[A-Z]\d+", a.id):
        sys.exit("Erro: use o id da ficha, como T012 ou C003.")
    raiz = pathlib.Path(a.raiz)
    f = project.versao(raiz) / "plans" / f"{a.id}.md"
    if f.exists():
        sys.exit(f"Erro: {f} já existe. Edite esse arquivo.")
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(texts.de(raiz)["plan"].format(id=a.id, nome=a.nome.strip(), hoje=datetime.date.today().isoformat()), encoding="utf-8")
    print(f"criado   {f}")


def secoes(texto):
    partes = re.split(r"^## +(.+?)\s*$", texto, flags=re.M)
    return dict(zip(partes[1::2], partes[2::2]))


def lista(valor):
    return [x.strip().strip("`").strip() for x in re.split(r"[,;]", valor) if x.strip().strip("`").strip().lower() not in NADA]


def raiz_do_jogo(caminho):
    return next((p.parent for p in caminho.resolve().parents if p.name == "docs"), pathlib.Path.cwd())


def conferir_skills(chave, campos, arqs, feito, existem, erros, avisos):
    """Skill é obrigatória: o pacote diz qual ou por que nenhuma serve, e só fica pronto se ela foi usada."""
    valor = campos.get("skills", "")
    if re.match(r"(none|nenhuma?)\b", valor, re.I) or not valor.strip():
        motivo = re.sub(r"^(none|nenhuma?)\b[\s:,.-]*", "", valor, flags=re.I).strip()
        if len(motivo) < 10:
            (avisos if feito else erros).append(f"{chave}: diga em 'skills' qual usar (ache com route.py search), ou 'none: motivo' se nenhuma serve")
        return []
    nomes = lista(valor)
    if faltam := [n for n in nomes if n.split(":")[-1] not in existem]:
        (avisos if feito else erros).append(f"{chave}: a skill {', '.join(faltam)} não está instalada. Confira o nome com route.py search")
    if len(nomes) > MAX_SKILLS:
        erros.append(f"{chave}: {len(nomes)} skills, e o máximo é {MAX_SKILLS}. Fique com as do assunto principal, ou divida o pacote")
    if any(re.search(r"(^|/)tests?/|tests?\.(cs|cpp)$", a, re.I) for a in arqs) and not any("test" in n for n in nomes):
        avisos.append(f"{chave}: escreve teste sem uma skill de teste (code-tests-unity ou code-tests-unreal)")
    if feito and "used" not in campos:
        avisos.append(f"{chave}: plano antigo, sem 'used'. Não dá para saber se as skills foram usadas")
    elif feito and (sem := [n for n in nomes if n not in lista(campos["used"])]):
        erros.append(f"{chave}: está done, mas 'used' não tem {', '.join(sem)}. Peça ao programador que confira o pacote com ela, e só então anote")
    return nomes


def ler(caminho, erros, avisos):
    try:
        texto = caminho.read_text(encoding="utf-8-sig")
    except OSError as e:
        sys.exit(f"Erro: não consegui ler {caminho}: {e.strerror}")
    texto = texts.padrao(texto)
    m = re.search(r"^id:\s*(\S+)", texto, re.M)
    ident = m[1] if m else caminho.stem
    s = secoes(texto)
    for n in SECOES:
        if n not in s:
            erros.append(f"{ident}: falta a seção '{n}'")
        elif n not in ("Packages", "Risks", "Out of the plan") and not [x for x in s[n].splitlines() if x.strip() and x.strip() not in GUIAS]:
            erros.append(f"{ident}: a seção '{n}' está vazia")
    if "___" in texto:
        erros.append(f"{ident}: ainda há ___ para preencher")
    aceite = s.get("Acceptance criteria", "")
    criterios = dict(re.findall(r"^- \[[ xX]\] *(A\d+)\b[ :.-]*(.*)$", aceite, re.M))
    if not criterios:
        erros.append(f"{ident}: nenhum critério de aceite. A linha é '- [ ] A1: Given..., when..., then...'")
    if len(re.findall(r"^- \[[ xX]\] *A\d+", aceite, re.M)) != len(criterios):
        erros.append(f"{ident}: número de critério de aceite repetido")
    testados = set(re.findall(r"\bA\d+\b", s.get("How it will be tested", "")))
    for c in criterios:
        if c not in testados:
            erros.append(f"{ident}: {c} não aparece em 'How it will be tested'")
    cobertos = set()
    pacotes = {}
    existem = set(route.coletar(raiz_do_jogo(caminho))) | route.CONDUTORAS
    partes = re.split(r"^### +(P\d+)\b[ .:-]*(.*)$", s.get("Packages", ""), flags=re.M)
    for num, nome, corpo in zip(partes[1::3], partes[2::3], partes[3::3]):
        chave = f"{ident}-{num}"
        if chave in pacotes:
            erros.append(f"{chave}: número repetido")
        campos = {k.strip().lower(): v.strip() for k, v in re.findall(r"^- ([\w ]+?):[ \t]*(.*)$", corpo, re.M)}
        arqs = lista(campos.get("files", ""))
        if not arqs:
            erros.append(f"{chave}: diga em 'files' quais arquivos são dele")
        if len(arqs) > 8:
            avisos.append(f"{chave}: {len(arqs)} arquivos. Dá para dividir?")
        for t in ("What", "How", "How to test", "Done when"):
            b = re.search(rf"\*\*{t}:?\*\*:?(.*?)(?=^\*\*|\Z)", corpo, re.M | re.S)
            if not b or not b[1].strip():
                erros.append(f"{chave}: falta '{t}'")
        if v := VAGO.search(corpo):
            avisos.append(f"{chave}: '{v[0]}' deixa a decisão para o programador")
        dep = [d if "-" in d else f"{ident}-{d}" for d in re.findall(r"(?:[A-Z]\d+-)?P\d+", campos.get("depends on", ""))]
        meus = re.findall(r"\bA\d+\b", campos.get("acceptance", ""))
        cobertos |= set(meus)
        if sem := [x for x in meus if x not in criterios]:
            erros.append(f"{chave}: acceptance {', '.join(sem)} não existe em 'Acceptance criteria'")
        estado = campos.get("status", "backlog").lower()
        if estado not in ("backlog", "done"):
            erros.append(f"{chave}: status é 'backlog' ou 'done', não '{estado}'")
        pacotes[chave] = {"nome": nome.strip(), "arquivos": arqs, "dep": dep, "done": estado == "done",
                          "editor": campos.get("editor", "no").lower().startswith("yes"), "skills": conferir_skills(chave, campos, arqs, estado == "done", existem, erros, avisos)}
    for c in criterios:
        if c not in cobertos:
            erros.append(f"{ident}: nenhum pacote entrega o {c}. Ponha em 'acceptance:' do pacote")
    for quantos, teto, nome in ((len(pacotes), MAX_PACOTES, "pacotes"), (len(criterios), MAX_CRITERIOS, "critérios de aceite")):
        if quantos > teto:
            erros.append(f"{ident}: {quantos} {nome}, e o máximo é {teto}. Uma tarefa é uma funcionalidade só: divida em tarefas menores, cada uma com o seu plano")
    if not pacotes:
        erros.append(f"{ident}: nenhum pacote. O título é '### P1 Name'")
    p = " ".join(x.strip() for x in s.get("Questions", "").splitlines() if x.strip() and x.strip() not in GUIAS)
    if p and p.strip(' ."').lower() not in NADA:
        avisos.append(f"{ident}: há perguntas para o usuário. Resolva antes de construir")
    return pacotes


def raiz_fixa(caminho):
    """'Assets/Torre/**' cobre tudo dentro de Assets/Torre. Sem diferença de maiúscula, como no Windows."""
    c = caminho.replace("\\", "/").removeprefix("./").lower()
    m = re.search(r"[*?\[]", c)
    return (c[: m.start()], True) if m else (c, c.endswith("/"))


def mesmo(a, b):
    (x, px), (y, py) = raiz_fixa(a), raiz_fixa(b)
    return x == y or (px and y.startswith(x)) or (py and x.startswith(y))


def choque(p, q):
    return next((a for a in p["arquivos"] for b in q["arquivos"] if mesmo(a, b)), None)


def ondas(pacotes, maximo):
    """Agrupa o que falta. Devolve (ondas, pacotes presos em um ciclo, motivos de espera)."""
    prontos = {n for n, p in pacotes.items() if p["done"]}
    falta = [n for n in pacotes if n not in prontos]
    saida, motivos = [], {}
    while falta:
        onda = []
        for n in falta:
            p = pacotes[n]
            if not set(p["dep"]) <= prontos:
                continue
            if len(onda) == maximo:
                motivos.setdefault(n, f"a onda já tem {maximo}")
                continue
            outro = next((o for o in onda if choque(p, pacotes[o])), None)
            if outro:
                motivos[n] = f"mexe em {choque(p, pacotes[outro])}, que é de {outro}"
                continue
            if p["editor"] and any(pacotes[o]["editor"] for o in onda):
                motivos[n] = "só um por vez no editor"
                continue
            onda.append(n)
        if not onda:
            return saida, falta, motivos
        saida.append(onda)
        prontos |= set(onda)
        falta = [n for n in falta if n not in onda]
    return saida, [], motivos


def testes_da_tarefa(caminho, pacotes, erros):
    """O que o plano de testes da versão deu para esta tarefa tem que aparecer no plano dela."""
    f = caminho.resolve().parent.parent / "test-plan.md"
    if not f.is_file() or not pacotes or all(p["done"] for p in pacotes.values()):
        return
    import rounds
    texto = caminho.read_text(encoding="utf-8-sig")
    faltam = [f"{v['teste']} ({v['o que']})" for v in rounds.linhas_do_plano(f.read_text(encoding="utf-8-sig"))
              if v["tipo"] != "playtest" and caminho.stem in re.findall(r"[A-Z]\d+", v["tarefa"]) and not re.search(rf"\b{v['teste']}\b", texto)]
    if faltam:
        erros.append(f"{caminho.stem}: o test-plan.md da versão pede {', '.join(faltam)} nesta tarefa. Cite em 'How it will be tested'")


def conferir(a):
    erros, avisos, pacotes = [], [], {}
    for f in a.planos:
        lidos = ler(pathlib.Path(f), erros, avisos)
        testes_da_tarefa(pathlib.Path(f), lidos, erros)
        for n, p in lidos.items():
            if n in pacotes:
                erros.append(f"{n}: aparece em dois planos")
            pacotes[n] = p
    for n, p in pacotes.items():
        for d in p["dep"]:
            if d not in pacotes:
                erros.append(f"{n}: depende de {d}, que não existe nos planos conferidos")
    grupos, presos, motivos = ([], [], {}) if any("não existe nos planos" in e for e in erros) else ondas(pacotes, a.maximo)
    if presos:
        erros.append(f"dependência em círculo entre {', '.join(presos)}")
    for titulo, itens in (("Erros", erros), ("Avisos", avisos)):
        if itens:
            print(f"{titulo}:\n" + "\n".join(f"  - {x}" for x in itens))
    if erros:
        sys.exit("\nConserte o plano antes de construir.")
    feitos = sum(p["done"] for p in pacotes.values())
    print(f"Plano certo: {len(pacotes)} pacote(s), {feitos} feito(s).")
    if not grupos:
        print("Tudo construído. Falta revisar e conferir o critério de aceite no jogo.")
    for k, onda in enumerate(grupos, 1):
        print(f"\nOnda {k}: {len(onda)} programador(es)" + (" ao mesmo tempo" if len(onda) > 1 else ""))
        for n in onda:
            p = pacotes[n]
            print(f"  {n}  {p['nome']}" + ("  [editor]" if p["editor"] else "") + (f"  ({motivos[n]})" if n in motivos else "") + (f"\n      skills: {', '.join(p['skills'])}" if p["skills"] else ""))


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    n = s.add_parser("new")
    n.add_argument("id")
    n.add_argument("nome")
    n.add_argument("--root", dest="raiz", default=".")
    c = s.add_parser("check")
    c.add_argument("planos", nargs="+")
    c.add_argument("--max", dest="maximo", type=int, default=4, help="programadores ao mesmo tempo (padrão: 4)")
    a = p.parse_args()
    if a.acao == "check" and a.maximo < 1:
        sys.exit("Erro: --max precisa ser 1 ou mais.")
    {"new": novo, "check": conferir}[a.acao](a)


if __name__ == "__main__":
    main()

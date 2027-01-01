#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Cria e lê os documentos de um projeto de jogo.

  uv run project.py init    --root . --track fast|full --engine "Unity 6000.7"
  uv run project.py status  --root .
  uv run project.py new task|fix|change|milestone "Name" --root . [--milestone E01] [--severity high]
  uv run project.py prototypes --root .                  todos os protótipos: pergunta, estado e o que falta levar para o jogo
  uv run project.py version v1.1.0 --root . [--rename]   fecha a versão atual e abre outra; o que está aberto passa junto
  uv run project.py search "drone rota" --root .         procura nas versões anteriores, que os outros comandos não leem
  uv run project.py migrate --root .     passa um docs/ de antes da versão 1.2.0 para os nomes em inglês

Cada versão tem a sua pasta em docs/versions/. Nunca sobrescreve um arquivo que já existe. Só usa a biblioteca padrão.
"""
import argparse
import datetime
import pathlib
import re
import sys
import unicodedata

sys.dont_write_bytecode = True
import texts  # noqa: E402

FASES = ["idea", "plan", "build", "release", "live", "closed"]
EST_TRABALHO = ["backlog", "ready", "doing", "review", "done", "cancelled"]
MIN_TAREFAS = 3  # tarefas na versão a partir das quais o plano de testes é um passo
TIPOS = {
    "milestone": ("milestones", "E", 2, ["backlog", "doing", "done", "cancelled"]),
    "task": ("tasks", "T", 3, EST_TRABALHO),
    "fix": ("fixes", "C", 3, EST_TRABALHO),
    "change": ("changes", "M", 3, ["proposed", "accepted", "refused"]),
    "round": ("rounds", "R", 2, ["doing", "done", "cancelled"]),  # quem cria e fecha é o rounds.py
}
GRAVIDADES = ["blocker", "high", "medium", "low"]
FIM = {"done", "cancelled"}
# Relidos toda hora: acima disso, custam a cada conversa
TETO_LINHAS = 200
PESADOS, TETO_MB = {".png", ".jpg", ".jpeg", ".webp", ".gif", ".psd", ".kra", ".ttf", ".otf", ".woff", ".woff2", ".mp4", ".wav", ".mp3", ".ogg"}, 5
CRESCEM = {
    "STATUS.md": "As decisões ficam em docs/decisions.md: rode docs.py tidy",
    "decisions.md": "Passe as que não valem mais para o summary.md da versão em que mudaram, e junte as que dizem o mesmo",
    "improvements.md": "Tire o que já foi feito ou recusado (game-improve)",
    "design/game.md": "Passe para a trilha completa, com um arquivo por assunto (game-maestro)",
    "technical/architecture.md": "Junte regras parecidas e leve os motivos para docs/technical/decisions/",
}
ANTIGO = "este docs/ usa os nomes de antes da versão 1.2.0. Faça um commit e rode 'project.py migrate --root .' para passar para o inglês."
NUMERO = re.compile(r"v(\d+)\.(\d+)\.(\d+)")
# De antes da 1.2.0 para agora
CAMINHOS = [("ESTADO.md", "STATUS.md"), ("melhorias.md", "improvements.md"), ("encerramento.md", "closing.md"),
            ("tecnico/arquitetura.md", "technical/architecture.md"), ("tecnico/raio-x.md", "technical/survey.md"), ("tecnico/decisoes", "technical/decisions"),
            ("design/niveis", "design/levels"), ("design/pesquisa-ideia.json", "design/idea-research.json"),
            *((f"design/{x}.md", f"design/{y}.md") for x, y in (("jogo", "game"), ("conceito", "concept"), ("escopo", "scope"), ("arte", "art"), ("narrativa", "narrative"),
              ("ideia", "idea"), ("historia", "story"), ("economia", "economy"), ("dificuldade", "difficulty"), ("balanceamento", "balancing")))]
PASTAS = {"entregas": "milestones", "tarefas": "tasks", "correcoes": "fixes", "mudancas": "changes", "planos": "plans"}  # planos por último: seguem a ficha
CAMPOS = {"estado": "status", "trilha": "track", "fase": "phase", "versao_publicada": "published_version", "entrega": "milestone", "gravidade": "severity",
          "criada": "created", "criado": "created", "arquivos": "files", "depende de": "depends on", "aceite": "acceptance"}
VALORES = dict(zip(
    "fila pronta fazendo revisar feita feito cancelada proposta aceita recusada bloqueia alta media baixa ideia plano construcao lancamento evolucao encerrado rapida completa nenhuma nenhum publicada preparando sim não nao".split(),
    "backlog ready doing review done done cancelled proposed accepted refused blocker high medium low idea plan build release live closed fast full none none published preparing yes no no".split())) | {"a escolher": "to choose"}

def cabecalho(caminho):
    linhas = caminho.read_text(encoding="utf-8-sig").splitlines()
    dados = {}
    if linhas and linhas[0].strip() == "---":
        for linha in linhas[1:]:
            if linha.strip() == "---":
                break
            chave, sep, valor = linha.partition(":")
            if sep:
                dados[chave.strip()] = valor.split(" #")[0].strip().strip("\"'")
    return dados


def secao(texto, titulo):
    m = re.search(rf"^## {titulo}\s*\n(.*?)(?=^## |\Z)", texto, re.M | re.S)
    return m.group(1).strip() if m else ""


def versao(raiz, erro=True):
    """Pasta da versão em que se trabalha. As anteriores ficam fora da leitura normal."""
    d = raiz / "docs"
    if not (d / "STATUS.md").exists():
        sys.exit("Erro: " + ANTIGO if (d / "ESTADO.md").exists() else "Erro: não achei docs/STATUS.md. Rode 'project.py init' primeiro ou confira --root.")
    v = cabecalho(d / "STATUS.md").get("working_version", "")
    if not NUMERO.fullmatch(v):
        sys.exit("Erro: em docs/STATUS.md, working_version precisa ser como v0.1.0.")
    return d / "versions" / v


def pasta(raiz, tipo):
    return versao(raiz) / TIPOS[tipo][0]


def arquivos(raiz, tipo):
    return sorted(pasta(raiz, tipo).glob("*.md"))


def escrever(caminho, texto):
    if caminho.exists():
        print(f"mantido  {caminho}")
        return
    caminho.parent.mkdir(parents=True, exist_ok=True)
    caminho.write_text(texto, encoding="utf-8")
    print(f"criado   {caminho}")


def iniciar(a, raiz):
    if not raiz.is_dir():
        sys.exit(f"Erro: a pasta {raiz} não existe.")
    d, texto = raiz / "docs", texts.de(raiz)
    if (d / "ESTADO.md").exists():
        sys.exit("Erro: " + ANTIGO)
    escrever(d / "STATUS.md", f"---\ntrack: {a.trilha}\nphase: idea\nengine: {a.engine}\nworking_version: {a.versao}\npublished_version: none\n---\n"
             + texto["status"].format(hoje=datetime.date.today().isoformat(), inicio=texto["started"], trilha=a.trilha))
    escrever(d / "decisions.md", texto["decisions"])
    escrever(d / "improvements.md", texto["improvements"])
    escrever(raiz / "CHANGELOG.md", texto["changelog"])
    for t in TIPOS:
        if t != "milestone" or a.trilha == "full":
            pasta(raiz, t).mkdir(parents=True, exist_ok=True)


def nova(a, raiz):
    versao(raiz)
    _, letra, casas, _ = TIPOS[a.tipo]
    nome = a.nome.strip()
    if not nome:
        sys.exit("Erro: dê um nome.")
    if a.entrega and not any(cabecalho(f).get("id") == a.entrega for f in arquivos(raiz, "milestone")):
        sys.exit(f"Erro: a entrega {a.entrega} não existe.")
    usados = [int(m.group(1)) for f in (raiz / "docs" / "versions").glob(f"*/{TIPOS[a.tipo][0]}/*.md") if (m := re.match(rf"{letra}(\d+)", f.name))]
    ident = f"{letra}{max(usados, default=0) + 1:0{casas}d}"
    limpo = unicodedata.normalize("NFKD", nome).encode("ascii", "ignore").decode().lower()
    limpo = re.sub(r"[^a-z0-9]+", "-", limpo).strip("-")[:50].strip("-") or "unnamed"
    campos = [f"id: {ident}", f"status: {'proposed' if a.tipo == 'change' else 'backlog'}"]
    if a.tipo == "task":
        if re.search(r"\s(e|and)\s|[,+/]", nome):
            print(f"Aviso: '{nome}' parece ter mais de uma funcionalidade. Cada tarefa é uma só, pequena e testável.")
        campos.append(f"milestone: {a.entrega or 'none'}")
        campos.append("skills: to choose")
        campos.append("depends: none")
    if a.tipo == "fix":
        campos.append(f"severity: {a.gravidade}")
        campos.append("skills: to choose")
    campos.append(f"created: {datetime.date.today().isoformat()}")
    escrever(pasta(raiz, a.tipo) / f"{ident}-{limpo}.md",
             "---\n" + "\n".join(campos) + f"\n---\n# {ident} {nome}\n\n" + texts.de(raiz)["models"][a.tipo])


def carregar(raiz, avisos):
    itens = {}
    for tipo, (_, _, _, validos) in TIPOS.items():
        itens[tipo] = []
        vistos = set()
        for f in arquivos(raiz, tipo):
            c = cabecalho(f)
            texto = texts.padrao(f.read_text(encoding="utf-8-sig"))
            m = re.search(r"^# (.+)$", texto, re.M)
            c.update(arquivo=f.name, titulo=m.group(1) if m else f.stem, texto=texto)
            c.setdefault("id", f.stem)
            if c.get("status") not in validos:
                avisos.append(f"{f.name}: status '{c.get('status', 'vazio')}' não existe. Use: {', '.join(validos)}")
                c["status"] = validos[0]
            if tipo == "fix" and c.get("severity") not in GRAVIDADES:
                avisos.append(f"{f.name}: severity precisa ser {', '.join(GRAVIDADES)}")
            if c["id"] in vistos:
                avisos.append(f"{f.name}: o id {c['id']} está repetido")
            vistos.add(c["id"])
            itens[tipo].append(c)
    return itens


def juntar(avisos):
    """O mesmo aviso em muitas fichas vira uma linha. Senão um projeto grande imprime centenas."""
    grupos = {}
    for x in avisos:
        m = re.match(r"([TCMER]\d+)(?:-\S+\.md)?:? (.*)", x)
        grupos.setdefault(m[2] if m else x, []).append(m[1] if m else None)
    for texto, ids in grupos.items():
        if len(ids) <= 3 or None in ids:
            yield from (f"{i} {texto}" if i else texto for i in ids)
        else:
            yield f"{len(ids)} fichas ({', '.join(ids[:3])}...): {texto}"


def aberta(f):
    return cabecalho(f).get("status") not in FIM | {"accepted", "refused"}


def abrir_versao(a, raiz):
    """Fecha a versão em que se trabalha e abre outra. O que não terminou passa junto; o resto fica onde está."""
    velha, nova_ = versao(raiz), raiz / "docs" / "versions" / a.numero
    if not NUMERO.fullmatch(a.numero):
        sys.exit("Erro: use um número como v1.2.0.")
    if nova_.exists() and any(nova_.rglob("*.md")):
        sys.exit(f"Erro: {nova_} já existe.")
    status = raiz / "docs" / "STATUS.md"
    texto = status.read_text(encoding="utf-8-sig")
    if a.renomear:
        if velha.exists():
            velha.rename(nova_)
        print(f"{velha.name} agora se chama {a.numero}")
    else:
        t = texts.de(raiz)
        linhas = {"done": [], "cancelled": [], "moved": []}
        for tipo in TIPOS:
            for f in arquivos(raiz, tipo):
                titulo = next((x[2:] for x in f.read_text(encoding="utf-8-sig").splitlines() if x.startswith("# ")), f.stem)
                passa = aberta(f)
                linhas["moved" if passa else "cancelled" if cabecalho(f).get("status") in ("cancelled", "refused") else "done"].append(f"- {titulo}")
                if passa:
                    plano = velha / "plans" / f"{cabecalho(f).get('id', f.stem)}.md"
                    for x in (f, plano):
                        if x.exists():
                            alvo = nova_ / x.relative_to(velha)
                            alvo.parent.mkdir(parents=True, exist_ok=True)
                            x.rename(alvo)
        for tipo in TIPOS:
            if tipo != "milestone" or cabecalho(status).get("track") == "full":
                (nova_ / TIPOS[tipo][0]).mkdir(parents=True, exist_ok=True)
        # O histórico de fases vai junto com a versão, para STATUS.md não crescer
        m = re.search(r"^## (?:Phase log|Histórico)[ \t]*\n+(\|.*\n\|[-| ]+\n)((?:\|.*\n?)*)", texto, re.M)
        registro = m[1] + m[2] if m and m[2] else ""
        if registro:
            texto = texto[: m.start(2)] + texto[m.end(2):]
        partes = [t["summary"].format(versao=velha.name)]
        partes += [f"## {t[k].format(versao=a.numero)}\n" + ("\n".join(v) or t["nothing"]) + "\n" for k, v in linhas.items()]
        escrever(velha / "summary.md", "\n".join(partes + ([f"## {t['log']}\n{registro}"] if registro else [])))
        print(f"{len(linhas['done'])} feita(s) ficam em {velha.name}, {len(linhas['moved'])} aberta(s) passaram para {a.numero}")
        if cabecalho(velha / "release.md" if (velha / "release.md").exists() else status).get("status") != "published":
            print(f"Aviso: {velha.name} não consta como publicada (release.md).")
    status.write_text(re.sub(r"^working_version:.*$", f"working_version: {a.numero}", texto, count=1, flags=re.M), encoding="utf-8", newline="\n")


def procurar(a, raiz):
    """Procura nas versões anteriores e mostra poucas linhas, para não abrir arquivo à toa."""
    termos, atual, achados = [sem_acento(x) for x in a.assunto.split()], versao(raiz), []
    for f in sorted((raiz / "docs" / "versions").glob("*/**/*.md")):
        if atual in f.parents or f.name == "summary.md":
            continue
        linhas = f.read_text(encoding="utf-8-sig", errors="ignore").splitlines()
        texto = sem_acento("\n".join(linhas))
        if n := sum(x in texto for x in termos):
            titulo = next((x[2:] for x in linhas if x.startswith("# ")), f.stem)
            trecho = next((x.strip() for x in linhas if not x.startswith("# ") and any(y in sem_acento(x) for y in termos)), "")
            achados.append((-n, -sum(y in sem_acento(titulo) for y in termos), f.relative_to(raiz).as_posix(), titulo, trecho[:140]))
    if not achados:
        print("Nada nas versões anteriores.")
    for *_, caminho, titulo, trecho in sorted(achados)[: a.n]:
        print(f"{titulo}\n" + (f"  {trecho}\n" if trecho else "") + f"  {caminho}")
    if len(achados) > a.n:
        print(f"... e mais {len(achados) - a.n}. Use palavras mais específicas.")


def sem_acento(x):
    return unicodedata.normalize("NFKD", x).encode("ascii", "ignore").decode().lower()


def migrar(a, raiz):
    """Troca pastas, nomes, chaves e estados. O texto que a pessoa escreveu, com os títulos, não muda."""
    d = raiz / "docs"
    if not (d / "ESTADO.md").exists():
        sys.exit("Nada para passar: não há docs/ESTADO.md.")
    pares = [(d / x, d / y) for x, y in CAMINHOS]
    if ocupados := [str(y) for y in [y for x, y in pares if x.exists()] + [d / "versions"] if y.exists()]:
        sys.exit("Erro: já existe " + ", ".join(ocupados) + ". Junte à mão e rode de novo. Nada foi mudado.")
    antes = cabecalho(d / "ESTADO.md")
    publicada = m[0] if (m := NUMERO.fullmatch(p if (p := antes.get("versao_publicada", "")).startswith("v") else "v" + p)) else None
    atual = seguinte(publicada) if publicada else "v0.1.0"

    def mover(x, y):
        y.parent.mkdir(parents=True, exist_ok=True)
        x.rename(y)

    for x, y in pares:
        if x.exists():
            mover(x, y)
    for f in sorted((d / "tecnico").rglob("*")):
        if f.is_file():
            mover(f, d / "technical" / f.relative_to(d / "tecnico"))
    for f in sorted((d / "lancamentos").glob("*.md")):
        mover(f, d / "versions" / f.stem / "release.md" if NUMERO.fullmatch(f.stem) else d / "versions" / atual / f.name)
    # Terminado fica na versão publicada; aberto, na próxima. Sem versão publicada, tudo é a mesma
    terminadas, onde = {"feita", "cancelada", "aceita", "recusada"}, {}
    for velho, novo_ in PASTAS.items():
        for f in sorted((d / "producao" / velho).glob("*.md")):
            c = cabecalho(f)
            v = onde.get(f.stem, atual) if velho == "planos" else publicada if publicada and c.get("estado") in terminadas else atual
            onde[c.get("id", f.stem)] = v
            mover(f, d / "versions" / v / novo_ / f.name)
    n = 0
    for f in sorted([*d.rglob("*.md"), raiz / "CHANGELOG.md"]):
        if not f.exists():
            continue
        inicio = texto = f.read_bytes().decode("utf-8-sig").replace("\r\n", "\n")
        if m := re.match(r"---\n(.*?)\n---\n", texto, re.S):
            texto = "---\n" + re.sub(r"^(\w+):[ \t]*(.*)$", campo, m[1], flags=re.M) + "\n---\n" + texto[m.end():]
        if f.parent.name == "plans":
            texto = re.sub(r"^- (estado|arquivos|depende de|editor|skills|aceite):[ \t]*(.*)$", lambda m: "- " + campo(m), texto, flags=re.M)
        for x, y in CAMINHOS:
            texto = re.sub(rf"(?<![\w-]){re.escape(x)}(?![\w-])", y, texto)
        texto = re.sub(r"docs/producao/(\w+)/([TCME]\d+)", lambda m: f"docs/versions/{onde.get(m[2], atual)}/{PASTAS.get(m[1], m[1])}/{m[2]}", texto)
        if f.name == "STATUS.md":
            texto = texto.replace("\npublished_version:", f"\nworking_version: {atual}\npublished_version:", 1)
        if texto != inicio:
            f.write_text(texto, encoding="utf-8", newline="\n")
            n += 1
    for p in (*(d / "producao" / x for x in PASTAS), d / "producao", d / "lancamentos", d / "tecnico"):
        if p.is_dir() and not any(p.iterdir()):
            p.rmdir()
    versao(raiz).mkdir(parents=True, exist_ok=True)
    print(f"Pronto: {n} arquivo(s) ajustado(s). Versão em que se trabalha: {atual}" + (f". O que já estava feito ficou em {publicada}" if publicada else "") + ".")
    print("O texto que você escreveu não mudou. Confira com git diff. Se o número da versão for outro: project.py version vX.Y.Z --rename")


def seguinte(v):
    a, b, _ = NUMERO.fullmatch(v).groups()
    return f"v{a}.{int(b) + 1}.0"


def campo(m):
    chave, valor = m[1], m[2]
    return f"{CAMPOS.get(chave, chave)}: {VALORES.get(valor.strip().lower(), valor)}"


def historia(raiz):
    """(passo de 1 a 10, o que falta, skill) da história, na ordem da gd-story. None se não há história ou já terminou."""
    d = raiz / "docs/design/story"
    if not (d / "story.md").exists():
        d = raiz / "docs/design"
        if not (d / "story.md").exists():
            return None
    ler = lambda f: f.read_text(encoding="utf-8-sig") if f.exists() else ""
    pronta = lambda t: re.search(r"^(- )?\**(Step|Passo):?\**:? *\**(done|pront|conclu|terminad)", t, re.M | re.I)
    t = ler(d / "story.md")
    if pronta(t):
        return None
    validada = any((d / x).exists() for x in ("validation.md", "story-validation.md"))
    adiantada = any(d.glob("**/scenes/*.md"))  # já passou do resumo: mandar voltar não ajuda
    validar = (6, "testar com pessoas o que já está escrito e anotar em validation.md" if adiantada else "validar o resumo antes de detalhar", "gd-validate-story")
    tabela = re.search(r"^\| *Episode *\|.*\n\|[-| :]+\|\n((?:\|.*\n?)*)", t, re.M | re.I)
    eps = re.findall(r"^\| *\**([A-Z][A-Z0-9]*)\** *\|", tabela[1], re.M) if tabela else []
    if eps:
        if not validada:
            return validar
        for n in eps:
            p = d / "episodes" / n
            if not (texto := ler(p / "episode.md")):
                return 5, f"episódio {n}: escrever episode.md, com a tabela de cenas", "gd-story"
            if not pronta(texto) and (falta := detalhe(p, texto, ler, True)):
                return falta[0], f"episódio {n}: {falta[1]}", falta[2]
        return None
    if not re.search(CENA, t, re.M):
        return 5, "terminar sinopse, personagens e tabela de cenas", "gd-story"
    if not validada:
        return validar
    return detalhe(d, t, ler, (d / "bible.md").exists())


CENA = r"^\| *((?:[A-Z0-9]+-)?S\d+) *\|"


def detalhe(d, t, ler, fichas):
    """O que falta nas cenas de uma pasta, a da história ou a de um episódio."""
    cenas = list(dict.fromkeys(re.findall(CENA, t, re.M)))
    if not cenas:
        return 5, "fazer a tabela de cenas", "gd-story"
    roteiros, falas = {f.stem for f in (d / "scenes").glob("*.md")}, set(re.findall(r"^[^,\n]+, *((?:[A-Z0-9]+-)?S\d+) *,", ler(d / "lines.csv"), re.M))
    if not fichas:
        # Jogo com pouco texto para no resumo e escreve as falas
        return None if set(cenas) <= falas else (7, "fazer as fichas, ou ir direto às falas (gd-dialogue) se o jogo tem pouco texto", "gd-story-bible")
    if f := [c for c in cenas if c not in roteiros]:
        return 8, f"escrever o roteiro de {', '.join(f)}", "gd-scene-script"
    if f := [c for c in cenas if c not in falas]:
        return 9, f"escrever as falas de {', '.join(f)}, ou anotar que são sem fala", "gd-dialogue"
    if not list((d / "storyboards").glob("*.md")):
        return 10, "desenhar as cenas especiais, ou pôr 'Step: done' no topo se não há", "gd-storyboard"
    return None


PASTAS_PROTO = ("prototypes", "Prototypes", "Assets/Prototypes", "Assets/_Project/Prototypes", "Content/Prototypes", "*/Assets/Prototypes", "*/Content/Prototypes")


def prototipos(raiz):
    """Os BRIEF.md: a pergunta, se já tem resposta, se ela é a dúvida que mata o jogo, e o que falta levar para o jogo de verdade."""
    achados = []
    for base in PASTAS_PROTO:
        for f in sorted(raiz.glob(f"{base}/*/BRIEF.md")):
            if any(f.samefile(x["arquivo"]) for x in achados):
                continue  # Windows e macOS não separam maiúscula
            t = f.read_text(encoding="utf-8-sig")
            campo = lambda n: m[1].strip() if (m := re.search(rf"^\W*{n}\W*?:[ \t*]*(.*)$", t, re.M | re.I)) else ""
            r, novo = campo("RESULT"), campo("REPLACED BY").strip("`*_ ")
            novo = novo if re.search(r"\w", novo) and not re.match(r"(?i)(none|nenhum|não|nao|-)\b", novo) else ""
            falta = not novo and (not r or bool(re.search(r"\bprovis|\bpendente|\bpending|not tested|sem testar|\b(?:falta|faltam|needs?) (?:algu|gente|pesso|o teste|testar|jogar|people|a test|testing)", r, re.I)) or bool(re.match(r"\W*(pend|provis|parcial|partial|aguard|awaiting|ainda|not yet|sem resposta|simula|todo|tbd|to do|falta|none|nenhum|a definir|\.\.\.|___|\[)", r, re.I)))
            veredito = m[1].lower() if (m := re.search(r"(?<!not )(?<!não )(?<!nao )\b(keep|kill|retune)\b", r, re.I)) else ""
            passagem = m[1] if (m := re.search(r"^#{2,4} Handoff\b[^\n]*\n(.*?)(?=^#{1,4} |\Z)", t, re.M | re.S | re.I)) else ""
            linhas = [[c.strip() for c in re.split(r"(?<!\\)\|", x.strip().strip("|"))] for x in passagem.splitlines() if x.count("|") >= 2][2:]
            achados.append({"arquivo": f, "nome": f.parent.relative_to(raiz).as_posix(), "pergunta": campo("QUESTION"), "killer": campo("KILLER").lower()[:3], "falta": falta,
                            "novo": novo, "resultado": r, "estado": "replaced" if novo else "open" if falta else veredito or "answered", "passagem": linhas})
    return achados


def sem_ficha(raiz):
    """Pasta de protótipo sem BRIEF.md: ninguém sabe que pergunta ela responde."""
    vistas = {}
    for base in PASTAS_PROTO:
        for p in sorted(raiz.glob(f"{base}/*/")):
            if p.is_dir() and not (p / "BRIEF.md").exists() and not p.name.startswith((".", "_")) and any(x.is_file() for x in p.rglob("*")):
                vistas.setdefault(p.stat().st_ino or str(p), p.relative_to(raiz).as_posix())
    return list(vistas.values())


def troca_ruim(p, todos):
    """REPLACED BY precisa levar a um protótipo que existe, sem dar a volta."""
    vistos, atual = [p["nome"]], p
    while atual["novo"]:
        alvo = atual["novo"].strip("/")
        prox = next((x for x in todos if x["nome"] == alvo or x["nome"].endswith("/" + alvo)), None) or next((x for x in todos if x["nome"] in alvo), None)
        if not prox:
            return f"{atual['nome']} foi substituído por '{atual['novo'][:60]}', que não existe"
        if prox["nome"] in vistos:
            return f"{p['nome']} e {prox['nome']} dão a volta em REPLACED BY, e a pergunta fica sem resposta"
        vistos.append(prox["nome"])
        atual = prox
    return ""


def todos_os_ids(raiz):
    """Fichas de todas as versões: a tarefa que recebeu a passagem pode já estar numa versão fechada."""
    return {m[1] for f in (raiz / "docs").rglob("*.md") if (m := re.match(r"([TCEM]\d{2,})\b", f.name))}


def passagem_aberta(p, raiz, ids):
    """O que o protótipo aprovado ensinou e ainda não tem lugar no jogo de verdade."""
    if p["estado"] != "keep":
        return []
    if not p["passagem"]:
        return ["falta a tabela Handoff"]
    ruins = []
    for linha in p["passagem"]:
        destino = linha[2] if len(linha) > 2 else ""
        tarefas = re.findall(r"\b[TCEM]\d{2,}\b", destino)
        arquivos = re.findall(r"[\w./-]+\.(?:md|csv|json)\b", destino)
        if not (any(t in ids for t in tarefas) or any((raiz / f).exists() or (raiz / "docs" / f).exists() for f in arquivos) or re.match(r"(?i)\W*(dropped|descartad|não vai|nao vai)", destino)):
            ruins.append(linha[0])
    return ruins


def duvida(d):
    """A dúvida que mata, de game.md ou concept.md."""
    for n in ("game.md", "concept.md"):
        if (f := d / "design" / n).exists() and (m := re.search(r"^## [^\n]*(?:Killer question|Dúvida que mata|Dúvida mortal)[^\n]*\n(.*?)(?=^## |\Z)", f.read_text(encoding="utf-8-sig"), re.M | re.S | re.I)):
            if (x := " ".join(m[1].split())) and "___" not in x:
                return x
    return ""


def presas(tarefas):
    """{tarefa: [de quem ela depende e que ainda não terminou]}, pela chave depends da ficha."""
    estado = {t["id"]: t["status"] for t in tarefas}
    return {t["id"]: f for t in tarefas if (f := [x for x in re.findall(r"T\d+", t.get("depends", "")) if estado.get(x, "done") not in FIM])}


def situacao(a, raiz):
    d = raiz / "docs"
    if not (d / "STATUS.md").exists():
        if (d / "ESTADO.md").exists():
            print(ANTIGO)
            return
        existe = (raiz / "ProjectSettings" / "ProjectVersion.txt").exists() or any(raiz.glob("*.uproject"))
        print("Não há docs/STATUS.md.\nPróximo passo: " + ("este projeto já existe e ainda não usa as skills. Use game-adopt para converter."
              if existe else "jogo novo, rode 'init'. Jogo que já existe, use game-adopt."))
        return
    avisos = []
    est = cabecalho(d / "STATUS.md")
    trilha, fase = est.get("track"), est.get("phase")
    if trilha not in ("fast", "full"):
        sys.exit("Erro: em STATUS.md, track precisa ser fast ou full.")
    if fase not in FASES:
        sys.exit(f"Erro: em STATUS.md, phase precisa ser uma de: {', '.join(FASES)}.")
    it = carregar(raiz, avisos)
    tarefas, corr, entregas = it["task"], it["fix"], it["milestone"]
    trab = corr + tarefas
    abertas = [i for i in trab if i["status"] not in FIM]
    propostas = [m for m in it["change"] if m["status"] == "proposed"]

    fazendo = [i for i in trab if i["status"] == "doing"]
    if len(fazendo) > 1:
        avisos.append(f"{len(fazendo)} itens em 'doing' ({', '.join(i['id'] for i in fazendo)}). Termine um antes, ou confirme que são pessoas ou planos conferidos juntos")
    for i in trab:
        if i["status"] == "done" and not secao(i["texto"], "Evidence"):
            avisos.append(f"{i['id']} está feita sem evidência")
        if i["status"] in ("ready", "doing", "review") and "___" in i["texto"]:
            avisos.append(f"{i['id']} está em '{i['status']}' com a ficha incompleta")
        if i["status"] in ("ready", "doing", "review") and i.get("skills", "").strip() in ("to choose", "none", "nenhuma"):
            avisos.append(f"{i['id']} está em '{i['status']}' sem skill escolhida. Ache com route.py search e anote em skills, ou 'none: motivo'")
    preso = presas(tarefas)
    for i in fazendo:
        if i["id"] in preso:
            avisos.append(f"{i['id']} está em 'doing' antes de {', '.join(preso[i['id']])}, de que ela depende")
    ids = {e["id"]: e for e in entregas}
    for t in tarefas:
        e = t.get("milestone", "none")
        if e not in ("none", "") and e not in ids:
            avisos.append(f"{t['id']} aponta para a entrega {e}, que não existe")
        elif e in ids and ids[e]["status"] in FIM and t["status"] not in FIM:
            avisos.append(f"{t['id']} está aberta em uma entrega já encerrada ({e})")
    if trilha == "fast" and len(abertas) > 10:
        avisos.append(f"{len(abertas)} itens abertos na trilha rápida (fast). Considere cortar ou passar para a completa (full)")

    if fase == "build" and (d / "design" / "art.md").exists() and not (d / "design" / "marketing.md").exists():
        avisos.append("A arte já está decidida e ninguém planejou a página da loja. Ela abre meses antes do lançamento (game-marketing, e a skill da loja)")

    docs = {
        ("idea", "fast"): [("design/game.md", "gd-idea se ainda não pesquisou parecidos, depois gd-concept e gd-core-loop")],
        ("idea", "full"): [("design/idea.md", "gd-idea"), ("design/idea-validation.md", "gd-validate-idea"), ("design/concept.md", "gd-concept"), ("design/loop.md", "gd-core-loop")],
        ("plan", "full"): [("design/scope.md", "gd-scope"), ("technical/architecture.md", "game-architecture")],
    }
    faltam = []
    for f in FASES[:FASES.index(fase) + 1]:
        faltam += [(c, s) for c, s in docs.get((f, trilha), []) if not (d / c).exists()]
    adotado = (d / "technical" / "survey.md").exists()
    if adotado:
        tem = any((d / "design" / n).exists() for n in ("game.md", "concept.md"))
        faltam = [] if tem else [("design/game.md", "game-adopt")]
        if re.search("To complete|A completar", (d / "technical" / "survey.md").read_text(encoding="utf-8")):
            avisos.append("docs/technical/survey.md ainda tem partes por completar (game-adopt)")
    elif fase in ("live", "closed"):
        faltam = []

    ordem = {g: n for n, g in enumerate(GRAVIDADES)}
    corr_ab = sorted((c for c in corr if c["status"] not in FIM), key=lambda c: ordem.get(c.get("severity"), 9))
    # O que espera outra tarefa vai para o fim da fila
    por = lambda e: sorted((i for i in trab if i["status"] == e), key=lambda i: i["id"] in preso)
    hist = historia(raiz)
    fechar = [e for e in entregas if e["status"] not in FIM and (ts := [t for t in tarefas if t.get("milestone") == e["id"]])
              and all(t["status"] in FIM for t in ts)]
    vazias = [e for e in entregas if e["status"] not in FIM and not any(t.get("milestone") == e["id"] for t in tarefas)]
    lanc = versao(raiz) / "release.md"
    testou = any((d / "design" / "playtests").glob("*.md"))
    todos = prototipos(raiz)
    protos = todos if fase in ("idea", "plan") else [p for p in todos if p["falta"]]
    mata = duvida(d) if protos and fase in ("idea", "plan") else ""
    # Só o protótipo que testa a dúvida que mata decide a fase. Sem a marca KILLER, ainda não se sabe se é ele
    sem_marca = [p for p in protos if not p["killer"]] if mata and not any(p["killer"] == "yes" for p in protos) else []
    decide = [p for p in protos if p["killer"] == "yes" or (not mata and p["killer"] != "no")]
    if protos and fase in ("idea", "plan"):  # com BRIEF.md, a resposta está nele
        testou = any(not p["falta"] and not p["novo"] for p in decide)
    skill = lambda i: "game-fix" if i["id"].startswith("C") else "game-task"

    import testruns
    import rounds  # aqui dentro porque rounds.py também usa este arquivo
    rodada = next((r for r in rounds.todas(raiz) if r.get("status") == "doing"), None)
    etapa, texto_rodada = rounds.passo(raiz, rodada) if rodada else ("", "")
    passou = [r for r in it["round"] if r.get("kind") == "release" and r.get("result") == "passed"]

    # Com poucas tarefas, os critérios de cada uma bastam. A partir daqui, sem plano o teste se repete ou falta
    planejado = versao(raiz) / "test-plan.md"
    sem_testes = fase == "build" and sum(t["status"] != "cancelled" for t in tarefas) >= MIN_TAREFAS and not (planejado.exists() and rounds.linhas_do_plano(planejado.read_text(encoding="utf-8-sig")))

    if fase == "closed":
        passo = f"Fechar ou cancelar, com o motivo: {', '.join(i['id'] for i in resto[:6])} (game-closing)" if (resto := abertas + propostas + [e for e in entregas if e['status'] not in FIM]) else "Projeto encerrado." if (d / "closing.md").exists() else "Escrever docs/closing.md (game-closing)"
    elif etapa in ("triage", "next", "passed"):
        passo = f"{texto_rodada} (game-test-rounds)"
    elif corr_ab and corr_ab[0].get("severity") == "blocker":
        passo = f"Consertar {corr_ab[0]['titulo']}, que bloqueia o jogo (game-fix)"
    elif etapa == "run":
        passo = f"{texto_rodada} (game-test-rounds)"
    elif etapa == "fix":
        passo = f"{texto_rodada} (game-fix)"
    elif propostas:
        passo = f"Decidir a mudança {propostas[0]['titulo']} (game-change)"
    elif por("review"):
        i = por("review")[0]
        passo = f"Conferir no jogo {i['titulo']} ({skill(i)})"
    elif fazendo:
        passo = f"Terminar {fazendo[0]['titulo']} ({skill(fazendo[0])})"
    elif faltam:
        passo = f"Escrever docs/{faltam[0][0]} ({faltam[0][1]})"
    elif fechar:
        passo = f"Fechar a entrega {fechar[0]['titulo']} (game-milestones)"
    elif corr_ab and corr_ab[0].get("severity") == "high":
        passo = f"Consertar {corr_ab[0]['titulo']} (game-fix)"
    elif sem_testes:
        passo = "Fazer o plano de testes da versão: o que testar, quem e quando (game-test-rounds)"
    elif por("ready") and por("ready")[0]["id"] not in preso:
        i = por("ready")[0]
        passo = f"Fazer {i['titulo']} ({skill(i)})"
    elif hist and fase in ("plan", "build") and (hist[0] <= 6 or not por("backlog") or vazias):
        passo = f"História, passo {hist[0]} de 10: {hist[1]} ({hist[2]})"  # as tarefas de cena saem daqui
    elif por("backlog"):
        i = por("backlog")[0]
        passo = f"Preparar {i['titulo']} (game-task)" + (f", mas antes resolva {', '.join(preso[i['id']])}: ela depende disso" if i["id"] in preso else "")
    elif por("ready"):
        i = por("ready")[0]
        passo = f"Resolver {', '.join(preso[i['id']])}, de que {i['titulo']} depende. Se for um círculo, corrija depends nas fichas (game-milestones)"
    elif vazias and fase in ("plan", "build"):
        passo = f"Quebrar em tarefas a entrega {vazias[0]['titulo']} (game-milestones)"
    elif fase == "idea":
        passo = ("Se a dúvida mortal foi respondida, mudar phase para plan (game-maestro)" if testou
                 else f"Testar com pessoas o protótipo {decide[0]['nome']} (gd-playtest)" if decide
                 else f"Ver se {' ou '.join(p['nome'] for p in sem_marca)} testa a dúvida que mata, e anotar KILLER no BRIEF.md (gd-playtest)" if sem_marca
                 else "Fazer o protótipo da dúvida que mata (prototype-fast) e testar com pessoas (gd-playtest)")
    elif fase == "plan":
        feito = any(t["status"] == "done" for t in tarefas)
        passo = "Escolher as próximas tarefas e passar para build (game-milestones)" if feito or not tarefas else "Passar phase para build (game-maestro)"
    elif fase == "build":
        passo = "Dá para jogar do início ao fim? Se sim, uma rodada completa (game-test-rounds), playtest e phase release. Se não, novas tarefas (game-milestones)"
    elif fase == "release":
        publicada = lanc.exists() and cabecalho(lanc).get("status") == "published"
        passo = "Abrir a próxima versão com project.py version e mudar phase para live (game-maestro)" if publicada else "Rodada release no jogo gerado, antes de publicar (game-test-rounds)" if lanc.exists() and not passou else "Preparar e publicar a versão (game-release)"
    else:
        passo = "Escolher o que entra na próxima versão (game-improve)"
    if fase == "plan" and passo.startswith(("Fazer", "Preparar")):
        passo += ". O plano já tem trabalho pronto: passe phase para build"

    parte = {"idea": "INÍCIO", "plan": "INÍCIO", "build": "MEIO", "release": "FIM"}.get(fase, "DEPOIS")
    print(f"{parte} | phase: {fase} | track: {trilha} | {est.get('engine', '')} | versão: {versao(raiz).name} | publicada: {est.get('published_version', 'none')}\n")
    for nome, lista in (("Tarefas", tarefas), ("Correções", corr)):
        cont = [f"{e} {n}" for e in EST_TRABALHO if (n := sum(i["status"] == e for i in lista))]
        print(f"{nome}: {', '.join(cont) or 'none'}")
    if fase in ("build", "release", "live") and not (versao(raiz) / "test-plan.md").exists():
        print("Testes: esta versão não tem plano (game-test-rounds)")
    if lentos := testruns.abrir(raiz).get("auto-slow", {}).get("passed"):
        print(f"Testes demorados: passaram pela última vez em {lentos['at'][:10]}")
    if it["round"]:
        print("Rodadas: " + ", ".join(f"{r['id']} {r.get('result', r['status'])}" for r in it["round"]))
    for e in entregas:
        ts = [t for t in tarefas if t.get("milestone") == e["id"] and t["status"] != "cancelled"]
        print(f"  {e['titulo']} [{e['status']}] {sum(t['status'] == 'done' for t in ts)}/{len(ts)} tarefas")
    for p in protos:
        print(f"Protótipo {p['nome']}: {'falta a resposta' if p['falta'] else 'substituído por ' + p['novo'] if p['novo'] else 'respondido'}" + (", não testa a dúvida que mata" if p["killer"] == "no" else ""))
    if fase in ("plan", "build"):
        conhecidos = todos_os_ids(raiz)
        for p in todos:
            if ruins := passagem_aberta(p, raiz, conhecidos):
                avisos.append(f"{p['nome']} foi aprovado, e o que ele ensinou ainda não tem lugar no jogo: {', '.join(ruins[:4])}" + (f" e mais {len(ruins) - 4}" if len(ruins) > 4 else "") + " (game-prototypes)")
    avisos += [x for p in todos if (x := troca_ruim(p, todos))]
    if soltos := sem_ficha(raiz):
        avisos.append(f"Protótipo sem BRIEF.md: {', '.join(soltos[:4])}. Escreva a pergunta e a resposta, mesmo depois de pronto (game-prototypes)")
    if sem_marca:
        avisos.append(f"A dúvida que mata: '{mata[:160]}'. " + " ".join(f"{p['nome']} pergunta: '{p['pergunta'][:120]}'." for p in sem_marca) + " É a mesma? Confira no protótipo se dá para fazer o que ela pede, e anote 'KILLER: yes' ou 'KILLER: no' no BRIEF.md")
    if hist:
        print(f"História: passo {hist[0]} de 10, falta {hist[1]} ({hist[2]})")
    if preso:
        print("Esperando outra tarefa: " + ", ".join(f"{t} espera {'+'.join(f)}" for t, f in preso.items()))
    print("\nEm andamento:")
    vivos = [i for i in trab if i["status"] in ("doing", "review", "ready")]
    print("\n".join(f"  {i['status']:<8} {i['titulo']}" for i in vivos) or "  nada")
    if len(re.findall(r"^\| *\d{4}-\d\d-\d\d", secao((d / "STATUS.md").read_text(encoding="utf-8-sig"), "(?:Locked decisions|Decisões travadas)"), re.M)) > 5:
        avisos.append("As decisões estão em STATUS.md, que é lido sempre. Rode docs.py tidy para levar a docs/decisions.md")
    import docs as indice  # aqui dentro porque docs.py também usa este arquivo
    avisos += indice.misturados(raiz)
    if soltas := indice.quebradas(raiz):
        avisos.append(f"Ligação para arquivo que não existe: {', '.join(soltas[:4])}" + (f" e mais {len(soltas) - 4}" if len(soltas) > 4 else ""))
    import work  # aqui dentro porque work.py também usa este arquivo
    if sem := work.faltam(raiz):
        avisos.append(f"Sem registro de quem conferiu: {', '.join(sem[:6])}" + (f" e mais {len(sem) - 6}" if len(sem) > 6 else "") + ". Quem fez não confere. Chame quem confere (team.md, 'Work that is not code') e anote com work.py add")
    if soltas := indice.sugestoes(raiz):
        onde = {}
        for r, *_ in soltas:
            onde[r] = onde.get(r, 0) + 1
        print(f"\nEsperando a pessoa decidir: {len(soltas)} sugestão(ões), em " + ", ".join(f"{r} ({n})" for r, n in onde.items()) + ". Liste com docs.py pending e pergunte as que travam o próximo passo")
    pesados = [f for f in d.rglob("*") if f.is_file() and f.suffix.lower() in PESADOS and "versions" not in f.relative_to(d).parts]
    if (mb := sum(f.stat().st_size for f in pesados) / 1e6) > TETO_MB:
        avisos.append(f"docs/ tem {mb:.0f} MB em {len(pesados)} imagens e fontes. Guarde as escolhidas e tire as opções recusadas (templates.md, 'Images')")
    for caminho, dica in CRESCEM.items():
        p = d / caminho
        if p.exists() and (n := len(p.read_text(encoding="utf-8-sig").splitlines())) > TETO_LINHAS:
            avisos.append(f"docs/{caminho} tem {n} linhas, e pesa a cada leitura. {dica}")
    if faltam:
        print("\nDocumentos que faltam nesta fase: " + ", ".join(c for c, _ in faltam))
    if avisos:
        print("\nAvisos:")
        print("\n".join(f"  - {x}" for x in juntar(avisos)))
    if g := indice.gravar(raiz):
        print(f"\nÍndice: docs/INDEX.md (~{g[0]} tokens, no lugar de ~{g[1]} para ler tudo). Leia ele antes de abrir outro documento")
    alvo = next((i for i in fazendo + por("review") + por("ready") if i["id"] in passo), None)
    print(f"\nPróximo passo: {passo}")
    if alvo and alvo.get("skills", "to choose") not in ("to choose", ""):
        print(f"Skills já escolhidas na ficha: {alvo['skills']}")


def listar_prototipos(a, raiz):
    todos, soltos = prototipos(raiz), sem_ficha(raiz)
    if not todos and not soltos:
        print("Nenhum protótipo em prototypes/, Assets/Prototypes/ ou Content/Prototypes/.")
        return
    conhecidos = todos_os_ids(raiz)
    for p in todos:
        print(f"{p['estado']:<9} {p['nome']}" + ("  [dúvida que mata]" if p["killer"] == "yes" else ""))
        print(f"          Pergunta: {p['pergunta'] or 'FALTA'}")
        print(f"          Resposta: {'substituído por ' + p['novo'] if p['novo'] else p['resultado'][:200] or 'nenhuma'}")
        if p["estado"] == "keep":
            ruins = passagem_aberta(p, raiz, conhecidos)
            print(f"          Passagem: {'sem lugar no jogo: ' + ', '.join(ruins) if ruins else 'completa, ' + str(len(p['passagem'])) + ' linha(s)'}")
        if aviso := troca_ruim(p, todos):
            print(f"          Aviso: {aviso}")
    for s in soltos:
        print(f"sem ficha {s}\n          Escreva o BRIEF.md: que pergunta ele responde, e qual foi a resposta")


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    i = s.add_parser("init")
    i.add_argument("--track", dest="trilha", choices=["fast", "full"], default="fast")
    i.add_argument("--engine", default="to define")
    n = s.add_parser("new")
    n.add_argument("tipo", choices=[t for t in TIPOS if t != "round"])
    n.add_argument("nome")
    n.add_argument("--milestone", dest="entrega")
    n.add_argument("--severity", dest="gravidade", choices=GRAVIDADES, default="medium")
    sit = s.add_parser("status")
    pts = s.add_parser("prototypes")
    mig = s.add_parser("migrate")
    i.add_argument("--version", dest="versao", default="v0.1.0")
    ver = s.add_parser("version")
    ver.add_argument("numero")
    ver.add_argument("--rename", dest="renomear", action="store_true")
    pro = s.add_parser("search")
    pro.add_argument("assunto")
    pro.add_argument("--n", type=int, default=5)
    for x in (i, n, sit, pts, mig, ver, pro):
        x.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    {"init": iniciar, "new": nova, "status": situacao, "prototypes": listar_prototipos, "migrate": migrar, "version": abrir_versao, "search": procurar}[a.acao](a, pathlib.Path(a.raiz))


if __name__ == "__main__":
    main()

"""Textos que os scripts escrevem em docs/, em português e em inglês.

Chaves, estados e nomes de arquivo são sempre em inglês. O resto segue core.document_output_language da configuração.
Em outro idioma, sai em inglês e quem preenche traduz o texto, não os títulos: os scripts leem os títulos nestes dois.
"""
import re

import config

EM_PT = {
    "models": {
    "task": """## Resultado
Quem joga passa a poder:

## Pronto quando
- [ ] Dado ___, quando ___, então ___

## Contexto
Documentos e decisões que valem aqui:

## Passos
1.

## Fora desta tarefa

## Evidência
""",
    "fix": """## O que acontece
Versão, plataforma e onde:

## O que deveria acontecer

## Como repetir
1.

## Causa

## Conserto

## Evidência
""",
    "change": """## O que motivou
Evidência:

## O que muda
| Documento ou tarefa | De | Para |
|---|---|---|

## Opções
| Opção | Ganha | Perde |
|---|---|---|

## Decisão e motivo
""",
    "milestone": """## O que dá para jogar no fim

## Pronto quando
- [ ]

## Tarefas
Ver tasks/ desta versão, com este id em milestone.

## Fechamento
Funcionou:
Atrapalhou:
Próxima entrega muda:
""",
    "round": """## Objetivo
O que esta rodada precisa responder:

## Preparação
Máquina, cena, save de teste, semente e comandos de teste:

## Casos
| Case | Who | From | Steps | Expected | Result | Evidence | Fix |
|---|---|---|---|---|---|---|---|
{casos}
## Observações
O que foi notado fora dos casos:
""",
},
    "test_plan": """---
version: {versao}
created: {hoje}
---
# Plano de testes da {versao}

## O que a pesquisa mostrou
Padrões que o projeto já segue, ferramentas e o que costuma quebrar neste tipo de jogo, com a fonte:

## Testes
| Test | What | Risk | Type | Who | When | How | Expected | Where | Speed | Covers | Task |
|---|---|---|---|---|---|---|---|---|---|---|---|
{linhas}
## Fora do plano
O que não será testado, e por quê:
""",
    "smoke": [("Abrir o jogo e começar uma partida", "A partida começa e os comandos respondem"),
              ("Jogar até o fim, ganhando ou perdendo, e recomeçar", "O fim aparece e a nova partida começa limpa"),
              ("Pausar no meio da ação e voltar", "Nada anda na pausa e tudo continua de onde parou"),
              ("Ler o Console ou o Output Log da sessão inteira", "Nenhum erro novo")],
    "plan": """---
id: {id}
created: {hoje}
---
# Plano {id} {nome}

## O que vai ser desenvolvido
O que muda para quem joga e o que passa a existir no projeto:

## Como está hoje
Arquivos lidos, com o que cada um faz (`caminho:linha`):

## Como será
### Decisões
| Decisão | Motivo | Muda se |
|---|---|---|

### Contratos
O que um pacote usa do outro, com a assinatura exata: classe, método, tipos, evento, asset, unidade.

## Pacotes

### P1 Nome do pacote
- status: backlog
- files: `Assets/Example.cs`
- depends on: none
- editor: no
- skills: ___
- used:
- acceptance: A1

**O quê:** ___

**Como**
1. ___

**Como testar:** ___

**Pronto quando**
- [ ] ___

**Cuidado:** ___

## Como será testado
| Critério | Tipo | Como | Resultado esperado |
|---|---|---|---|
| A1 | ___ | ___ | ___ |

Comandos de compilar e testar no fim de cada onda:

## Critério de aceite
Só se aceita com todos marcados. Cada um se confere com sim ou não.
- [ ] A1: Dado ___, quando ___, então ___

## Riscos

## Fora do plano

## Perguntas
Só o que é decisão do usuário. Se não há, escreva "nenhuma".
""",
    "status": """# Estado do jogo

As decisões travadas estão em `decisions.md`.

## Dúvidas abertas

## Histórico
| Data | O que mudou | Evidência |
|---|---|---|
| {hoje} | {inicio}, track {trilha} | |
""",
    "decisions": """# Decisões travadas

Só as que ainda valem, por assunto, uma linha cada. As substituídas vão para o summary.md da versão em que mudaram.

## Jogo
| Data | Decisão | Motivo |
|---|---|---|

## História

## Arte e som

## Técnica
""",
    "improvements": "# Melhorias\n\nIdeias e pedidos ainda não escolhidos. Escolha com a skill game-improve. O que foi feito ou recusado sai daqui a cada versão.\n\n"
                    "| Data | De onde veio | O quê | Por quê | Quantos pediram |\n|---|---|---|---|---|\n",
    "changelog": "# Novidades\n\n## Próxima versão\n",
    "started": "Projeto iniciado", "adopted": "Projeto existente adotado",
    "summary": "# Resumo da {versao}\n\nO que foi feito nesta versão. Abra uma ficha só se precisar do detalhe.\n",
    "done": "Feito", "cancelled": "Cancelado", "moved": "Passou para a {versao}", "log": "Histórico", "nothing": "Nada.",
}
EN = {
    "models": {
    "task": """## Result
The player can now:

## Done when
- [ ] Given ___, when ___, then ___

## Context
Documents and decisions that apply here:

## Steps
1.

## Out of this task

## Evidence
""",
    "fix": """## What happens
Version, platform and where:

## What should happen

## How to reproduce
1.

## Cause

## Correction

## Evidence
""",
    "change": """## What motivated it
Evidence:

## What changes
| Document or task | From | To |
|---|---|---|

## Options
| Option | Gains | Loses |
|---|---|---|

## Decision and reason
""",
    "milestone": """## What can be played at the end

## Done when
- [ ]

## Tasks
See tasks/ of this version, with this id in milestone.

## Closing
Worked:
Got in the way:
The next milestone changes:
""",
    "round": """## Goal
What this round must answer:

## Setup
Machine, scene, test save, seed and test commands:

## Cases
| Case | Who | From | Steps | Expected | Result | Evidence | Fix |
|---|---|---|---|---|---|---|---|
{casos}
## Notes
What was noticed outside the cases:
""",
},
    "test_plan": """---
version: {versao}
created: {hoje}
---
# Test plan of {versao}

## What the research showed
Patterns the project already follows, tools and what usually breaks in this kind of game, with the source:

## Tests
| Test | What | Risk | Type | Who | When | How | Expected | Where | Speed | Covers | Task |
|---|---|---|---|---|---|---|---|---|---|---|---|
{linhas}
## Out of the plan
What will not be tested, and why:
""",
    "smoke": [("Open the game and start a match", "The match starts and the controls respond"),
              ("Play to the end, winning or losing, and restart", "The end shows and the new match starts clean"),
              ("Pause in the middle of the action and resume", "Nothing moves while paused and everything continues from where it was"),
              ("Read the Console or Output Log of the whole session", "No new error")],
    "plan": """---
id: {id}
created: {hoje}
---
# Plan {id} {nome}

## What will be developed
What changes for the player and what will exist in the project:

## Current state
Files read, with what each one does (`path:line`):

## How it will be
### Decisions
| Decision | Reason | Changes if |
|---|---|---|

### Contracts
What one package uses from another, with the exact signature: class, method, types, event, asset, unit.

## Packages

### P1 Package name
- status: backlog
- files: `Assets/Example.cs`
- depends on: none
- editor: no
- skills: ___
- used:
- acceptance: A1

**What:** ___

**How**
1. ___

**How to test:** ___

**Done when**
- [ ] ___

**Watch out:** ___

## How it will be tested
| Criterion | Type | How | Expected result |
|---|---|---|---|
| A1 | ___ | ___ | ___ |

Commands to compile and test at the end of each wave:

## Acceptance criteria
Accepted only with all of them ticked. Each one is answered with yes or no.
- [ ] A1: Given ___, when ___, then ___

## Risks

## Out of the plan

## Questions
Only decisions that belong to the user. If there are none, write "none".
""",
    "status": """# Game status

Locked decisions are in `decisions.md`.

## Open questions

## Phase log
| Date | What changed | Evidence |
|---|---|---|
| {hoje} | {inicio}, {trilha} track | |
""",
    "decisions": """# Locked decisions

Only the ones still in force, by subject, one line each. Replaced ones go to the summary.md of the version where they changed.

## Game
| Date | Decision | Reason |
|---|---|---|

## Story

## Art and sound

## Technical
""",
    "improvements": "# Improvements\n\nIdeas and requests not chosen yet. Choose with the game-improve skill. What was done or refused leaves this list at each version.\n\n"
                    "| Date | Origin | What | Why | How many asked |\n|---|---|---|---|---|\n",
    "changelog": "# Changelog\n\n## Next version\n",
    "started": "Project started", "adopted": "Existing project adopted",
    "summary": "# Summary of {versao}\n\nWhat was done in this version. Open a file only if you need the detail.\n",
    "done": "Done", "cancelled": "Cancelled", "moved": "Moved to {versao}", "log": "Phase log", "nothing": "Nothing.",
}
# Título em português: o mesmo em inglês. Os scripts leem os dois
TITULOS = {
    "Resultado": "Result", "Pronto quando": "Done when", "Contexto": "Context", "Passos": "Steps", "Fora desta tarefa": "Out of this task", "Evidência": "Evidence",
    "O que acontece": "What happens", "O que deveria acontecer": "What should happen", "Como repetir": "How to reproduce", "Causa": "Cause", "Conserto": "Correction",
    "O que motivou": "What motivated it", "O que muda": "What changes", "Opções": "Options", "Decisão e motivo": "Decision and reason",
    "O que dá para jogar no fim": "What can be played at the end", "Tarefas": "Tasks", "Fechamento": "Closing",
    "Decisões travadas": "Locked decisions", "Dúvidas abertas": "Open questions", "Histórico": "Phase log", "Estado do jogo": "Game status", "Melhorias": "Improvements",
    "O que vai ser desenvolvido": "What will be developed", "Como está hoje": "Current state", "Como será": "How it will be", "Decisões": "Decisions", "Contratos": "Contracts",
    "Diagrama": "Diagram", "Pacotes": "Packages", "Como será testado": "How it will be tested", "Critério de aceite": "Acceptance criteria", "Riscos": "Risks",
    "Fora do plano": "Out of the plan", "Perguntas": "Questions", "O quê": "What", "Como": "How", "Como testar": "How to test", "Cuidado": "Watch out",
    "Objetivo": "Goal", "Preparação": "Setup", "Casos": "Cases", "Observações": "Notes",
}


def em_portugues(raiz):
    return config.ler(raiz)[0]["core.document_output_language"].lower().startswith(("portug", "pt"))


def de(raiz):
    return EM_PT if em_portugues(raiz) else EN


def padrao(texto):
    """Passa os títulos para o inglês, só na memória, para ler um documento em qualquer um dos dois idiomas."""
    texto = re.sub(r"^(#+ )(.+?)[ \t]*$", lambda m: m[1] + TITULOS.get(m[2], m[2]), texto, flags=re.M)
    return re.sub(r"^\*\*([^*:]+)(:?)\*\*", lambda m: f"**{TITULOS.get(m[1], m[1])}{m[2]}**", texto, flags=re.M)

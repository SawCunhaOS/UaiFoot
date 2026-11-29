---
title: "Story 1.7: Opções ajustáveis do save e autosave"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
baseline_revision: 'd787ee5bc2d7943af8a9fe6e4e6f212e1e5c3dc4'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
deferred:
  - summary: >-
      O `content_hash` depende de o host ter chamado `autosave`, porque o contador fica no SimState e é zerado fora do ciclo diário.
    evidence: |-
      Um laço de `advance` puro e o `sim` da CLI dão hashes diferentes para os mesmos pack, seed e comandos. A Story 1.8 (replay) precisa partir do autosave ou registrar a zeragem; a intenção manda zerar o contador ao gravar.
    location: >-
      crates/engine/src/session.rs
    severity: medium
  - summary: >-
      `DefinirOpcao` pode ser emitido por qualquer etapa; a tabela de donos não é imposta.
    evidence: |-
      Mesmo item de donos adiado na Story 1.5.
    location: >-
      crates/core/src/apply.rs
    severity: low
  - summary: >-
      Nível de caos e interrupções não têm limites nem efeito.
    evidence: |-
      A intenção só pede armazenar; o efeito pertence a stories posteriores.
    location: >-
      crates/core/src/types.rs
    severity: low
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem separação estrita entre opções imutáveis e ajustáveis nem gatilho único de autosave no motor, alterações fora de comando quebram o replay e hosts divergem na cadência de gravação.

**Approach:** Armazenar `FixedSaveOptions` e `SaveOptions` no `SimState`, permitir mutações apenas via `UserCommand::DefinirOpcao` em `ComandosDoUsuario` e emitir `autosave_devido` quando `dias_desde_autosave >= N`.

## Boundaries & Constraints

**Always:** Opções fixas (pack, seed, modo, seleção-alvo) permanecem imutáveis; opções ajustáveis (VAR por competição, caos inteiro, interrupções, frequência `N` em dias) usam tipos inteiros/`BTreeMap` sem `HashMap` ou floats (`AD-3`). O motor decide `autosave_devido` de forma pura e zera o contador somente ao gravar autosave. Hosts mantêm configurações globais isoladas sem leitura pelo `uaifoot-core`.

**Never:** Ler arquivos de configuração do host no `core`, permitir mutação direta de opções fora de `apply(&mut World, Command)`, reter mais de 2 autosaves rotativos na CLI ou introduzir texto com identificador "prancheta".

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Alterar opção ajustável | `UserCommand::DefinirOpcao` para caos inteiro, VAR, interrupções ou autosave `N > 0` | `apply` atualiza `SaveOptions` na etapa `ComandosDoUsuario` e muda `content_hash` | N/A |
| Tentar mudar opção fixa | `UserCommand::DefinirOpcao` visando pack, seed, modo ou seleção-alvo | Estado inalterado e retorno de erro tipado | `CoreError::ImmutableOption` |
| Gatilho de autosave | `dias_desde_autosave >= N` ao término do ciclo diário | `advance` devolve `autosave_devido = true`; CLI grava e mantém últimos 2 autosaves | N/A |
| Frequência inválida ou zero | `DefinirOpcao` com `autosave_dias == 0` ou competição inexistente no mapa VAR | Recusa sem pânico preservando `SaveOptions` anterior | `CoreError::InvalidOptionValue` |

</frozen-after-approval>

## Code Map

- `crates/core/src/types.rs` -- `FixedSaveOptions` imutável e `SaveOptions` ajustável (`var_por_competicao`, `caos`, `interrupcoes`, `autosave_dias`)
- `crates/core/src/command.rs` -- variante `UserCommand::DefinirOpcao(OpcaoAjustavel)` e `Command::DefinirOpcao`
- `crates/core/src/apply.rs` -- aplicação determinística da opção em `ComandosDoUsuario` e rejeição de campos fixos
- `crates/core/src/world.rs` -- `SimState` contendo opções e contador `dias_desde_autosave: u32`
- `crates/core/src/cycle.rs` -- incremento de `dias_desde_autosave` ao final de cada dia simulado
- `crates/engine/src/session.rs` -- `AdvanceOutcome { autosave_devido: bool, .. }` e reset do contador ao salvar autosave
- `crates/cli/src/cmd_sim.rs` -- gravação automática ao receber `autosave_devido = true` com rotação para 2 arquivos

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/src/types.rs` -- definir `FixedSaveOptions`, `SaveOptions` e enum `OpcaoAjustavel` sem floats -- garantir replay e `content_hash` consistentes
- [x] `crates/core/src/command.rs` -- expor `UserCommand::DefinirOpcao` e `apply` com validação de imutabilidade -- isolar mutação pela escrita única
- [x] `crates/engine/src/session.rs` -- calcular `autosave_devido` quando `dias_desde_autosave >= autosave_dias` e resetar após autosave -- unificar gatilho entre hosts
- [x] `crates/cli/src/cmd_sim.rs` -- gravar autosave e podar excedentes mantendo os 2 mais recentes -- cumprir política de rotação da CLI
- [x] `crates/engine/tests/options_autosave.rs` -- testar alteração válida, recusa de opção fixa, gatilho `>= N` e retenção de 2 autosaves -- validar todos os critérios

**Acceptance Criteria:**
- Given `FixedSaveOptions` e `SaveOptions` no `SimState`, when `UserCommand::DefinirOpcao` é enviado, then somente opções ajustáveis mudam, tentativas em fixas retornam erro sem pânico e o core não lê configurações globais do host.
- Given frequência `N` dias, when `dias_desde_autosave >= N` ao fim de um dia, then `advance` retorna `autosave_devido = true` e a CLI grava mantendo apenas os 2 últimos autosaves.

## Implementation Notes

- `opcoes` e `dias_desde_autosave` ficam em `World` (dentro do `SimState`), para que `apply(&mut World, Command)` seja a única escrita; `opcoes_fixas` fica fora do `World`, inalcançável por comandos.
- Opção fixa é representada por `OpcaoAjustavel::Fixa(OpcaoFixa)`, sempre recusada. A validação roda no `Enqueue` (o `send` devolve o erro) e de novo na gravação.
- O contador sobe em `Command::AdvanceDate` e zera só em `GameSession::autosave(gravar)`; se `gravar` falhar, o estado não muda.
- `AdvanceOutcome` continua o enum `DiaFechado { eventos, autosave_devido }` (AD-4); o struct das Design Notes é esboço.
- `FORMAT_VERSION` 2 com novo save dourado; saves da versão 1 são recusados.
- CLI: `<nome>.autosave-1.<ext>` (mais novo) e `.autosave-2.<ext>`. A retenção é testada em `tests/golden_save.rs`, que tem o binário da CLI.

## Spec Change Log

## Review Triage Log

### 2026-11-29 — Review pass
- verdicts: 38 findings — high 0, medium 18, low 16, false 4, maybe-false 0
- findings:
  - `[medium]` `[patch]` Symlink no slot 1 é seguido — Slots não regulares são recusados.
  - `[medium]` `[patch]` Rotação contorna as proteções de destino — Recusa de slot somente leitura ou não regular.
  - `[medium]` `[patch]` Rotação antes dos bytes em disco — Grava em arquivo intermediário e só então rotaciona.
  - `[low]` `[reject]` Sim com falha deixa autosaves à frente do save — Os autosaves são estados válidos e o erro aponta o arquivo.
  - `[low]` `[reject]` Retomar de autosave aninha o nome — Improvável; exige regra de nomes.
  - `[low]` `[reject]` Autosave devido não é gravado ao carregar — A intenção avalia ao fim de um dia.
  - `[medium]` `[defer]` Hash depende da cadência de autosave do host — Ver item adiado; Story 1.8.
  - `[low]` `[patch]` Etapa pode zerar o contador — Rejeitado em lotes de etapa.
  - `[medium]` `[patch]` Opções não validadas no load — Estado inválido é recusado no load.
  - `[low]` `[defer]` Caos e interrupções sem limites — Stories posteriores.
  - `[low]` `[patch]` EventKind desligado de GameEventKind — kind() com match exaustivo.
  - `[low]` `[patch]` Dourado v1 órfão — Teste exige VersaoIncompativel.
  - `[low]` `[reject]` dias_concluidos reinicia após autosave — Nenhum consumidor mostra progresso hoje.
  - `[medium]` `[patch]` Symlink no slot 1 — Recusado.
  - `[medium]` `[patch]` Slot 2 destruído pela rotação — Recusado se protegido ou não regular.
  - `[medium]` `[patch]` Slot 1 somente leitura movido — Recusado.
  - `[medium]` `[patch]` Falha após o rename deixa um autosave — Arquivo intermediário.
  - `[low]` `[reject]` Nome próximo do limite — Raro.
  - `[medium]` `[patch]` autosave_dias zero carregado — Recusado no load.
  - `[medium]` `[patch]` Fila inválida carregada trava o jogo — Recusada no load.
  - `[low]` `[patch]` Etapa zera contador — Rejeitado.
  - `[low]` `[defer]` DefinirOpcao por qualquer etapa — Donos não impostos.
  - `[low]` `[reject]` Teste de retenção em outro arquivo — Registrado nas Implementation Notes; corrigir seria editar o spec.
  - `[low]` `[patch]` Arquivos v1 órfãos — Teste de recusa.
  - `[medium]` `[patch]` apply de DefinirOpcao sem teste — Teste direto.
  - `[medium]` `[patch]` Falha de escrita após rotação sem teste — Teste com limite de tamanho.
  - `[low]` `[patch]` Nome sem extensão sem teste — Caso adicionado.
  - `[medium]` `[patch]` Symlink no slot 1 — Recusado.
  - `[medium]` `[patch]` Autosave com permissões padrão — Herda as do save principal.
  - `[low]` `[defer]` Exclusividade de escrita não imposta — Donos não impostos.
  - `[medium]` `[defer]` Segunda escrita fora do ciclo diário — Mesmo item do hash.
  - `[medium]` `[patch]` Manter os 2 últimos falha em escrita parcial — Arquivo intermediário e testes.
  - `[medium]` `[patch]` Load não valida opções — Validação no load.
  - `[low]` `[defer]` Opções armazenadas sem consumo — Stories posteriores.
  - `[false]` `[reject]` Sem comando de opções na CLI — A intenção pede o comando no motor, não na CLI.
  - `[false]` `[reject]` Sem configuração de host nem teste de nome banido — A restrição é negativa e coberta pelos portões existentes.
  - `[false]` `[reject]` FORMAT_VERSION 2 além da intenção — Exigido pela mudança de layout, pela regra da Story 1.6.
  - `[false]` `[reject]` Divergências de contabilidade do spec — Registradas nas Implementation Notes; sem efeito no código.

## Design Notes

Todas as mutações de opção entram no ciclo diário como `UserCommand::DefinirOpcao`, permitindo rastreamento idêntico em simulações diretas e replays. A CLI nunca calcula periodicidade própria: apenas observa `autosave_devido`.

```rust
pub enum OpcaoAjustavel {
    VarCompeticao { comp: CompetitionId, ativo: bool },
    NivelCaos(u8),
    Interrupcoes(Vec<EventKind>),
    AutosaveDias(u16),
}
pub struct AdvanceOutcome { pub autosave_devido: bool, pub dias_simulados: u32 }
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine -p uaifoot-cli` -- expected: todos os testes de opções, erro em opção fixa, `autosave_devido` e rotação de 2 autosaves passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings ou violações de lints arquiteturais

## Auto Run Result

Status: done

**Resumo:** opções ajustáveis por `UserCommand::DefinirOpcao`, `autosave_devido` no motor e rotação de 2 autosaves na CLI. `FORMAT_VERSION` passou a 2.

**Arquivos:**
- `crates/core/src/*` — opções, comandos, contador e validação
- `crates/engine/src/session.rs`, `crates/engine/tests/options_autosave.rs`
- `crates/cli/src/{cmd_sim,main}.rs` — autosaves
- `crates/pack/src/loader.rs`, `crates/save/src/format.rs`, `tests/`, `tests/golden/save-v2.*`

**Revisão:** 9 correções enviadas (nenhuma high); itens adiados na lista `deferred`. Rejeitados:
  - Sim com falha deixa autosaves à frente do save — Os autosaves são estados válidos e o erro aponta o arquivo.
  - Retomar de autosave aninha o nome — Improvável; exige regra de nomes.
  - Autosave devido não é gravado ao carregar — A intenção avalia ao fim de um dia.
  - dias_concluidos reinicia após autosave — Nenhum consumidor mostra progresso hoje.
  - Nome próximo do limite — Raro.
  - Teste de retenção em outro arquivo — Registrado nas Implementation Notes; corrigir seria editar o spec.
  - Sem comando de opções na CLI — A intenção pede o comando no motor, não na CLI.
  - Sem configuração de host nem teste de nome banido — A restrição é negativa e coberta pelos portões existentes.
  - FORMAT_VERSION 2 além da intenção — Exigido pela mudança de layout, pela regra da Story 1.6.
  - Divergências de contabilidade do spec — Registradas nas Implementation Notes; sem efeito no código.

**Revisão de acompanhamento recomendada: sim.** A nova sequência de rotação com arquivo intermediário e a validação no load não passaram por revisão independente.

**Verificação:** fmt, clippy, testes do workspace e do core, `cargo deny` e build wasm saíram com exit 0, no Linux.

**Riscos residuais:** hash varia conforme o host faça autosave; processo morto entre os dois renames deixa o slot 1 ausente; saves da versão 1 são recusados; Windows e CI não executados.

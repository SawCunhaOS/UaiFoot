---
title: "Story 1.7: Opções ajustáveis do save e autosave"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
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
- [ ] `crates/core/src/types.rs` -- definir `FixedSaveOptions`, `SaveOptions` e enum `OpcaoAjustavel` sem floats -- garantir replay e `content_hash` consistentes
- [ ] `crates/core/src/command.rs` -- expor `UserCommand::DefinirOpcao` e `apply` com validação de imutabilidade -- isolar mutação pela escrita única
- [ ] `crates/engine/src/session.rs` -- calcular `autosave_devido` quando `dias_desde_autosave >= autosave_dias` e resetar após autosave -- unificar gatilho entre hosts
- [ ] `crates/cli/src/cmd_sim.rs` -- gravar autosave e podar excedentes mantendo os 2 mais recentes -- cumprir política de rotação da CLI
- [ ] `crates/engine/tests/options_autosave.rs` -- testar alteração válida, recusa de opção fixa, gatilho `>= N` e retenção de 2 autosaves -- validar todos os critérios

**Acceptance Criteria:**
- Given `FixedSaveOptions` e `SaveOptions` no `SimState`, when `UserCommand::DefinirOpcao` é enviado, then somente opções ajustáveis mudam, tentativas em fixas retornam erro sem pânico e o core não lê configurações globais do host.
- Given frequência `N` dias, when `dias_desde_autosave >= N` ao fim de um dia, then `advance` retorna `autosave_devido = true` e a CLI grava mantendo apenas os 2 últimos autosaves.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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

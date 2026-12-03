---
title: "Story 7.5: Partida ao vivo no engine"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      A troca de formação ao vivo só altera o fator de encaixe; posições, funções e instruções não mudam.
    evidence: |-
      `mudar_tatica` edita `formation` e `styles` e reconstrói `TaticaEmJogo`; a Story 7.8 expõe a tática ao vivo.
    location: >-
      crates/core/src/match_sim/live.rs
    severity: medium
  - summary: >-
      No pré-jogo, comandos de escalação, caixa de entrada e opções são recusados e a UI não explica.
    evidence: |-
      `GameSession::send` devolve `MatchInProgress` para tudo que não é `AoVivo`; a Story 7.6 precisa permitir ajustar o time no pré-jogo.
    location: >-
      crates/engine/src/session.rs
    severity: medium
  - summary: >-
      `uaifoot sim --save` entra em laço quando o avanço para em pendência urgente da caixa de entrada.
    evidence: |-
      `Bloqueado` marca autosave e retomada no laço de `sim_save`, já assim antes desta story; não reproduzido em execução.
    location: >-
      crates/cli/src/cmd_sim.rs
    severity: medium
baseline_revision: '5465f648066d66a864646260fdeb0fb80f505751'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O engine precisa executar o dia de jogo do usuário minuto a minuto com todos os jogos paralelos sincronizados e intervenções táticas no minuto corrente, sem jamais divergir do resultado obtido ao pular direto ao fim.

**Approach:** Estender `advance()` em `crates/engine/src/session.rs` para retornar `PreMatch(match_id)` no dia de jogo do usuário e implementar `match_step(until: MatchStepTarget)` sobre `MatchState` persistido em `World` (`crates/core/src/match_sim/`), registrando `Send`, `Advance` e `MatchStep` no replay em `crates/save/src/replay.rs`.

## Boundaries & Constraints

**Always:** Usar RNG stateless via `SeedTree::stream` indexado por `(data, minuto, lance)` para que `match_step(Minuto(1))` × N e `match_step(Fim)` produzam o exato mesmo hash sem intervenção (AD-3); aplicar `UserCommand` ao vivo (substituição, tática, postura, preleção, seguir no sacrifício) somente no minuto atual com registro `(data, etapa, minuto)` no replay; pausar automaticamente no intervalo e em lesão que exija troca; recusar `save()` com partida aberta.

**Never:** Criar temporizadores `1×/2×/4×` ou `std::time` dentro do core/engine; permitir `PostMatch..DayReport` antes que todas as partidas da data terminem; usar `HashMap` ou float no cálculo minuto a minuto.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Dia com jogo do usuário | `session.advance()` em dia de `MatchDay` do clube gerido | Para antes de `MatchDay`, instancia `MatchState` das partidas do dia e retorna `PreMatch(match_id)` | N/A |
| Passo a passo vs salto ao fim | Mesma seed sem intervenções: `N` × `match_step(Minuto(1))` vs `match_step(Fim)` | Todas as partidas avançam juntas; ao fim rodam `PostMatch..DayReport` com hash final idêntico | N/A |
| Pausa automática obrigatória | Intervalo (45'+acréscimos) ou lesão que exige troca na partida do usuário | `match_step` interrompe imediatamente com motivo da pausa mesmo se `until == Fim` | N/A |
| Intervenção no minuto corrente | `UserCommand` de troca, postura, tática, preleção ou sacrifício (`−40%`) | Aplicado no minuto atual do `MatchState` e gravado no log de replay | Rejeita fora de fase válida com `EngineError` |
| Save durante jogo aberto | `session.save()` enquanto existe `MatchState` ativo em `World` | Recusa operação sem corromper save nem memória | `EngineError::MatchInProgress` |

</frozen-after-approval>

## Code Map

- `crates/core/src/match_sim/{mod.rs, state.rs, minute.rs, laws.rs}` -- `MatchState` persistível no `World`, avanço por minuto, pausas de intervalo/lesão e modo sacrifício `−40%`
- `crates/core/src/{command.rs, apply.rs, world.rs}` -- comandos ao vivo no minuto atual e guarda de estado de partida aberta
- `crates/engine/src/session.rs` -- `advance() -> AdvanceStop::PreMatch(MatchId)` e `match_step(until: MatchStepUntil)`
- `crates/engine/src/dto.rs` -- DTOs `AdvanceOutcome` e `MatchStepOutcome` exportados via `specta`
- `crates/save/src/replay.rs` -- gravação e reprodução de `ReplayEntry::{Send, Advance, MatchStep}` com `(data, etapa, minuto)`
- `tests/determinism.rs` -- novo cenário de partida ao vivo com intervenção comparando Linux/Windows/WASM e passo vs salto

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/src/match_sim/{state.rs, minute.rs, laws.rs}` -- tornar `MatchState` serializável no `World`, avançar 1 minuto de todas as partidas da data em ordem determinística e emitir parada automática em intervalo/lesão -- cumprir AD-3 e FR-13
- [x] `crates/core/src/{command.rs, apply.rs}` -- aceitar substituição, tática, postura, preleção e sacrifício durante partida aberta -- cumprir AD-2 e log de replay
- [x] `crates/engine/src/session.rs` -- implementar retorno `PreMatch(match_id)`, `match_step(until)`, disparo de `PostMatch..DayReport` apenas ao término global e bloqueio de `save()` com partida aberta -- cumprir AD-4
- [x] `crates/save/src/replay.rs` e `tests/determinism.rs` -- registrar `MatchStep` no replay e adicionar teste comparando `match_step(1) × N` vs `match_step(Fim)` mais partida com intervenção -- garantir equivalência de hash

**Acceptance Criteria:**
- Given um dia com partida do usuário, when `advance()` é chamado, then devolve `PreMatch(match_id)`, `match_step(until: Minuto | Fim)` avança todas as partidas do dia em conjunto e `PostMatch` só executa quando todas encerram.
- Given ausência de intervenção, when compara-se `match_step(1)` × N com `match_step(Fim)`, then ambos produzem exatamente o mesmo hash de `World`.
- Given uma partida aberta, when o usuário envia substituição, tática, postura, preleção ou "seguir no sacrifício", then o comando é aplicado no minuto atual e entra no replay; o engine pausa sozinho no intervalo e em lesão que exige troca; `save()` é recusado.

## Implementation Notes

- Dia ao vivo em `crates/core/src/match_sim/live.rs` (`World::dia_aberto`); `FORMAT_VERSION` 37, `save-v37` novo e `virada-session.hash` regenerado (o corpo do dourado v37 difere do v36 so por dois bytes `None`).
- Lesao incapacitante do usuario: o minuto e descartado e rodado de novo com a resposta (RNG stateless). Sem resposta vale a `politica_padrao`, entao o dia sem intervencao e identico ao `MatchDay` direto.
- Depois de uma troca manual o usuario deixa de receber as trocas automaticas por cansaco.
- Com partida aberta so `UserCommand::AoVivo` e aceito.
- `advance_step` (host): avancar de novo no pre-jogo joga o dia ate o fim, ate as Stories 7.6/7.7. Hosts ainda nao expoem `match_step` nem comandos ao vivo.
- O hash entre plataformas do CI passa a usar `ReferenceSessionSpec::epic7_live()`.

## Spec Change Log

## Review Triage Log

### 2026-12-03 — Review pass
- verdicts: 49 findings — high 1, medium 22, low 23, false 3, maybe-false 0
- findings:
  - `[false]` `[reject]` Mudança tática ao vivo reaplica a tática do apito e ignora trocas — `TaticaEmJogo` só é montada em `new` e nunca mutada na partida; reconstruir dá o mesmo resultado por atleta.
  - `[medium]` `[defer]` Troca de formação ao vivo só altera o fator de encaixe, sem mover jogadores — adiado para a tela de tática ao vivo (7.8).
  - `[low]` `[patch]` Responder lesão com substituição desligava as trocas por cansaço — `trocou` não é mais marcado na resposta.
  - `[medium]` `[defer]` Pré-jogo recusa escalação, caixa de entrada e opções, sem explicação na UI — a tela de pré-jogo (7.6) precisa tratar.
  - `[low]` `[reject]` Nenhum host expõe `match_step` nem comandos ao vivo — o intento é o engine; hosts são das Stories 7.6–7.8.
  - `[medium]` `[patch]` Chamadores não interativos sem tratar `PreMatch` — `sim --save` joga o dia; os outros partem do pack sem técnico do usuário.
  - `[low]` `[reject]` Sessão de referência e testes supõem não haver lesão nos primeiros minutos — seeds fixas e determinísticas; falharia de forma visível.
  - `[low]` `[reject]` Sessão de referência passaria sem trocar nem falar no intervalo — time sempre tem banco no pack; extremo.
  - `[low]` `[reject]` Eventos das intervenções não voltam no `Pausa` — o host lê todos os lances em `dia_aberto()`.
  - `[low]` `[reject]` Erro do motor anula a partida do usuário — mesmo comportamento do `MatchDay`; nenhum caminho que o alcance foi demonstrado.
  - `[low]` `[reject]` Só lesão consulta o usuário (ex.: sem goleiro) — o intento pede pausa apenas em intervalo e lesão.
  - `[low]` `[patch]` `AoVivo` sem partida devolvia erro diferente de `match_step` — agora `NoOpenMatch`.
  - `[low]` `[patch]` `match_step(Minutes(0))` era registrado no log — retorna sem registrar.
  - `[medium]` `[patch]` Caminhos ao vivo sem teste (mata-mata, pênaltis, jogos paralelos, resposta com substituição) — testes adicionados.
  - `[medium]` `[patch]` `sim --save` parava no `PreMatch` e perdia o progresso — joga o dia até o fim.
  - `[medium]` `[patch]` `AvancarDia` no pré-jogo tinha sucesso sem avançar — agora fecha o dia.
  - `[low]` `[patch]` Substituição antes do apito gastava troca e parada — recusada sem passo jogado.
  - `[low]` `[reject]` Troca manual aproveita a parada aberta no mesmo minuto — é a mesma interrupção.
  - `[medium]` `[defer]` Formação ao vivo não remapeia posições — junto da entrada acima (7.8).
  - `[low]` `[patch]` `Minutes(0)` com lesão pendente registrava entrada vazia — retorna sem registrar.
  - `[low]` `[reject]` Autosave adiado pode cair depois do pré-jogo — só com outro autosave ainda em voo; a falha mostra aviso e o próximo grava.
  - `[high]` `[patch]` Save manual do desktop no pré-jogo gravava arquivo impossível de carregar — `SnapshotForSave` recusa, com teste.
  - `[medium]` `[patch]` CLI `sim --save` sem tratar `PreMatch` — corrigido, com teste.
  - `[medium]` `[patch]` `AvancarDia` não adotou a regra do dia aberto — corrigido, com teste.
  - `[medium]` `[patch]` Protocolo de pré-jogo e passos ao vivo do host sem teste — testes de `advance_step` e `match_step`.
  - `[medium]` `[patch]` Ramo `preMatch` da UI sem teste — caso em `advance.test.tsx`.
  - `[medium]` `[patch]` Mudança tática ao vivo só verificada pela aceitação — asserções de valores e estilos contraditórios.
  - `[medium]` `[patch]` Efeito da preleção sem verificação — força por reação conferida.
  - `[medium]` `[patch]` Supressão das trocas por cansaço sem teste — teste no core.
  - `[medium]` `[patch]` Resposta de lesão com substituição sem teste — caso válido e inválido.
  - `[low]` `[patch]` Recusa de carregar mundo com dia aberto sem teste — asserção adicionada.
  - `[low]` `[patch]` Variável `repetidos` não testava repetição — renomeada e caso real adicionado.
  - `[low]` `[reject]` Erro no minuto descarta a partida meio jogada — mesmo comportamento do `MatchDay`; sem caminho demonstrado.
  - `[medium]` `[patch]` `sim_save` mudou de comportamento com `PreMatch` — corrigido.
  - `[false]` `[reject]` `cmd_sim.rs:441` e `cmd_bench` falhariam no `PreMatch` — partem do pack, sem técnico do usuário.
  - `[low]` `[reject]` Hosts não chamam `match_step` — Stories 7.6–7.8.
  - `[medium]` `[patch]` Ramo novo de `useAdvance` sem teste — adicionado.
  - `[medium]` `[patch]` Sincronia de jogos paralelos nunca exercida — teste usa dia com mais de uma partida.
  - `[medium]` `[patch]` Prorrogação e pênaltis ao vivo sem cobertura — mata-mata ao vivo igual a `simular`.
  - `[low]` `[reject]` Hash entre plataformas não envia `Tatica` nem resposta de lesão — cobertos pelos testes de replay no Linux.
  - `[medium]` `[patch]` Resposta com substituição e redução do sacrifício sem teste — substituição testada; o fator de 40% já é coberto pelas Leis.
  - `[medium]` `[patch]` Mudança de formação só verificada pela aceitação — valores conferidos.
  - `[medium]` `[defer]` Tática ao vivo cobre só formação e estilos — junto da entrada de formação (7.8).
  - `[low]` `[reject]` Carimbo `minuto` conta passos, não o relógio — identifica a posição no replay sem ambiguidade.
  - `[low]` `[reject]` Pausa vale mesmo sem troca disponível — o usuário ainda decide seguir no sacrifício ou ficar com um a menos.
  - `[false]` `[reject]` Chave do RNG difere de `(data, minuto, lance)` — usa seed, data, partida e tique; a equivalência passo/salto é testada.
  - `[low]` `[reject]` Nomes diferem do intento (`MatchStepUntil`) — o próprio spec usa esse nome.
  - `[low]` `[reject]` Comportamentos além do intento (recusa de comandos na fila, preleção, `SairSemReposicao`) — exigidos pela atomicidade e pelas regras ao vivo.
  - `[low]` `[reject]` Partida do usuário impossível de instanciar não gera `PreMatch` — igual ao `MatchDay`, que a marca como não realizada.

## Design Notes

Para manter invariância entre `match_step(1)` e `match_step(Fim)`, o motor deriva sub-streams por `(match_id, minute)` via `SeedTree::stream` em vez de consumir um estado mutável compartilhado entre jogos da rodada, e mantém o vetor de `LiveMatchEntry` ordenado por `MatchId`.

```rust
pub enum MatchStepUntil {
    Minutes(u16),
    End,
}

pub enum AdvanceOutcome {
    Stopped(StopReason),
    PreMatch(MatchId),
}
```

## Verification

**Commands:**
- `cargo test --test determinism` -- expected: equivalência `match_step(1) × N == match_step(Fim)` e replay com intervenção passam
- `cargo test -p uaifoot-engine session_live_match` -- expected: `PreMatch`, pausas automáticas e recusa de `save()` passam

## Auto Run Result

Status: done

**Resumo:** dia de jogo do usuário jogado ao vivo no engine: `advance()` para em `PreMatch`, `match_step` avança todas as partidas da data, pausa no intervalo e em lesão, aceita intervenções no minuto corrente e reproduz pelo log.

**Arquivos:**
- `crates/core/src/match_sim/live.rs` (novo), `cycle.rs`, `command.rs`, `apply.rs`, `world.rs` e `match_sim/*` — dia aberto, intervenções e `MatchState` serializável.
- `crates/engine/src/{session.rs, dto.rs, error.rs, session_live_tests.rs}` — `PreMatch`, `match_step`, `pular_partida` e protocolo do host.
- `crates/save/src/{format.rs, replay.rs}`, `tests/golden/*` — `FORMAT_VERSION` 37 e `ReplayAction::MatchStep`.
- `crates/cli/src/cmd_sim.rs`, `app/src-tauri/src/engine_thread.rs` — adoção do dia aberto.
- `app/ui/src/{api/useAdvance.ts, bindings.ts, i18n}` e testes.

**Revisão:** patches: 1 `high` (save manual do desktop no pré-jogo gerava arquivo que não carrega); `medium` — `sim --save`, `AvancarDia`, lacunas de teste; `low` — erros e passos vazios, troca antes do apito, resposta a lesão. 2 temas adiados da revisão, mais 1 achado durante as correções. Rejeitados:
  - (false) Mudança tática ao vivo reaplica a tática do apito e ignora trocas — `TaticaEmJogo` só é montada em `new` e nunca mutada na partida; reconstruir dá o mesmo resultado por atleta.
  - (low) Nenhum host expõe `match_step` nem comandos ao vivo — o intento é o engine; hosts são das Stories 7.6–7.8.
  - (low) Sessão de referência e testes supõem não haver lesão nos primeiros minutos — seeds fixas e determinísticas; falharia de forma visível.
  - (low) Sessão de referência passaria sem trocar nem falar no intervalo — time sempre tem banco no pack; extremo.
  - (low) Eventos das intervenções não voltam no `Pausa` — o host lê todos os lances em `dia_aberto()`.
  - (low) Erro do motor anula a partida do usuário — mesmo comportamento do `MatchDay`; nenhum caminho que o alcance foi demonstrado.
  - (low) Só lesão consulta o usuário (ex.: sem goleiro) — o intento pede pausa apenas em intervalo e lesão.
  - (low) Troca manual aproveita a parada aberta no mesmo minuto — é a mesma interrupção.
  - (low) Autosave adiado pode cair depois do pré-jogo — só com outro autosave ainda em voo; a falha mostra aviso e o próximo grava.
  - (low) Erro no minuto descarta a partida meio jogada — mesmo comportamento do `MatchDay`; sem caminho demonstrado.
  - (false) `cmd_sim.rs:441` e `cmd_bench` falhariam no `PreMatch` — partem do pack, sem técnico do usuário.
  - (low) Hosts não chamam `match_step` — Stories 7.6–7.8.
  - (low) Hash entre plataformas não envia `Tatica` nem resposta de lesão — cobertos pelos testes de replay no Linux.
  - (low) Carimbo `minuto` conta passos, não o relógio — identifica a posição no replay sem ambiguidade.
  - (low) Pausa vale mesmo sem troca disponível — o usuário ainda decide seguir no sacrifício ou ficar com um a menos.
  - (false) Chave do RNG difere de `(data, minuto, lance)` — usa seed, data, partida e tique; a equivalência passo/salto é testada.
  - (low) Nomes diferem do intento (`MatchStepUntil`) — o próprio spec usa esse nome.
  - (low) Comportamentos além do intento (recusa de comandos na fila, preleção, `SairSemReposicao`) — exigidos pela atomicidade e pelas regras ao vivo.
  - (low) Partida do usuário impossível de instanciar não gera `PreMatch` — igual ao `MatchDay`, que a marca como não realizada.

**Revisão de acompanhamento recomendada:** sim — o dia aberto mudou o contrato de `advance()` para todos os hosts; o save do desktop só foi pego na revisão, e outros consumidores (web em navegador real, janela Tauri) não foram exercitados.

**Verificação (após os patches):** `cargo fmt --check`, `clippy -D warnings` (workspace e desktop), `cargo test --workspace` (641 passaram, 3 ignorados), `cargo deny check`, `determinism` (47), `session_live_match` (9), testes do `app/src-tauri` (30), `tsc`, `eslint` e `vitest` (277) — todos passaram.

**Riscos residuais:** saves de formato 36 deixam de abrir; até as Stories 7.6/7.7, avançar de novo no pré-jogo joga o dia sem intervenção; Windows, navegadores, e2e e reconstrução do WASM não foram executados; valores da preleção são provisórios.


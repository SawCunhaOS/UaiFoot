---
title: "Story 2.4: Cartões, lesões, substituições e W.O."
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '34113a0e827e949db422476aafcd13ec9a5a9511'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: true
deferred:
  - summary: >-
      Suspensões e lesões nunca são cumpridas ou contadas para baixo, e a condição física nunca se recupera.
    evidence: |-
      Nenhum código decrementa `suspensao` ou `lesao` nem restaura `condicao`; em simulações longas os elencos encolhem até o W.O. A contagem e a recuperação são da Story 2.9.
    location: >-
      crates/core/src/apply.rs
    severity: medium
  - summary: >-
      A força em campo não cai com o cansaço, então a troca por fadiga pode colocar um reserva bem mais fraco.
    evidence: |-
      `forca` é fixada no apito inicial (comportamento da Story 2.3); a política só exige reserva com mais condição. Tratar na calibragem (Story 2.10) ou na Story 2.9.
    location: >-
      crates/core/src/inbox.rs
    severity: low
  - summary: >-
      A suspensão de um jogo por expulsão e o vermelho no segundo amarelo estão fixos no código, não nas Leis.
    evidence: |-
      `LawsDef` não tem esses campos; já registrado na Story 2.2.
    location: >-
      crates/rules/src/laws.rs
    severity: low
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O motor minuto a minuto da Story 2.3 ainda não aplica expulsões, cartões à comissão, lesões em campo, limites de substituições/paradas, decisões táticas da IA, encerramento por W.O. nem os efeitos pós-jogo de suspensão e desgaste físico (FR-12).

**Approach:** Implementar a avaliação das Leis IFAB 2026/27 durante a partida em `match_sim::laws`, centralizar as decisões automáticas de substituição e sacrifício em `politica_padrao(&World, decisao)` no `core`, e consolidar suspensões (`desde = D + 1`), duração de lesões e perda de condição na barreira `PostMatch`.

## Boundaries & Constraints

**Always:** Ler limites disciplinares, contagens de tempo (`5 s`/`8 s`/`10 s`, `1` min fora) e janelas de troca de `LawsDef` no `World`. Decidir substituições da IA e omissões do usuário exclusivamente via `politica_padrao(&World, decisao)` pura e determinística. Registrar suspensões e lesões em `PostMatch` com vigência `desde = D + 1` via `Command`/`apply`, mantendo zero float e zero `HashMap`.

**Never:** Permitir retorno de jogador substituído ou entrada de atleta suspenso, lesionado ou não inscrito; substituir jogador expulso; aplicar suspensão no próprio dia `D` conflitando com a partida encerrada; ou antecipar revisão do VAR (Story 2.5) e prorrogação `+1/+1` (Story 2.6).

**Decision (Leis dos amistosos, 2026-11-30):** Cada amistoso de `calendario-<ano>.ron` declara o campo obrigatório `regras: "<id>"`, apontando um `RuleSet` do pack, e a partida segue as Leis desse conjunto; o `Fixture` guarda a referência e `pack validate` recusa conjunto inexistente (mudança de formato: incrementar `SCHEMA_VERSION` e `FORMAT_VERSION`). `uaifoot match` aceita `--regras <id>`, com padrão `padrao`, e falha limpa se o conjunto não existir. Partidas de competição seguem as Leis do conjunto da competição (`World::leis`). Não há Leis globais nem fallback implícito no `World`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Cartões, vantagem e contagens IFAB | Falta para 2º amarelo, técnico reclamando, atendimento médico, vantagem seguida de gol ou estouro de `5 s`/`8 s` | 2º amarelo expulsa sem reposição; técnico expulso cede comando ao auxiliar; atendido fica `1` min fora; gol na vantagem omite cartão; `5 s`/`8 s` revertem lateral/escanteio | N/A |
| Substituição automática via `politica_padrao` | Lesão ou fadiga em time da IA (ou usuário sem comando), com trocas/paradas disponíveis vs esgotadas | Respeita `5` trocas em `3` paradas (intervalo isento; amistoso de seleção `8`/`11`); sem trocas restantes, mantém lesionado no sacrifício (`-40%` na força) ou deixa com menos um | `CoreError::IllegalSubstitution` se comando manual violar regra |
| Queda para menos de 7 atletas | Nova expulsão ou saída por lesão grave reduz equipe a `6` em campo | Encerra imediatamente a partida decretando derrota por W.O. (`3×0` ou placar vigente se mais vantajoso ao vencedor) | N/A |
| Consolidação em `PostMatch` | Fim das partidas do dia `D` com expulsos, `3º` amarelo acumulado, lesionados e minutos atuados | Grava suspensões e lesões em dias com `desde = D + 1` e reduz `condicao` saturando em `1..=99` conforme minutos e `resistencia` | N/A |

</frozen-after-approval>

## Code Map

- `crates/core/src/match_sim/laws.rs` -- avalia cartões a atletas e comissão, vantagem sem cartão em gol, `1` min fora pós-atendimento, atrasos `5 s`/`8 s`/`10 s`, sacrifício (`-4_000` bps) e gatilho de W.O. (`< 7`)
- `crates/core/src/match_sim/{state.rs, minute.rs}` -- rastreia amarelos na partida, paradas/trocas usadas, atletas temporariamente fora (`1` min), auxiliar no comando e integra `laws.rs` a cada minuto e intervalo
- `crates/core/src/inbox.rs` -- implementa `politica_padrao(&World, decisao)` para escolha determinística de substituição e decisão entre sacrifício (`-40%`) ou atuar com menos um
- `crates/core/src/living_world/injuries.rs` -- sorteia gravidade e duração em dias das lesões de partida conforme condição física e entrada sofrida
- `crates/core/src/{cycle.rs, command.rs, apply.rs, events.rs}` -- executa `PostMatch` emitindo comandos ordenados de suspensão (`desde = D + 1`), lesão e desgaste físico, além dos novos `GameEventKind`

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/src/living_world/injuries.rs` -- criar sorteio determinístico de lesão em partida (leve vs incapacitante, duração em dias) -- base para decisões em campo e `PostMatch`
- [x] `crates/core/src/match_sim/laws.rs` -- implementar 2º amarelo, comissão com auxiliar, vantagem em gol sem cartão, `1` min fora, `5 s`/`8 s`/`10 s`, limites de trocas/paradas e W.O. `< 7` -- jurisdição das Leis 2026/27
- [x] `crates/core/src/inbox.rs` -- estender `politica_padrao` para substituições da IA/omissão, sacrifício (`-40%`) e atuar com menos um -- paridade rápida vs passo a passo
- [x] `crates/core/src/match_sim/{state.rs, minute.rs}` -- acoplar `laws.rs` e `politica_padrao` ao loop de minutos/intervalo e emitir `GameEvent`s -- ativar regras na partida
- [x] `crates/core/src/{cycle.rs, command.rs, apply.rs}` -- aplicar em `PostMatch` suspensões (vermelho/`3` amarelos), lesões (`desde = D + 1`) e queda de condição -- escrita única no dia
- [x] `tests/determinism.rs` -- testar cartões, comissão, vantagem, `1` min fora, `5 s`/`8 s`, trocas `5/3`, sacrifício, W.O. e `PostMatch` -- validar matriz de bordas

**Acceptance Criteria:**
- Given uma partida em andamento, when ocorrem faltas, atrasos e lesões, then `2` amarelos resultam em vermelho, expulso não é substituído, técnico e comissão podem levar cartão (expulso o técnico, o auxiliar comanda), jogador atendido aguarda `1` minuto fora, vantagem em chance clara que termina em gol omite o cartão, contagens de `5 s`/`8 s` geram lateral ou escanteio ao adversário e o time reduzido a menos de `7` atletas em campo perde imediatamente por W.O.
- Given um time controlado pela IA ou pelo usuário sem decisão manual, when surge necessidade de substituição por lesão, fadiga ou intervalo, then `politica_padrao(&World, decisao)` em `core` decide a troca respeitando `5` substituições em até `3` paradas (intervalo isento), impedindo retorno de quem saiu e entrada de suspensos, lesionados ou não inscritos, e quando não há trocas disponíveis define se o lesionado segue no sacrifício (`-40%`) ou se o time atua com menos um.
- Given o encerramento das partidas do dia `D`, when a etapa `PostMatch` roda no ciclo diário, then suspensões (vermelho ou acúmulo de `3` amarelos) e lesões (com duração em dias) são gravadas com `desde = D + 1` e a condição física de cada atleta cai proporcionalmente aos minutos jogados.

## Implementation Notes

- `politica_padrao` devolve uma `Resposta`, não um `Command` (AD-16), porque o estado da partida ainda não está no `World`.
- Ainda não há comando de usuário para substituição (Story 7.5/7.8): a política decide pelos dois lados.
- Os dois amarelos de uma expulsão não entram no acúmulo; amarelo seguido de vermelho direto entra. O acúmulo é um contador único para todas as competições.
- Saída lenta (mais de 10 s) deixa o substituto fora pelo tempo de atendimento; trocas por lesão são isentas. Goleiro atendido permanece em campo. Lesão leve custa 0 dia.
- As contagens de 5 s/8 s geram eventos de reversão; não há modelo de posse da bola que mude o lance.
- Os limites de amistoso de seleção (8/11) existem e são testados, mas nenhuma partida do calendário é de seleção.
- Um time com menos de 7 aptos já antes do jogo perde por W.O.; com os dois assim, a partida não se realiza.

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 48 findings — high 0, medium 10, low 31, false 7, maybe-false 0
- findings:
  - `[low]` `[patch]` desgaste zero baixa a condição de 100 para 99 — `Desgastar` só é emitido quando há queda.
  - `[medium]` `[defer]` suspensões e lesões nunca acabam — contagem é a Story 2.9; registrado em `deferred`.
  - `[low]` `[patch]` lesionado sofre atraso de saída de 10 s — trocas por lesão isentas.
  - `[low]` `[reject]` vantagem sem `FaltaCometida`, lesão ou vermelho — escolha de desenho; acrescentar muda o comportamento.
  - `[low]` `[defer]` cansaço não reduz força — comportamento anterior; registrado em `deferred`.
  - `[low]` `[reject]` goleiro reserva usado na linha — só com banco sem outra opção; exige novo filtro.
  - `[low]` `[reject]` atletas em atendimento invisíveis a trocas e cartões — janela curta e sem comando manual alcançável.
  - `[low]` `[reject]` sorteio com lista de linha vazia — exigiria todos os jogadores de linha fora ao mesmo tempo.
  - `[low]` `[patch]` placar de W.O. diverge dos eventos — documentado e testado.
  - `[low]` `[reject]` W.O. não gravado no resultado — o spec não pede; exigiria campo novo.
  - `[low]` `[reject]` eventos de W.O. e auxiliar sem minuto — raro; exigiria mudar o formato.
  - `[low]` `[reject]` disciplina do técnico sem efeito após o jogo — o intent só pede o auxiliar no comando.
  - `[false]` `[reject]` erro de data engole o `PostMatch` — `add_days(1)` só falha no limite do calendário.
  - `[low]` `[reject]` tique do sorteio truncado em `u16` — exigiria IDs separados por 65.536 na mesma partida.
  - `[low]` `[patch]` lacunas de teste — testes adicionados.
  - `[low]` `[reject]` spec sem notas e com API inexistente — a correção seria editar o desenho do spec; notas preenchidas no fechamento.
  - `[medium]` `[defer]` suspensão e lesão permanentes — Story 2.9.
  - `[medium]` `[defer]` condição não se recupera — Story 2.9.
  - `[low]` `[patch]` suspensão sem cartão novo com limite menor — acúmulo só completa com amarelo novo.
  - `[low]` `[reject]` sorteio com linha vazia — mesma razão.
  - `[low]` `[reject]` truncamento do ID no sorteio — mesma razão.
  - `[low]` `[reject]` parada aberta reaproveitada por troca manual — não há troca manual alcançável.
  - `[low]` `[reject]` cansaço desiste se o mais cansado não tem reserva — improvável com banco de 12.
  - `[false]` `[reject]` data da partida difere da do mundo — os dois caminhos usam a data do mundo.
  - `[false]` `[reject]` W.O. conta quem está em atendimento — atendido temporário segue sendo parte da equipe.
  - `[low]` `[reject]` escolha do goleiro de emergência fora da política — não é substituição nem omissão do usuário.
  - `[medium]` `[patch]` limite de amarelos do conjunto sem teste — segundo conjunto com limite 2.
  - `[medium]` `[patch]` `MatchDay` pode ignorar `fixture.regras` — teste com `trocas_oficiais` 0.
  - `[medium]` `[patch]` carga de `Amistoso.regras` sem teste — teste no pack.
  - `[medium]` `[patch]` `--regras` sem efeito comprovado — teste via `simulate_match`.
  - `[medium]` `[patch]` gol na vantagem sem teste no laço — asserção em partidas inteiras.
  - `[low]` `[patch]` reserva de troca e parada sem teste — teste da política.
  - `[low]` `[patch]` escolha de quem entra sem teste — teste da política.
  - `[low]` `[patch]` janelas do segundo tempo sem teste — teste adicionado.
  - `[low]` `[patch]` lesão sem contato sem teste — asserção em partidas inteiras.
  - `[low]` `[patch]` volta no intervalo sem teste — teste adicionado.
  - `[low]` `[patch]` `Lesionar` e `Suspender` sem teste — `apply` direto.
  - `[low]` `[patch]` linhas novas do CLI sem teste — seed 12 com substituição e cartão.
  - `[medium]` `[defer]` contagem regressiva ausente (outros achados) — Story 2.9.
  - `[medium]` `[defer]` efeitos não se cumprem — Story 2.9.
  - `[false]` `[reject]` sem `UserCommand` para substituição — o intent não pede; Story 7.5/7.8.
  - `[low]` `[reject]` decisões automáticas fora da política — janelas são o gatilho; a política escolhe quem.
  - `[false]` `[reject]` contagens só geram eventos — a matriz pede a reversão; não há modelo de posse.
  - `[low]` `[reject]` efeitos só como marcação — auxiliar e comissão conforme pedido.
  - `[low]` `[defer]` segundo amarelo e suspensão fixos — registrado em `deferred`.
  - `[false]` `[reject]` caminhos de competição e seleção sem uso — ainda não há partidas de competição ou seleção.
  - `[false]` `[reject]` interpretação do W.O. — segue a matriz.
  - `[low]` `[patch]` nível dos testes — cobertura em partidas inteiras ampliada.

## Design Notes

As Leis vêm do `RuleSet` da competição da partida (`World::leis(comp)`, `regras/<id>.ron`); não existe mais `LawsDef` global no `World` (ver `spec-2-2-leis-por-ruleset.md`).

Manter contadores de paradas separadamente de substituições em `SideMatchState` permite múltiplas trocas no mesmo minuto consumindo uma única janela e preserva a isenção do intervalo (`MatchPhase::Intervalo`). Na ausência de trocas, o modificador `no_sacrificio` aplica redutor multiplicativo de `6_000 / 10_000` (`-40%`) na força efetiva daquele atleta até o apito final:

```rust
pub fn can_substitute(side: &SideMatchState, phase: MatchPhase, laws: &LawsDef) -> bool {
    if side.subs_made >= laws.max_subs(side.is_national_friendly, side.eleven_subs_agreed) {
        return false;
    }
    phase == MatchPhase::Intervalo
        || side.current_minute_stoppage_open
        || side.stoppages_used < laws.paradas_oficiais
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core match_sim::laws` -- expected: todos os testes unitários de cartões, vantagem, `1` min fora, `5 s`/`8 s`, trocas `5/3`, sacrifício `-40%` e W.O. passam
- `cargo test -p uaifoot-core post_match` -- expected: suspensões por vermelho/`3` amarelos, lesões com `desde = D + 1` e queda de condição passam deterministicamente
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos e conformidade estrita com `clippy.toml`

## Auto Run Result

Status: done

**Resumo:** o motor aplica cartões (atletas e comissão), vantagem, atendimento, contagens, substituições e paradas, lesões e W.O.; a política padrão decide trocas e sacrifício; o `PostMatch` grava suspensões, lesões e desgaste com vigência no dia seguinte. Cada amistoso declara o conjunto de regras.

**Arquivos alterados:**
- `crates/core/src/match_sim/*`, `inbox.rs`, `living_world/*` — Leis, política e lesões.
- `crates/core/src/{cycle,apply,command,events,world,error,rng}.rs`, `entities/player.rs`, `competitions/calendar.rs` — `PostMatch` e estado novo.
- `crates/pack/src/*`, `data/sample/` — `regras` por amistoso, schema 6.
- `crates/save/src/format.rs`, `tests/golden/save-v8.*` — save 8.
- `crates/engine/`, `crates/cli/` — `--regras` e novas linhas de saída.
- testes.

**Revisão:** 48 achados. Corrigidos, por entrada no maior veredito: 2 medium (regras por partida sem teste; vantagem sem teste no laço) e 7 low (testes da política e do fluxo; `Lesionar`/`Suspender`; saída do CLI; desgaste zero; atraso de saída de lesionado; W.O. documentado; suspensão sem cartão novo). Adiados: 3. Rejeitados e motivos no Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Os patches não passaram por revisão independente, em especial a isenção do atraso de saída e a nova regra de acúmulo de amarelos. O diff de implementação foi lido pelos revisores, não integralmente pelo orquestrador.

**Verificação (Linux):** `fmt`, `clippy` (workspace, `uaifoot-core` e wasm), `cargo test --workspace` (181 passaram), `cargo deny check`, `pack validate` e testes wasm no Firefox headless passaram. Nativo (1 e 8 threads) e Firefox deram o hash `2f12a7b59fa52187656c417749dfd9a4bd5e4345c76782d4d0164f982a87043f`.

**Mudanças de formato:** schema do pack 6 e save 8.

**Riscos residuais:**
- Até a Story 2.9, suspensões e lesões são permanentes.
- Em 300 partidas pelo CLI a média foi de 3,3 gols, no limite da meta; calibragem na Story 2.10.
- Chrome, Windows e o workflow no GitHub não rodaram antes do primeiro push.


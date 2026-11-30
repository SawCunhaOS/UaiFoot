---
title: "Story 2.6: Prorrogação e pênaltis"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      O calendário nunca vai à prorrogação nem aos pênaltis porque a Fixture não tem regulamento eliminatório.
    evidence: |-
      cycle.rs fixa TiebreakMode::None e prior_aggregate None. O motor de competições (Epic 3, mata-mata) precisa fornecê-los pela Fixture.
    location: >-
      crates/core/src/cycle.rs
    severity: medium
baseline_revision: '80a6f7d4dc6aca29e58a8b9f92231b4a8abf6fc9'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O motor de partida encerra o confronto ao fim do segundo tempo regulamentar, sem conseguir decidir um vencedor obrigatório em jogos eliminatórios empatados no tempo normal ou no placar agregado.

**Approach:** Estender `MatchPhase`, `MatchInput` e `MatchResult` com o módulo `crates/core/src/match_sim/shootout.rs` para executar prorrogação (`2×15` minutos + acréscimos com `+1` substituição e `+1` parada) e disputa de pênaltis (5 cobranças alternadas seguidas de alternadas sucessivas), conforme o regulamento recebido na partida.

## Boundaries & Constraints

**Always:** Operar exclusivamente em aritmética inteira de pontos-base (`0..10_000`) sem floats ou `HashMap`; derivar sorteios da prorrogação e de cada cobrança via `SeedTree::stream(seed, SystemTag::Partida, ...)` sem `gen_range`; manter paridade exata entre execução contínua (`MatchDay` / `match_step(Fim)`) e execução passo a passo usando `politica_padrao`; emitir um `GameEvent` estruturado por cobrança com IDs de cobrador, goleiro e resultado.

**Never:** Somar gols da disputa de pênaltis ao placar de bola rolando ou às estatísticas de artilharia; escalar jogadores expulsos, substituídos ou ausentes para bater pênaltis; embutir regras de chaveamento de torneio em `match_sim` além do modo de desempate e do agregado prévio fornecidos em `MatchInput`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Mata-mata com prorrogação + pênaltis | Confronto empatado aos 90+acréscimos (no jogo único ou somando agregado prévio) com modo `ExtraTimeThenPenalties` | Roda `2×15` min + acréscimos liberando `+1` troca e `+1` parada por equipe (intervalo entre tempos extras sem gastar parada); se o empate persistir, executa disputa de pênaltis até definir vencedor | N/A |
| Mata-mata com pênaltis diretos | Confronto empatado após 90+acréscimos com modo `PenaltiesOnly` | Ignora a prorrogação e inicia imediatamente as 5 cobranças alternadas na ordem definida de cobradores em campo | N/A |
| Decisão matemática antecipada ou alternadas sucessivas | Vantagem inalcançável durante os 5 pares iniciais (ex.: 3×0 após 3 pares) ou igualdade após 5×5 | Interrompe imediatamente quando matematicamente decidido; em igualdade após 5 pares, avança em cobranças alternadas sucessivas (1×1), reiniciando a fila elegível se todos já tiverem batido | N/A |
| Assimetria numérica em campo ou entrada inconsistente | Uma equipe termina com menos jogadores em campo (ex.: 10 contra 11, mas `>= 7`) antes dos pênaltis, ou `MatchInput` pede agregado sem informá-lo | Aplica redução para equiparar o tamanho do ciclo de cobradores conforme Leis da IFAB antes de reciclar a ordem; entrada malformada é rejeitada sem pânico | `CoreError::InvalidTiebreakConfig` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/laws.rs` -- fornece duração dos tempos extras, cota adicional de substituição e parada na prorrogação (`+1`/`+1`) e parâmetros da disputa de pênaltis
- `crates/core/src/match_sim/state.rs` -- estende `MatchInput` (`TiebreakMode`, placar agregado anterior opcional), `MatchPhase` (`ExtraFirstHalf`, `ExtraHalfTime`, `ExtraSecondHalf`, `PenaltyShootout`) e `MatchResult` (placar de pênaltis e clube vencedor do desempate)
- `crates/core/src/match_sim/shootout.rs` -- implementa avaliação de empate no confronto, ordenação e equiparação numérica de cobradores elegíveis e simulação cobrança a cobrança (finalização, decisão, temperamento e característica cobrador/pegador vs reflexo e posicionamento do goleiro)
- `crates/core/src/match_sim/minute.rs` -- reutiliza o loop de ticks para os dois tempos de 15 minutos + acréscimos sorteados, mantendo fadiga contínua, cartões e protocolo do VAR ativos
- `crates/core/src/match_sim/laws.rs` -- habilita `+1` substituição e `+1` parada ao entrar na prorrogação (além de trocas livres na pausa antes do 1º tempo extra e no intervalo da prorrogação) e trata W.O. `< 7` durante o tempo extra
- `crates/core/src/events.rs` -- adiciona `GameEventKind::ExtraTimeStarted`, `GameEventKind::PenaltyShootoutKick` (cobrador, goleiro, desfecho convertido/defendido/trave-fora e placar parcial) e `GameEventKind::PenaltyShootoutEnded`
- `crates/cli/src/cmd_sim.rs` -- expõe flag opcional de modo de desempate em `uaifoot match` para inspecionar prorrogação e pênaltis na linha de comando

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/src/match_sim/state.rs` -- definir `TiebreakMode` (`None`, `ExtraTimeThenPenalties`, `PenaltiesOnly`), placar agregado prévio opcional em `MatchInput`, novas fases em `MatchPhase` e resumo da disputa em `MatchResult` -- estabelecer contratos de estado para mata-mata
- [x] `crates/core/src/events.rs` -- incluir variantes de eventos da prorrogação e de cada cobrança de pênalti (`taker`, `keeper`, `outcome`, número da cobrança e placar da série) -- registrar histórico auditável sem strings no core
- [x] `crates/core/src/match_sim/laws.rs` -- incrementar em `+1` troca e `+1` parada os limites das equipes na transição para a prorrogação e atualizar `politica_padrao` para gerenciar cansaço nos 30 minutos extras -- cumprir a Lei 3 da IFAB
- [x] `crates/core/src/match_sim/shootout.rs` -- implementar seleção ordenada de cobradores em campo, regra de equiparação numérica, série inicial de 5 alternadas com corte matemático e alternadas sucessivas -- garantir resolução determinística de qualquer empate
- [x] `crates/core/src/match_sim/mod.rs` -- encadear fim do 2º tempo -> verificação de empate (jogo ou agregado) -> prorrogação (`minute.rs`) -> pênaltis (`shootout.rs`) e atualizar opção de teste em `crates/cli/src/cmd_sim.rs` -- fechar o fluxo ponta a ponta
- [x] `crates/core/src/match_sim/shootout.rs` -- adicionar testes cobrindo empate no agregado, `ExtraTimeThenPenalties`, `PenaltiesOnly`, corte matemático (ex.: 3×0), alternadas sucessivas após 11+ cobranças e time com 10 jogadores -- validar todos os casos de borda

**Acceptance Criteria:**
- Given uma partida configurada como mata-mata com regra `ExtraTimeThenPenalties` ou `PenaltiesOnly`, when ela termina empatada no tempo regulamentar (ou no placar agregado informado em `MatchInput`), then o motor executa a prorrogação (`2×15` minutos + acréscimos sorteados, concedendo `+1` substituição e `+1` parada por time) quando exigida pela regra e, persistindo a igualdade, inicia a disputa de pênaltis.
- Given o início de uma disputa de pênaltis, when as cobranças são executadas, then seguem 5 cobranças alternadas (encerrando antes se matematicamente decidida) e, se necessário, cobranças alternadas sucessivas respeitando a ordem definida de cobradores elegíveis em campo e reciclando a lista ao esgotar os atletas.
- Given cada cobrança na disputa de pênaltis, when ela é resolvida pelo stream determinístico da partida, then é emitido um `GameEvent` individual contendo `PlayerId` do cobrador, `PlayerId` do goleiro, resultado da batida e placar parcial da disputa, sem somar esses gols ao placar regulamentar.

## Implementation Notes

- Testes da disputa em `match_sim/shootout/tests.rs` (convencao do repo).
- `LawsDef.desempate` (`prorrogacao_minutos`, `penaltis_cobrancas`) e `MatchResult` mudaram o layout do save: `FORMAT_VERSION` 10 e dourado novo.
- `InvalidTiebreakConfig`: com os tipos das Design Notes, a unica entrada inconsistente representavel e `prior_aggregate` com `TiebreakMode::None`.
- A pausa antes da prorrogacao e `ExtraFirstHalf` no minuto 0.
- A ordem dos cobradores e automatica (nota de cobranca, goleiro por ultimo) ate a Story 2.7.
- O comando de verificacao com `--home 0 --away 1` falha: a CLI recebe o `id` do clube no pack.

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 29 findings — high 0, medium 8, low 14, false 7, maybe-false 0
- findings:
  - `[medium]` `[patch]` Campo novo em `LawsDef` sem subir o schema do pack — `SCHEMA_VERSION` 8, sample e testes de versão atualizados.
  - `[low]` `[patch]` Janela do 2º tempo extra no minuto fixo 8 nunca ocorre em prorrogação curta — derivada da duração (`div_ceil(2)`).
  - `[false]` `[reject]` Fadiga mal coberta nos 30 minutos — espelha o regulamentar (janelas só no 2º tempo, mais as pausas); a política reserva uma troca para lesão por desenho.
  - `[low]` `[reject]` `vencedor_desempate` fica `None` quando o agregado decide no tempo normal — documentado; quem chama tem o `prior_aggregate`; mudar altera a semântica do campo.
  - `[low]` `[reject]` `MatchResult` não informa prorrogação nem seus acréscimos — superfície nova sem consumidor.
  - `[false]` `[reject]` Relógio errado em `Encerrada`/disputa — nenhum lance lê o relógio nesses estados.
  - `[false]` `[reject]` Ramo de W.O. na disputa é morto — não é alcançável; nenhum resultado ruim.
  - `[low]` `[patch]` Sem cobertura ponta a ponta de `--tiebreak` e `simulate_match` com desempate — testes na CLI e no determinismo.
  - `[low]` `[reject]` Pênalti em jogo e na disputa usam modelos diferentes — os fatores da disputa são os que o spec pede; calibragem na 2.10.
  - `[low]` `[reject]` Cobrador usa a característica `CobradorDeFalta` — é a única de cobrador no pack; IDs definidos nas regras seriam superfície nova.
  - `[low]` `[reject]` Familiaridade de posição pesa só na finalização — cosmético; calibragem na 2.10.
  - `[low]` `[reject]` Pausa antes da prorrogação vem junto do 1º minuto — o chamador já pode trocar antes de a bola rolar; fase nova adiciona superfície.
  - `[false]` `[reject]` Número da cobrança satura em 255 — inalcançável com chance entre 5% e 95%.
  - `[medium]` `[defer]` (intenção) `MatchDay` fixa `TiebreakMode::None`, então o calendário nunca vai à prorrogação — a `Fixture` não tem regulamento eliminatório (preexistente).
  - `[false]` `[reject]` (intenção) "Agregado pedido sem informar" não é o que se rejeita — os tipos do Design Notes só permitem a inconsistência rejeitada.
  - `[medium]` `[patch]` (intenção) W.O. no tempo normal que empata o agregado fica sem vencedor — vencedor do W.O. definido; teste.
  - `[low]` `[reject]` (intenção) Assimetria testada em um caso — substituídos saem da fila por construção.
  - `[low]` `[reject]` (intenção) Testes forçam estado em vez de alcançá-lo — há testes de partida inteira para o fluxo principal.
  - `[low]` `[patch]` (intenção) CLI e `simulate_match` sem teste com desempate — mesmo patch de cobertura ponta a ponta.
  - `[medium]` `[patch]` W.O. antes da prorrogação com agregado nivelado — mesmo patch do W.O.
  - `[low]` `[patch]` Prorrogação com menos de 8 minutos sem janela — mesmo patch da janela.
  - `[false]` `[reject]` `penaltis.take()` perderia a disputa num erro — os erros possíveis são violações de invariante não alcançáveis.
  - `[false]` `[reject]` Afirmação sobre agregado ausente — mesma refutação do item de intenção.
  - `[medium]` `[patch]` `--tiebreak` e saída nunca exercitados — `pack_cli` e determinismo 1×8 threads.
  - `[medium]` `[patch]` Janelas e política de cansaço na prorrogação sem teste — testes das pausas e da janela.
  - `[medium]` `[patch]` Ticks dos streams por tempo não fixados — asserção 1, 101, 201, 301.
  - `[low]` `[patch]` Relógio só conferido como 91..=120 — faixas por fase.
  - `[low]` `[patch]` Valores de `desempate` nunca variados — caso com 10 minutos e 3 cobranças.
  - `[medium]` `[patch]` Nada prova que as notas mudam a conversão — comparação com seeds.

## Auto Run Result

Status: done

**Resumo:** o motor decide confrontos eliminatórios com prorrogação (+1 troca e +1 parada) e disputa de pênaltis (`match_sim/shootout.rs`), com agregado anterior, três eventos novos e resultado da disputa em `MatchResult`.

**Arquivos alterados:**
- `crates/core/src/match_sim/{shootout.rs,shootout/tests.rs}` — desempate, disputa e testes (novos).
- `crates/core/src/match_sim/{minute.rs,laws.rs,state.rs,mod.rs,var.rs}`, `inbox.rs` — fases novas, relógio, trocas e política.
- `crates/core/src/{events.rs,error.rs,cycle.rs,lib.rs,rng.rs}` — eventos e `InvalidTiebreakConfig`.
- `crates/rules/`, `crates/pack/`, `data/sample/` — `LawsDef.desempate`, schema 8.
- `crates/save/src/format.rs`, `tests/golden/save-v10.*` — formato 10.
- `crates/engine/`, `crates/cli/` — `--tiebreak` e saída da disputa.
- `tests/determinism.rs`, `tests/golden_save.rs`, `crates/cli/tests/pack_cli.rs` — cobertura.

**Review:** 9 patches (medium 6, low 3), 1 item adiado, rejeitados com motivo no log acima.

**Revisão de acompanhamento recomendada:** sim (6 patches medium). Risco não verificado: a regra nova de vencedor em W.O. com agregado nivelado é uma escolha que o spec não define, e os patches não passaram por revisão independente.

**Verificação (após os patches):** `cargo fmt --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` sem avisos; `cargo test -p uaifoot-core match_sim::shootout` 14 passaram; `cargo test --workspace` 210 passaram; CLI com `--tiebreak extra-penalties` ok; `pack validate data/sample` ok; `cargo deny check` ok. O comando CLI do spec (`--home 0 --away 1`) não funciona: a CLI espera os IDs de clube do pack, e a verificação usou `atletico-brumavento` e `porto-zimbro`.

**Riscos residuais:** o calendário ainda não usa desempate; os pesos da disputa não estão calibrados (2.10); saves v9 e packs com schema 7 são recusados.

## Design Notes

`MatchInput` recebe apenas `tiebreak: TiebreakMode` e `prior_aggregate: Option<(u8, u8)>`, somando `(prior_home + match_home, prior_away + match_away)` sem acoplar regras externas de torneio.

```rust
pub enum TiebreakMode { None, ExtraTimeThenPenalties, PenaltiesOnly }

pub enum ShootoutKickOutcome { Scored, Saved, Missed }

pub struct ShootoutKickRecord {
    pub order: u8,
    pub club: ClubId,
    pub taker: PlayerId,
    pub keeper: PlayerId,
    pub outcome: ShootoutKickOutcome,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core match_sim::shootout` -- expected: prorrogação (`+1/+1`), pênaltis, corte matemático, morte súbita e equiparação passam
- `cargo run -p uaifoot-cli -- match --home 0 --away 1 --seed 42 --tiebreak extra-penalties` -- expected: partida determinística sem erro
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos

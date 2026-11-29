---
title: "Story 2.6: Prorrogação e pênaltis"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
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
- [ ] `crates/core/src/match_sim/state.rs` -- definir `TiebreakMode` (`None`, `ExtraTimeThenPenalties`, `PenaltiesOnly`), placar agregado prévio opcional em `MatchInput`, novas fases em `MatchPhase` e resumo da disputa em `MatchResult` -- estabelecer contratos de estado para mata-mata
- [ ] `crates/core/src/events.rs` -- incluir variantes de eventos da prorrogação e de cada cobrança de pênalti (`taker`, `keeper`, `outcome`, número da cobrança e placar da série) -- registrar histórico auditável sem strings no core
- [ ] `crates/core/src/match_sim/laws.rs` -- incrementar em `+1` troca e `+1` parada os limites das equipes na transição para a prorrogação e atualizar `politica_padrao` para gerenciar cansaço nos 30 minutos extras -- cumprir a Lei 3 da IFAB
- [ ] `crates/core/src/match_sim/shootout.rs` -- implementar seleção ordenada de cobradores em campo, regra de equiparação numérica, série inicial de 5 alternadas com corte matemático e alternadas sucessivas -- garantir resolução determinística de qualquer empate
- [ ] `crates/core/src/match_sim/mod.rs` -- encadear fim do 2º tempo -> verificação de empate (jogo ou agregado) -> prorrogação (`minute.rs`) -> pênaltis (`shootout.rs`) e atualizar opção de teste em `crates/cli/src/cmd_sim.rs` -- fechar o fluxo ponta a ponta
- [ ] `crates/core/src/match_sim/shootout.rs` -- adicionar testes cobrindo empate no agregado, `ExtraTimeThenPenalties`, `PenaltiesOnly`, corte matemático (ex.: 3×0), alternadas sucessivas após 11+ cobranças e time com 10 jogadores -- validar todos os casos de borda

**Acceptance Criteria:**
- Given uma partida configurada como mata-mata com regra `ExtraTimeThenPenalties` ou `PenaltiesOnly`, when ela termina empatada no tempo regulamentar (ou no placar agregado informado em `MatchInput`), then o motor executa a prorrogação (`2×15` minutos + acréscimos sorteados, concedendo `+1` substituição e `+1` parada por time) quando exigida pela regra e, persistindo a igualdade, inicia a disputa de pênaltis.
- Given o início de uma disputa de pênaltis, when as cobranças são executadas, then seguem 5 cobranças alternadas (encerrando antes se matematicamente decidida) e, se necessário, cobranças alternadas sucessivas respeitando a ordem definida de cobradores elegíveis em campo e reciclando a lista ao esgotar os atletas.
- Given cada cobrança na disputa de pênaltis, when ela é resolvida pelo stream determinístico da partida, then é emitido um `GameEvent` individual contendo `PlayerId` do cobrador, `PlayerId` do goleiro, resultado da batida e placar parcial da disputa, sem somar esses gols ao placar regulamentar.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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

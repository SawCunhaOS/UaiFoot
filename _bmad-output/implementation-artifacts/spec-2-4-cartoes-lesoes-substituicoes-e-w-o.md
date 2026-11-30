---
title: "Story 2.4: Cartões, lesões, substituições e W.O."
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

**Problem:** O motor minuto a minuto da Story 2.3 ainda não aplica expulsões, cartões à comissão, lesões em campo, limites de substituições/paradas, decisões táticas da IA, encerramento por W.O. nem os efeitos pós-jogo de suspensão e desgaste físico (FR-12).

**Approach:** Implementar a avaliação das Leis IFAB 2026/27 durante a partida em `match_sim::laws`, centralizar as decisões automáticas de substituição e sacrifício em `politica_padrao(&World, decisao)` no `core`, e consolidar suspensões (`desde = D + 1`), duração de lesões e perda de condição na barreira `PostMatch`.

## Boundaries & Constraints

**Always:** Ler limites disciplinares, contagens de tempo (`5 s`/`8 s`/`10 s`, `1` min fora) e janelas de troca de `LawsDef` no `World`. Decidir substituições da IA e omissões do usuário exclusivamente via `politica_padrao(&World, decisao)` pura e determinística. Registrar suspensões e lesões em `PostMatch` com vigência `desde = D + 1` via `Command`/`apply`, mantendo zero float e zero `HashMap`.

**Never:** Permitir retorno de jogador substituído ou entrada de atleta suspenso, lesionado ou não inscrito; substituir jogador expulso; aplicar suspensão no próprio dia `D` conflitando com a partida encerrada; ou antecipar revisão do VAR (Story 2.5) e prorrogação `+1/+1` (Story 2.6).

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
- [ ] `crates/core/src/living_world/injuries.rs` -- criar sorteio determinístico de lesão em partida (leve vs incapacitante, duração em dias) -- base para decisões em campo e `PostMatch`
- [ ] `crates/core/src/match_sim/laws.rs` -- implementar 2º amarelo, comissão com auxiliar, vantagem em gol sem cartão, `1` min fora, `5 s`/`8 s`/`10 s`, limites de trocas/paradas e W.O. `< 7` -- jurisdição das Leis 2026/27
- [ ] `crates/core/src/inbox.rs` -- estender `politica_padrao` para substituições da IA/omissão, sacrifício (`-40%`) e atuar com menos um -- paridade rápida vs passo a passo
- [ ] `crates/core/src/match_sim/{state.rs, minute.rs}` -- acoplar `laws.rs` e `politica_padrao` ao loop de minutos/intervalo e emitir `GameEvent`s -- ativar regras na partida
- [ ] `crates/core/src/{cycle.rs, command.rs, apply.rs}` -- aplicar em `PostMatch` suspensões (vermelho/`3` amarelos), lesões (`desde = D + 1`) e queda de condição -- escrita única no dia
- [ ] `tests/determinism.rs` -- testar cartões, comissão, vantagem, `1` min fora, `5 s`/`8 s`, trocas `5/3`, sacrifício, W.O. e `PostMatch` -- validar matriz de bordas

**Acceptance Criteria:**
- Given uma partida em andamento, when ocorrem faltas, atrasos e lesões, then `2` amarelos resultam em vermelho, expulso não é substituído, técnico e comissão podem levar cartão (expulso o técnico, o auxiliar comanda), jogador atendido aguarda `1` minuto fora, vantagem em chance clara que termina em gol omite o cartão, contagens de `5 s`/`8 s` geram lateral ou escanteio ao adversário e o time reduzido a menos de `7` atletas em campo perde imediatamente por W.O.
- Given um time controlado pela IA ou pelo usuário sem decisão manual, when surge necessidade de substituição por lesão, fadiga ou intervalo, then `politica_padrao(&World, decisao)` em `core` decide a troca respeitando `5` substituições em até `3` paradas (intervalo isento), impedindo retorno de quem saiu e entrada de suspensos, lesionados ou não inscritos, e quando não há trocas disponíveis define se o lesionado segue no sacrifício (`-40%`) ou se o time atua com menos um.
- Given o encerramento das partidas do dia `D`, when a etapa `PostMatch` roda no ciclo diário, then suspensões (vermelho ou acúmulo de `3` amarelos) e lesões (com duração em dias) são gravadas com `desde = D + 1` e a condição física de cada atleta cai proporcionalmente aos minutos jogados.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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

---
title: "Story 11.2: Janelas, inscrição e limites"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-11-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem janelas de transferência, teto de inscrição e limite de jogos ou estrangeiros, o mercado e as escalações ignoram o regulamento das competições brasileiras.

**Approach:** Configurar duas janelas anuais e limites regulamentares em `uaifoot-rules`, implementar a validação de elegibilidade em `crates/core/src/market/windows.rs`, e conectar as checagens tanto na inscrição quanto na escalação em `tactics.rs` e `match_sim`.

## Boundaries & Constraints

**Always:** Regras lidas exclusivamente do `.uaipack` via `crates/rules/src/{club_rules.rs, competition.rs}` sem hardcode de clubes/competições; escrita única em `apply.rs` (AD-2); determinismo total sem `HashMap` ou float (AD-3); respeito a `desde: Date` (`D+1`) para registro de atletas e bloqueio explícito na UI via DTOs (AD-5).

**Never:** Não implementar propostas entre clubes ou contratações de juniores alheios (Stories 11.3–11.5); não permitir burla de limite na escalação automática de `tactics.rs`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Janela fechada | Transferência onerosa fora das 2 janelas do pack | Operação bloqueada; apenas atletas sem contrato assinam | `CoreError::TransferWindowClosed` |
| Teto de inscritos na competição | Elenco tenta inscrever 51º atleta em Série A (teto 50) | Inscrição recusada mantendo lista atual intacta | `CoreError::RegistrationLimitReached` |
| Limite de jogos na competição | Atleta com 13 jogos na Série A tenta inscrever por outro clube | Inscrição na mesma competição negada (máx. 12 jogos) | `CoreError::MaxAppearancesExceeded` |
| Estrangeiros na partida | Escalação com 9 atletas de `nation_id != competition_nation` | Escalação inválida na validação pré-jogo (teto 8) | `CoreError::ForeignLimitExceeded` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- `TransferWindowDef` (duas janelas anuais) e `foreign_players_per_match_limit`
- `crates/rules/src/competition.rs` -- `max_registered_players` (ex.: 50) e `max_appearances_before_transfer` (ex.: 12)
- `crates/core/src/market/windows.rs` -- `is_window_open`, `can_register_player`, `can_sign_outside_window` e `RegistrationRoster`
- `crates/core/src/tactics.rs` -- validação de estrangeiros por partida (`<= 8`) e atletas não inscritos na escalação
- `crates/core/src/apply.rs` -- comandos `RegisterPlayer` / `UnregisterPlayer` e incremento de jogos na competição
- `crates/engine/src/views/market.rs` -- exposição de janela aberta, prazo restante e cota de estrangeiros/inscritos

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/{club_rules.rs, competition.rs}` -- adicionar definições serde das duas janelas anuais e limites de inscrição, jogos prévios e estrangeiros no pack -- parametrizar regulamento sem hardcode
- [ ] `crates/core/src/market/windows.rs` -- implementar verificação de janela ativa, exceção para livres, teto por competição e trava de 12 jogos -- centralizar regras de elegibilidade
- [ ] `crates/core/src/tactics.rs` -- validar limite de 8 estrangeiros e status de inscrição ao montar ou autoescalar time -- impedir escalação irregular
- [ ] `crates/engine/src/views/market.rs` e `data/sample/` -- atualizar pack fictício com 2 janelas e limites, e expor status da janela nos DTOs -- alinhar pack e engine
- [ ] `crates/core/src/market/windows.rs` e `crates/pack/src/validate.rs` -- testar janelas fechadas, 50 inscritos, 12 jogos e 8 estrangeiros -- assegurar conformidade determinística

**Acceptance Criteria:**
- Given duas janelas por ano definidas no pack, when a janela está fechada, then apenas jogadores sem contrato podem assinar.
- Given os limites da competição e de partida no pack, when um clube inscreve ou escala jogadores, then são aplicados o teto de inscritos (ex.: 50 na Série A), o máximo de jogos prévios para troca na mesma competição (12 jogos) e o limite de 8 estrangeiros por partida.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Manter `appearances_by_comp: BTreeMap<CompetitionId, u16>` no histórico sazonal do atleta em `World` permite validar a regra dos 12 jogos em O(log N) sem varrer partidas antigas e zera na etapa `Virada`.

```rust
pub fn can_register_for_competition(
    world: &World,
    club_id: ClubId,
    player_id: PlayerId,
    comp_id: CompetitionId,
) -> Result<(), CoreError>
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::windows` -- expected: bloqueios de janela fechada, 50 inscritos, 12 jogos e 8 estrangeiros passam
- `cargo run -p uaifoot-cli -- pack validate data/sample` -- expected: pack `sample` com janelas e limites valida sem erros

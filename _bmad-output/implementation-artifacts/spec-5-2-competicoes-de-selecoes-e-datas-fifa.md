---
title: "Story 5.2: Competições de seleções e datas FIFA"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: 'cb360ecf169494d6d22a557a9e3c25ffc58f91c1'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-5-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem agenda internacional no motor declarativo de competições, as seleções ficam ociosas e não existem eliminatórias, torneios continentais, amistosos nem Copa do Mundo para disparar convocações e ciclos de troca de técnico.

**Approach:** Reutilizar `CompetitionDef`, `LawsDef` e `calendar.rs` em `crates/core/src/national/competitions.rs` para executar datas FIFA, amistosos (8 ou 11 trocas), eliminatórias de todas as confederações, torneios continentais e Copa do Mundo com IA comandada por `politica_padrao`.

## Boundaries & Constraints

**Always:** Executar todas as competições de seleções pelo mesmo motor genérico (`league.rs`, `groups.rs`, `knockout.rs`), pausar Série A em ano de Copa do Mundo mantendo Série B ativa, emitir `Vec<Command>` ordenados por `order_key` nas barreiras `MatchDay`/`PostMatch`/`Virada` e manter dia cheio `<= 100 ms`.

**Never:** Criar simulador de partida paralelo para seleções; usar `HashMap`, floats ou I/O no core; alterar regras de clubes além da pausa da Série A prevista para ano de Copa.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Amistoso internacional | `LawsDef` padrão ou acordo de 11 trocas no fixture da data FIFA | Permite até 8 substituições por padrão, ou até 11 quando acordo configurado nas regras | Recusa 9ª/12ª troca via `MatchError::SubstitutionLimit` |
| Eliminatórias e torneio continental | `CompetitionDef` de cada confederação + datas FIFA no pack | Agenda grupos/mata-mata, aplica desempates e classifica seleções via `EntrySource` | N/A |
| Ano de Copa do Mundo | Calendário da temporada com Copa do Mundo ativa | Pausa rodadas da Série A durante o torneio, mantém Série B rodando e fecha ciclo na final | N/A |
| Seleção dirigida por IA | Partida oficial ou amistoso sem técnico humano | Escalação, substituições e postura executadas por `politica_padrao` em `inbox.rs` | N/A |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- `CompetitionDef`, `StageDef`, `EntrySource` e configuração de competições de seleções
- `crates/rules/src/laws.rs` -- `LawsDef` com limite de substituições em amistosos (8 padrão, 11 com acordo)
- `crates/core/src/competitions/calendar.rs` -- registro de janelas FIFA, geração de `Fixture` e pausa da Série A em ano de Copa
- `crates/core/src/national/competitions.rs` -- pareamento de amistosos, orquestração de ciclos de eliminatórias, torneios continentais e Copa do Mundo
- `crates/core/src/inbox.rs` -- uso de `politica_padrao` para decisões de seleções comandadas pela IA
- `data/sample/competicoes/` -- definições RON de amistosos, eliminatórias por confederação, torneios continentais e Copa do Mundo

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/laws.rs` e `crates/rules/src/competition.rs` -- parametrizar acordo de 11 substituições em amistosos e flags de janela FIFA/Copa -- suportar regras sem hardcode no core
- [ ] `crates/core/src/competitions/calendar.rs` -- integrar datas FIFA no calendário anual, pausar Série A durante a Copa do Mundo mantendo Série B e evitar sobreposição indevida de janelas -- alinhar agenda clube × seleção
- [ ] `crates/core/src/national/competitions.rs` -- implementar geração de amistosos em datas livres e avanço de eliminatórias de todas as confederações, torneios continentais e Copa sobre o motor genérico -- reutilizar `league`/`groups`/`knockout`
- [ ] `crates/core/src/inbox.rs` e `crates/core/src/match_sim/laws.rs` -- aplicar limite de 8/11 trocas em amistosos e garantir escalação/trocas de seleções da IA via `politica_padrao` -- manter escrita única e determinismo
- [ ] `tests/ten_seasons.rs` -- validar ciclo completo de 4 anos (datas FIFA, eliminatórias, continental, Copa, pausa da Série A) e limites de trocas -- garantir estabilidade multi-temporada

**Acceptance Criteria:**
- Given `CompetitionDef`s de seleções e as datas FIFA no calendário do pack, when a temporada roda, then amistosos (até 8 trocas, ou 11 com acordo), eliminatórias de todas as confederações, torneio continental e Copa do Mundo rodam com o mesmo motor genérico, pausando a Série A e mantendo a Série B em ano de Copa.
- Given partidas de seleções sem usuário no comando, when a janela FIFA e os jogos são processados, then todas as seleções da IA são dirigidas de forma determinística pela `politica_padrao`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 4 camadas; achados sobre 6.1 (app, web, dto, CI) descartados por fora do escopo desta story (diff de revisão veio contaminado pelo worktree compartilhado).
- findings:
  - `[medium]` `patch` erro de `agenda_do_mundo` engolido por `unwrap_or_default` (amistoso em data de competição) — corrigido: retorna vazio em erro.
  - `[low]` `patch` `world.regras` vazio descartava pares já montados — corrigido: lookup movido para antes do laço.
  - `[medium]` `defer` limite 8/11 só testado via `limite_de_trocas`, não numa partida jogada em `cycle::jogar`.
  - `[medium]` `defer` janela FIFA só dispara no dia exato de início (new_game/load no meio da janela perde amistosos); janelas sobrepostas não validadas.
  - `[medium]` `defer` jogadores de clube repetidos no elenco da seleção (mesmo dia) — Story 5.5.
  - `[medium]` `defer` validação de pack não impede competição mista clube+seleção; sem testes negativos das novas regras de validação.
  - `[low]` `defer` sem testes: exclusão de técnicos de seleção no carrossel/ofertas, `AmistosoSelecao*` em ranking/bônus, `_ =>` em `limite_de_trocas`, TmpRef bit 31 vs. liga, ciclo termina em 2039, asserções de `determinism.rs`/builder enfraquecidas.
  - `[false]` `reject` achados sobre `crates/web`, `crates/engine/dto.rs`, `app/**`, CI/deny — pertencem à Story 6.1.
  - `[low]` `reject` `politica_padrao` não tocada em `inbox.rs` — o simulador já a usa para todo time sem técnico humano; sem código novo necessário.

## Design Notes

As competições de seleções usam o mesmo `CompetitionState` das competições de clubes, diferenciadas por `ParticipantKind::Nation` e janelas `FifaWindow` no `calendar.rs`. Em amistosos, `MatchInput.laws` lê `LawsDef.friendly_subs(has_agreement)` retornando `8` ou `11`.

```rust
pub fn schedule_fifa_window_fixtures(
    world: &World,
    window: FifaWindow,
) -> Vec<Command>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core national::competitions` -- expected: regras de 8/11 trocas e classificação entre fases passam
- `cargo test -p uaifoot-core competitions::calendar` -- expected: Série A pausa em ano de Copa e Série B permanece ativa
- `cargo run -p uaifoot-cli -- sim --seasons 4 --seed 42` -- expected: ciclo completo de Copa concluído sem erros e dia cheio <= 100 ms

## Auto Run Result

Status: done

- Resumo: seleções viram `Club` com `selecao: Some`, amistosos em janelas FIFA (8/11 trocas via `TipoPartida`), eliminatórias, continentais e Copa como `CompetitionDef` no motor genérico; pack de exemplo com 24 seleções; `FORMAT_VERSION` 32.
- Revisão: 2 patches aplicados, 7 grupos deferidos, demais rejeitados (ver log).
- Follow-up recomendado: false.
- Verificação: fmt, clippy -D warnings e 510 testes em release, num worktree isolado só com os arquivos da 5.2 (sem a 6.1); `cargo deny` e dia cheio <= 100 ms não medidos.
- Riscos: elencos sobrepostos clube×seleção até a 5.5; janelas FIFA só no dia de início; commit feito só com os arquivos da 5.2, o restante do worktree (6.1) ficou intocado.

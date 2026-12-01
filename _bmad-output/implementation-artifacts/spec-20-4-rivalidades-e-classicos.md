---
title: "Story 20.4: Rivalidades e clássicos no pack e nas partidas"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-20-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Clássicos históricos (ex.: Atlético × Cruzeiro, Fla × Flu, Gre-Nal, Real × Barça) têm peso especial em público, moral e pressão da torcida, mas sem dados explícitos de rivalidade no pack são tratados como jogos comuns.

**Approach:** Adicionar o campo opcional `#[serde(default)] pub rivais: Vec<String>` em `Clube` no pack (e `Vec<ClubId>` no `World`), integrando modificadores de público, moral, confiança de diretoria/torcida e selo de "Clássico" no pré-jogo, narração e feed.

## Boundaries & Constraints

**Always:** Manter `rivais` 100% opcional no `.uaipack` (packs antigos sem `rivais` validam normalmente); validar que cada ID em `rivais` existe no pack e não aponta para o próprio clube; aplicar bônus/penalidades configuráveis em `RuleSet` via aritmética inteira; permitir editar rivalidades no Editor de packs.

**Never:** Permitir autorreferência (`clube_a` rival de `clube_a`); quebrar compatibilidade com packs `1.0.0`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Partida entre dois rivais declarados | `mandante` tem `visitante` em `rivais` (ou vice-versa) | Marca `is_derby = true`, aumenta público/renda, dobra peso em moral/confiança e exibe badge "Clássico" no pré-jogo e feed | N/A |
| Pack sem campo `rivais` | Pack `1.0.0` ou `data/sample` | Carrega com `rivais: []` sem erro | N/A |
| Rival inexistente ou próprio clube | `rivais: ["inexistente"]` | Recusado por `pack validate` | `PackError::UnknownReference` / `InvalidRecord` |

</frozen-after-approval>

## Code Map

- `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- campo opcional `rivais` em `Clube` e validação referencial
- `crates/core/src/{entities/club.rs, match_sim/, career/}` -- flag `is_derby` e multiplicadores de público, moral e confiança
- `app/ui/src/screens/{inicio, partida, editor-pack}/` -- badge "Clássico" e editor de rivais do clube

## Tasks & Acceptance

**Execution:**
- [ ] `crates/pack/src/` e `crates/core/src/` -- adicionar `rivais` opcional em `Clube`/`Club`, validar referências e aplicar efeitos em público, moral e confiança -- dar peso real aos clássicos
- [ ] `app/ui/src/screens/` -- exibir badge "Clássico" no card Próximo jogo, pré-jogo, narração e feed, e permitir selecionar rivais no Editor -- feedback imediato ao jogador
- [ ] `crates/pack/tests/` e `crates/core/tests/` -- testar validação de `rivais`, compatibilidade sem o campo e efeito em confiança/público -- cobrir todas as bordas

**Acceptance Criteria:**
- Given dois clubes declarados como rivais no pack, when se enfrentam, then o jogo é identificado como **Clássico** na UI/feed e aplica os modificadores de público, moral e confiança configurados no `RuleSet`.

## Verification

**Commands:**
- `cargo test -p uaifoot-pack -p uaifoot-core -- rivals` -- expected: validação e efeitos de clássicos passam 100%

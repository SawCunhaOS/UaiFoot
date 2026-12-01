---
title: "Story 18.1: Seleção de países ativos no Novo Jogo e active_nations no World"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-18-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Packs multi-país (como o importado do Brasfoot com até 224 países) não podem simular todas as ligas ao mesmo tempo sem estourar memória e tempo de simulação; o usuário precisa escolher quais países serão jogáveis.

**Approach:** Adicionar `paises_ativos: Vec<NationId>` em `FixedSaveOptions`/`World`, filtrando o carregamento de competições domésticas em `new_game`, e incluir a etapa de seleção de países no assistente `screens/novo-jogo/` com indicador de desempenho estimado.

## Boundaries & Constraints

**Always:** Exigir pelo menos 1 país com competição ativa em `paises_ativos`; manter países não selecionados disponíveis como seleções e adversários continentais; exibir alerta de desempenho acima de 8 países no desktop ou 4 na web sem bloquear arbitrariamente o usuário; preservar determinismo com `BTreeSet<NationId>` e `SeedTree`.

**Never:** Carregar partidas/tabelas domésticas de países não selecionados; alterar `paises_ativos` após a criação do save (é opção fixa); usar `HashSet` ou floats no core.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Pack com 1 país (ex.: `data/sample`) | Apenas 1 nação com liga | Seleciona automaticamente o país e pula ou pré-marca a etapa | N/A |
| Pack multi-país (ex.: Brasfoot) | Usuário marca `BRA`, `ARG`, `ESP`, `ING` | `new_game` ativa apenas ligas desses 4 países; demais viram seleções/exteriores | Aviso âmbar se > 8 (PC) ou > 4 (web) |
| Lista vazia de países | `paises_ativos: []` | `new_game` recusa com erro tipado | `CoreError::NoActiveNation` |

</frozen-after-approval>

## Code Map

- `crates/core/src/world.rs` -- `FixedSaveOptions.paises_ativos` e `World.active_nations: BTreeSet<NationId>`
- `crates/pack/src/loader.rs` -- filtragem determinística de competições domésticas em `instantiate_sim_state`
- `crates/engine/src/dto.rs` e `app/ui/src/screens/novo-jogo/` -- etapa de escolha de países ativos com contagem de clubes/competições e indicador de carga

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/world.rs` e `crates/pack/src/loader.rs` -- adicionar `paises_ativos` em `FixedSaveOptions` e filtrar competições domésticas em `new_game` -- manter memória e CPU proporcionais ao recorte escolhido
- [ ] `crates/engine/src/dto.rs` e `app/ui/src/screens/novo-jogo/` -- exibir lista filtrável de países do pack com bandeira (`CountryFlag`), contagem de divisões/clubes e indicador de carga -- usabilidade clara para packs grandes
- [ ] `crates/pack/tests/` e `crates/core/tests/` -- testar criação com 1 país, 4 países e rejeição de lista vazia -- validar determinismo

**Acceptance Criteria:**
- Given um `.uaipack` com múltiplos países, when o usuário escolhe quais países ativar no Novo Jogo, then apenas as ligas desses países são simuladas no `World` mantendo seleções e continentais funcionais.
- Given a mesma seed e o mesmo conjunto `paises_ativos`, when criado em plataformas diferentes, then produz o mesmo hash inicial.

## Verification

**Commands:**
- `cargo test -p uaifoot-pack -p uaifoot-core -- active_nations` -- expected: filtragem determinística e validação passam

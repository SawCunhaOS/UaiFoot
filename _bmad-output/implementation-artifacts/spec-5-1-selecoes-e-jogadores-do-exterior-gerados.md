---
title: "Story 5.1: Seleções e jogadores do exterior gerados"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-5-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Seleções nacionais precisam de elencos completos e plausíveis sem o custo de simular ligas estrangeiras nem inflar o `.uaipack` com atletas externos gerados pelo `data-builder`.

**Approach:** Carregar as definições de nações do `.uaipack` em `new_game` e gerar determinísticamente jogadores atuando no exterior (incluindo brasileiros fora do Brasil) via `SeedTree` e `SystemTag::GeracaoInicial`.

## Boundaries & Constraints

**Always:** Usar aritmética inteira sem floats (`float_arithmetic`/`float_cmp = deny`), coleções ordenadas (`BTreeMap`/`Vec`), `SeedTree::stream` com `SystemTag::GeracaoInicial` e amostragem inteira sem `gen_range`. Alocar IDs em `Arena<PlayerId, Player>` na criação do save respeitando `new_game <= 3 s` e determinismo bit a bit entre Windows, Linux e WASM.

**Never:** Gerar atletas estrangeiros ou brasileiros no exterior dentro do `data-builder`; simular clubes ou campeonatos estrangeiros completos; usar `HashMap`, `HashSet`, I/O ou relógio do sistema em `crates/core`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Geração padrão no `new_game` | `.uaipack` com `NationDef` (força, confederação, listas de nomes) e `seed` fixa | Gera elenco exterior por nação, incluindo brasileiros no exterior, com `NameId` na `NameTable` e atributos proporcionais à força | N/A |
| Reprodutibilidade cruzada | Mesmo `.uaipack` e mesma `seed` em execuções ou plataformas distintas | Mesmos `PlayerId`, nomes, posições, idades e atributos bit a bit | N/A |
| Nação com atletas domésticos insuficientes | Nação sem clubes no Brasil (estrangeira) ou com poucos brasileiros no pack | Completa cota posicional mínima (goleiros, defensores, meias, atacantes) gerando atletas no exterior | N/A |
| Lista de nomes vazia ou força fora da faixa | `NationDef` malformada no pack | Rejeita o pack na validação antes de iniciar `new_game` | `PackError::InvalidNationDef` |

</frozen-after-approval>

## Code Map

- `crates/core/src/entities/nation.rs` -- `Nation`, `NationId`, `Confederation`, força da seleção e vínculo com `NameTable`
- `crates/core/src/entities/player.rs` -- `Player` com flag/vínculo de atuação no exterior e nacionalidade (`NationId`)
- `crates/core/src/national/generation.rs` -- geração determinística de atletas no exterior via `SeedTree::stream(SystemTag::GeracaoInicial)`
- `crates/pack/src/validate.rs` -- validação de `NationDef`, listas de nomes por nacionalidade e limites de força em `data/sample/selecoes/`
- `crates/pack/src/loader.rs` -- carregamento das nações do `.uaipack` e invocação da geração na montagem do `World` inicial
- `crates/data-builder/src/generate.rs` -- garantia de não gerar atletas estrangeiros nem brasileiros no exterior no build do pack

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/entities/nation.rs` e `crates/core/src/entities/player.rs` -- definir `Nation`, `Confederation` e marcação de atuação no exterior em `Player` -- suportar nacionalidade e base de convocação sem clube brasileiro
- [ ] `crates/core/src/national/generation.rs` -- implementar geração determinística de elencos no exterior por força da nação e distribuição posicional com `SystemTag::GeracaoInicial` e slugs `seed + caminho` -- garantir paridade entre plataformas e `new_game <= 3 s`
- [ ] `crates/pack/src/validate.rs` e `crates/pack/src/loader.rs` -- validar listas de nomes por nacionalidade e acionar geração em `new_game` -- impedir entrada inválida no `World`
- [ ] `crates/data-builder/src/generate.rs` -- assegurar ausência de atletas no exterior no output do `data-builder` -- cumprir separação pack vs. save
- [ ] `tests/determinism.rs` -- testar geração de seleções com `data/sample/selecoes/` verificando igualdade bit a bit por `pack + seed` e cobertura posicional -- comprovar reprodutibilidade

**Acceptance Criteria:**
- Given nações no pack com força, confederação e listas de nomes por nacionalidade, when `new_game` roda, then o core gera jogadores que atuam fora do Brasil (inclusive brasileiros no exterior) com `SystemTag::GeracaoInicial`, nomes fictícios por nacionalidade e nível proporcional à força da seleção.
- Given a execução do `data-builder` e duas inicializações de `new_game` com o mesmo pack e `seed`, when os elencos gerados são comparados, then o `data-builder` não gera estrangeiros e o mesmo pack + seed produz exatamente os mesmos atletas no exterior.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A geração percorre `NationId` em ordem crescente e deriva streams independentes via `SeedTree` (`SystemTag::GeracaoInicial`, slug da nação + índice posicional), registrando nomes na `NameTable` e alocando `Player` na `Arena` com atributos inteiros escalados pela força da seleção e variância limitada.

```rust
pub fn generate_foreign_based_players(
    world: &mut World,
    nations: &[NationDef],
    seed_tree: &SeedTree,
) -> Result<(), CoreError>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core national::generation` -- expected: todos os testes unitários passam sem warnings nem floats
- `cargo test --test determinism` -- expected: hashes de `World` idênticos para mesmo pack e seed
- `cargo run -p uaifoot-cli -- validate data/sample` -- expected: pack `data/sample/selecoes/` validado com código 0

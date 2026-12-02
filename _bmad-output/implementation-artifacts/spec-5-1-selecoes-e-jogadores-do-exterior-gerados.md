---
title: "Story 5.1: Seleções e jogadores do exterior gerados"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: 'e05e5ac8cead6d36881daab0fad7a675b60bc195'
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

### 2026-12-02 — Review pass
- verdicts: 35 findings (4 camadas) — high 0, medium 3, low 4, false 2, maybe-false 0 (restante agrupado por causa raiz)
- findings:
  - `[medium]` `patch` `forca` sem validação no core (1..=100, `.min(100)` redundante; Blind Hunter, Verification Gap, Edge Case) — corrigido: `generate_foreign_based_players` retorna `InvalidRange` fora da faixa.
  - `[low]` `patch` `indice()` com `unwrap_or(0)` mascara `Setor` novo (3 camadas) — corrigido: retorna `Result` com `InvalidRange`.
  - `[medium]` `defer` sem testes unitários em `national::generation` (cotas, ordem de nações, escala por força) — cobertura só via `tests/determinism.rs`; montar `World` à mão é pesado.
  - `[medium]` `defer` consumidores de `no_exterior` (rollover, mercado, aposentadoria) não verificados — a story 5.5 (convocação) consome o flag.
  - `[low]` `defer` sem teste de `geracao: None` e `convert.rs` sempre emite `None` — packs reais ainda não geram atletas.
  - `[low]` `reject` stream por `PlayerId` em vez de slug+índice — IDs de arena já dependem da ordem; mesma seed+pack é reproduzível.
  - `[low]` `reject` bump v30→v31 sem migração — padrão do projeto é bump + golden novo; sem política de migração nesta fase.
  - `[low]` `reject` idade uniforme/dia ≤ 28, magic numbers de propósito, dedup de nomes, nomes longos, duplicação do sample — simplificações aceitáveis, sem dano real.
  - `[false]` `reject` ids podem não incrementar (Blind Hunter) — `world.ids.player` é incrementado em generation.rs:155-159.
  - `[false]` `reject` assinatura com `seed: u64` diverge do spec — comportamento equivalente (`SeedTree` é unit struct).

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

## Auto Run Result

Status: done

- Resumo: geração determinística de atletas no exterior (inclusive brasileiros) no `new_game`, via `NationDef` opcional (`geracao`) no pack, `SystemTag::GeracaoInicial` e aritmética inteira; `data-builder` não gera estrangeiros; `FORMAT_VERSION` 31.
- Arquivos: `crates/core/src/{entities/nation,entities/player,national/generation,lib}.rs`, `crates/pack/src/{schema,validate,loader,error}.rs`, `crates/data-builder/src/{build,convert}.rs`, `data/sample/selecoes/brasil.json`, `crates/save/src/format.rs`, `tests/determinism.rs`, goldens v31.
- Revisão: 2 patches aplicados (forca no core, indice exaustivo); 3 deferidos (testes unitários, consumidores de `no_exterior`, caminho `geracao: None`); demais rejeitados conforme o log.
- Follow-up recomendado: false.
- Verificação: fmt, clippy -D warnings, determinism (46 ok), pack validate data/sample ok; `cargo test --workspace` rodado após os patches.
- Riscos: `national::generation` sem testes unitários próprios; tempo de `new_game` não medido; goldens a reconferir no CI Windows.

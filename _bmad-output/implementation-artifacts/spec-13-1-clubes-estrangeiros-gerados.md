---
title: "Story 13.1: Clubes estrangeiros gerados"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-13-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** As copas sul-americanas não têm adversários de fora do Brasil quando o simulador roda sem ligas estrangeiras. Simular campeonatos externos explodiria o tempo de turno e o consumo de memória.

**Approach:** Gerar clubes sul-americanos fictícios com uniformes, escudos gerados e elencos completos na inicialização do jogo usando a força por país do pack, e sortear anualmente os classificados estrangeiros na virada de temporada de forma determinística.

## Boundaries & Constraints

**Always:** Usar `SeedTree::stream` com `SystemTag::GeracaoInicial` em `new_game` e `SystemTag` própria na `Virada`; alocar IDs via `Command::Create { tmp: TmpRef(n), .. }`; reutilizar jogadores estrangeiros de `national/generation.rs` ou criar novos por nacionalidade em `BTreeMap` ordenado; usar aritmética inteira sem `HashMap` ou float.

**Never:** Simular ligas fora do Brasil, gerar clubes estrangeiros no `data-builder`, usar `gen_range`, `HashSet` ou I/O no `crates/core`, ou deixar atletas estrangeiros sem contrato ou salário válido.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Geração inicial válida | Pack com países Conmebol e parâmetros de força | Clubes estrangeiros, `Escudo::Gerado` e elencos completos via `TmpRef` | N/A |
| Reaproveitamento de atletas | Jogadores estrangeiros já existentes na seleção | Vincula atletas livres do país antes de gerar novos nomes | N/A |
| Sorteio anual ponderado | Pesos por país na `Virada` e mesma seed | Lista ordenada e idêntica em 1 ou N threads | N/A |
| País sem vagas ou peso zero | País com cota zero ou lista insuficiente no pack | Validação rejeita pack inválido antes de `new_game` | Erro tipado em `pack/validate.rs` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- `EntrySource` para sorteio ponderado por país e força no pack
- `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- leitura e validação de força/vagas por país sul-americano
- `crates/core/src/competitions/continental.rs` -- geração de clubes estrangeiros, elencos e sorteio anual na `Virada`
- `crates/core/src/national/generation.rs` -- coordenação de pool de atletas estrangeiros por `NationId`
- `crates/core/src/entities/{club.rs, player.rs, nation.rs}` -- `Escudo::Gerado { cores, padrao }`, contratos e atributos proporcionais
- `crates/core/src/competitions/season_rollover.rs` -- chamada do sorteio estrangeiro antes da compactação anual
- `tests/determinism.rs` -- verificação de hashes idênticos entre execuções paralelas e sequenciais

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/competition.rs` e `crates/pack/src/{schema.rs, validate.rs}` -- definir e validar parâmetros de força e cotas por país no pack -- garantir base declarativa íntegra sem ligas externas
- [ ] `crates/core/src/competitions/continental.rs` e `crates/core/src/national/generation.rs` -- gerar clubes estrangeiros com elencos e `Escudo::Gerado` em `new_game` usando `SystemTag::GeracaoInicial` -- popular adversários sul-americanos sem I/O
- [ ] `crates/core/src/competitions/continental.rs` e `season_rollover.rs` -- implementar sorteio anual determinístico dos classificados estrangeiros pelos pesos do pack -- renovar participantes a cada temporada respeitando evolução e regens
- [ ] `tests/determinism.rs` -- testar geração inicial, vínculo de atletas existentes e sorteio anual multi-temporada -- comprovar determinismo e ausência de pânico

**Acceptance Criteria:**
- Given parâmetros de força por país no pack, when `new_game` roda, then o core gera clubes estrangeiros com elencos completos (reutilizando atletas estrangeiros existentes ou criando novos) via `SystemTag::GeracaoInicial`, sem ligas simuladas.
- Given a `Virada` de temporada, when o sorteio anual executa, then a classificação estrangeira de cada ano é sorteada pelos pesos e força do pack de forma determinística e reproduzível com mesma seed.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada país sul-americano definido em `data/sample/selecoes/` declara força base e cota de clubes gerados em `new_game`. Em `continental.rs`, o gerador consome uma subárvore determinística de `SeedTree` derivada de `SystemTag::GeracaoInicial`, preenche o elenco com atletas estrangeiros ainda sem clube daquela `NationId` e cria os faltantes com nomes fictícios e nível proporcional ao país, emitindo `Command::Create`. Na `Virada`, os classificados de cada país são sorteados sem reposição usando pesos inteiros em pontos-base.

```rust
pub struct CountryContinentalProfile {
    pub nation_id: NationId,
    pub base_strength: u16,
    pub pool_size: u16,
    pub weight_bps: u32,
}

pub fn generate_foreign_clubs(world: &World, tree: &SeedTree) -> Vec<Command>;
pub fn draw_foreign_qualifiers(world: &World, comp: CompetitionId, tree: &SeedTree) -> Vec<ClubId>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core continental` -- expected: geração e sorteio estrangeiro passam sem avisos
- `cargo test --test determinism` -- expected: hash idêntico em 1 e N threads para `new_game` e virada
- `cargo run -p uaifoot-cli -- validate data/sample` -- expected: pack `sample` validado com código de saída 0

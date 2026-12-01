---
title: "Story 10.1: Evolução por idade e potencial"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-10-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem progressão e declínio por idade, elencos permanecem estáticos ao longo das temporadas e escalar jovens não gera retorno esportivo nem diferencia clubes com boa formação.

**Approach:** Implementar o módulo `progression.rs` no estágio `Club` usando tabela inteira de curva etária em `player_rules.rs` e pontos-base determinísticos rumo ao potencial oculto, ponderados por minutos, liga, estrutura de treino, média recente e Desenvolvimento do técnico.

## Boundaries & Constraints

**Always:** Aritmética 100% inteira em pontos-base (`0..10_000`) sem floats; atributos limitados a `1..=99`; stream dedicado `SeedTree::stream` por jogador com `SystemTag::Progression`; escrita exclusiva via `Command` ordenada por `order_key`; paridade entre atletas de clubes reais e estrangeiros gerados; `BTreeMap`/`IndexMap` ordenados e compatibilidade com `par_map_sorted`.

**Never:** Introduzir `f32`/`f64`, `HashMap`/`HashSet` ou I/O no `crates/core`; expor o potencial numérico oculto diretamente nas views públicas de elenco (reservado ao formato qualitativo); alterar aposentadoria, lesões ou finanças fora do escopo desta story.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Jovem titular em forma | Idade ≤ 23, `nota_media >= 70` (7,0), minutos altos, técnico com Desenvolvimento alto | Bônus combinado em pontos-base aproxima atributos do potencial sem ultrapassar `99` | N/A |
| Jovem com título `Craque` | Atleta com `craque == true` (nascido na base ou conquistado) em evolução/jogos decisivos | Recebe bônus inteiro adicional de evolução jovem (`craque_youth_bonus_bps`), valorização de mercado/salário e leve bônus inteiro em jogos decisivos definidos no `RuleSet` | N/A |
| Platô e declínio | Idade entre `28..=30` vs idade `>= 31` | Curva inteira mantém platô em `28..=30` e aplica declínio físico gradual após `30`, preservando piso `1` | N/A |
| Estrangeiro gerado | Jogador em clube continental gerado, fora das ligas jogáveis | Evolui pela mesma curva etária e minutos simulados com variação própria por `PlayerId` | N/A |
| Potencial já atingido ou inválido | Atributo igual ao potencial ou `potencial` fora de `1..=99` | Delta positivo bloqueado acima do potencial; valores saturam em `1..=99` sem overflow | Saturação determinística em `apply.rs` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/player_rules.rs` -- curva inteira de evolução/declínio por faixa etária e pesos em pontos-base (`AgeCurveEntry`, `ProgressionRules`)
- `crates/core/src/entities/player.rs` -- acumulador inteiro de progresso por atributo e histórico de minutos/média na temporada
- `crates/core/src/living_world/progression.rs` -- cálculo puro paralelo em `Club` gerando deltas de atributos
- `crates/core/src/rng.rs` -- `SystemTag::Progression` para variação individual determinística por `PlayerId`
- `crates/core/src/apply.rs` -- aplicação única de `Command::ApplyAttributeProgress` respeitando `1..=99`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/player_rules.rs` -- definir `ProgressionRules` com curva inteira até ~27, platô ~28–30, declínio >30 e pesos para minutos, liga, CT, média ≥ 7,0 (≤23) e Desenvolvimento -- parametrizar evolução sem floats
- [ ] `crates/core/src/entities/player.rs` e `crates/core/src/rng.rs` -- adicionar campos de progresso fracionário em pontos-base e `SystemTag::Progression` -- acumular evolução gradual determinística
- [ ] `crates/core/src/living_world/progression.rs` e `crates/core/src/apply.rs` -- implementar passo periódico em `Club` (incluindo estrangeiros gerados) e comando único de escrita -- garantir `par_map_sorted` e `1..=99`
- [ ] `crates/core/tests/progression_tests.rs` -- testar curva etária, bônus de jovem com média ≥ 7,0, efeito do técnico, estrangeiros gerados e determinismo 1×N threads -- validar todos os critérios de aceite

**Acceptance Criteria:**
- Given a curva de idade do `RuleSet` em tabela inteira (sobe até ~27, estável até ~30, cai depois) e o potencial oculto, when o processamento periódico de evolução roda no estágio `Club`, then os atributos progridem ou declinam em pontos-base dentro de `1..=99` rumo ao potencial.
- Given minutos jogados, nível da liga, estrutura de treino e média ≥ 7,0 em jogadores ≤ 23, when a evolução é calculada, then cada fator acelera proporcionalmente o ganho com variação aleatória determinística via stream próprio do jogador.
- Given jogadores de clubes estrangeiros gerados e clubes com técnicos de diferentes valores em Desenvolvimento, when o passo roda, then estrangeiros evoluem pela mesma regra e técnicos com maior Desenvolvimento aceleram jovens (≤ 23) do próprio clube.

## Implementation Notes

## Spec Change Log

- **2026-12-01 (renegociação aprovada pelo usuário):** Incluído o suporte ao título permanente de **Craque** (`craque: bool`, `craque_desde_ano: Option<i32>` em `Player` e parâmetros inteiros em `player_rules.rs`) com bônus de evolução para jovens craques, valorização de mercado/salário e leve bônus inteiro em jogos decisivos via `RuleSet`.

## Review Triage Log

## Design Notes

O acúmulo em pontos-base (`0..10_000`) permite passos diários ou semanais sem perda de precisão nem ponto flutuante: quando o saldo acumulado cruza `10_000` (ou `-10_000`), emite-se `+1` (ou `-1`) no atributo alvo respeitando o teto do potencial oculto e o intervalo `1..=99`.

```rust
pub struct ProgressionRules {
    pub age_curve_bps: Vec<(u8, i32)>, // (idade_max, delta_base_bps)
    pub youth_high_rating_bonus_bps: i32, // media >= 70 e idade <= 23
    pub coach_dev_weight_bps: i32,
}
pub fn step_player_progression(
    world: &World,
    player_id: PlayerId,
    rng: &mut ChaCha8Rng,
) -> Option<Command>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core progression` -- expected: testes de curva etária, bônus de jovens, estrangeiros e determinismo passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos ou violações de lints de float/`HashMap`

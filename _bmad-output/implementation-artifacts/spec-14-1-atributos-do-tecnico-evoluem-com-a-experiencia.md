---
title: "Story 14.1: Atributos do técnico evoluem com a experiência"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-14-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Técnicos humanos e da IA permanecem estáticos nos 6 atributos iniciais (escala `1–20`) ao longo da carreira, impedindo que experiência em partidas e conquista de títulos gerem evolução mensurável (FR-34).

**Approach:** Criar `crates/core/src/career/progression.rs` com curvas inteiras configuráveis em `crates/rules/src/career_rules.rs`, acumulando pontos-base por jogos e títulos para técnico humano e da IA na `Virada` e `PostMatch`, com teto estrito `20`.

## Boundaries & Constraints

**Always:** Manter determinismo bit a bit sem floats, `HashMap`/`HashSet`, I/O ou `unsafe`; usar `u8` saturado em `20` e inteiros base; aplicar mutações via `Vec<Command>` em `crates/core/src/apply.rs` com `Career` dona dos campos do técnico; validar regra igualmente para humano, IA e ex-jogadores aposentados; expor evolução na UI `app/ui/src/screens/carreira/` via `GameClient.view`.

**Never:** Permitir atributo abaixo de `1` ou acima de `20`; aplicar evolução fora do ciclo (`PostMatch`/`Virada`); usar floats para médias ou taxas de ganho; duplicar código de progressão entre usuário e IA; implementar cursos de licença (`14.2`) ou histórico por décadas (`14.4`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Acúmulo por jogos | Técnico com atributo `12` atinge limiar de jogos no `RuleSet` | Sobe `+1` no atributo correspondente e registra delta | N/A |
| Bônus por título | Técnico vence competição oficial na `Virada` | Concede pontos-base conforme peso do torneio e eleva atributos elegíveis | N/A |
| Teto máximo 20 | Técnico com atributo `20` recebe novo ganho de experiência | Valor permanece saturado em `20` sem overflow nem erro | N/A |
| Técnico IA aposentado | Ex-atleta convertido em técnico acumula partidas e títulos | Evolui exatamente pela mesma curva determinística do usuário | N/A |
| `RuleSet` inválido | Curva com limiar zero ou peso negativo no pack | Rejeitado na validação de `uaifoot-pack` antes da simulação | `PackError::InvalidRules` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- adiciona `ExperienceCurveRule` com pontos por jogo, título e limiares por atributo
- `data/sample/regras/carreira.ron` -- define parâmetros padrão da curva de evolução `1–20`
- `crates/core/src/career/progression.rs` -- implementa `evaluate_experience_progression` pura sobre `&World`
- `crates/core/src/career/ai_coaches.rs` -- garante chamada unificada para técnicos da IA e ex-atletas
- `crates/core/src/apply.rs` -- aplica `Command::UpdateCoachAttributes` com saturação em `20`
- `crates/engine/src/views/career.rs` -- expõe histórico de ganhos recentes nos atributos para a UI
- `app/ui/src/screens/carreira/` -- exibe barras `MeterBar.tsx` `1–20` com delta recente e `AttributeTooltip.tsx`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- adicionar regras serde de experiência por jogos e títulos -- manter parametrização no `RuleSet`
- [ ] `crates/core/src/career/progression.rs` -- implementar sistema de progressão inteira para humano e IA -- garantir determinismo e teto `20`
- [ ] `crates/core//src/cycle.rs` -- integrar emissão ordenada em `PostMatch` e `Virada` -- respeitar escrita única via `apply.rs`
- [ ] `crates/engine/src/views/career.rs` -- atualizar DTO da tela Carreira e regenerar `bindings.ts` -- manter contrato `specta`
- [ ] `app/ui/src/screens/carreira/` -- renderizar os 6 atributos com delta de evolução e tooltip -- seguir tokens AA e pt-BR
- [ ] `tests/uj_core.rs` -- testar evolução por jogos/títulos para usuário e IA, saturação em `20` e replay determinístico -- cobrir matriz I/O

**Acceptance Criteria:**
- Given os 6 atributos do técnico na escala `1–20`, when acumula partidas oficiais e conquista títulos conforme o `RuleSet`, then os atributos elegíveis sobem com teto estrito `20`.
- Given um técnico da IA (inclusive ex-jogador aposentado) sob as mesmas condições, when cumpre os mesmos marcos de jogos e títulos, then evolui pela mesma regra determinística do técnico humano.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Os pontos-base de experiência acumulam em `Coach` usando inteiros `u32` (jogos oficiais, vitórias e títulos por tier) e convertem para acréscimos nos 6 atributos via tabela de limiares no `RuleSet`, evitando aritmética de ponto flutuante e mantendo `u8` saturado em `20`.

```rust
pub struct ExperienceCurveRule {
    pub matches_per_point: u16,
    pub title_points_by_tier: [u16; 4],
    pub attribute_cap: u8, // sempre 20
}
pub fn evaluate_experience_progression(world: &World, rules: &CareerRules) -> Vec<Command>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-rules -- career::progression` -- expected: todos os testes unitários passam com teto `20` e determinismo
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos ou violações de lint
- `cargo run -p uaifoot-cli -- sim --seasons 5 --seed 42` -- expected: execução CLI limpa com evolução verificada para usuário e IA

---
title: "Story 10.10: Fechamento do marco 0.2"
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

**Problem:** Sem simulação multi-década automatizada medindo equilíbrio esportivo e econômico nos packs fictício e real, não há garantia de que evolução, aposentadoria, regens e finanças não colapsem o mundo após várias temporadas.

**Approach:** Implementar o comando CLI de 20 temporadas com relatório e o teste integrado `tests/twenty_seasons.rs` verificando estabilidade das ligas, teto de clubes IA em crise, determinismo 1×N threads, metas de desempenho e todas as suítes `0.1`, `UJ-3` e `UJ-5`.

## Boundaries & Constraints

**Always:** Determinismo bit a bit entre execução 1 thread e N threads, bem como entre Linux, Windows e WASM. Limite de dia cheio <= 100 ms em desktop 8 threads e temporada <= 30 s. Critérios do marco `0.1`, `UJ-3` e `UJ-5` (décadas) obrigatoriamente verdes. Nenhuma alteração ad-hoc de regras fora de `crates/rules` durante calibração.

**Never:** Aceitar colapso de força média das divisões, explosão inflacionária/deflacionária ou quebra de invariantes de conservação de dinheiro em 20 temporadas. Afrouxar limiares de teste para mascarar desequilíbrio da simulação.


**Decision (Estabilidade 0.2):** Exigir em 20 temporadas variação da força média por divisão `≤ ±4` pontos frente à temporada 1 e no máximo `10%` dos clubes da IA em crise financeira simultânea.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Simulação 20 temporadas | `uaifoot sim --seasons 20 --report` no pack fictício e no real | Conclui 20 temporadas exibindo força média por divisão e fração de clubes IA em crise dentro dos limites | N/A |
| Determinismo 1×N | Mesma seed executada com 1 thread e N threads | Hashes `blake3` de estado final idênticos bit a bit | Falha explícita em divergência de hash |
| Performance alvo | Temporada típica e dia cheio no benchmark CLI | Dia cheio <= 100 ms (8 threads) e temporada <= 30 s | Falha de critério no `cmd_bench` |
| Suítes e UJ-5 | Execução de `0.1`, `UJ-3`, `UJ-5` e `twenty_seasons` | Todas as jornadas e regressões de save/arquitetura passam 100% | Falha bloqueia fechamento do marco 0.2 |

</frozen-after-approval>


## Code Map

- `crates/cli/src/cmd_sim.rs` -- subcomando `uaifoot sim --seasons 20 --report` imprimindo métricas anuais por divisão, regens e crises financeiras
- `crates/cli/src/cmd_bench.rs` -- validação automatizada de dia cheio <= 100 ms e temporada <= 30 s
- `tests/twenty_seasons.rs` -- teste integrado de 20 temporadas para pack fictício e real com asserções de estabilidade e `UJ-5`
- `tests/determinism.rs` -- verificação bit a bit 1×N threads e consistência após `living_world` completo
- `tests/uj_core.rs` -- cobertura completa de `UJ-5` (décadas) junto a `UJ-1..UJ-4` e critérios `0.1`
- `crates/rules/src/{player_rules.rs, club_rules.rs, career_rules.rs}` -- ajustes finais de calibração caso o relatório de 20 temporadas aponte deriva

## Tasks & Acceptance

**Execution:**
- [ ] `crates/cli/src/cmd_sim.rs` -- implementar `uaifoot sim --seasons 20 --report` com métricas por divisão, aposentadorias, regens e taxa de crise -- viabilizar inspeção objetiva do mundo
- [ ] `tests/twenty_seasons.rs` -- criar suíte de 20 temporadas para packs fictício e real verificando faixa de estabilidade da força média e teto de IA em crise -- automatizar gate do marco 0.2
- [ ] `tests/uj_core.rs` -- implementar/validar jornada `UJ-5` (décadas) e revalidar suítes do `0.1` e `UJ-3` -- garantir continuidade entre marcos
- [ ] `crates/rules/src/` -- calibrar parâmetros de evolução, regens e finanças até o relatório de 20 temporadas estabilizar em ambos os packs -- equilibrar economia e nível técnico
- [ ] `tests/determinism.rs` e `crates/cli/src/cmd_bench.rs` -- verificar determinismo 1×N threads e tempos <= 100 ms/dia e <= 30 s/temporada -- assegurar NFRs do marco 0.2

**Acceptance Criteria:**
- Given o comando `uaifoot sim --seasons 20 --report`, when executado sobre o pack fictício e sobre o pack real, then o relatório gerado comprova o nível médio de cada liga por temporada dentro da faixa de estabilidade documentada e a fração de clubes da IA em crise financeira abaixo do limite definido.
- Given a suíte completa de testes e benchmarks do workspace, when executada no fechamento do 0.2, then todos os critérios do marco `0.1`, `UJ-3`, determinismo 1×N threads, limites de latência e a jornada `UJ-5` (décadas) rodam completos e passam sem falhas.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O relatório de 20 temporadas agrega métricas exclusivamente no `Virada` de cada ano sem alocar estruturas não determinísticas, comparando o nível médio de cada divisão contra a linha de base da temporada 1 e contabilizando clubes em estágio de crise financeira.

```rust
pub struct SeasonHealthSnapshot {
    pub season_year: i32,
    pub division_avg_ovr: BTreeMap<DivisionId, u16>,
    pub retirements: u32,
    pub regens_created: u32,
    pub ai_clubs_in_crisis_bps: u16,
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- sim --seasons 20 --report --pack data/sample` -- expected: 20 temporadas estáveis no pack fictício dentro dos limiares
- `cargo test --test twenty_seasons --test determinism --test uj_core` -- expected: estabilidade de 20 temporadas, determinismo 1×N e jornadas `0.1`/`UJ-3`/`UJ-5` verdes
- `cargo run -p uaifoot-cli -- bench` -- expected: dia cheio <= 100 ms (8 threads) e temporada <= 30 s

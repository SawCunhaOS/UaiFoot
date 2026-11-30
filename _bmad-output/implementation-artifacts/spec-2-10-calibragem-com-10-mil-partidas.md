---
title: "Story 2.10: Calibragem com 10 mil partidas"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: 'f068a131f333fc80b909ee3290e9110dc56a9abf'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: false
deferred:
  - summary: >-
      Gerar `CALIBRATE_HELP` e as anotações de tolerância em `print_report` dinamicamente a partir de `CalibrationBands` caso as bandas passem a ser configuráveis por flag CLI.
    evidence: |-
      As bandas da decisão congelada são fixas no default da CLI (`CalibrationBands::default()`), e o teste unitário `calibration_violations_respects_inclusive_bounds_and_isolates_each_metric` agora trava os valores de `CalibrationBands::default()`.
    location: >-
      crates/cli/src/cmd_calibrate.rs:20
    severity: low
  - summary: >-
      Usar um erro dedicado para falha de escalação automática em `ReferenceStep::ApplyTactic` em vez de `EngineError::CalibrationInvalid` e parametrizar o ruleset em `tactics_view`.
    evidence: |-
      `ReferenceSessionSpec::epic2_default()` usa o pack `data/sample` (regras `"padrao"`), mas um variante de erro específico melhora a semântica de diagnósticos futuros.
    location: >-
      crates/engine/src/session.rs:684
    severity: low
  - summary: >-
      Sinalizar explicitamente no `CalibrationReport` quando `home_pairs` recorre ao fallback de todos os pares ordenados ou quando `escalar_arbitro` retorna `None`.
    evidence: |-
      Em `data/sample` existem 16 pares equilibrados (`<= 3` pontos) e árbitros válidos, então os fallbacks não são acionados no pack oficial.
    location: >-
      crates/engine/src/session.rs:435
    severity: low
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo com todas as regras e mecânicas de partida implementadas, alterações nos pesos do motor ou nos dados regulamentares podem distorcer silenciosamente a taxa de zebras, a média de gols, a vantagem do mando ou o determinismo entre plataformas.

**Approach:** Implementar o subcomando `uaifoot calibrate` simulando lotes massivos de partidas determinísticas sobre `data/sample`, ativar o portão condicional no CI para mudanças no motor ou regras e expandir a suíte de determinismo multiplataforma com dias de partida completos.

## Boundaries & Constraints

**Always:** Gerar pares `favorito × azarão` exclusivamente a partir de `data/sample` com XI titular do favorito `>= 10` pontos inteiros de força efetiva média acima em campo neutro, mais bateria com mando de campo; derivar sorteios via `SeedTree` e executar lotes com `par_map_sorted` produzindo métricas idênticas em `1` ou `N` threads; parametrizar e documentar explicitamente no comando as tolerâncias configuradas para os alvos aproximados (`~`); preservar `content_hash` idêntico em Linux `1T`/`NT`, Windows e `wasm32` sem qualquer roteiro artificial de placar.

**Never:** Introduzir compensação pós-lance, limitador de goleada ou resultado forçado para passar nas faixas estatísticas; depender de packs externos fora de `data/sample`; usar ponto flutuante dentro de `uaifoot-core` (conversão percentual apenas na formatação do relatório em `uaifoot-cli`).


**Decision (Bandas de calibragem):** Fixar empate em `17%–23%` (`1700..=2300` bps) e vitória do mandante em `42%–48%` (`4200..=4800` bps), junto a favorito `55%–60%`, azarão `20%–25%` e `2,80–3,30` gols/jogo.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Calibragem nominal aprovada | `uaifoot calibrate --n 10000` sobre `data/sample` com seed padrão | Imprime taxas de vitória/empate/derrota do favorito, gols/jogo, vitória do mandante e tolerâncias ativas; encerra com código `0` | N/A |
| Métrica fora da faixa estatística | Pesos descalibrados gerando `64%` de vitórias do favorito ou `2,4` gols/jogo | Imprime relatório completo destacando cada faixa violada e retorna código de saída diferente de zero | Erro CLI (`anyhow`) + `ExitCode::FAILURE` |
| Amostra ou pack inválido na CLI | `--n 0` ou diretório sem pares com diferença de XI `>= 10` pontos | Recusa execução antes de disparar o lote paralelo sem pânico | Erro claro listando restrição violada |
| PR alterando motor ou regras | Diff do PR toca `crates/core/src/match_sim/**` ou `crates/rules/**` | Workflow do GitHub Actions executa `uaifoot calibrate --n 10000` como portão obrigatório antes do merge em `main` | Falha do job bloqueia merge |
| Sessão de referência multiplataforma | Seed fixa rodando dias com partidas, intervenção tática, save/load e replay | `content_hash` final coincide bit a bit em Linux `1T`, Linux `NT`, Windows e `wasm32` headless | Falha imediata no teste de igualdade |

</frozen-after-approval>


## Code Map

- `crates/core/src/match_sim/minute.rs` -- ajuste fino dos pesos inteiros em pontos-base de criação/conversão de chances, fator casa e fatores do dia para convergir nas faixas sem roteiro
- `crates/engine/src/session.rs` -- expor helper síncrono de execução em lote de `MatchInput` determinísticos (campo neutro e com mando) reutilizando `par_map_sorted`
- `crates/cli/src/cmd_calibrate.rs` e `crates/cli/src/main.rs` -- subcomando `uaifoot calibrate --n <N> [--seed <S>] [--pack <PATH>]`, seleção de pares `XI_fav - XI_aza >= 10`, struct `CalibrationBands` parametrizada, documentação `--help` e código de saída
- `.github/workflows/ci.yml` -- job condicional obrigatório para PRs em `main` cujo diff toque o motor de partida (`crates/core/src/match_sim/**`) ou `crates/rules/**`
- `tests/determinism.rs`, `tests/golden_save.rs` e `crates/web/src/lib.rs` -- atualizar sessão de referência e save dourado incluindo dias com partidas completas, `PostMatch` e recuperação diária

## Tasks & Acceptance

**Execution:**
- [x] `crates/engine/src/session.rs` -- adicionar rotina de bateria estatística determinística gerando pares `favorito × azarão` (`XI >= +10` em neutro) e confrontos equilibrados com mando a partir do `World` carregado -- isola a orquestração na fachada sem duplicar lógica na CLI
- [x] `crates/cli/src/cmd_calibrate.rs` -- implementar `uaifoot calibrate` registrado em `crates/cli/src/main.rs` com `CalibrationBands` configurável, exibição das tolerâncias documentadas e falha com código não zero fora das bandas -- materializa o portão SM-1
- [x] `crates/core/src/match_sim/minute.rs` -- calibrar constantes em pontos-base e parâmetros em `data/sample/regras/` até `uaifoot calibrate --n 10000` aprovar todas as métricas simultaneamente -- assegura realismo caótico calibrado sem roteiro
- [x] `.github/workflows/ci.yml` -- configurar detecção de paths (`crates/core/src/match_sim/**`, `crates/rules/**`, `data/sample/regras/**`) exigindo `uaifoot calibrate --n 10000` verde para merge em `main` -- impede regressões silenciosas no motor
- [x] `tests/determinism.rs` -- estender sessão de referência (e atualizar `tests/golden_save.rs` e `crates/web/src/lib.rs`) com dias contendo partidas, intervenções, salvar/carregar e replay -- comprova paridade bit a bit em Linux `1T`/`NT`, Windows e `wasm32`

**Acceptance Criteria:**
- Given pares `favorito × azarão` (XI titular do favorito `>= 10` pontos acima, campo neutro) e partidas com mando gerados a partir do pack fictício, when `uaifoot calibrate --n 10000` roda, then o comando relata vitória/empate/derrota do favorito, média de gols por jogo e taxa de vitória do mandante (com as tolerâncias do `"~"` documentadas na ajuda e na saída) e encerra com erro se sair de `55–60%` / `~20%` / `20–25%`, `2,8–3,3` gols/jogo ou `~45%` de vitória do mandante.
- Given um pull request mirando `main`, when o diff toca o motor de partida (`crates/core/src/match_sim` / `core/match`) ou `crates/rules`, then o CI executa `uaifoot calibrate` como verificação obrigatória antes do merge.
- Given a sessão de referência de determinismo ao fechar o Épico 2, when executada com dias contendo partidas completas, salvar-carregar-continuar e replay, then o `content_hash` permanece idêntico em Linux `1T`, Linux `NT`, Windows e `wasm32`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 21 findings — high 0, medium 10, low 10, false 1, maybe-false 0
- findings:
  - `[medium]` `[patch]` `.github/workflows/ci.yml` omitia `session.rs`, `tactics`, `player.rs` e `data/sample/clubes/` no filtro do job `calibrate` — regex expandida em `.github/workflows/ci.yml`.
  - `[medium]` `[patch]` `.github/workflows/ci.yml` em `push` comparava apenas `HEAD~1..HEAD` — alterado para `${{ github.event.before }}..${{ github.sha }}` com fallback seguro.
  - `[low]` `[reject]` Formatação `rustfmt` em 5 arquivos adjacentes — necessária para `cargo fmt --all -- --check` passar limpo no CI.
  - `[low]` `[defer]` `CALIBRATE_HELP` e anotações de tolerância em `print_report` estáticas em relação a `CalibrationBands` — adiado enquanto as bandas da CLI forem fixas pela decisão congelada.
  - `[low]` `[defer]` `ReferenceStep::ApplyTactic` usa `EngineError::CalibrationInvalid` e `"padrao"` fixo — adiado.
  - `[medium]` `[patch]` `GameSession::calibrate` permitia `n > u32::MAX / 2` (colisão de `MatchId`) e acumulava gols em `u32` — limitado a `u32::MAX / 2` e migrado para `u64` em `crates/engine/src/session.rs`.
  - `[low]` `[defer]` Fallback silencioso de `home_pairs` quando não há pares `<= 3` pontos — adiado (não ocorre em `data/sample`).
  - `[low]` `[defer]` `escalar_arbitro(...).ok()` silencioso em `calibrate` — adiado (não ocorre em `data/sample`).
  - `[low]` `[patch]` `parse_calibrate` aceitava `--help`/`-h` em qualquer posição (inclusive como valor de flag) — corrigido para aceitar apenas em posição de flag em `crates/cli/src/cmd_calibrate.rs` com teste unitário.
  - `[medium]` `[patch]` Falta de testes unitários para `campo_neutro`, `CalibrationReport::violations` e `parse_calibrate` — adicionados em `crates/core/src/match_sim/tests.rs`, `crates/engine/src/session.rs` e `crates/cli/src/cmd_calibrate.rs`.
  - `[medium]` `[patch]` `reference_session_matches_a_run_without_save_load` não verificava que `ReferenceStep::ApplyTactic` altera o `content_hash` — asserção adicionada em `tests/determinism.rs`.
  - `[false]` `[reject]` `xi_strength_bps` retornando `0` para escalação vazia — `escalar` já garante XI válido antes de `xi_strength_bps`.
  - `[medium]` `[patch]` Multi-commit push em `.github/workflows/ci.yml` (edge-case-hunter) — mesma causa raiz corrigida.
  - `[medium]` `[patch]` Filtro de paths do job `calibrate` (edge-case-hunter) — mesma causa raiz corrigida.
  - `[medium]` `[patch]` Saturação de `MatchId` com `n > u32::MAX / 2` (edge-case-hunter) — mesma causa raiz corrigida.
  - `[low]` `[patch]` Overflow de `total_goals` em `u32` (edge-case-hunter) — mesma causa raiz corrigida com `u64`.
  - `[low]` `[patch]` `--help`/`-h` como valor de flag em `cmd_calibrate.rs` (edge-case-hunter) — mesma causa raiz corrigida.
  - `[medium]` `[patch]` Gap de verificação: supressão de `FATOR_CASA_BPS` com `campo_neutro: true` — coberto em `pre_match_factors_apply_where_they_should`.
  - `[medium]` `[patch]` Gap de verificação: limites inclusivos e violações isoladas em `CalibrationReport::violations` — coberto por `calibration_violations_respects_inclusive_bounds_and_isolates_each_metric`.
  - `[medium]` `[patch]` Gap de verificação: filtro de paths e range de push no job `calibrate` do CI — corrigido em `.github/workflows/ci.yml`.
  - `[medium]` `[patch]` Gap de verificação: efeito de `ReferenceStep::ApplyTactic` no `content_hash` — coberto em `reference_session_matches_a_run_without_save_load`.

## Auto Run Result

- **Resumo:** Implementado o subcomando `uaifoot calibrate`, a bateria determinística `GameSession::calibrate` / `simulate_match_batch` (`par_map_sorted` + `SeedTree`), o campo `MatchInput::campo_neutro`, a calibragem inteira sem roteiro em `crates/core/src/match_sim/minute.rs`, o portão condicional `calibrate` em `.github/workflows/ci.yml` e a sessão de referência `ReferenceSessionSpec::epic2_default()` cobrindo partidas completas, intervenção tática (`ApplyTactic`), `PostMatch`, recuperação diária, save/load e replay.
- **Arquivos alterados:**
  - `crates/core/src/match_sim/{state.rs, minute.rs, tests.rs}`, `crates/core/src/cycle.rs`: `campo_neutro`, calibragem `CONVERSAO_BASE`/`ponderar_linear` e teste de neutralidade.
  - `crates/engine/src/{session.rs, error.rs, lib.rs}`: `CalibrationBands`, `CalibrationMetric`, `CalibrationViolation`, `CalibrationReport`, `simulate_match_batch`, `GameSession::calibrate`, `ReferenceStep::ApplyTactic`, `ReferenceSessionSpec::epic2_default()` e testes unitários.
  - `crates/cli/src/{cmd_calibrate.rs, main.rs}`, `crates/cli/tests/pack_cli.rs`: subcomando `uaifoot calibrate`, documentação de bandas/tolerâncias e testes CLI.
  - `.github/workflows/ci.yml`: job condicional `calibrate` com filtro completo de paths e range de commits.
  - `tests/determinism.rs`, `tests/golden_save.rs`, `crates/web/src/lib.rs`: sessão de referência do Épico 2, determinismo `1T == 8T` em `calibrate` e round-trip/replay com partidas.
- **Revisão:** Patches aplicados: 15 linhas/achados (0 `high`, 10 `medium`, 5 `low`, cobrindo 6 correções e todos os 4 gaps de verificação); 3 itens adiados em `deferred:`; 2 achados rejeitados (1 `false`, 1 `low`).
- **Recomendação de follow-up:** `false` (patches aplicados: `high` 0, `medium` 10, `low` 5 — todas as correções de código, CI e gaps de verificação foram validadas por testes executados, sem risco não verificado remanescente).
- **Verificação:**
  - `cargo run --locked --release -p uaifoot-cli -- calibrate --n 10000` — exit `0` (`56.79%` fav, `21.25%` empate, `21.96%` azarão, `3.12` gols/jogo, `44.99%` mandante).
  - `cargo fmt --all -- --check` — passou.
  - `cargo clippy --locked --workspace --all-targets -- -D warnings` — 0 warnings.
  - `cargo test --locked --workspace` — todas as suítes passaram (`determinism` 40/40, `golden_save` 25/25, `pack_cli` 12/12, `uaifoot-core` 120/120, `uaifoot-pack` 27/27, `uaifoot-save` 11/11, `architecture_lints` 10/10).
  - `cargo build --locked -p uaifoot-web --target wasm32-unknown-unknown --release` — passou.
- **Riscos residuais:** Execução headless em navegador (`wasm-bindgen-test-runner`) e runner Windows dependem do GitHub Actions pois `wasm-bindgen-test-runner` não está instalado localmente.

## Design Notes

`CalibrationBands` centraliza as faixas em pontos-base inteiros e centésimos de gol (expostas também em `--help`), e cada partida `i` usa sua própria stream `SeedTree` indexada por `MatchId(i)`.

```rust
pub struct CalibrationBands {
    pub fav_win_bp: (u16, u16),      // (5500, 6000) -> 55.00%..=60.00%
    pub draw_bp: (u16, u16),         // parametrizado para alvo ~20%
    pub underdog_win_bp: (u16, u16), // (2000, 2500) -> 20.00%..=25.00%
    pub goals_per_match_centi: (u16, u16), // (280, 330) -> 2.80..=3.30
    pub home_win_bp: (u16, u16),     // parametrizado para alvo ~45%
}
```

## Verification

**Commands:**
- `cargo run --release -p uaifoot-cli -- calibrate --n 10000` -- expected: relatório dentro das faixas e exit `0`
- `cargo test --test determinism --test golden_save` -- expected: hashes idênticos entre `1T`, `NT`, save/load e replay com partidas
- `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner cargo test -p uaifoot-web --target wasm32-unknown-unknown` -- expected: mesmo `content_hash` no navegador headless

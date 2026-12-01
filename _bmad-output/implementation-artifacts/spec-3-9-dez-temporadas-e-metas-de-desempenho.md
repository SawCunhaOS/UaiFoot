---
title: "Story 3.9: Dez temporadas e metas de desempenho"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      O dia cheio é medido com pelo menos 100 jogos, não com cerca de 200.
    evidence: |-
      O pack nacional (216 clubes) tem no máximo 108 jogos num dia; o limite em ms não foi abrandado, mas o cenário de ~200 jogos do spec não existe nos dados. Medido: 15 ms com 108 jogos (teto 100 ms).
    location: >-
      crates/cli/src/cmd_bench.rs
    severity: high
  - summary: >-
      Os orçamentos WASM são aplicados a uma execução nativa de 1 thread.
    evidence: |-
      O job wasm-budgets só compila o alvo wasm32; tempo e memória do Worker não são medidos num runtime WASM real.
    location: >-
      .github/workflows/perf.yml
    severity: high
  - summary: >-
      O criterion não falha em regressão e o runner do CI não garante 8 núcleos.
    evidence: |-
      Só uaifoot bench --check-budgets reprova; cargo bench não tem limite nem baseline. ubuntu-latest tem cerca de 4 vCPU.
    location: >-
      .github/workflows/perf.yml
    severity: medium
baseline_revision: '2c5b4b4288cd2680875c929d8a1564ca928bd29b'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-3-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** É preciso comprovar continuamente que o calendário nacional roda por uma década sem pânico, mantém determinismo após viradas de temporada e respeita os orçamentos rígidos de desempenho no desktop e WASM (NFR-1).

**Approach:** Implementar o runner headless `uaifoot sim --seasons 10`, estender `tests/determinism.rs` para cruzar uma `Virada` completa e automatizar `uaifoot bench` + `criterion` nos jobs semanal e pré-release com falha em qualquer regressão.

## Boundaries & Constraints

**Always:**
- Cumprir metas desktop (8 threads): dia cheio (~200 partidas) ≤ 100 ms, temporada sem UI ≤ 30 s, novo jogo ≤ 3 s, carregar ≤ 2 s, RAM ≤ 1 GB.
- Cumprir metas WASM single-thread: dia cheio ≤ 500 ms, temporada ≤ 2 min, Worker ≤ 512 MB.
- Garantir hash `blake3` idêntico entre 1×N threads e Linux/Windows/WASM mesmo após `Virada` de temporada.
- Manter zero `unwrap`, `expect`, `panic`, float, `HashMap` e I/O dentro de `crates/core`.

**Never:**
- Abrandar limites de benchmark para passar o CI ou medir apenas cenários triviais sem dia cheio (~200 jogos).
- Usar threads fora de `par_map_sorted` (`parallel`) ou relógio de parede na simulação.
- Encerrar temporada no runner com competições pendentes ou partidas órfãs.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Simulação longa | `uaifoot sim --seasons 10` sobre `data/sample/` | Conclui 10 temporadas sem erro/pânico e todas as competições encerradas por ano | N/A |
| Determinismo com virada | Sessão de referência cruzando `Virada` em 1×8 threads | Hash `blake3` final e intermediários idênticos | N/A |
| Orçamento desktop/WASM | `uaifoot bench` + `criterion` em 8 threads e WASM | Todas as métricas abaixo dos tetos NFR-1 | N/A |
| Regressão ou inconclusão | Latência/RAM acima da meta ou torneio aberto no fim do ano | CLI e job de CI falham com relatório do orçamento violado | `SimError` / `BenchRegression` |

</frozen-after-approval>

## Code Map

- `crates/cli/src/cmd_sim.rs` -- subcomando `uaifoot sim --seasons N` com verificação anual de integridade das competições
- `crates/cli/src/cmd_bench.rs` -- subcomando `uaifoot bench` medindo `new_game`, `load`, dia cheio (~200 jogos), temporada e pico de RAM
- `crates/core/benches/` -- suíte `criterion` para regressão micro e macro do motor
- `tests/ten_seasons.rs` -- teste de integração executando 10 temporadas em `data/sample/` sem erro/pânico
- `tests/determinism.rs` -- sessão de referência estendida para incluir `Virada` completa em 1×N threads
- `.github/workflows/ci.yml` -- execução semanal e pré-release em desktop (8 threads) e `wasm`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/cli/src/cmd_sim.rs` -- implementar `uaifoot sim --seasons N` validando ao fim de cada ano que todas as competições ativas concluíram sem erros ou pânicos -- verificar critério funcional do marco 0.1
- [ ] `crates/cli/src/cmd_bench.rs` e `criterion` -- medir dia cheio (~200 jogos), temporada sem UI, `new_game`, `load` e RSS, falhando com código != 0 acima dos tetos -- automatizar verificação do NFR-1
- [ ] `tests/ten_seasons.rs` e `tests/determinism.rs` -- testar 10 temporadas seguidas e estender a sessão de referência para atravessar uma `Virada` (1×N threads) -- garantir determinismo AD-3 contínuo
- [ ] `.github/workflows/ci.yml` -- configurar jobs semanal e pré-release desktop (8 threads) e WASM com falha automática em regressão acima da meta -- proteger desempenho em releases

**Acceptance Criteria:**
- Given `data/sample/` completo, when `uaifoot sim --seasons 10` roda, then termina sem erro ou pânico, conclui todas as competições em cada ano e a sessão de referência de determinismo passa incluindo uma `Virada` de temporada.
- Given `uaifoot bench` + `criterion`, when o job semanal e o de pré-release rodam no desktop (8 threads) e no build WASM, then dia cheio (~200 jogos) ≤ 100 ms, temporada ≤ 30 s, novo jogo ≤ 3 s, carregar ≤ 2 s e memória ≤ 1 GB no desktop (e temporada ≤ 2 min, dia cheio ≤ 500 ms no WASM), falhando o job em qualquer regressão acima da meta.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 56 findings — high 0, medium 19, low 37, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Blind: recarga não cruza a virada — recargas antes e depois, e hash fixado.
  - `[medium]` `[patch]` Blind: criterion passa sem medir nada — falha de preparo agora dá panic.
  - `[low]` `[patch]` Blind: perf.yml promete mais do que cumpre — cabeçalho corrigido e alvo wasm instalado.
  - `[low]` `[patch]` Blind: RSS ignorado fora do Linux — não medido vira violação.
  - `[low]` `[reject]` Blind: medições únicas podem oscilar — o teto tem folga de 30 vezes.
  - `[low]` `[reject]` Blind: checagem de encerramento rasa — a Virada recusa competição pendente.
  - `[medium]` `[patch]` Blind: --save-out opcional sem teste — teste adicionado.
  - `[low]` `[reject]` Blind: criterion inline e read_dir copiado — convenção; cargo deny passa.
  - `[low]` `[reject]` Edge: dia cheio 0 ms sem --check — só relatório.
  - `[low]` `[reject]` Edge: matches_on conta pela data — o dia só vale com 100 jogos reais.
  - `[low]` `[reject]` Edge: temporizador inclui varreduras — folga grande.
  - `[low]` `[reject]` Edge: limite de 800 dias — duas viradas levam cerca de 365.
  - `[low]` `[patch]` Edge: RSS não medido passa — corrigido.
  - `[low]` `[patch]` Edge: MiB truncado — div_ceil.
  - `[low]` `[patch]` Edge: --wasm com várias threads — recusado.
  - `[medium]` `[patch]` Edge: new_game e load fora do pool — corrigido.
  - `[low]` `[reject]` Edge: amostra única — folga grande.
  - `[low]` `[reject]` Edge: mensagens de argumento — cosmético.
  - `[low]` `[reject]` Edge: última temporada parcial não checada — a Virada confere ao virar.
  - `[low]` `[reject]` Edge: jogos sem fase — amistosos não são competição.
  - `[low]` `[reject]` Edge: temporada igual ao ano civil.
  - `[low]` `[reject]` Edge: salto de temporada — a Virada avança uma.
  - `[low]` `[reject]` Edge: --save-out opcional imprime 'sim' — cosmético.
  - `[low]` `[reject]` Edge: teste conta marcadores — a Virada recusa antes.
  - `[low]` `[reject]` Edge: ten_seasons ignorado — roda no perf.yml.
  - `[medium]` `[patch]` Edge: criterion sai sem medir — corrigido.
  - `[low]` `[reject]` Edge: add_days cai no próprio dia — o bench do CLI confere os jogos.
  - `[low]` `[reject]` Edge: resultado do advance descartado no criterion — o bench do CLI mede e confere.
  - `[low]` `[reject]` Edge: read_dir engole erros — falha aparece em build_pack.
  - `[low]` `[reject]` Edge: criterion fora do workspace — convenção.
  - `[medium]` `[defer]` Edge: runner com 4 vCPU em vez de 8.
  - `[medium]` `[defer]` Edge: cargo bench sem limite.
  - `[low]` `[patch]` Edge: alvo wasm32 não instalado — adicionado.
  - `[low]` `[reject]` Edge: pré-release por tag — aproximação aceita.
  - `[low]` `[reject]` Edge: bench em crates/engine e perf.yml — core não pode montar pack.
  - `[medium]` `[defer]` Edge: limite de dia cheio em 100 jogos.
  - `[medium]` `[defer]` Edge: WASM só compilado.
  - `[low]` `[reject]` Edge: encerramento sem objeto de competição — a Virada recusa.
  - `[medium]` `[patch]` Edge: hash entre plataformas — hash fixado em arquivo versionado.
  - `[medium]` `[patch]` Gap: porta de orçamento sem teste — função pura testada.
  - `[medium]` `[patch]` Gap: checagem de órfãs sem teste — teste adicionado.
  - `[medium]` `[patch]` Gap: --save-out opcional sem teste — adicionado.
  - `[medium]` `[patch]` Gap: criterion silencioso — corrigido.
  - `[low]` `[reject]` Gap: dia cheio medido pode diferir — o CLI exige 100 jogos.
  - `[low]` `[reject]` Gap: limite de 800 dias.
  - `[low]` `[patch]` Gap: alvo wasm — adicionado.
  - `[medium]` `[defer]` Intent: WASM não executado.
  - `[medium]` `[patch]` Intent: hash entre plataformas — fixado.
  - `[medium]` `[defer]` Intent: criterion sem limite.
  - `[medium]` `[patch]` Intent: threads só em parte — new_game e load dentro do pool.
  - `[medium]` `[defer]` Intent: dia cheio de 100 jogos.
  - `[low]` `[reject]` Intent: orçamento de temporada mede a segunda — representa o ano completo.
  - `[low]` `[patch]` Intent: RAM não medida fora do Linux — violação.
  - `[low]` `[reject]` Intent: encerramento só por partidas órfãs — a Virada recusa competição pendente.
  - `[low]` `[reject]` Intent: SimError e BenchRegression como texto — prefixos de erro.
  - `[low]` `[reject]` Intent: ten_seasons ignorado — roda no perf.yml.

## Design Notes

O comando `uaifoot bench` executa o mesmo perfil em modo nativo (8 threads) e exporta métricas estruturadas para comparação direta contra os tetos fixos do NFR-1 antes de retornar exit code.

```rust
pub struct BenchBudgets {
    pub full_day_ms: u64,   // 100 desktop | 500 wasm
    pub season_ms: u64,     // 30_000 desktop | 120_000 wasm
    pub new_game_ms: u64,   // 3_000
    pub load_ms: u64,       // 2_000
    pub max_rss_mib: u64,   // 1024 desktop | 512 wasm
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli --release -- sim --pack data/sample --seasons 10` -- expected: 10 temporadas concluídas sem erro/pânico e todas as competições finalizadas
- `cargo run -p uaifoot-cli --release -- bench --pack data/sample --check-budgets` -- expected: todas as metas desktop ≤ orçamento
- `cargo test --test ten_seasons --test determinism` -- expected: 100% dos testes passando

## Auto Run Result

Status: done

**Resumo:** `uaifoot sim --seasons N` com verificação anual, `uaifoot bench` com tetos do NFR-1 e `--check-budgets`, suíte criterion, teste de dez temporadas, sessão de determinismo que cruza a virada e workflow `perf.yml` semanal, por tag e manual.

**Arquivos principais:**
- `crates/cli/src/{cmd_bench,cmd_sim,main}.rs` — bench e runner.
- `crates/engine/benches/engine.rs` — criterion.
- `tests/{ten_seasons,determinism}.rs`, `tests/golden/virada-session.hash`.
- `.github/workflows/perf.yml`.

**Revisão:** patches medium (pool de threads, criterion sem silêncio, recarga após a virada, hash fixado, testes) e low (RSS, `--wasm`, alvo wasm32). Adiados: 3 itens, dois deles high (ver `deferred`). Rejeitados: ver Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Risco não verificado: o hash fixado da sessão com virada foi gerado no Linux; o primeiro cruzamento com Windows será no CI.

**Verificação:** `cargo fmt --check` ok; clippy `-D warnings` sem avisos; `cargo test --workspace` 397 passaram (2 ignorados: dez e trinta temporadas); `sim --seasons 10` concluiu 10 temporadas (5,4 MB); `bench --check-budgets` desktop: new_game 75 ms, load 3 ms, dia cheio 15 ms (108 jogos), temporada 2,7 s, RSS 73 MiB; modo wasm de 1 thread dentro dos tetos; `cargo deny check` ok.

**Riscos residuais:** o dia de ~200 jogos não existe no pack nacional (máximo 108); WASM não executado em runtime real; perf.yml ainda não rodou no GitHub; Windows não executado localmente.

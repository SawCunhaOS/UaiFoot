---
title: "Story 9.7: Fechamento do marco 0.1"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-9-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O marco `0.1` só pode ser encerrado após comprovar que o candidato gerado com o pack real funciona por várias temporadas, mantém calibração realista, produz o mesmo hash em todas as plataformas, cumpre o orçamento de desempenho e não carrega termos legados da marca.

**Approach:** Consolidar e executar a suíte de certificação final sobre `brasil-2027.uaipack` integrando `ten_seasons`, `calibrate`, paridade de sessão de referência (`1T`/`NT`/Windows/WASM), `bench`, testes e2e `UJ-1` a `UJ-5` e verificação lexical NFR-10.

## Boundaries & Constraints

**Always:** Executar toda a certificação sobre o candidato real `brasil-2027.uaipack` produzido pelo pipeline da Story 9.6 sob os limites estáticos do `0.1` (sem evolução, transferências ou finanças dinâmicas); exigir hash idêntico da sessão de referência em Linux `1T`/`NT`, Windows e navegador; respeitar `bench` NFR-1 (desktop 8T: dia ≤100ms, temporada ≤30s, novo jogo ≤3s, carregar ≤2s, RAM ≤1GB; web 1T: dia ≤500ms, temporada ≤2min, Worker ≤512MB); barrar `"Prancheta"`, `"Brasfoot"` e `"sucessor"` (case-insensitive) em código, UI e textos distribuídos.

**Never:** Ajustar ou relaxar faixas de `calibrate` (favorito 55–60%V / ~20%E / 20–25%D; 2,8–3,3 gols/jogo; mandante ~45%), pular qualquer plataforma da matriz ou aceitar exceções de lint lexical nos arquivos distribuídos.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Candidato `0.1` aprovado | `brasil-2027.uaipack` + builds Linux/Windows/WASM | 10 temporadas sem erro, `calibrate` nas faixas, hash igual nos 4 alvos, `bench` e UJ-1..5 verdes | N/A |
| Divergência entre plataformas | Hash WASM `1T` difere de Linux `NT` ou Windows | `replay` compara checksum por tick e aponta ponto exato da divergência | Falha em `golden_save` / gate de paridade |
| Termo proibido em UI ou código | Ocorrência de `"Prancheta"`, `"Brasfoot"` ou `"sucessor"` | Verificação NFR-10 lista arquivo e linha e reprova candidato | Falha em `architecture_lints.rs` / script de verificação |

</frozen-after-approval>

## Code Map

- `tests/ten_seasons.rs` -- simula 10 temporadas completas com `brasil-2027.uaipack` verificando zero erros e consistência de calendário/rankings
- `tests/golden_save.rs` -- valida paridade bit a bit da sessão de referência entre Linux `1T`/`NT`, Windows e navegador
- `tests/architecture_lints.rs` -- inclui checagem automatizada de ausência de `"Prancheta"`, `"Brasfoot"` e `"sucessor"` em código, UI e i18n
- `crates/cli/src/{cmd_calibrate.rs, cmd_bench.rs, cmd_replay.rs, cmd_sim.rs}` -- executa calibração (10 mil jogos), benchmark NFR-1 e comparação de replay
- `app/ui/e2e/` -- suítes Playwright (navegador) e `tauri-driver` (desktop) cobrindo `UJ-1` a `UJ-5`

## Tasks & Acceptance

**Execution:**
- [ ] `tests/ten_seasons.rs` e `tests/golden_save.rs` -- parametrizar execução sobre `brasil-2027.uaipack` verificando 10 temporadas sem erro e igualdade de hash entre Linux `1T`/`NT`, Windows e WASM -- certificar estabilidade e determinismo com dados reais
- [ ] `tests/architecture_lints.rs` -- adicionar varredura case-insensitive em `crates/`, `app/`, `data/` e textos distribuídos rejeitando `"Prancheta"`, `"Brasfoot"` e `"sucessor"` -- automatizar conformidade com NFR-10
- [ ] `crates/cli/src/cmd_calibrate.rs` e `crates/cli/src/cmd_bench.rs` -- rodar `calibrate` (10 mil partidas) e `bench` com pack real conferindo faixas estatísticas e limites NFR-1 desktop/web -- comprovar SM-1 e NFR-1
- [ ] `app/ui/e2e/` -- executar suítes `UJ-1` a `UJ-5` contra build Tauri e build web WASM com `brasil-2027.uaipack` -- validar jornadas fim a fim nas duas plataformas

**Acceptance Criteria:**
- Given o candidato a release com o pack real, when o checklist do `0.1` roda, then 10 temporadas rodam sem erro, `calibrate` fica nas faixas (favorito 55–60%V / ~20%E / 20–25%D; 2,8–3,3 gols/jogo; mandante ~45%), a sessão de referência dá o mesmo hash em Linux `1T`/`NT`, Windows e navegador, o `bench` cumpre o NFR-1 e as suítes e2e `UJ-1` a `UJ-5` passam nas duas plataformas.
- Given código, UI e textos distribuídos do candidato, when a verificação automática de marca executa, then confirma que `"Prancheta"`, `"Brasfoot"` e `"sucessor"` não aparecem em nenhum arquivo analisado.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O fechamento do `0.1` atua como portão de evidência sem alterar regras do motor: combina testes Rust de integração, medições CLI sobre o mesmo `brasil-2027.uaipack` e varredura lexical determinística para atestar conformidade antes de promover a tag.

```rust
const FORBIDDEN_TERMS: [&str; 3] = ["prancheta", "brasfoot", "sucessor"];
fn assert_clean_brand_text(path: &Path, content: &str) {
    let lower = content.to_lowercase();
    for term in FORBIDDEN_TERMS {
        assert!(!lower.contains(term), "termo proibido '{term}' em {}", path.display());
    }
}
```

## Verification

**Commands:**
- `cargo test --test ten_seasons --test golden_save --test architecture_lints` -- expected: 10 temporadas, paridade de hash e lint NFR-10 verdes
- `cargo run -p uaifoot-cli -- calibrate --pack data/generated/brasil-2027.uaipack --matches 10000` -- expected: métricas dentro das faixas e código de saída 0
- `cargo run -p uaifoot-cli -- bench --pack data/generated/brasil-2027.uaipack` -- expected: todos os tempos e memória dentro dos limites NFR-1
- `pnpm --dir app/ui test:e2e` -- expected: suítes `UJ-1` a `UJ-5` aprovadas em navegador e desktop

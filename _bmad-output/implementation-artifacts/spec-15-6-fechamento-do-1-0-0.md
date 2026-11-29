---
title: "Story 15.6: Fechamento do 1.0.0"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-15-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem um fechamento formal que congele os formatos binários e valide integralmente os portões acumulados de `0.1` a `0.5`, o lançamento `1.0.0` correria risco de regressão silenciosa de determinismo, quebra na cadeia de migração de saves ou inconsistência de metadados entre instaladores e versão web.

**Approach:** Congelar `CURRENT_FORMAT_VERSION` e o artefato de `tests/golden_save.rs` como âncora inicial da cadeia `vN -> vN+1`, verificar ponta a ponta que um pack editado gera save jogável por uma temporada, exibir versão e `pack_id` na tela Sobre e configurar `.github/workflows/release.yml` para publicar `v1.0.0` como release estável.

## Boundaries & Constraints

**Always:**
- Preservar `crates/core` puro sem I/O, floats, `HashMap`/`HashSet`, `unsafe`, `unwrap`, `expect` ou `panic` (`tests/architecture_lints.rs`).
- Validar todos os portões `0.1`–`0.5`: 10 e 20 temporadas sem quebradeira da IA, calibragem de 10 mil partidas, determinismo bit a bit (Linux 1/N threads, Windows e WASM), continentais sem conflito e save de 30 temporadas <= 50 MB.
- Manter paridade funcional offline entre desktop (`.msi`, `.AppImage`, `.deb`) e navegador estático (`/v1.0.0/`), exibindo versão `1.0.0` e `pack_id` via DTO em `app/ui/src/screens/sobre/` com textos em `app/ui/src/i18n/pt-BR/`.

**Never:**
- Alterar o layout binário de `SimState` em `postcard = "=1.2.0"` ou `lz4_flex = "=0.14.0"` após congelar `tests/golden_save.rs` sem incrementar `format_version`.
- Publicar tag `v1.0.0` marcada como pre-release ou com divergência entre commit, `Cargo.toml`, `tauri.conf.json` e `package.json`.
- Adicionar telemetria, chamadas de rede em runtime ou lógica de editor no `crates/core`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Checklist 1.0.0 completo | Tag candidata `v1.0.0` sem pre-release e suite completa | Todos os portões `0.1`–`0.5`, `golden_save` e pack editado passam; release publicado como estável | N/A |
| Tela Sobre com pack ativo | Sessão desktop ou Worker carregada com pack padrão ou editado | `screens/sobre/` exibe `app_version = "1.0.0"` e `pack_id` completo do `SaveHeader`/`World` | Fallback tipado `"-"` se nenhuma sessão aberta |
| Pack editado em 1 temporada | `.uaipack` exportado nas Stories `15.1`–`15.4` | Novo jogo inicia e simula 1 temporada inteira sem erros de calendário ou regras | Falha no teste de integração com diagnóstico estruturado |
| Regressão de formato dourado | `SimState` alterado sem atualização de `golden_save` ou migração | `tests/golden_save.rs` detecta mismatch de `content_hash` ou versão e bloqueia CI | Erro de asserção explícito sem pânico em runtime |

</frozen-after-approval>

## Code Map

- `Cargo.toml`, `app/src-tauri/tauri.conf.json`, `app/ui/package.json` -- alinhamento de versão estável para `1.0.0`.
- `crates/save/src/format.rs`, `crates/save/src/migration.rs` -- congelamento de `CURRENT_FORMAT_VERSION` `1.0.0` e ponto inicial da cadeia `vN -> vN+1`.
- `tests/golden_save.rs` -- fixture dourada `1.0.0` em `data/sample/` verificando `SaveHeader`, `content_hash` e migração.
- `tests/ten_seasons.rs`, `tests/twenty_seasons.rs`, `tests/determinism.rs`, `tests/uj_core.rs` -- portões de estabilidade, determinismo e temporada jogável de pack editado.
- `crates/engine/src/views/mod.rs`, `app/ui/src/screens/sobre/` -- exposição e renderização de versão e `pack_id`.
- `.github/workflows/ci.yml`, `.github/workflows/release.yml` -- validação multiplataforma e publicação não pre-release de `v1.0.0`.

## Tasks & Acceptance

**Execution:**
- [ ] `Cargo.toml`, `app/src-tauri/tauri.conf.json`, `app/ui/package.json` -- atualizar metadados de versão para `1.0.0` -- unificar identificador de release em crates, Tauri e frontend.
- [ ] `crates/save/src/{format.rs,migration.rs}`, `tests/golden_save.rs` -- congelar `CURRENT_FORMAT_VERSION` `1.0.0` e gerar/validar o save dourado -- ancorar a cadeia de migração sem regressão binária.
- [ ] `crates/engine/src/views/`, `app/ui/src/screens/sobre/` -- exibir `app_version` e `pack_id` ativo via DTO e `pt-BR` -- atender visibilidade de build e pack na UI.
- [ ] `tests/uj_core.rs` -- adicionar teste ponta a ponta que exporta pack editado, cria save e simula 1 temporada -- comprovar jogabilidade de conteúdo customizado no `1.0.0`.
- [ ] `.github/workflows/release.yml` -- garantir `prerelease: false` para tags sem sufixo e empacotamento `.msi`, `.AppImage`, `.deb` e `/v1.0.0/` -- publicar artefato estável do mesmo commit.

**Acceptance Criteria:**
- Given o candidato `1.0.0`, when o checklist automatizado roda em CI, then todos os critérios de `0.1` a `0.5` permanecem verdes, um pack editado cria save e simula 1 temporada sem erros e `tests/golden_save.rs` congela o formato `1.0.0` como origem da migração.
- Given o aplicativo desktop ou web `1.0.0` em execução, when o usuário abre a tela Sobre, then versão `1.0.0` e `pack_id` vigente aparecem corretamente, e o workflow publica `v1.0.0` como release estável.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O fechamento trata o formato `1.0.0` como contrato imutável identificado por `format_version` e `content_hash = blake3(postcard(SimState))`, evitando que evoluções futuras quebrem saves lançados. O workflow de release diferencia tags estáveis (`v1.0.0`) de tags `0.x` ou sufixadas para controlar o flag `prerelease` automaticamente.

```rust
pub const CURRENT_FORMAT_VERSION: u32 = 1;
pub const APP_VERSION_1_0_0: &str = "1.0.0";

pub struct AboutViewDto {
    pub app_version: String,
    pub format_version: u32,
    pub pack_id: Option<String>,
}
```

## Verification

**Commands:**
- `cargo test --workspace` -- expected: todos os testes unitários e de integração (`golden_save`, `determinism`, `ten_seasons`, `twenty_seasons`, `architecture_lints`, `uj_core`) aprovados.
- `cargo run -p uaifoot-cli -- validate data/sample && cargo run -p uaifoot-cli -- calibrate --matches 10000` -- expected: pack válido e métricas dentro dos intervalos de calibragem.
- `pnpm --dir app/ui test && pnpm --dir app/ui build` -- expected: testes da tela Sobre e build estático offline sem erros nem avisos de `bindings.ts`.

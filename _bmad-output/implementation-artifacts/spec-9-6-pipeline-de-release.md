---
title: "Story 9.6: Pipeline de release"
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

**Problem:** Releases manuais ou desacoplados entre desktop e navegador podem distribuir binários e web apps com packs divergentes, sem validação prévia ou com dados de terceiros vazando para o Git.

**Approach:** Automatizar a publicação por tag `vX.Y.Z` em `.github/workflows/release.yml`, construindo uma única vez `brasil-2027.uaipack` com `exclusoes.ron`, validando-o com `uaifoot pack validate` e empacotando o mesmo arquivo em `.msi`, `.AppImage`, `.deb` e GitHub Pages `/vX.Y.Z/` com licença explícita.

## Boundaries & Constraints

**Always:** Disparar somente por tag `vX.Y.Z`; gerar um único `brasil-2027.uaipack` do mesmo commit via `data-builder build` (com cache e `exclusoes.ron`) e bloquear publicação se `uaifoot pack validate` falhar; publicar versões `0.x` como GitHub *pre-release* sem assinatura nem migração de saves; servir Pages em `/vX.Y.Z/` com raiz redirecionando à última versão e `app/ui/public/sw.js` isolado por versão; exibir a licença em `LICENSE` e em `app/ui/src/screens/sobre/`.

**Never:** Commitar `.cache/`, `data/generated/` ou `brasil-2027.uaipack` no Git; compilar `crates/web` com `--workspace` ou threads; publicar instaladores ou site se validação ou arquivo `LICENSE` faltarem.


**Decision (Licença de release):** Incluir licenciamento `MIT OR Apache-2.0` (`LICENSE-MIT` e `LICENSE-APACHE` / `LICENSE`) na raiz do repositório e nos artefatos de release público.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Tag `v0.1.0` válida | Cache do job + `exclusoes.ron` + `LICENSE` | Gera um `brasil-2027.uaipack`, valida e publica pre-release (`.msi`, `.AppImage`, `.deb`) + Pages `/v0.1.0/` | N/A |
| Nova tag `v0.1.1` no Pages | `/v0.1.0/` já publicado no branch do Pages | Preserva `/v0.1.0/`, publica `/v0.1.1/` e atualiza redirect da raiz para `/v0.1.1/` | N/A |
| Pack inválido ou sem `LICENSE` | `uaifoot pack validate` falha ou `LICENSE` ausente | Job aborta antes de criar release GitHub ou publicar no Pages | Falha explícita no step de validação |

</frozen-after-approval>


## Code Map

- `.github/workflows/release.yml` -- workflow disparado por `vX.Y.Z`: job de pack único, matriz Tauri, build WASM e deploy Pages
- `LICENSE` -- licença escolhida na raiz do repositório e copiada nos pacotes distribuídos
- `app/ui/src/screens/sobre/` -- tela Sobre exibindo versão da tag, `pack_id` e licença do projeto
- `app/ui/public/sw.js` -- Service Worker com cache escopado ao prefixo `/vX.Y.Z/`
- `app/ui/vite.config.ts` -- mantém `base: './'` para funcionar sob `/vX.Y.Z/`
- `app/src-tauri/tauri.conf.json` -- bundle incluindo `brasil-2027.uaipack` e `LICENSE` em `.msi`, `.AppImage` e `.deb`

## Tasks & Acceptance

**Execution:**
- [ ] `.github/workflows/release.yml` -- criar job `pack` (`data-builder build` + `exclusoes.ron` + `uaifoot pack validate`), upload como artifact único e consumo nos jobs `desktop` (`.msi`, `.AppImage`, `.deb`) e `web` (`wasm-pack` / `uaifoot-web`) -- garantir pack idêntico no mesmo commit
- [ ] `.github/workflows/release.yml` -- publicar pre-release GitHub para `0.x` e deployar `/vX.Y.Z/` no GitHub Pages com `index.html` raiz redirecionando à última versão -- preservar releases anteriores na web
- [ ] `LICENSE` e `app/ui/src/screens/sobre/` -- adicionar arquivo de licença definido e exibir texto/resumo da licença na tela Sobre -- cumprir requisito legal antes da primeira release pública
- [ ] `app/ui/public/sw.js` e `app/src-tauri/tauri.conf.json` -- validar escopo de cache por versão e inclusão do `.uaipack` nos bundles sem alteração binária -- assegurar funcionamento offline e desktop/web alinhados

**Acceptance Criteria:**
- Given a tag `vX.Y.Z`, when o job de release roda no GitHub Actions, then executa `data-builder build` (cache do job), aplica `exclusoes.ron`, roda `uaifoot pack validate`, produz um único `brasil-2027.uaipack` e o empacota sem alteração no `.msi`, `.AppImage`, `.deb` e no site em `/vX.Y.Z/` do GitHub Pages, com a raiz redirecionando para a última versão.
- Given falha em `pack validate` ou tag `0.x`, when o workflow executa, then nada é publicado em caso de erro, `0.x` sai como GitHub *pre-release*, desktop e web saem do mesmo commit e o pack real nunca é commitado.
- Given a licença do código decidida, when entra no repositório, then `LICENSE` e a tela Sobre exibem a licença antes do primeiro release público.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O job inicial `pack` roda uma única vez no mesmo `GITHUB_SHA` da tag, grava `data/generated/brasil-2027.uaipack`, verifica integridade via `uaifoot pack validate` e compartilha o arquivo por artifact para os jobs consumidores sem reconstrução.

```yaml
on:
  push:
    tags: ['v[0-9]+.[0-9]+.[0-9]+']
jobs:
  pack:
    steps:
      - run: test -f LICENSE
      - run: cargo run -p data-builder -- build --exclusions crates/data-builder/exclusoes.ron
      - run: cargo run -p uaifoot-cli -- pack validate data/generated/brasil-2027.uaipack
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- pack validate data/generated/brasil-2027.uaipack` -- expected: saída zero e `pack_id` impresso antes de qualquer empacotamento
- `cargo build -p uaifoot-web --target wasm32-unknown-unknown --release && pnpm --dir app/ui build` -- expected: bundle web gerado sem `--workspace` com `brasil-2027.uaipack` copiado em `dist/`
- `cargo test -p uaifoot-pack` -- expected: todos os testes de manifesto, checksum e validação verdes

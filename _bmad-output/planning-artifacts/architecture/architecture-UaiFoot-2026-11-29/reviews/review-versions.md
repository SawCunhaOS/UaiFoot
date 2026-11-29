---
type: review
target: ARCHITECTURE-SPINE.md
lens: verificação de versões e encaixe tecnológico
date: '2026-11-29'
---

# Revisão de versões e encaixe — Architecture Spine UaiFoot

Checagem feita em 2026-11-29 nos registros oficiais (API do crates.io, registro npm, manifesto do canal estável do Rust, docs.rs, docs oficiais). O spine **não** foi alterado.

**Legenda:** ✅ confirmado · ✏️ corrigir (versão correta + fonte) · ❓ não verificável · ⚠️ problema de encaixe

**Totais:** 45 itens: 37 confirmados, 5 a corrigir, 3 não verificáveis. Além disso, o item 8 pede um ajuste de texto: "0.x atual" deve virar `0.12`. Há também 9 problemas de encaixe (seção 3).

## 1. Tabela Stack

| # | Item (spine) | Status | Achado (2026-11-29) | Fonte |
|---|---|---|---|---|
| 1 | Rust 1.100.0 | ✏️ | Canal estável atual: **1.100.1** (point release, 2026-11-25). Fixe `1.100.1` no `rust-toolchain.toml`. | https://static.rust-lang.org/dist/channel-rust-stable.toml |
| 2 | Edition 2024 | ✅ | Estável desde 1.85. | https://doc.rust-lang.org/edition-guide/rust-2024/ |
| 3 | Alvos linux-gnu / windows-msvc / wasm32-unknown-unknown | ✅ | Todos são tier 1 ou tier 2 com std no estável. | https://doc.rust-lang.org/rustc/platform-support.html |
| 4 | rand 0.10 | ✅ | 0.10.4 (2026-11-15). Ver ⚠️ E1. | https://crates.io/crates/rand |
| 5 | rand_chacha 0.10 | ✅ | 0.10.0 (2026-02-02), ainda publicado e não deprecado. Ver ⚠️ E1. | https://crates.io/crates/rand_chacha |
| 6 | rayon 1.x | ✅ | 1.12.0 (2026-04-13). | https://crates.io/crates/rayon |
| 7 | serde 1.x | ✅ | 1.0.229. | https://crates.io/crates/serde |
| 8 | ron "0.x atual" | ✅ | **0.12.3** (2026-10-28). Troque "0.x atual" por `0.12`. | https://crates.io/crates/ron |
| 9 | serde_json 1.x | ✅ | 1.0.154. | https://crates.io/crates/serde_json |
| 10 | postcard 1.1 | ✏️ | Atual: **1.2.0** (2026-11-21). Existe também 2.0.0-rc.1: não use, porque o formato de fio pode mudar. Fixe `1.2`. | https://crates.io/crates/postcard |
| 11 | lz4_flex 0.14 | ✅ | 0.14.2 (2026-11-15). Os padrões já incluem `safe-encode`, `safe-decode`, `frame`, `std` e `checked-decode`. | https://crates.io/crates/lz4_flex |
| 12 | wasm-bindgen 0.2.12x | ✏️ | Atual: **0.2.130** (2026-10-30). O `wasm-bindgen-cli` precisa ser **exatamente** a mesma versão (ver ⚠️ E6). | https://crates.io/crates/wasm-bindgen |
| 13 | specta 2.0.0-rc | ✅ | **2.0.0-rc.28** (2026-11-05). Fixe junto `specta-typescript 0.0.15` e `specta-serde 0.0.15`. Ver item 41 e ⚠️ E3. | https://crates.io/crates/specta, https://docs.rs/specta-typescript/latest/specta_typescript/ |
| 14 | thiserror 2.x | ✅ | 2.0.21. | https://crates.io/crates/thiserror |
| 15 | anyhow 1.x | ✅ | 1.0.105 (2026-11-23). | https://crates.io/crates/anyhow |
| 16 | tracing 0.1.x | ✅ | 0.1.44. | https://crates.io/crates/tracing |
| 17 | Tauri 2.12.x | ✏️ | **2.13.0** saiu em 2026-11-28 (crate `tauri` e `@tauri-apps/api` e `@tauri-apps/cli`). 2.12.6 continua utilizável; decida entre fixar 2.12.6 ou subir para 2.13.0. Há 3.0.0-alpha.6: ignorar. | https://crates.io/crates/tauri, https://www.npmjs.com/package/@tauri-apps/api |
| 18 | React 19.3 | ✅ | 19.3.1 (2026-10-14). | https://www.npmjs.com/package/react |
| 19 | TypeScript 7.0 | ✅ | 7.0.2 (7.0 saiu em 2026-07-08; 7.1 em beta). Ver ⚠️ E4. | https://www.npmjs.com/package/typescript, https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/ |
| 20 | Vite 8.x | ✅ | 8.4.0 (2026-11-26). | https://www.npmjs.com/package/vite |
| 21 | TanStack Router 1.x | ✅ | 1.170.46. | https://www.npmjs.com/package/@tanstack/react-router |
| 22 | TanStack Query 5.x | ✅ | 5.108.4. **A v6 não saiu** (nem em pré-release). | https://www.npmjs.com/package/@tanstack/react-query |
| 23 | TanStack Table 8.x | ✏️ | O `latest` é **9.3.1** (2026-10-12). A v8 é a linha anterior; projeto novo deve começar na **9.x**. | https://www.npmjs.com/package/@tanstack/react-table |
| 24 | TanStack Virtual 3.x | ✅ | 3.14.29. | https://www.npmjs.com/package/@tanstack/react-virtual |
| 25 | Zustand ("lockfile") | ✅ | 5.1.0 (2026-11-06). | https://www.npmjs.com/package/zustand |
| 26 | i18next ("lockfile") | ✅ | i18next 27.2.10 e react-i18next 18.0.3. | https://www.npmjs.com/package/i18next |
| 27 | proptest | ✅ | 1.12.0. | https://crates.io/crates/proptest |
| 28 | insta | ✅ | 1.49.0. | https://crates.io/crates/insta |
| 29 | criterion | ✅ | 0.8.2. | https://crates.io/crates/criterion |
| 30 | wasm-bindgen-test em navegador headless | ✅ | 0.3.80. Roda Chrome/Firefox headless (`wasm_bindgen_test_configure!(run_in_browser)` ou `run_in_dedicated_worker`, via `wasm-bindgen-test-runner` com chromedriver/geckodriver). Ver ⚠️ E6. | https://crates.io/crates/wasm-bindgen-test, https://github.com/wasm-bindgen/wasm-bindgen/blob/main/guide/src/wasm-bindgen-test/browsers.md |
| 31 | Vitest | ✅ | 5.1.2. | https://www.npmjs.com/package/vitest |
| 32 | Playwright | ✅ | 1.65.1. | https://www.npmjs.com/package/@playwright/test |
| 33 | tauri-driver (Linux/Windows) | ✅ | crate 2.2.0. Rodando direto, só funciona em Windows e Linux; macOS não tem driver, mas o PRD não pede macOS. Linux usa `WebKitWebDriver`; Windows usa Edge WebDriver, que precisa casar com a versão do WebView2. | https://v2.tauri.app/develop/tests/webdriver/, https://crates.io/crates/tauri-driver |
| 34 | GitHub Actions ubuntu/windows | ✅ | Sem ressalvas. | — |
| 35 | GitHub Pages (site estático) | ✅ | Serve `.wasm` como `application/wasm`: a tabela MIME do Pages vem do mime-db, que mapeia `wasm` → `application/wasm`. **Não permite headers customizados** (sem CSP por header, sem COOP/COEP). Limites: site ≤ 1 GB, banda soft de 100 GB/mês, deploy ≤ 10 min, proibido uso como hospedagem comercial. Ver ⚠️ E5. | https://github.com/jshttp/mime-db/blob/master/db.json, https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits |

## 2. Itens citados nos ADs e perguntas específicas

| # | Item | Status | Achado | Fonte |
|---|---|---|---|---|
| 36 | `directories` (AD-9) | ✅ | 6.0.0. | https://crates.io/crates/directories |
| 37 | `IndexMap` (AD-3) | ✅ | indexmap 2.14.2. | https://crates.io/crates/indexmap |
| 38 | `cargo deny` (AD-15) | ✅ | cargo-deny 0.22.2 (2026-11-27). | https://crates.io/crates/cargo-deny |
| 39 | getrandom / `wasm_js` | ✅ | `rand_chacha 0.10` usa getrandom **só como dev-dependency**. No `rand 0.10`, `getrandom ^0.4` é opcional e entra pelas features default (`sys_rng`/`thread_rng`). Com `default-features = false` (e semeando só por u64/seed), getrandom **não** entra no grafo e não precisa de `wasm_js`. Se entrar (ex.: `rand` com defaults no crate web), o getrandom 0.4 exige a feature `wasm_js` no wasm32-unknown-unknown. Não há mais flag `getrandom_backend` no RUSTFLAGS para esse caso. Em CI, verifique com `cargo tree -p uaifoot-web --target wasm32-unknown-unknown -i getrandom`. | https://crates.io/api/v1/crates/rand/0.10.4/dependencies, https://docs.rs/getrandom/0.4.3/getrandom/ |
| 40 | rayon no wasm32 com a feature desligada | ✅ | Como dependência `optional` atrás de `parallel`, o rayon nem compila no build wasm. Mesmo que entrasse, o rayon-core ≥ 1.11 tem fallback quando não há threads ("Added a fallback when threading is unsupported"). Cuidado com a unificação de features (⚠️ E7). | https://github.com/rayon-rs/rayon/blob/main/RELEASES.md |
| 41 | lz4_flex no wasm32-unknown-unknown | ✅ (por inspeção) | Rust puro e sem binding C; a única dependência é `twox-hash`, opcional, para `frame`. O formato block é `no_std`; o frame usa `std::io`, que existe no wasm32-unknown-unknown. Não compilei localmente (sem toolchain nesta máquina): a primeira build do job wasm confirma. | https://crates.io/crates/lz4_flex, https://docs.rs/crate/lz4_flex/0.14.2 |
| 42 | specta 2.0 rc sem tauri-specta | ✅ | Funciona sozinho: `specta` (features `derive`, `collect`) + `specta-serde` + `specta-typescript`, e `Typescript::default().export_to("bindings.ts", &types, specta_serde::Format)`. A API muda entre rcs: fixe as três versões exatas. | https://docs.rs/specta-typescript/latest/specta_typescript/ |
| 43 | Estabilidade de valor do ChaCha8Rng entre versões | ❓ | O rand_chacha diz que os geradores são "deterministic and portable", testados contra vetores de referência, mas **não promete explicitamente** estabilidade de valor entre versões menores. A política geral do rand permite quebra de valor em versão menor desde que anotada no CHANGELOG. O keystream ChaCha em si é fixado pelo algoritmo. O que já mudou entre versões foi o que fica em volta: amostragem de `random_range`/distribuições (0.9), e `StdRng`/`SmallRng`, que são explicitamente não portáteis. `seed_from_u64` mora no `rand_core` e também está sujeito a essa política. Ver ⚠️ E1/E2. | https://docs.rs/rand_chacha/0.10.0/rand_chacha/, https://rust-random.github.io/book/crate-reprod.html, https://github.com/rust-random/rand/blob/master/CHANGELOG.md |
| 44 | CSP via `<meta>` no GitHub Pages | ❓ (parcial) | `<meta http-equiv>` funciona para o documento, exceto `frame-ancestors`, `report-uri` e `sandbox` (CSP3 §3.3). Pelo spec do HTML, o Web Worker carregado por URL própria recebe a CSP **dos headers da própria resposta**; um `blob:` herda a do criador. Com Pages sem headers, o worker que roda o wasm fica **sem CSP**. Não achei uma fonte primária curta que cite isso literalmente; a referência é o algoritmo "run a worker" do HTML Standard. Ver ⚠️ E5. | https://www.w3.org/TR/CSP/ (§3.3), https://html.spec.whatwg.org/multipage/workers.html |
| 45 | Lints do clippy proibindo `std::fs`/`net`/`time`/`thread` (AD-1) | ❓ | `disallowed_methods`/`disallowed_types` recebem caminhos exatos. Não confirmei se aceitam um módulo inteiro (`std::fs`). Provavelmente é preciso listar funções e tipos um a um. A proteção mais forte já existe: compilar o core para wasm32 no CI. | https://rust-lang.github.io/rust-clippy/master/#disallowed_methods |

> Nota de contagem: as correções são os itens 1, 10, 12, 17 e 23; os não verificáveis são os itens 43–45; todo o resto está confirmado.

## 3. Problemas de encaixe (⚠️)

- **E1. Duas fontes de ChaCha8.** No rand 0.10 a dependência de `rand_chacha` foi trocada por `chacha20`, e o `rand` reexporta `ChaCha8Rng` atrás da feature `chacha`. Use **uma** fonte: ou `rand_chacha 0.10` direto (com `rand_core`), ou `rand` com `features=["chacha"]` e `default-features=false`. Não está verificado se as duas produzem o mesmo stream; qualquer troca exige rodar o teste de vetor de ouro.
- **E2. Determinismo depende de mais que o RNG.** Mesmo com ChaCha8 estável, `random_range`, `shuffle`, `choose` e distribuições podem mudar de algoritmo numa versão menor do rand. Recomendações: (a) fixar `rand`/`rand_chacha`/`rand_core` com `=x.y.z` no workspace; (b) `SeedTree` deriva a seed de 32 bytes por conta própria e usa `from_seed`, em vez de `seed_from_u64`; (c) teste de **vetor de ouro** (N primeiras saídas `u32` para a seed de referência) no CI; (d) se o custo compensar, sorteio por inteiro próprio (`next_u32` + rejeição) em vez de `random_range`, para tirar o core da política de valor do rand.
- **E3. `Money(i64)` e IDs `u64` cruzando para TypeScript.** O specta-typescript trata `i64`/`u64` como BigInt e exige opt-in (`BigInt`); o comportamento padrão dele não foi confirmado na doc. Além disso, JSON → `number` perde precisão acima de 2^53. Decida no AD-5: dinheiro em DTO como `i64` limitado a ±2^53 com `#[specta(type = f64)]`/`number`, ou como string. A seed (`u64`) na `View` também precisa de string.
- **E4. TypeScript 7.0 não tem API programática.** typescript-eslint e outras ferramentas que importam `typescript` não funcionam com o 7.0; a API está prevista para o 7.1. A Microsoft recomenda instalar com alias: `"typescript": "npm:@typescript/typescript6@^6.0.2"` para as ferramentas e o 7.0 só para o `tsc`/typecheck. Vite não depende do tsc (usa esbuild/oxc), então o build não é afetado. Registrar isso no AD ou na Stack.
- **E5. CSP da web é só meia proteção no GitHub Pages.** Sem headers customizados, a CSP vem só pela `<meta>`, que cobre o documento, mas **não o Web Worker** onde o wasm roda: o worker carregado por URL fica sem CSP. Na prática o risco é baixo (site estático, sem conteúdo de terceiros, worker same-origin), mas o AD-13 promete "CSP restritiva em desktop e web" e isso não vale literalmente na web. Opções: aceitar e documentar (o worker não carrega nada remoto; `importScripts`/`fetch` restritos por código), criar o worker a partir de `blob:`, que herda a CSP do documento (exige `worker-src blob:`), ou hospedar onde haja headers (Cloudflare Pages/Netlify via `_headers`). Também: `'wasm-unsafe-eval'` na `<meta>` só importa se o wasm for instanciado na thread principal.
- **E6. `wasm-bindgen-cli` precisa casar exatamente com o crate.** O CI tem que instalar `wasm-bindgen-cli` (que inclui o `wasm-bindgen-test-runner`) com a **mesma** versão travada no `Cargo.lock` (hoje 0.2.130); senão o build e os testes falham. Fixe `wasm-bindgen = "=0.2.130"`. O `wasm-pack` (org rustwasm, arquivada em 2025) não é necessário: use `cargo test --target wasm32-unknown-unknown` com `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner` + `WASM_BINDGEN_USE_DEDICATED_WORKER=1` (ou `run_in_dedicated_worker`), para testar no mesmo ambiente de produção (Worker).
- **E7. Unificação de features do Cargo.** `cargo test --workspace` (nativo) liga `parallel` em todos os crates do grafo, porque os hosts ativam a feature. Isso está certo no nativo. O job wasm precisa compilar **só** `-p uaifoot-web --target wasm32-unknown-unknown`, nunca `--workspace`, porque o `app/src-tauri` e o `cli` não compilam para wasm. O teste "Linux 1 thread" precisa forçar 1 thread via configuração do pool, já que a feature estará ligada.
- **E8. Exemplo de tag de enum contraditório e postcard.** A convenção diz "enums com tag externa `{"type": ..., ...}`", mas esse formato é **tag interna** (`#[serde(tag = "type")]`); tag externa seria `{"Variante": {...}}`. Isso é inofensivo nos DTOs, que vão em JSON. O risco aparece se a mesma convenção for aplicada a tipos do `World`/save: o postcard não é autodescritivo e **não suporta** `#[serde(tag = ...)]`, `untagged`, `flatten` nem `skip_serializing_if`. Recomendo deixar explícito que a convenção vale só para DTOs.
- **E9. Tauri 2.13.0 saiu ontem (2026-11-28).** Para o 0.1, fixe uma versão exata (2.12.6 ou 2.13.0) em `Cargo.toml` **e** em `@tauri-apps/api`/`@tauri-apps/cli`, alinhadas na mesma minor. O Tauri avisa quando as versões Rust e npm divergem.

## 4. Itens que o autor já tinha checado

| Item | Resultado |
|---|---|
| Rust 1.100.0 (12/11/2026) | Existe, mas já há **1.100.1** → corrigir |
| Tauri 2.12.6 | Válido, mas já há **2.13.0** → decidir |
| React 19.3 | ✅ 19.3.1 |
| Vite 8.x | ✅ 8.4.0 |
| TypeScript 7.0 | ✅ 7.0.2 (ver E4) |
| rand / rand_chacha 0.10 | ✅ (ver E1/E2) |
| postcard 1.1.3 | Desatualizado → **1.2.0** |
| lz4_flex 0.14 | ✅ 0.14.2 |
| wasm-bindgen 0.2.12x | Desatualizado → **0.2.130** |
| specta 2.0 rc | ✅ rc.28 |
| TanStack Router 1.x | ✅ |

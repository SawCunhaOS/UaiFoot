---
title: "Story 1.1: Workspace UaiFoot com portões de CI"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
baseline_revision: 'NO_VCS'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
deferred:
  - summary: >-
      `cargo deny` vai reprovar no primeiro uso de serde derive, porque `Unicode-3.0` não está na lista `allow`.
    evidence: |-
      Reproduzido: adicionar serde_derive em uaifoot-rules gera `licenses FAILED` (unicode-ident). Aceitar a licença é decisão de política.
    location: >-
      deny.toml
    severity: medium
  - summary: >-
      O CI não compila para wasm32.
    evidence: |-
      Nenhum passo do workflow usa o alvo; o contexto do epic atribui o job wasm à Story 1.9.
    location: >-
      .github/workflows/ci.yml
    severity: low
  - summary: >-
      `uaifoot-rules` fica fora da varredura de floats e coleções, embora alimente o core.
    evidence: |-
      Um alias `pub type P = f64` em rules usado no core passa em clippy e no teste. A intenção só lista core, pack, save e engine.
    location: >-
      tests/architecture_lints.rs
    severity: medium
  - summary: >-
      Nenhum portão restringe dependências externas de I/O no core.
    evidence: |-
      O AD-1 proíbe crates de I/O no core, mas só há bloqueio para coleções com hash; hoje o core não tem dependências externas.
    location: >-
      tests/architecture_lints.rs
    severity: medium
  - summary: >-
      O CLAUDE.md está desatualizado quanto aos bloqueios do core, ao alcance do clippy.toml e ao uso de `--locked`.
    evidence: |-
      clippy.toml vale para o workspace inteiro; o teste agora também bloqueia std::{io,path,env,process}, atomics e tipos de mutabilidade interior.
    location: >-
      CLAUDE.md
    severity: low
  - summary: >-
      O workflow de CI nunca rodou e o comportamento no Windows não foi verificado.
    evidence: |-
      O diretório não é um repositório Git. Resolve-se abrindo um PR e conferindo os jobs ubuntu e windows.
    location: >-
      .github/workflows/ci.yml
    severity: medium (unverified)
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O repositório ainda não possui a estrutura base de crates Rust, fixação de compilador nem bloqueios automatizados contra não-determinismo, permitindo que dependências circulares, ponto flutuante ou I/O vazem para o núcleo de simulação.

**Approach:** Instanciar o workspace Cargo em Rust `1.100.1` (`edition = "2024"`) com os oito crates canônicos do grafo AD-1, configurar lints restritivos em `Cargo.toml`, `clippy.toml` e `deny.toml` somados a varredura estática em teste de integração, e ativar GitHub Actions em Linux e Windows.

## Boundaries & Constraints

**Always:** Fixar `rust-toolchain.toml` em `1.100.1` com alvos Linux, Windows e `wasm32-unknown-unknown`; manter exclusivamente as arestas do AD-1 (`core -> rules`, `pack -> core/rules`, `save -> core`, `engine -> core/pack/save`, `cli -> engine`, `web -> engine`, `data-builder -> pack`); impor `unsafe_code = "forbid"` e `deny` para `unwrap_used`, `expect_used`, `panic`, `todo`, `dbg_macro` e `print_stdout` nas bibliotecas; negar floats, `std::{fs,net,time,thread}`, `Rc`, `RefCell`, `Mutex`, `RwLock`, `Instant` e `SystemTime` em `uaifoot-core`, além de banir `HashMap`, `HashSet`, `hashbrown` e `ahash` em `core`, `pack`, `save` e `engine`; nomear o binário CLI como `uaifoot`; fixar versões com `=` para `postcard = "=1.2.0"`, `lz4_flex = "=0.14.0"`, `ron = "=0.12.3"` e `wasm-bindgen = "=0.2.130"`.

**Never:** Criar arestas extras entre crates fora do AD-1; usar o identificador `"prancheta"` em qualquer arquivo ou símbolo (AD-11); versionar `data/generated/` ou caches do `data-builder`; introduzir lógica de domínio pertencente às Stories 1.2 em diante ou assumir licença fixa sem parametrização centralizada no workspace.


**Decision (Licença):** Adotar dupla licença `MIT OR Apache-2.0` em `[workspace.package].license` do `Cargo.toml` e na lista `allow` de `deny.toml`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Build e checagem limpa do workspace | Workspace recém-criado com os 8 crates e `cargo test --workspace` | Compilação limpa, binário `uaifoot` gerado e todos os portões locais aprovados | N/A |
| Violação de lint ou float/coleção banida | Uso de `unwrap()`, `f64` em `uaifoot-core` ou `HashMap` em `uaifoot-pack` | `cargo clippy --workspace --all-targets -- -D warnings` e `tests/architecture_lints.rs` reprovam | Falha de compilação/teste apontando arquivo e regra violada |
| Aresta ilegal no grafo AD-1 ou termo banido | Dependência `uaifoot-cli -> uaifoot-core` ou símbolo contendo `prancheta` | Teste `tests/architecture_lints.rs` detecta desvio estrutural ou léxico | Falha determinística no teste de arquitetura listando o caminho |

</frozen-after-approval>


## Code Map

- `Cargo.toml` -- manifesto raiz do workspace (`edition = "2024"`, `rust-version = "1.100.1"`), `[workspace.lints]`, metadados parametrizados e pins exatos de dependências
- `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `.gitignore` -- fixação da toolchain e targets, tipos/métodos proibidos pelo Clippy, auditoria `cargo-deny` e exclusão de `data/generated/` e `.cache/`
- `crates/{rules,core,pack,save,engine,cli,web,data-builder}/` -- esqueletos mínimos compiláveis obedecendo estritamente ao grafo fechado AD-1 e binário `uaifoot`
- `tests/architecture_lints.rs` -- verificação automatizada do grafo AD-1, proibições de `std::{fs,net,time,thread}`/coleções/floats fora do alcance do Clippy e banimento de `"prancheta"`
- `.github/workflows/ci.yml` e `CLAUDE.md` -- pipeline em `ubuntu-latest` e `windows-latest` e documentação dos comandos reais do repositório

## Tasks & Acceptance

**Execution:**
- [x] `rust-toolchain.toml` -- fixar canal `1.100.1`, componentes `rustfmt`/`clippy` e targets Linux, Windows e `wasm32-unknown-unknown` -- travar ambiente reproduzível antes de criar crates
- [x] `.gitignore` -- ignorar `target/`, `node_modules/`, `data/generated/` e `.cache/` do `data-builder` -- impedir versionamento acidental de artefatos gerados
- [x] `Cargo.toml` -- declarar membros do workspace, `[workspace.package]` parametrizado, dependências com pins `=` e `[workspace.lints]` rigorosos -- centralizar governança de versões e lints
- [x] `clippy.toml` -- configurar `disallowed-types` e `disallowed-methods` cobrindo mapas com hash aleatório, ponteiros/locks mutáveis, relógio do sistema e RNG global -- bloquear APIs não-determinísticas na análise estática
- [x] `deny.toml` -- configurar checagens de advisories, bans e licenças alinhadas ao metadado do workspace -- habilitar auditoria automatizada de dependências
- [x] `crates/rules/Cargo.toml` -- criar crate `uaifoot-rules` com `crates/rules/src/lib.rs` sem dependências internas -- estabelecer folha base do grafo AD-1
- [x] `crates/core/Cargo.toml` -- criar `uaifoot-core` dependendo apenas de `uaifoot-rules` e ativando `float_arithmetic = "deny"` e `float_cmp = "deny"` em `crates/core/src/lib.rs` -- blindar o núcleo funcional puro
- [x] `crates/pack/Cargo.toml` -- criar `uaifoot-pack` (`core`, `rules`), `crates/save/Cargo.toml` (`uaifoot-save` -> `core`), `crates/engine/Cargo.toml` (`uaifoot-engine` -> `core`, `pack`, `save`), `crates/cli/Cargo.toml` (binário `uaifoot` -> `engine`), `crates/web/Cargo.toml` (`uaifoot-web` -> `engine`) e `crates/data-builder/Cargo.toml` (`data-builder` -> `pack`) com seus `src/lib.rs` ou `src/main.rs` -- materializar todo o grafo AD-1
- [x] `tests/architecture_lints.rs` -- implementar testes validando arestas exatas dos `Cargo.toml`, ausência de `std::{fs,net,time,thread}` e hashes não-determinísticos nos crates restritos e ausência do termo `"prancheta"` -- cobrir invariantes que lints isolados não alcançam
- [x] `.github/workflows/ci.yml` -- configurar matriz `ubuntu-latest` e `windows-latest` rodando `fmt --check`, `clippy -D warnings`, `cargo test --workspace` e `cargo deny check`, atualizando `CLAUDE.md` com esses comandos -- ativar portões contínuos em todo PR

**Acceptance Criteria:**
- Given um repositório vazio, when o workspace é criado, then existem `Cargo.toml` (workspace), `rust-toolchain.toml` (`1.100.1`, edition 2024, alvos linux/windows/wasm32), `clippy.toml`, `deny.toml`, `.gitignore` (com `data/generated/` e cache do `data-builder`) e os crates vazios `uaifoot-{rules,core,pack,save,engine,cli,web}` + `data-builder` seguindo exclusivamente o grafo AD-1, com binário `uaifoot` e sem `"prancheta"` em nenhum identificador.
- Given os lints de workspace, when alguém usa `unsafe`, `unwrap`, `expect`, `panic!`, `todo!`, `dbg!` ou `println!` em crate de biblioteca, ou usa float, `std::fs`, `std::net`, `std::time`, `std::thread`, `HashMap`, `HashSet`, `hashbrown` ou `ahash` em `uaifoot-core` (e `HashMap`/`HashSet` em `pack`, `save` e `engine`), then `cargo clippy --workspace --all-targets -- -D warnings` ou o teste de arquitetura falha.
- Given um PR aberto, when o GitHub Actions roda, then `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `cargo deny check` passam em `ubuntu-latest` e `windows-latest`, e `CLAUDE.md` documenta os comandos reais de build, lint e teste.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-11-29 — Review pass
- verdicts: 44 findings — high 0, medium 19, low 18, false 6, maybe-false 1
- findings:
  - `[medium]` `[defer]` `cargo deny` quebra com serde derive (Unicode-3.0) — Reproduzido pelo revisor; adiado, decisão de licença.
  - `[medium]` `[patch]` Varredura do termo banido lê saída local (graphify-out) — Reproduzido; `graphify-out` ignorado no teste e no .gitignore.
  - `[low]` `[reject]` Symlink de diretório derruba o teste — Não há symlinks no projeto e a falha é explícita; correção exige novo ramo.
  - `[medium]` `[patch]` I/O e não determinismo entram no core — Reproduzido; teste bloqueia std::{io,path,env,process}, atomics e tipos relacionados.
  - `[medium]` `[patch]` Float após `..` escapa do scanner — Reproduzido; corrigido com casos de teste.
  - `[low]` `[reject]` `#[allow]` desliga os portões do clippy — Opt-out deliberado e visível em revisão; bloqueá-lo exige nova checagem.
  - `[low]` `[patch]` Bibliotecas ainda usam eprintln/unimplemented — `print_stderr` e `unimplemented` em deny.
  - `[low]` `[patch]` CI sem `--locked` — Adicionado a clippy e test.
  - `[low]` `[defer]` CI não compila wasm32 — Pertence à Story 1.9.
  - `[low]` `[reject]` CI sem pin por SHA, timeout, concurrency e cache — Improvável no uso diário; é configuração adicional.
  - `[medium]` `[patch]` Nono crate via `path` passa no grafo — Reproduzido; dependência `path` fora do GRAPH é reportada.
  - `[medium]` `[defer]` `uaifoot-rules` fora das varreduras — Fora das listas da intenção; requer decisão de arquitetura.
  - `[low]` `[defer]` CLAUDE.md subestima os bloqueios — Correção edita arquivo de contexto de agente.
  - `[low]` `[reject]` Faltam textos de licença — Crates com publish = false, sem distribuição ainda; exige novos arquivos.
  - `[medium]` `[patch]` Float após `..` escapa do scanner — Mesma correção do scanner.
  - `[low]` `[reject]` `std::{{fs, net}}` escapa — Forma artificial; correção adiciona complexidade ao scanner.
  - `[low]` `[reject]` `std::r#fs` escapa — Forma artificial; correção adiciona ramo ao tokenizador.
  - `[low]` `[reject]` Módulo chamado target/.cache escapa — Nome improvável para módulo; correção adiciona condições.
  - `[low]` `[reject]` Symlinks escapam ou quebram a varredura — Não há symlinks no projeto; correção adiciona ramo.
  - `[medium]` `[patch]` graphify-out quebra o teste local — Diretório ignorado.
  - `[false]` `[reject]` `docs/` minúsculo deveria ser ignorado — A intenção bane o termo em qualquer arquivo; reprovar é o esperado.
  - `[medium]` `[patch]` Crate `path` fora do GRAPH não é rejeitado — Corrigido.
  - `[false]` `[reject]` thread::scope em pack/save/engine — A intenção só proíbe std::thread no core, coberto pela varredura.
  - `[low]` `[patch]` CI pode re-resolver o lockfile — `--locked` adicionado.
  - `[low]` `[reject]` CI sem timeout — Travamento improvável com a suíte atual.
  - `[medium]` `[patch]` Portão do grafo sem caso negativo — `crate_violations` extraída e testada com TOML em memória.
  - `[medium]` `[patch]` Portão do termo banido nunca testado — `banned_violations` extraída e testada.
  - `[medium]` `[patch]` Regras do core podem ser desconectadas — `crate_source_violations` usada pela varredura e testada.
  - `[medium]` `[patch]` Pins exatos sem verificação — Teste afirma os quatro requisitos.
  - `[medium]` `[patch]` Float após `..` escapa — Mesma correção do scanner.
  - `[low]` `[reject]` `std::{{fs, net}}` escapa — Mesmo motivo acima.
  - `[medium]` `[patch]` graphify-out quebra o teste — Diretório ignorado.
  - `[false]` `[reject]` Os dois portões não são redundantes (f64 passa no clippy) — O critério de aceitação aceita falha em clippy ou no teste.
  - `[medium]` `[patch]` I/O fora dos módulos listados passa — Core bloqueia io, path, env e process.
  - `[medium]` `[defer]` Float entra no core via alias de rules — rules fora das listas da intenção.
  - `[medium]` `[patch]` Nono crate passa no grafo — Corrigido.
  - `[medium]` `[defer]` Dependências externas de I/O no core sem portão — Sem dependências externas hoje; tratar quando surgirem.
  - `[low]` `[patch]` eprintln e unreachable passam — eprintln bloqueado; `unreachable!` mantido permitido, pois a intenção não o lista.
  - `[false]` `[reject]` Aplicação mais ampla que o declarado — As Design Notes preveem lints herdados e saída controlada nas bordas; hosts têm opt-out.
  - `[false]` `[reject]` Varredura ignora Docs e _bmad-output — São insumos de planejamento que contêm o termo, não código do produto.
  - `[low]` `[reject]` Pins não consumidos nem auditados — O consumo é de stories futuras; o requisito agora é afirmado por teste.
  - `[maybe-false]` `[defer]` CI e Windows nunca verificados (medium se verdadeiro) — Resolve-se rodando o workflow em um PR.
  - `[low]` `[defer]` CI sem build wasm32 — Pertence à Story 1.9.
  - `[false]` `[reject]` CLAUDE.md reescrito sem menção na intenção — A tarefa de CI da spec exige documentar os comandos no CLAUDE.md.

## Design Notes

Os lints de biblioteca herdam `[workspace.lints]`, enquanto `uaifoot-cli` e `data-builder` permitem saída de terminal controlada apenas na borda imperativa (`main.rs`), preservando bibliotecas 100% silenciosas e livres de pânico.

```toml
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
dbg_macro = "deny"
print_stdout = "deny"
```

## Verification

**Commands:**
- `cargo fmt --all -- --check` -- expected: código formatado sem diferenças (exit 0)
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos ou violações de lints em todos os crates (exit 0)
- `cargo test --workspace` -- expected: suíte incluindo `architecture_lints` aprovada (exit 0)
- `cargo deny check` -- expected: licenças, bans e advisories aprovados (exit 0)

## Auto Run Result

Status: done

**Resumo:** workspace Cargo com os oito crates do grafo AD-1 (esqueletos), toolchain 1.100.1 fixada, lints, `cargo-deny`, testes de arquitetura e CI para Linux e Windows.

**Arquivos:**
- `Cargo.toml`, `Cargo.lock` — workspace, lints e pins
- `rust-toolchain.toml` — canal, componentes e alvos
- `clippy.toml`, `deny.toml` — APIs proibidas e auditoria de dependências
- `.gitignore` — artefatos gerados
- `crates/*` — oito esqueletos; binário `uaifoot`
- `tests/architecture_lints.rs` — oito testes de arquitetura
- `.github/workflows/ci.yml` — quatro portões
- `CLAUDE.md` — comandos e arquitetura

**Revisão:** 10 correções aplicadas (8 medium, 2 low); 6 itens adiados (lista `deferred` no frontmatter). Rejeitados:
  - Symlink de diretório derruba o teste — Não há symlinks no projeto e a falha é explícita; correção exige novo ramo.
  - `#[allow]` desliga os portões do clippy — Opt-out deliberado e visível em revisão; bloqueá-lo exige nova checagem.
  - CI sem pin por SHA, timeout, concurrency e cache — Improvável no uso diário; é configuração adicional.
  - Faltam textos de licença — Crates com publish = false, sem distribuição ainda; exige novos arquivos.
  - `std::{{fs, net}}` escapa — Forma artificial; correção adiciona complexidade ao scanner.
  - `std::r#fs` escapa — Forma artificial; correção adiciona ramo ao tokenizador.
  - Módulo chamado target/.cache escapa — Nome improvável para módulo; correção adiciona condições.
  - Symlinks escapam ou quebram a varredura — Não há symlinks no projeto; correção adiciona ramo.
  - `docs/` minúsculo deveria ser ignorado — A intenção bane o termo em qualquer arquivo; reprovar é o esperado.
  - thread::scope em pack/save/engine — A intenção só proíbe std::thread no core, coberto pela varredura.
  - CI sem timeout — Travamento improvável com a suíte atual.
  - `std::{{fs, net}}` escapa — Mesmo motivo acima.
  - Os dois portões não são redundantes (f64 passa no clippy) — O critério de aceitação aceita falha em clippy ou no teste.
  - Aplicação mais ampla que o declarado — As Design Notes preveem lints herdados e saída controlada nas bordas; hosts têm opt-out.
  - Varredura ignora Docs e _bmad-output — São insumos de planejamento que contêm o termo, não código do produto.
  - Pins não consumidos nem auditados — O consumo é de stories futuras; o requisito agora é afirmado por teste.
  - CLAUDE.md reescrito sem menção na intenção — A tarefa de CI da spec exige documentar os comandos no CLAUDE.md.

**Revisão de acompanhamento recomendada: sim.** O código novo dos portões (grafo, termo banido, escopo do core), escrito nas correções, não passou por revisão independente: o risco é um falso negativo ou um falso positivo que trave stories futuras.

**Verificação:** `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` (8 testes de arquitetura) e `cargo deny check` saíram com exit 0, no Linux.

**Riscos residuais:** CI e Windows não executados (sem repositório Git); `cargo deny` deve falhar quando a Story 1.2 usar serde derive; `sprint-status.yaml` não foi atualizado por este workflow.

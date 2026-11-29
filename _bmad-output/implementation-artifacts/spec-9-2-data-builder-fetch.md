---
title: "Story 9.2: data-builder fetch"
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

**Problem:** O `data-builder` não pode depender de rede durante o `build` nem martelar APIs públicas como o Wikidata a cada geração do pack. Sem cache local incremental e respeitoso a limites de taxa, builds tornam-se lentos, instáveis e não reproduzíveis.

**Approach:** Implementar o subcomando `data-builder fetch` em `crates/data-builder/src/fetch.rs` para baixar fontes públicas (Wikidata SPARQL, `openfootball/south-america` e `transfermarkt-datasets`) para `.cache/` (ignorado pelo Git) com controle de TTL, lotes e backoff por `Retry-After`.

## Boundaries & Constraints

**Always:**
- Enviar cabeçalho `User-Agent` identificando o projeto UaiFoot e URL/contato técnico, sem nenhum dado pessoal do usuário.
- Consultar Wikidata em lotes máximos de 30 entidades/itens por requisição paginada e honrar exatamente o cabeçalho HTTP `Retry-After` (segundos ou data HTTP).
- Persistir cache e índice de metadados em `.cache/` (presente no `.gitignore`) usando `BTreeMap` e nomes determinísticos de arquivo.
- Garantir idempotência incremental: reexecutar `fetch` só baixa artefatos ausentes, inválidos ou com TTL expirado.

**Never:**
- Usar `crates/data-builder` em runtime do jogo ou commitar qualquer arquivo de `.cache/` no Git.
- Consultar Wikipédia ou BID da CBF.
- Ignorar status `429`/`503` ou usar `unwrap_used`/`expect_used`/`panic` em erros de rede ou disco.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Primeira execução | `.cache/` vazio e rede disponível | Baixa Wikidata (lotes de 30), openfootball e transfermarkt `.csv.gz` com `manifest.ron` de cache | N/A |
| Reexecução com cache válido | `.cache/` populado dentro do TTL | Pula downloads válidos e baixa apenas faltantes ou expirados | N/A |
| Rate limit HTTP 429 | Servidor responde `429` com `Retry-After: 5` | Aguarda no mínimo o tempo indicado antes de retentar o lote | Falha com `anyhow::Error` após limite de tentativas |
| Rede indisponível ou fonte corrompida | Timeout ou JSON/CSV truncado | Não sobrescreve cache íntegro anterior; reporta item falho | Erro contextualizado via `anyhow` sem panic |

</frozen-after-approval>

## Code Map

- `crates/data-builder/src/main.rs` -- CLI `clap` expondo subcomandos `fetch` e `build` com flags de `--cache-dir`, `--ttl-hours` e `--force`
- `crates/data-builder/src/fetch.rs` -- cliente HTTP síncrono/controlado, executor das 8 queries SPARQL em lotes de 30, download de `openfootball/south-america` e `transfermarkt-datasets` (`.csv.gz`) e índice de expiração
- `.gitignore` -- garante exclusão de `.cache/` e `data/generated/`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/data-builder/src/main.rs` -- definir subcomando `fetch` com parâmetros `--cache-dir` (padrão `.cache`), `--ttl-hours` e `--only` -- permitir execução seletiva ou completa
- [ ] `crates/data-builder/src/fetch.rs` -- implementar cliente Wikidata com `User-Agent` do projeto sem PII, paginação em lotes de 30 e parser de `Retry-After` -- respeitar política do endpoint SPARQL
- [ ] `crates/data-builder/src/fetch.rs` -- implementar download e controle de TTL para `openfootball/south-america` e `transfermarkt-datasets` (`.csv.gz`) -- evitar downloads repetidos
- [ ] `.gitignore` -- verificar/assegurar presença de `.cache/` e `data/generated/` -- impedir commit acidental de dados externos
- [ ] `crates/data-builder/src/fetch.rs` (tests) -- testar cache hit/miss, expiração de TTL, divisão em lotes de 30 e respeito a `Retry-After` com servidor HTTP mock local -- validar comportamento offline e de backoff

**Acceptance Criteria:**
- Given `data-builder fetch` com cache vazio, when executado, then baixa as 8 consultas/lotes do Wikidata (em lotes de 30, `User-Agent` do projeto sem PII e respeitando `Retry-After`), `openfootball/south-america` e `transfermarkt-datasets` para `.cache/` listado no `.gitignore`.
- Given um cache parcialmente populado ou expirado, when `data-builder fetch` roda novamente, then apenas os itens faltantes ou com TTL expirado são requisitados à rede.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O índice de cache em `.cache/fetch-index.ron` mapeia chaves textuais ordenadas (`BTreeMap<String, CacheEntry>`) para timestamp UTC, hash `blake3` e caminho relativo, permitindo revalidação atômica via arquivo temporário antes de substituir o destino final.

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct FetchConfig {
    pub cache_dir: PathBuf,
    pub ttl_seconds: u64,
    pub wikidata_batch_size: usize, // fixo em 30
    pub user_agent: String,
}

pub fn run_fetch(cfg: &FetchConfig) -> anyhow::Result<FetchReport>;
```

## Verification

**Commands:**
- `cargo test -p data-builder fetch` -- expected: testes de lotes de 30, `Retry-After`, cache hit/miss e atomicidade passam
- `cargo clippy -p data-builder -- -D warnings` -- expected: zero warnings, sem `HashMap` nem `unwrap`

---
title: "Story 1.8: Log de replay e reprodução de bugs"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '88faf4c6b4788752dc1fe1213a4b200e3a9fc7de'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: true
deferred:
  - summary: >-
      Só `uaifoot replay` grava log `tracing`; `new` e `sim`, que produzem a sessão de campo, não gravam.
    evidence: |-
      A AD-14 pede um relatório com último autosave, log de replay e log de `tracing`; `cmd_sim.rs` não inicializa `tracing` (já não inicializava antes desta story). Candidato para a Story 6.16.
    location: >-
      crates/cli/src/main.rs
    severity: low
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem registro determinístico das entradas aplicadas após um autosave e um executor dedicado, falhas reportadas em campo não podem ser reproduzidas bit a bit para diagnóstico.

**Approach:** Gravar entradas mutantes carimbadas com `(data, etapa, minuto)` fora do `SimState` no `.uaifoot` e implementar `uaifoot replay <save>` na CLI com `tracing` rotativo e `anyhow`.

## Boundaries & Constraints

**Always:** O log registra somente entradas mutantes (`Send(UserCommand)`, `Advance`; `MatchStep(until)` será adicionado na Story 7.5) acumuladas desde o último autosave, fora do `SimState` para preservar `content_hash = blake3(postcard(SimState))` (`AD-3`, `AD-4`). Serialização usa `postcard` + `lz4_flex` sem `HashMap` ou atributos proibidos. Libs usam `thiserror`; apenas a CLI usa `anyhow` e `tracing` rotativo.

**Never:** Incluir o log dentro de `SimState`, registrar leituras de `view` no log de replay, usar `unwrap`/`expect`/`panic` em libs ou violar limites de grafo de dependências (`AD-1`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Entradas mutantes após autosave | Chamadas `send` e `advance` na sessão | Entradas `Send(UserCommand)` e `Advance` anexadas ao log com `(data, etapa, minuto)` | N/A |
| Gravação do `.uaifoot` | Save gerado após interações | Log serializado fora do `SimState`; `content_hash` reflete apenas `SimState` | N/A |
| Execução de `uaifoot replay` | Autosave válido com `ReplayLog` anexado | Carrega estado base, reaplica entradas em ordem e imprime hash igual ao original | N/A |
| Arquivo ou log corrompido | Save truncado, `format_version` divergente ou entrada inválida | Falha sem pânico retornando erro claro via `thiserror`/`anyhow` | `SaveError` / exit != 0 |

</frozen-after-approval>

## Code Map

- `crates/save/src/replay.rs` -- `ReplayLog`, `ReplayEntry` (`Send(UserCommand)`, `Advance`) e carimbo `ReplayStamp { data, etapa, minuto }`
- `crates/save/src/format.rs` -- envelope `.uaifoot` serializando `SaveHeader`, `SimState` e `ReplayLog` separado via `postcard` + `lz4_flex`
- `crates/engine/src/session.rs` -- captura de entradas em `send`/`advance`, truncagem ao rodar autosave e método `replay_entries`
- `crates/cli/src/main.rs` -- inicialização de `tracing` com arquivo rotativo e roteamento do subcomando `replay`
- `crates/cli/src/cmd_replay.rs` -- implementação de `uaifoot replay <save>` com `anyhow::Result` e impressão do `content_hash`
- `tests/golden_save.rs` -- verificação de reprodução exata do `content_hash` após `load` e reaplicação do log

## Tasks & Acceptance

**Execution:**
- [x] `crates/save/src/replay.rs` -- modelar `ReplayStamp` e `ReplayEntry` (`Send`, `Advance`) sem `tag`/`flatten` serde -- garantir compatibilidade `postcard`
- [x] `crates/save/src/format.rs` -- persistir `ReplayLog` no `.uaifoot` fora de `SimState` -- manter `content_hash` independente do log
- [x] `crates/engine/src/session.rs` -- registrar `Send`/`Advance` carimbados desde o último autosave e expor executor de replay -- reproduzir estado idêntico
- [x] `crates/cli/src/cmd_replay.rs` -- implementar `uaifoot replay <save>` usando `anyhow` e `tracing` rotativo em `main.rs` -- habilitar reprodução em linha de comando
- [x] `tests/golden_save.rs` -- comparar `content_hash` da execução direta contra carregamento de autosave + `replay` -- comprovar determinismo NFR-8

**Acceptance Criteria:**
- Given um save, when o engine recebe entradas mutantes (`Send(UserCommand)`, `Advance`), then cada entrada é carimbada com `(data, etapa, minuto)` desde o último autosave e serializada no `.uaifoot` fora do `SimState`.
- Given um autosave com log, when `uaifoot replay <save>` executa, then carrega o save, reaplica o log e imprime `content_hash` idêntico ao original, com `tracing` rotativo e `anyhow` restrito ao host.

## Implementation Notes

- `ReplayLog` tem, além de `entries`, o campo `base: Option<SimState>` (estado antes da primeira entrada; `None` com o log vazio). Sem ele um único arquivo não permite "load + reaplicar": o `SimState` gravado já é o estado final. O save com log guarda dois estados.
- `FORMAT_VERSION` passou a 3 (o corpo ganhou o log); novo save dourado `save-v3`, v1 e v2 recusados.
- `etapa` é sempre `ComandosDoUsuario` e `minuto` 0 até a partida ao vivo (Story 7.5).
- O primeiro comando de Verification não roda como escrito: o alvo `golden_save` é de `uaifoot-cli` (usa o binário). Usar `cargo test -p uaifoot-cli --test golden_save`.

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 40 findings — high 0, medium 3, low 28, false 9, maybe-false 0
- findings:
  - `[false]` `[reject]` `sim` que falha perde o log — o save principal fica intacto e `sim` não envia `Send`; rodar de novo a partir dele (ou do autosave) reproduz a falha de forma determinística.
  - `[false]` `[reject]` autosave bem-sucedido não deixa nada para reproduzir — o intent define o log como as entradas desde o último autosave.
  - `[false]` `[reject]` replay com log vazio reporta sucesso sem conferir — a saída declara `0 entradas`, e o `decode` já conferiu o hash do estado.
  - `[low]` `[reject]` log sem checagem de integridade — só uma corrupção que decodifica, preserva carimbos e estado final passaria; a correção exige novo campo no cabeçalho.
  - `[low]` `[reject]` log ruim impede carregar save íntegro — a matriz exige erro para log corrompido; a correção seria editar o spec.
  - `[low]` `[reject]` diferença de `app_version` não explicada — não há releases publicados e o log `tracing` já registra a versão do save; corrigir exige novo ramo.
  - `[low]` `[reject]` log `tracing` não localiza pânico — libs proíbem pânico por lint e todas as entradas já estão no log; progresso por entrada exigiria nova superfície.
  - `[low]` `[defer]` só `replay` grava `tracing` — pré-existente em `new`/`sim`; registrado em `deferred`.
  - `[low]` `[patch]` replay depende de escrita ao lado do save — falha de log vira aviso e o replay roda.
  - `[low]` `[reject]` log `tracing` sem limite de tamanho — 7 arquivos diários com poucas entradas por autosave; improvável incomodar.
  - `[low]` `[reject]` limite de tamanho cobre dois estados — saves atuais têm poucos KB; já há comentário `ponytail:` apontando a Story 3.8.
  - `[low]` `[reject]` clone extra do estado em `advance` — uma cópia por segmento de autosave; otimizar adiciona complexidade.
  - `[medium]` `[patch]` golden v3 sem entrada `Advance` — golden regenerado com `Send` e `Advance`.
  - `[low]` `[patch]` ordem das variantes não documentada — doc comments em `Stage` e `ReplayAction`.
  - `[low]` `[reject]` estado decodificado antes da checagem de hash — continua erro claro e sem pânico; manter a ordem antiga exigiria mudar o formato.
  - `[low]` `[patch]` replay aborta em pasta somente leitura — falha de log vira aviso e o replay roda.
  - `[low]` `[patch]` caminho errado culpa `logs/` ou cria pasta solta — `init_tracing` só roda se o save existe.
  - `[low]` `[reject]` poda apaga arquivos `uaifoot*log` alheios — improvável haver arquivos do usuário nesse padrão dentro de `logs/`; trocar o prefixo não elimina o caso.
  - `[low]` `[reject]` log adulterado reproduz como ok — mesma causa da falta de integridade do log; exige mudar o formato.
  - `[low]` `[reject]` `load` aceita log não reproduzível — só com arquivo forjado; `replay` o recusa; exigiria novas guardas.
  - `[low]` `[reject]` divergência de versão entre binários — sem releases publicados; versão registrada no log `tracing`.
  - `[low]` `[reject]` `save()` falha com dois estados acima de 256 MiB — longe do tamanho atual; Story 3.8.
  - `[low]` `[reject]` log corrompido bloqueia jogo íntegro — a matriz exige erro; a correção seria editar o spec.
  - `[low]` `[reject]` `Decodificacao` no lugar de `HashDivergente` — erro continua claro; preservar o anterior exigiria mudar o formato.
  - `[medium]` `[patch]` `advance` que falha não era conferido fora do log — asserção em `tests/determinism.rs`.
  - `[low]` `[patch]` `check_options` na base do replay sem teste — caso com `autosave_dias = 0` na base.
  - `[medium]` `[patch]` golden não congela `Advance` — golden regenerado.
  - `[low]` `[patch]` conteúdo do log `tracing` pouco verificado — asserções de `indice=` e `diverge`.
  - `[low]` `[reject]` retenção de logs sem teste — é uma linha de configuração da biblioteca; o teste não compensa.
  - `[low]` `[patch]` caminho `log indisponivel` sem teste — teste `cli_replay_runs_without_a_log`.
  - `[low]` `[patch]` replay falha sem `logs/` (outros achados) — falha de log vira aviso.
  - `[low]` `[reject]` log fora do hash aceito por `load` (outros achados) — só `replay` confere o log, por desenho; exige mudar o formato.
  - `[false]` `[reject]` nenhum arquivo de autosave tem log — o save com log embute como base o autosave; `replay <save>` cumpre o AC com um arquivo.
  - `[false]` `[reject]` caminho de dois arquivos só no teste — o contrato da CLI é um único `<save>`.
  - `[false]` `[reject]` falhas de campo vs. sessões salvas — o intent trata de entradas aplicadas; o save intacto reproduz a falha por determinismo.
  - `[false]` `[reject]` `Send` não exercitado pelo binário — a CLI não tem comando que envie `Send`; coberto na API do engine.
  - `[false]` `[reject]` dois sentidos de `hash igual ao original` — ambos são testados; não há divergência.
  - `[low]` `[reject]` linha de log corrompido sem checksum próprio — mesma causa da falta de integridade do log; exige mudar o formato.
  - `[low]` `[patch]` rotação sem teste e replay dependia de `logs/` — a dependência de `logs/` foi removida; a rotação segue sem teste.
  - `[false]` `[reject]` `etapa` e `minuto` constantes — previsto até a Story 7.5.

## Design Notes

Manter `ReplayLog` fora do `SimState` garante que duas sessões no mesmo estado lógico compartilhem exatamente o mesmo `content_hash` independentemente do histórico de replay embarcado. A entrada `MatchStep(until)` entrará no enum apenas na Story 7.5.

```rust
pub struct ReplayStamp { pub data: Date, pub etapa: Stage, pub minuto: u16 }
pub enum ReplayAction { Send(UserCommand), Advance }
pub struct ReplayEntry { pub stamp: ReplayStamp, pub action: ReplayAction }
pub struct ReplayLog { pub entries: Vec<ReplayEntry> }
```

## Verification

**Commands:**
- `cargo test -p uaifoot-save -p uaifoot-engine --test golden_save` -- expected: replay a partir do autosave produz `content_hash` bit a bit idêntico
- `cargo run -p uaifoot-cli -- replay <caminho_save>` -- expected: imprime o mesmo `content_hash` da sessão original e grava log `tracing` rotativo

## Auto Run Result

Status: done

**Resumo:** o `.uaifoot` (formato v3) guarda o log de replay fora do `SimState`, e `uaifoot replay <save>` reaplica as entradas, confere o `content_hash` e registra a execução com `tracing` rotativo.

**Arquivos alterados:**
- `crates/save/src/replay.rs` — tipos do log de replay.
- `crates/save/src/format.rs`, `lib.rs` — log no corpo do save, coerência conferida, `FORMAT_VERSION` 3.
- `crates/engine/src/session.rs`, `error.rs`, `lib.rs` — captura das entradas, executor de replay e erros.
- `crates/core/src/command.rs` — `Stage` serializável.
- `crates/cli/src/cmd_replay.rs`, `main.rs`, `cmd_sim.rs`, `Cargo.toml` — subcomando `replay` e `tracing`.
- `Cargo.toml`, `Cargo.lock` — `anyhow` e `tracing` (só na CLI).
- `tests/golden_save.rs`, `tests/determinism.rs`, `tests/golden/save-v3.*` — testes e golden v3.

**Revisão:** 40 achados. Corrigidos (por entrada, no maior veredito): 2 medium (golden sem `Advance`; `advance` que falha fora do log) e 4 low (falha de log vira aviso; doc da ordem das variantes; teste da base inválida; teste do conteúdo do log). Adiado: 1 (`tracing` em `new`/`sim`). Os rejeitados e seus motivos estão no Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Os patches não passaram por revisão independente, em especial o novo fallback de `init_tracing` em `main.rs` (o replay roda sem log quando `logs/` falha) e o golden v3 regenerado.

**Verificação (Linux):** `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` (117 passaram), `cargo deny check` e build wasm de `uaifoot-web` passaram. `cargo test -p uaifoot-cli --test golden_save` passou (substitui o primeiro comando de Verification, que não roda como escrito). De ponta a ponta (`new --seed 42`, `sim --days 10`, `replay`), o hash foi igual (`72edc2dd…093e`), com 3 entradas.

**Riscos residuais:** Windows só será coberto pelo CI. O log fica fora do `content_hash`. Um save com log carrega dois estados.


---
title: "Story 1.6: Salvar e carregar `.uaifoot`"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O motor já cria o mundo (Story 1.4) e avança dias (Story 1.5), mas não existe formato canônico, versionado e à prova de corrupção para interromper e retomar uma carreira com o mesmo hash de uma simulação contínua.

**Approach:** Definir em `uaifoot-save` o formato `.uaifoot` (`SaveHeader` + `SimState` em `postcard` comprimido com `lz4_flex`, `content_hash = blake3(postcard(SimState))`), validação tipada no `load`, reconstrução de índices em ordem de ID, escrita atômica no host CLI e um teste de save dourado no CI.

## Boundaries & Constraints

**Always:** `engine.save()` recebe `&self` e nunca muda o estado; `SimState` contém somente dados de simulação, enquanto log, nome de slot, timestamps, versão do app e índices/caches ficam fora dele e são reconstruídos em ordem de ID no `load`; tipos do `SimState` não usam `tag`, `untagged`, `flatten` nem `skip_serializing_if`; `load` verifica `format_version`, limite descomprimido antes de alocar, integridade do `postcard` e `content_hash`; erros são enums `thiserror` (`SaveError`) sem pânico; escrita nativa usa temporário no mesmo diretório + `sync_all` + `rename`; zero `HashMap`, float ou `unwrap`.

**Never:** Implementar migrações entre versões (entram no `1.0.0`; nos `0.x` versão divergente é recusada); fazer I/O de arquivo em `uaifoot-save` ou `uaifoot-engine` (só bytes; arquivo é do host); serializar log de replay ou opções ajustáveis/autosave (Stories 1.7 e 1.8); alterar `format_version` sem atualizar o save dourado; usar a palavra proibida do legado.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Ida e volta contínua | Mundo de `data/sample` com seed fixa: 30 dias → `save` → `load` → 30 dias | `content_hash` final igual ao de 60 dias direto | N/A |
| Save sem efeito colateral | `save()` chamado duas vezes seguidas | Bytes idênticos e `content_hash` do estado inalterado | N/A |
| Versão divergente | Header com `format_version` diferente do atual | `load` recusa | `SaveError::VersaoIncompativel { encontrada, esperada }` |
| Arquivo truncado ou corrompido | Bytes cortados no meio do header ou do corpo | `load` recusa sem pânico | `SaveError::Truncado` / `SaveError::Decodificacao` |
| Bomba de descompressão | Tamanho declarado acima de `LIMITE_DESCOMPRIMIDO` | Recusa antes de alocar | `SaveError::LimiteExcedido { declarado, limite }` |
| Hash não confere | Corpo alterado mantendo header | `load` recusa | `SaveError::HashDivergente` |
| Processo morto na gravação | `kill -9` durante escrita do novo save | Arquivo anterior intacto; só o temporário fica órfão | `anyhow` no host |

</frozen-after-approval>

## Code Map

- `crates/save/src/format.rs` -- `SaveHeader { format_version, app_version, pack_id, seed, content_hash }`, constantes `FORMAT_VERSION`, `MAGIC` e `LIMITE_DESCOMPRIMIDO`, `encode(&SaveFile) -> Vec<u8>` e `decode(&[u8]) -> Result<SaveFile, SaveError>`; reutiliza o cálculo de `content_hash` da Story 1.4.
- `crates/save/src/error.rs` -- enum `SaveError` com `thiserror`.
- `crates/save/src/migration.rs` -- `checar_versao(v) -> Result<(), SaveError>` recusando divergência nos `0.x`.
- `crates/save/src/lib.rs` -- reexporta API pública.
- `crates/core/src/world.rs` -- separa `SimState` (serializado) de `World` derivado; `World::from_sim_state` reconstrói índices/caches em ordem de ID.
- `crates/engine/src/session.rs` -- `GameSession::save(&self)` e `load(bytes)` sobre `uaifoot-save`, mantendo `send`/`advance`/`run_until` da Story 1.5.
- `crates/cli/src/main.rs` -- helper `gravar_atomico(path, bytes)` usado por `new` e `sim`.
- `tests/golden_save.rs` -- sessão fixa de `data/sample` com bytes e hash commitados em `tests/golden/`.

## Tasks & Acceptance

**Execution:**
- [ ] `crates/save/src/error.rs` -- criar `SaveError` com variantes `VersaoIncompativel`, `Truncado`, `LimiteExcedido`, `Decodificacao`, `HashDivergente`, `MagicInvalido` -- base de erros claros para todas as validações.
- [ ] `crates/core/src/world.rs` -- auditar tipos do `SimState` removendo `tag`/`untagged`/`flatten`/`skip_serializing_if`, mover índices/caches para fora e criar `World::from_sim_state` em ordem de ID -- garante serialização canônica.
- [ ] `crates/save/src/migration.rs` -- implementar `checar_versao` -- política `0.x` de recusa.
- [ ] `crates/save/src/format.rs` -- implementar `SaveHeader`, `encode` (`postcard` + `lz4_flex` com tamanho prefixado) e `decode` validando magic, versão, limite, truncamento e `blake3` -- núcleo do formato.
- [ ] `crates/engine/src/session.rs` -- implementar `save(&self) -> Result<Vec<u8>, EngineError>` e `load(&[u8]) -> Result<GameSession, EngineError>` com `app_version` vindo de `env!("CARGO_PKG_VERSION")` -- fachada aos hosts.
- [ ] `crates/cli/src/main.rs` -- implementar `gravar_atomico` (temporário + `sync_all` + `rename` + `sync` do diretório quando suportado) e usá-lo em `new` e `sim` -- save nunca corrompe.
- [ ] `crates/save/src/format.rs` -- testes de ida e volta `postcard` para cada tipo do `SimState` e de cada erro da matriz -- regressão de formato.
- [ ] `tests/golden_save.rs` -- testes 30+30 vs 60 dias, save dourado e escrita atômica com falha injetada -- portões de CI.

**Acceptance Criteria:**
- Given um mundo em andamento, when `engine.save()` é chamado, then produz bytes `SaveHeader { format_version, app_version, pack_id, seed, content_hash }` + `SimState` em `postcard` comprimido com `lz4_flex`, com `content_hash = blake3(postcard(SimState))`, sem mudar o estado.
- Given um save carregado, when `load` termina, then log, nome de slot, timestamps, versão do app e índices/caches estão fora do `SimState` e foram reconstruídos em ordem de ID.
- Given um save, when o fluxo "simular 30 dias → salvar → carregar → simular mais 30" roda, then o hash final é igual ao de simular 60 dias direto.
- Given os tipos do `SimState`, when o teste de ida e volta em `postcard` roda, then cobre todos eles e nenhum usa `tag`/`untagged`/`flatten`/`skip_serializing_if`.
- Given um arquivo com `format_version` diferente, truncado, maior que o limite descomprimido ou com hash que não confere, when `load` é chamado, then devolve erro tipado (`thiserror`) com mensagem clara, sem pânico.
- Given o host CLI gravando um save, when o processo é morto no meio da gravação, then o arquivo anterior continua íntegro (temporário + `sync_all` + `rename`).
- Given o teste de save dourado (sessão fixa de `data/sample` → bytes e hash commitados), when o layout do `SimState` muda sem incrementar `format_version`, then o teste falha no CI.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O header vai sem compressão para permitir inspeção barata (tela de saves futura); o corpo usa `lz4_flex::compress_prepend_size`, e o tamanho prefixado é comparado com `LIMITE_DESCOMPRIMIDO` antes de descomprimir. O hash é calculado sobre o `postcard` descomprimido, nunca sobre os bytes comprimidos, para independer do compressor.

```rust
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SaveHeader {
    pub format_version: u32,
    pub app_version: String,
    pub pack_id: String,
    pub seed: u64,
    pub content_hash: [u8; 32],
}
pub fn decode(bytes: &[u8]) -> Result<SaveFile, SaveError>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-save` -- expected: ida e volta e todos os erros da matriz passam.
- `cargo test --test golden_save` -- expected: 30+30 igual a 60 dias e bytes/hash dourados conferem.
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings.

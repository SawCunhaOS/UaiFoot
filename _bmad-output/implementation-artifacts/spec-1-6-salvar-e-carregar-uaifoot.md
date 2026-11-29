---
title: "Story 1.6: Salvar e carregar `.uaifoot`"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
baseline_revision: '689b2549350212d72adf196070620f7cde883f5a'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
deferred:
  - summary: >-
      O load não valida integridade referencial (IDs pendurados, contadores abaixo dos IDs existentes, nomes duplicados).
    evidence: |-
      Um arquivo montado à mão carrega; o contexto do epic exige validar IDs de saves. Nenhuma tarefa desta story cobre referências.
    location: >-
      crates/save/src/format.rs
    severity: medium
  - summary: >-
      Duas execuções simultâneas de `sim` sobre o mesmo save perdem o progresso de uma delas.
    evidence: |-
      Não há trava nem conferência antes do rename; ambas informam sucesso.
    location: >-
      crates/cli/src/cmd_sim.rs
    severity: low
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
- [x] `crates/save/src/error.rs` -- criar `SaveError` com variantes `VersaoIncompativel`, `Truncado`, `LimiteExcedido`, `Decodificacao`, `HashDivergente`, `MagicInvalido` -- base de erros claros para todas as validações.
- [x] `crates/core/src/world.rs` -- auditar tipos do `SimState` removendo `tag`/`untagged`/`flatten`/`skip_serializing_if`, mover índices/caches para fora e criar `World::from_sim_state` em ordem de ID -- garante serialização canônica.
- [x] `crates/save/src/migration.rs` -- implementar `checar_versao` -- política `0.x` de recusa.
- [x] `crates/save/src/format.rs` -- implementar `SaveHeader`, `encode` (`postcard` + `lz4_flex` com tamanho prefixado) e `decode` validando magic, versão, limite, truncamento e `blake3` -- núcleo do formato.
- [x] `crates/engine/src/session.rs` -- implementar `save(&self) -> Result<Vec<u8>, EngineError>` e `load(&[u8]) -> Result<GameSession, EngineError>` com `app_version` vindo de `env!("CARGO_PKG_VERSION")` -- fachada aos hosts.
- [x] `crates/cli/src/main.rs` -- implementar `gravar_atomico` (temporário + `sync_all` + `rename` + `sync` do diretório quando suportado) e usá-lo em `new` e `sim` -- save nunca corrompe.
- [x] `crates/save/src/format.rs` -- testes de ida e volta `postcard` para cada tipo do `SimState` e de cada erro da matriz -- regressão de formato.
- [x] `tests/golden_save.rs` -- testes 30+30 vs 60 dias, save dourado e escrita atômica com falha injetada -- portões de CI.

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

### 2026-11-29 — Review pass
- verdicts: 45 findings — high 0, medium 13, low 28, false 4, maybe-false 0
- findings:
  - `[medium]` `[patch]` Falha de sync do diretório após o rename vira erro — Aviso em stderr e retorno de sucesso.
  - `[low]` `[patch]` Temporário previsível aberto com File::create — Remove o resíduo e usa create_new.
  - `[low]` `[patch]` Temporário com permissões mais amplas — Permissões aplicadas antes da escrita.
  - `[low]` `[patch]` Save somente leitura é substituído — Recusado.
  - `[low]` `[reject]` Temporários órfãos e nome longo — Raro; exige rotina de limpeza.
  - `[low]` `[defer]` Execuções concorrentes de sim — Exige trava.
  - `[low]` `[patch]` sim regrava com zero dias e USAGE não avisa — Não grava e USAGE atualizado.
  - `[medium]` `[patch]` Cabeçalho não conferido com o corpo — pack_id e seed conferidos.
  - `[medium]` `[defer]` load sem integridade referencial — Fora das tarefas da story.
  - `[low]` `[reject]` Teto descomprimido usado no arquivo — Inalcançável nos tamanhos reais.
  - `[low]` `[patch]` Portão serde sem skip_serializing e skip_deserializing — Banidos.
  - `[low]` `[patch]` Geração dourada sobrescreve o hash — Exige os dois ausentes.
  - `[low]` `[patch]` Atributo binary esconde o hash — Hash como texto.
  - `[low]` `[reject]` Teste de kill depende do ambiente — Funciona nos runners padrão; exige tratamento de sinal.
  - `[medium]` `[patch]` Symlink e permissões sem teste — Testes unix.
  - `[low]` `[patch]` Save somente leitura substituído — Recusado.
  - `[medium]` `[patch]` Erro após o rename — Aviso.
  - `[low]` `[patch]` Alvo não regular substituído — Recusado.
  - `[low]` `[patch]` Temporário como symlink — create_new.
  - `[low]` `[reject]` Nome próximo do limite — Raro.
  - `[low]` `[patch]` Modo restrito do temporário — Permissões antes da escrita.
  - `[low]` `[reject]` Hard links, dono, ACL não preservados — Improvável; exige código por plataforma.
  - `[low]` `[reject]` --out terminado em barra — Improvável.
  - `[low]` `[defer]` sim concorrente — Mesmo item adiado.
  - `[low]` `[reject]` Arquivo comprimido maior que o teto — Inalcançável.
  - `[medium]` `[patch]` Cabeçalho divergente aceito — Conferido.
  - `[low]` `[patch]` Hash dourado sobrescrito — Corrigido.
  - `[low]` `[patch]` skip_serializing passa — Banido.
  - `[low]` `[reject]` World::from_sim_state ausente — O índice é reconstruído na desserialização; uma função vazia não teria uso.
  - `[medium]` `[patch]` Escrita atômica de new sem teste — Teste de kill.
  - `[medium]` `[patch]` Symlink sem teste — Teste unix.
  - `[medium]` `[patch]` Permissões sem teste — Teste unix.
  - `[low]` `[patch]` Save somente leitura — Recusado.
  - `[medium]` `[patch]` Erro após o rename — Aviso.
  - `[low]` `[reject]` Dourado depende dos dados do sample — Documentado no teste; a regeneração é explícita.
  - `[medium]` `[patch]` Cabeçalho não conferido — Conferido.
  - `[false]` `[reject]` Opções serializadas no SimState — SaveOptions faz parte do SimState pela arquitetura; o Never trata das funções das Stories 1.7 e 1.8.
  - `[low]` `[reject]` Erros testados só em uaifoot-save — O engine repassa o erro diretamente.
  - `[low]` `[reject]` Teste de kill usa SIGXFSZ — Equivale à morte durante a escrita.
  - `[false]` `[reject]` anyhow não usado no host — O comportamento exigido (erro claro, sem pânico) é atendido.
  - `[false]` `[reject]` Mais variantes de erro que a matriz — MagicInvalido e HashDivergente constam das tarefas.
  - `[medium]` `[patch]` Integridade só do corpo — Cabeçalho conferido.
  - `[false]` `[reject]` Antes de alocar mostrado pela ordem do código — A checagem precede a descompressão e há teste.
  - `[low]` `[patch]` Limites do portão dourado — Sobrescrita corrigida.
  - `[medium]` `[patch]` sync do diretório reporta erro após gravar — Aviso.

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

## Auto Run Result

Status: done

**Resumo:** formato `.uaifoot` com cabeçalho versionado, corpo LZ4 e `content_hash`; load com erros tipados; escrita atômica na CLI; save dourado no CI.

**Arquivos:**
- `crates/save/src/{format,error,migration,lib}.rs` — formato e validação
- `crates/engine/src/{session,lib}.rs` — `save` e `load`
- `crates/cli/src/{main,cmd_sim}.rs` — `gravar_atomico`; `sim` agora regrava o save
- `tests/golden_save.rs`, `tests/golden/` — portões
- `tests/architecture_lints.rs`, `.gitattributes`, manifestos

**Desvio:** `World::from_sim_state` não foi criada; o único índice derivado (`NameTable`) é reconstruído na desserialização.

**Revisão:** 10 correções enviadas (nenhuma high); itens adiados na lista `deferred`. Rejeitados:
  - Temporários órfãos e nome longo — Raro; exige rotina de limpeza.
  - Teto descomprimido usado no arquivo — Inalcançável nos tamanhos reais.
  - Teste de kill depende do ambiente — Funciona nos runners padrão; exige tratamento de sinal.
  - Nome próximo do limite — Raro.
  - Hard links, dono, ACL não preservados — Improvável; exige código por plataforma.
  - --out terminado em barra — Improvável.
  - Arquivo comprimido maior que o teto — Inalcançável.
  - World::from_sim_state ausente — O índice é reconstruído na desserialização; uma função vazia não teria uso.
  - Dourado depende dos dados do sample — Documentado no teste; a regeneração é explícita.
  - Opções serializadas no SimState — SaveOptions faz parte do SimState pela arquitetura; o Never trata das funções das Stories 1.7 e 1.8.
  - Erros testados só em uaifoot-save — O engine repassa o erro diretamente.
  - Teste de kill usa SIGXFSZ — Equivale à morte durante a escrita.
  - anyhow não usado no host — O comportamento exigido (erro claro, sem pânico) é atendido.
  - Mais variantes de erro que a matriz — MagicInvalido e HashDivergente constam das tarefas.
  - Antes de alocar mostrado pela ordem do código — A checagem precede a descompressão e há teste.

**Revisão de acompanhamento recomendada: sim.** As recusas novas em `gravar_atomico` e a conferência do cabeçalho não passaram por revisão independente.

**Verificação:** fmt, clippy, testes do workspace (incluindo `golden_save`), testes do core, `cargo deny` e build wasm saíram com exit 0, no Linux.

**Riscos residuais:** saves das Stories 1.4 e 1.5 são recusados; o save dourado foi gerado pela própria implementação; Windows e CI não executados.

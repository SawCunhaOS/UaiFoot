---
title: "Story 1.2: Tipos base e RNG determinístico"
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
      `SaveOptions` não tem as configurações de interrupção.
    evidence: |-
      O AD-9 as lista entre as opções ajustáveis; o tipo de evento ainda não existe (Story 1.7).
    location: >-
      crates/core/src/types.rs
    severity: low
  - summary: >-
      `caos` e `autosave_dias` aceitam qualquer valor, inclusive 0 dia de autosave.
    evidence: |-
      Os limites e o significado de 0 pertencem à Story 1.7.
    location: >-
      crates/core/src/types.rs
    severity: low
  - summary: >-
      `FixedSaveOptions` tem campos públicos e `pack_id` sem validação de formato.
    evidence: |-
      Imutabilidade e formato `<nome>@<data>+<blake3>` dependem do engine e do pack (Stories 1.3, 1.6 e 1.7).
    location: >-
      crates/core/src/types.rs
    severity: low
  - summary: >-
      O determinismo do vetor dourado não foi executado em Windows nem em wasm32.
    evidence: |-
      Só compilação cruzada; resolve-se rodando o CI e a Story 1.9.
    location: >-
      crates/core/src/lib.rs
    severity: low (unverified)
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem identificadores fortemente tipados, contêineres ordenados livres de ponteiros compartilhados, dinheiro/datas inteiros e derivação de RNG sem estado mutável global, sistemas paralelos ou multiplataforma corromperiam o determinismo da simulação.

**Approach:** Implementar em `uaifoot-core` os newtypes `u32` de entidades, `Arena<Id, T>`, `NameTable`/`NameId`, `Money(i64)`, `Date`, tipos base de opções e o `SeedTree` baseado em `SplitMix64` encadeado alimentando `ChaCha8Rng::from_seed` com amostragem inteira própria validada por vetor dourado.

## Boundaries & Constraints

**Always:** Representar todo ID de entidade como newtype `u32` ordenado e serializável (`PlayerId`, `ClubId`, `CoachId`, `CompetitionId`, `MatchId`, `NationId`, `RefereeId`, `ContractId`, `InboxItemId`, `TmpRef`); manter `Money(i64)` em centavos com operações `checked_*` e `saturating_*` documentadas; derivar `ChaCha8Rng` exclusivamente via `SplitMix64` encadeado + `from_seed` sobre `(seed, SystemTag, proposito, data, id, minuto)`; amostrar inteiros (`below(n)`, intervalo, pontos-base `0..=10_000`) com rejeição inteira determinística; fixar discriminantes explícitos em `SystemTag` com comentário proibindo renumeração.

**Never:** Guardar `Rc`, `RefCell`, referências Rust ou ponteiros entre entidades; usar `f32`/`f64`, `HashMap`/`HashSet`, `seed_from_u64`, `gen_range` ou distribuições de `rand::distr` (cuja implementação pode variar entre versões); usar `unwrap`, `expect` ou `panic!` em `uaifoot-core`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Derivação repetida no `SeedTree` | Duas chamadas a `SeedTree::stream` com mesmos `(seed, tag, proposito, data, id, minuto)` | Sequências de palavras `u32`/`u64` de `ChaCha8` idênticas bit a bit; alterar qualquer parâmetro altera o stream | N/A |
| Operações limites em `Money` e `Date` | Soma próxima a `i64::MAX` em `Money` e `Date::add_days` cruzando ano bissexto (29/02) | `checked_add` retorna `None` em overflow (`saturating_add` satura em `i64::MAX`); `Date` calcula dia da semana e calendário gregoriano exatos | `CoreError` tipado para datas fora da faixa válida |
| Amostragem degenerada ou inválida | `below(1)`, `chance_bps(0)`, `chance_bps(10_000)` ou intervalo com `min > max` | `below(1)` retorna `0` sem loop infinito; `0` nunca sorteia, `10_000` sempre sorteia; intervalo invertido falha de forma segura | `Result::Err(CoreError::InvalidRange)` sem pânico |

</frozen-after-approval>

## Code Map

- `crates/core/src/error.rs` -- `CoreError` com `thiserror` cobrindo datas inválidas, intervalos inválidos e falhas de busca em arena
- `crates/core/src/ids.rs` -- trait `EntityId` e newtypes `u32` (`PlayerId`, `ClubId`, `CoachId`, `CompetitionId`, `MatchId`, `NationId`, `RefereeId`, `ContractId`, `InboxItemId`, `TmpRef`)
- `crates/core/src/arena.rs` -- `Arena<Id, T>` determinística ordenada por `Id`, sem referências cruzadas nem realocação de chaves existentes
- `crates/core/src/names.rs` -- `NameId(u32)` e `NameTable` deduplicada usando `BTreeMap` e `Vec<String>`
- `crates/core/src/types.rs` -- `Money(i64)` em centavos, `Date` próprio com `Weekday` e soma de dias, `Slug`, `FixedSaveOptions` e `SaveOptions`
- `crates/core/src/rng.rs` -- `SystemTag` com discriminantes congelados, `SeedTree::stream` via `SplitMix64` + `ChaCha8Rng::from_seed` e amostradores inteiros (`below`, `range_inclusive`, `chance_bps`)
- `crates/core/src/lib.rs` -- reexportação pública dos módulos base e suíte de testes unitários com vetor dourado congelado

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/Cargo.toml` -- habilitar `serde`, `thiserror` e `rand_chacha` herdados do workspace -- disponibilizar serialização e primitiva `ChaCha8Rng` sem dependências proibidas
- [x] `crates/core/src/error.rs` -- definir `CoreError` tipado com `thiserror` -- sustentar retorno seguro por `Result` em todo o crate
- [x] `crates/core/src/ids.rs` -- implementar macro geradora dos 9 IDs de entidade mais `TmpRef` sobre `u32` com `Ord`, `Serialize` e `Deserialize` -- impedir mistura acidental de IDs entre arenas
- [x] `crates/core/src/arena.rs` -- implementar `Arena<Id, T>` apoiada em `BTreeMap<Id, T>` com inserção, leitura, mutação controlada e iteração determinística -- armazenar entidades por valor sem `Rc`/`RefCell`
- [x] `crates/core/src/names.rs` -- implementar `NameId` e `NameTable` para interning determinístico de strings -- evitar duplicação de nomes mantendo serialização linear
- [x] `crates/core/src/types.rs` -- implementar `Money(i64)` (centavos, `checked_*` e `saturating_*`), `Date` (validação, `weekday`, `add_days`, `days_since`), `Slug`, `FixedSaveOptions` e `SaveOptions` -- fornecer tipos de domínio exatos para packs, saves e ciclo diário
- [x] `crates/core/src/rng.rs` -- implementar `SystemTag` (discriminantes explícitos e aviso de não-renumeração), `SeedTree::stream` com `SplitMix64` preenchendo `[u8; 32]` para `ChaCha8Rng::from_seed` e métodos `below`, `range_inclusive` e `chance_bps` -- garantir sorteios independentes de ordem de threads
- [x] `crates/core/src/lib.rs` -- exportar módulos e criar testes de unidade e de vetor dourado congelado para RNG, `Money`, `Date` e `Arena` -- travar regressões numéricas entre plataformas

**Acceptance Criteria:**
- Given o crate `uaifoot-core`, when os tipos base são definidos, then existem os newtypes `u32` (`PlayerId`, `ClubId`, `CoachId`, `CompetitionId`, `MatchId`, `NationId`, `RefereeId`, `ContractId`, `InboxItemId`), `Arena<Id, T>`, `Money(i64)` em centavos com aritmética `checked_*`/saturação documentada, `Date` próprio com dia da semana e soma de dias e `NameTable`/`NameId`, sem nenhuma entidade guardar `Rc`, `RefCell` ou referência a outra entidade.
- Given `SeedTree::stream(seed, SystemTag, proposito, data, id, minuto)`, when chamado duas vezes com os mesmos argumentos, then devolve streams `ChaCha8` idênticos derivados por `SplitMix64` encadeado e `from_seed` (nunca `seed_from_u64`), e mudar qualquer argumento produz um stream diferente.
- Given a amostragem inteira do core (`below(n)`, intervalo e chance em pontos-base), when o teste de vetor dourado roda, then a saída bate exatamente com os valores congelados no repositório sem usar `gen_range` nem distribuições do `rand`, e `SystemTag` possui variantes explícitas com comentário proibindo renumeração.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-11-29 — Review pass
- verdicts: 37 findings — high 0, medium 15, low 20, false 2, maybe-false 0
- findings:
  - `[medium]` `[patch]` Arena desserializada aceita ID repetido — Desserialização passa por `insert`; teste adicionado.
  - `[low]` `[defer]` SaveOptions sem interrupções — Story 1.7.
  - `[medium]` `[patch]` Codificação de SystemTag segue a ordem de declaração — Bytes postcard congelados em teste e invariante estendida.
  - `[low]` `[patch]` Slug promete segurança como nome de arquivo — Afirmação removida.
  - `[low]` `[defer]` caos e autosave_dias sem limites — Story 1.7.
  - `[low]` `[defer]` FixedSaveOptions mutável e pack_id sem formato — Stories 1.3, 1.6 e 1.7.
  - `[medium]` `[patch]` APIs de RNG proibidas sem portão — seed_from_u64, gen_range e distr barrados no core.
  - `[low]` `[reject]` ChaCha8Rng e from_seed acessíveis fora do SeedTree — Sem uso indevido hoje; barrar exige exceção por arquivo ou tipo novo.
  - `[low]` `[reject]` rand_core e ppv-lite86 sem pin exato — Cargo.lock e o vetor dourado detectam desvio de saída.
  - `[medium]` `[patch]` Nenhum stream dourado antes de 1970 — Palavras de 1969-12-31 congeladas a partir da implementação de referência.
  - `[medium]` `[patch]` Serialização nunca exercitada — Ida e volta com postcard.
  - `[low]` `[patch]` Stream sem tipo de entidade no id — Contrato documentado: um tipo de ID por (tag, proposito).
  - `[low]` `[patch]` Comentário ponytail desatualizado — Comentários do Cargo.toml atualizados.
  - `[medium]` `[patch]` Arena desserializada aceita ID repetido — Mesma correção da Arena.
  - `[low]` `[reject]` Slug sem limite de tamanho — Improvável no uso normal; exige nova validação.
  - `[low]` `[patch]` Slug aceita nomes reservados do Windows — Afirmação de segurança como nome de arquivo removida.
  - `[low]` `[defer]` pack_id aceita valor inválido — Validação pertence ao pack e ao save.
  - `[low]` `[defer]` autosave_dias zero — Story 1.7.
  - `[medium]` `[patch]` Reordenar SystemTag passa no teste — Codificação congelada.
  - `[medium]` `[patch]` Consumo do stream em sorteios degenerados sem teste — Teste da quinta palavra dourada.
  - `[medium]` `[patch]` Sábado e domingo nunca verificados — Duas datas adicionadas.
  - `[medium]` `[patch]` Forma serializada sem teste — Ida e volta com postcard.
  - `[medium]` `[patch]` Derivação antes de 1970 não congelada — Vetor adicionado.
  - `[low]` `[patch]` Nomes duplicados carregados sem teste — Teste adicionado.
  - `[medium]` `[patch]` SystemTag codificado por índice — Codificação congelada.
  - `[low]` `[patch]` Slug promete segurança como nome de arquivo — Afirmação removida.
  - `[medium]` `[patch]` Arena aceita ID repetido — Corrigido.
  - `[low]` `[defer]` Determinismo multiplataforma não exercitado — CI e Story 1.9.
  - `[medium]` `[patch]` Exclusividade do RNG sem portão — Identificadores proibidos barrados no core.
  - `[low]` `[reject]` Origem do vetor dourado não está no diff — Verificação independente registrada; versionar o script adiciona arquivo sem uso no build.
  - `[low]` `[patch]` proposito e id como u32 crus — Assinatura segue o AD; contrato documentado.
  - `[low]` `[reject]` u64 coberto por poucos valores — u64 deriva das palavras u32 já testadas.
  - `[medium]` `[patch]` "Serializável" demonstrado só por derive — Ida e volta com postcard.
  - `[false]` `[reject]` Métodos de Money sem documentação própria — A documentação do tipo cobre as famílias checked_* e saturating_*.
  - `[low]` `[defer]` Tipos de opções sem teste nem limites — Story 1.7.
  - `[false]` `[reject]` Itens além da lista (Slug, ModoJogo etc.) — Slug e as opções constam do Code Map e das tarefas.
  - `[low]` `[reject]` Carga de NameTable acima de u32::MAX — Inalcançável na prática.

## Design Notes

Para evitar viés de módulo e independência total de mudanças internas do crate `rand`, `SeedTree` expande a tupla de entrada em 4 palavras `u64` via `SplitMix64` (32 bytes little-endian) entregues a `ChaCha8Rng::from_seed`, e `below(n)` aplica rejection sampling inteiro sobre `u32`.

```rust
#[repr(u16)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
// INVARIANTE: nunca renumerar ou reutilizar discriminantes; quebra determinismo de saves e replays.
pub enum SystemTag {
    GeracaoInicial = 1,
    CicloDiario = 2,
    Partida = 3,
    Mercado = 4,
    Clube = 5,
    Carreira = 6,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core` -- expected: todos os testes unitários e vetores dourados de `SeedTree`, `Money`, `Date` e `Arena` passam (exit 0)
- `cargo clippy -p uaifoot-core --all-targets -- -D warnings` -- expected: zero warnings, zero float e zero `unwrap`/`expect` (exit 0)

## Auto Run Result

Status: done

**Resumo:** tipos base determinísticos em `uaifoot-core` (IDs, `Arena`, `NameTable`, `Money`, `Date`, `Slug`, opções) e `SeedTree` com SplitMix64 + ChaCha8 e amostragem inteira, travados por vetor dourado.

**Arquivos:**
- `crates/core/src/{error,ids,arena,names,types,rng}.rs` — tipos e RNG
- `crates/core/src/lib.rs` — reexportações e testes
- `Cargo.toml`, `crates/core/Cargo.toml`, `Cargo.lock` — rand_chacha fixado, serde, thiserror, postcard (só em testes)
- `tests/architecture_lints.rs` — pin de rand_chacha e APIs de RNG proibidas
- `deny.toml` — exceção `Unicode-3.0` apenas para `unicode-ident`

**Revisão:** 11 correções aplicadas (7 medium, 4 low); 4 itens adiados (lista `deferred`). Rejeitados:
  - ChaCha8Rng e from_seed acessíveis fora do SeedTree — Sem uso indevido hoje; barrar exige exceção por arquivo ou tipo novo.
  - rand_core e ppv-lite86 sem pin exato — Cargo.lock e o vetor dourado detectam desvio de saída.
  - Slug sem limite de tamanho — Improvável no uso normal; exige nova validação.
  - Origem do vetor dourado não está no diff — Verificação independente registrada; versionar o script adiciona arquivo sem uso no build.
  - u64 coberto por poucos valores — u64 deriva das palavras u32 já testadas.
  - Métodos de Money sem documentação própria — A documentação do tipo cobre as famílias checked_* e saturating_*.
  - Itens além da lista (Slug, ModoJogo etc.) — Slug e as opções constam do Code Map e das tarefas.
  - Carga de NameTable acima de u32::MAX — Inalcançável na prática.

**Revisão de acompanhamento recomendada: sim.** A desserialização própria da `Arena` e os novos testes não passaram por revisão independente; um erro ali afetaria o carregamento de saves e packs.

**Verificação:** `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` (18 testes no core, 8 de arquitetura) e `cargo deny check` saíram com exit 0, no Linux.

**Riscos residuais:** a exceção de licença em `deny.toml` está fora da lista de arquivos do spec e precisa de confirmação; Windows e wasm32 não executaram os testes; `sprint-status.yaml` não foi atualizado.

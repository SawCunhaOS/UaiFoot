---
title: 'Leis do Jogo por RuleSet (correção da Story 2.2)'
type: 'refactor'
created: '2026-11-30'
status: 'done'
baseline_revision: 'd5ba09d8f5deed77cb507ea72dec878039fc0c22'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
warnings: []
deferred:
  - summary: >-
      Amistosos de seleção não têm competição, então não há como obter as Leis deles.
    evidence: |-
      `World::leis` exige um `CompetitionId` e não há fallback global; a spec 5-2 prevê amistosos com "`LawsDef` padrão". Decidir na Story 5.2, por exemplo com uma competição de amistosos.
    location: >-
      _bmad-output/implementation-artifacts/spec-5-2-competicoes-de-selecoes-e-datas-fifa.md
    severity: low
  - summary: >-
      A AD-7 e o critério da Story 2.2 dizem que a disponibilidade do VAR vem do `RuleSet`, mas ela está na `CompetitionDef`.
    evidence: |-
      A decisão desta correção mantém as flags por competição; falta alinhar o texto da arquitetura.
    location: >-
      _bmad-output/planning-artifacts/architecture
    severity: low
---

<intent-contract>

## Intent

**Problem:** A Story 2.2 deixou uma única `LawsDef` por mundo (`World.leis`, `regras/leis.ron`), então competições não podem ter regras diferentes, contra a AD-7 ("As Leis e os limites ficam em `RuleSet`") e contra a decisão do usuário de que cada competição tem suas próprias regras.

**Approach:** Mover a `LawsDef` para o campo `leis` do `RuleSet` (`regras/<id>.ron`), de modo que cada competição use as Leis do conjunto apontado por seu campo `regras`, resolvidas por uma consulta no core.

## Boundaries & Constraints

**Always:** Cada `RuleSet` declara suas Leis completas (campo obrigatório) e `pack validate` confere as faixas de cada um, apontando arquivo e campo. As flags de VAR por competição (`var_disponivel`, `var_padrao_ativo`, `impedimento_semiautomatico`, `var_revisa_escanteio`) continuam na `CompetitionDef`. `var_revisa_escanteio` exige `Escanteio` nos lances revisáveis das Leis do conjunto daquela competição. O `World` continua autossuficiente. Mudança de formato: incrementar `SCHEMA_VERSION` do pack e `FORMAT_VERSION` do save, com novo save dourado.

**Never:** Manter `World.leis`, `regras/leis.ron` ou um fallback global de Leis; mover ou alterar `regras/jogadores.ron`; mudar faixas aceitas, semântica do VAR ou escalação de árbitros; criar herança ou mesclagem entre conjuntos de regras.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Competições com Leis diferentes | Pack com dois `RuleSet` (ex.: 5 e 3 trocas) e uma competição apontando cada um | A consulta devolve, para cada competição, as Leis do seu conjunto | N/A |
| Competição inexistente ou conjunto ausente no `World` | `CompetitionId` desconhecido, ou `def.regras` sem conjunto carregado | A consulta falha sem pânico | `CoreError::NotFound` |
| Leis fora de faixa em um dos conjuntos | `regras/<id>.ron` com `min_jogadores_em_campo: 6` | Pack recusado apontando aquele arquivo e o campo | `PackError::InvalidLaws` |
| Conjunto sem Leis | `regras/<id>.ron` sem o campo `leis` | Pack recusado apontando o arquivo | `PackError` de leitura |
| Escanteio por conjunto | Competição com `var_revisa_escanteio: true` cujo conjunto não lista `Escanteio`, mesmo que outro liste | Pack recusado apontando a competição | `PackError::InvalidLaws` |

</intent-contract>

## Code Map

- `crates/rules/src/lib.rs` -- `RuleSet` (linha 25) ganha `leis: LawsDef`.
- `crates/rules/src/laws.rs` -- doc do módulo ainda diz `regras/leis.ron`, "validas para o mundo inteiro".
- `crates/core/src/world.rs` -- remover `World.leis` (linha 52) e ajustar import.
- `crates/core/src/entities/referee.rs` -- `var_efetivo` mostra o padrão de consulta por `CompetitionId`; a nova consulta de Leis fica no core (em `world.rs`), reexportada em `lib.rs` se for função livre.
- `crates/core/src/error.rs` -- reutilizar `CoreError::NotFound { kind, id }`.
- `crates/pack/src/loader.rs` -- remover `Pack.leis` (linhas 28, 160, 336).
- `crates/pack/src/validate.rs` -- `LAWS_PATH` (linha 20), leitura (86, 141), `check_laws` (279, hoje com caminho fixo) passa a rodar por conjunto; `check_competition_var` (por volta de 377) usa as Leis de `r.regras[competicao.regras]`, depois de `check_references`.
- `crates/pack/src/manifest.rs` -- `SCHEMA_VERSION` passa de 3 para 4.
- `crates/save/src/format.rs` -- `FORMAT_VERSION` passa de 5 para 6; fixture de round-trip (linhas 283, 427).
- `data/sample/regras/leis.ron` -- remover; o conteúdo vai para `data/sample/regras/padrao.ron`.
- `crates/engine/src/lib.rs` (linha 232), `crates/pack/tests/pack.rs` (linhas 798, 922), `tests/determinism.rs`, `tests/golden_save.rs`, `tests/golden/` -- testes que leem `world.leis` ou editam `leis.ron`.
- `_bmad-output/implementation-artifacts/spec-2-{4,10}-*.md` -- citam `LawsDef` no `World` ou `regras/leis.ron`.

## Tasks & Acceptance

**Execution:**
- [x] `crates/rules/src/{lib.rs,laws.rs}` -- campo `leis` no `RuleSet` e docs corrigidos -- AD-7.
- [x] `crates/core/src/{world.rs,lib.rs}` -- remover `World.leis` e expor a consulta das Leis por `CompetitionId` -- ponto único para as Stories 2.3 a 2.5.
- [x] `crates/pack/src/{validate.rs,loader.rs,manifest.rs}` -- validar Leis por conjunto, remover `regras/leis.ron`, schema 4.
- [x] `crates/save/src/format.rs` e `tests/golden/` -- save 6 e novo dourado.
- [x] `data/sample/regras/{padrao.ron,leis.ron}` -- mover as Leis para `padrao.ron`.
- [x] `crates/pack/tests/pack.rs`, `crates/engine/src/lib.rs`, `tests/determinism.rs`, `tests/golden_save.rs` -- adaptar os testes e cobrir cada linha da matriz.
- [x] `_bmad-output/implementation-artifacts/spec-2-4-*.md` e `spec-2-10-*.md` -- fora do bloco congelado, registrar em Design Notes/Code Map que as Leis vêm do `RuleSet` da competição.

**Acceptance Criteria:**
- Given o pack de exemplo, when `uaifoot pack validate data/sample` roda, then sai com código 0 sem existir `regras/leis.ron`.
- Given um mundo criado de um pack, when as Leis de uma competição são consultadas, then vêm do `RuleSet` apontado pela sua `CompetitionDef`.

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 18 findings — high 0, medium 2, low 12, false 4, maybe-false 0
- findings:
  - `[medium]` `[patch]` validação por conjunto só testada no primeiro — caso fora de faixa em `padrao.ron` com `curto.ron` válido.
  - `[low]` `[reject]` erro de conjunto ausente mostra o id da competição — o spec prescreve `NotFound`; variante nova amplia a API e o caso é inalcançável por pack válido.
  - `[low]` `[reject]` `load` não confere o vínculo competição→conjunto — só com save forjado; exige nova guarda.
  - `[false]` `[reject]` spec 2-4 se contradiz — a `LawsDef` continua dentro do `World`, em `regras[..].leis`; a nota só nega a global.
  - `[low]` `[defer]` amistosos sem competição ficam sem Leis — registrado em `deferred`.
  - `[low]` `[patch]` spec 2-2 original desatualizada — linha apontando a spec que a substitui.
  - `[low]` `[patch]` spec 2-10 aponta calibragem para os dados — caminho removido do Code Map.
  - `[low]` `[reject]` `regras/leis.ron` remanescente sem teste — formato nunca distribuído; o erro de leitura aponta o arquivo.
  - `[low]` `[patch]` checagem de Escanteio aceita conjunto ausente — condição invertida para falhar fechada.
  - `[medium]` `[patch]` só o primeiro conjunto é exercitado — mesmo patch do primeiro item.
  - `[low]` `[reject]` mensagem 'RuleSet 1 nao encontrado' — prescrita pelo spec e comentada no código.
  - `[false]` `[reject]` uso das Leis só na consulta e na validação — ainda não há motor de partida (Story 2.3).
  - `[false]` `[reject]` dados de exemplo não diferem por competição — o intent pede a capacidade, coberta por teste.
  - `[low]` `[reject]` sem round-trip de save com dois conjuntos — serialização genérica já coberta.
  - `[false]` `[reject]` formatos antigos recusados — o spec pede os dois incrementos.
  - `[low]` `[defer]` texto da AD-7 sobre disponibilidade do VAR — registrado em `deferred`.
  - `[low]` `[patch]` documentação desatualizada nas specs — notas adicionadas.
  - `[low]` `[reject]` `NotFound` carrega o id da competição — mesma razão.

## Design Notes

A competição já aponta um conjunto (`regras: "padrao"`); basta resolver por ele:

```rust
let def = &world.competicoes.get(comp)?.def;
let leis = &world.regras.get(&def.regras).ok_or(CoreError::NotFound { kind: "RuleSet", id: comp.0 })?.leis;
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- pack validate data/sample` -- expected: código 0
- `cargo test --workspace` -- expected: todos passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos

## Auto Run Result

Status: done

**Resumo:** as Leis saíram do `World` global e passaram a ser o campo `leis` de cada `RuleSet`. `World::leis(competição)` devolve as do conjunto que a competição aponta em `regras:`.

**Arquivos alterados:**
- `crates/rules/src/{lib.rs, laws.rs}` — `RuleSet.leis`.
- `crates/core/src/world.rs` — consulta `World::leis`.
- `crates/pack/src/{validate.rs, loader.rs, manifest.rs}`, `tests/pack.rs` — validação por conjunto, schema 4.
- `crates/save/src/format.rs`, `tests/golden/save-v6.*` — save 6.
- `data/sample/` — Leis em `regras/padrao.ron`; `regras/leis.ron` removido.
- `crates/engine/src/lib.rs`, `tests/determinism.rs` — testes.
- specs 2-2, 2-4 e 2-10 — notas sobre o novo desenho.

**Revisão:** 18 achados. Corrigidos: 1 medium (validação do segundo conjunto sem teste) e 4 low (Escanteio falha fechado; três notas em specs). Adiados: 2 (Leis em amistosos; texto da AD-7 sobre o VAR). Rejeitados e motivos no Review Triage Log.

**Revisão de acompanhamento recomendada:** não.

**Verificação (Linux):** `fmt`, `clippy` (workspace, `uaifoot-core` e wasm), `cargo test --workspace` (134 passaram), `cargo deny check`, `pack validate data/sample` e testes wasm no Firefox headless passaram, com o hash `75208af81f7848801cd06d773618173be89729101cca356742330722716a2812`.

**Mudanças de formato:** schema do pack 4 e save 6.

**Riscos residuais:** o pack de exemplo tem um só conjunto, então as duas competições seguem as mesmas Leis. Chrome, Windows e o workflow no GitHub não rodaram.


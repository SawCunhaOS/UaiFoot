---
title: "Story 5.6: Progresso rumo à seleção-alvo e jornada UJ-4"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-5-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O jogador escolhe uma seleção-alvo na criação do save, mas ainda não dispõe de projeção consolidada comparando sua reputação à exigida nem de validação ponta a ponta da jornada UJ-4 no núcleo determinístico.

**Approach:** Expor `ViewRequest::ProgressoSelecao` em `crates/engine/src/views/national.rs` com DTOs tipados via `specta` e implementar o roteiro determinístico da jornada UJ-4 em `tests/uj_core.rs` exercitando `5.1`–`5.5`.

## Boundaries & Constraints

**Always:** Manter leitura pura de `&World` na view sem mutação nem I/O; serializar DTOs em JSON `camelCase` (`type`/`data`) sincronizados com `app/ui/src/bindings.ts` via `specta`; usar aritmética inteira e coleções ordenadas (`BTreeMap`/`Vec` ordenado por `NationId`/reputação); garantir bit-determinismo do teste UJ-4 entre Windows, Linux e WebAssembly.

**Never:** Criar novas telas React neste épico (as telas de Seleção pertencem ao Épico 8); calcular reputação em ponto flutuante; introduzir estado oculto fora de `World`; usar `HashMap`, `HashSet`, `Instant` ou `unwrap()` fora de testes.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Progresso normal | `ViewRequest::ProgressoSelecao` com seleção-alvo ocupada | Retorna alvo, reputação atual × exigida, ocupante, prazo e seleções observadoras ordenadas | N/A |
| Seleção-alvo vaga ou assumida | Cargo da seleção-alvo sem técnico ou ocupado pelo usuário | Indica status vago (`ocupante: null`) ou assumido pelo usuário mantendo observadoras | N/A |
| Técnico sem seleções observadoras | Reputação inicial abaixo do limiar de todas as seleções | Lista `observadoras` vazia e `faltante` positivo até atingir o piso exigido | N/A |
| Jornada UJ-4 completa | Roteiro em `tests/uj_core.rs` com seed fixa e pack `data/sample/` | Reputação sobe, convite menor chega e é aceito, convocação ocorre na data FIFA e auxiliar assume conflito com hash estável | Erro de sessão se comando inválido |
| Técnico do usuário ausente | `World` sem `CoachId` humano configurado | Retorna erro tipado de consulta sem pânico | `EngineError::InvalidState` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/national.rs` -- implementa consulta pura para `ViewRequest::ProgressoSelecao` e montagem do `ProgressoSelecaoDto`
- `crates/engine/src/dto.rs` -- registra `ProgressoSelecaoDto` e `SelecaoObservadoraDto` com `serde(rename_all = "camelCase")` e `specta::Type`
- `crates/core/src/national/appointment.rs` -- reutiliza cálculo de reputação exigida, status do cargo e filtro de seleções observando o técnico
- `crates/rules/src/career_rules.rs` -- fornece limiares de reputação por força da nação e janela de observação
- `app/ui/src/bindings.ts` -- atualizado pelo gerador `specta` via `uaifoot` CLI
- `tests/uj_core.rs` -- adiciona teste de integração determinístico da jornada UJ-4 com verificação de hash final

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/dto.rs` -- definir `ProgressoSelecaoDto`, `OcupacaoCargoDto` e `SelecaoObservadoraDto` derivados de `Serialize` e `specta::Type` -- garantir contrato JSON único entre engine e UI
- [ ] `crates/engine/src/views/national.rs` -- atender `ViewRequest::ProgressoSelecao` lendo `&World`, `Nation`, `Coach`, `Contract` e regras de `appointment.rs` -- entregar projeção pura e determinística sem mutar estado
- [ ] `app/ui/src/bindings.ts` -- regenerar bindings TypeScript via comando `bindings` do `crates/cli` -- manter paridade de tipos com o `specta`
- [ ] `tests/uj_core.rs` -- implementar roteiro completo UJ-4 (subida de reputação, convite menor, aceite, convocação em data FIFA e `Delegacao` ao auxiliar em conflito) com dupla execução e comparação de hash `blake3` -- validar integração `5.1`–`5.5` e bit-determinismo

**Acceptance Criteria:**
- Given `ViewRequest::ProgressoSelecao`, when a UI ou cliente solicita o painel, then recebe a seleção-alvo configurada no save, reputação atual × exigida, situação do cargo (ocupado ou vago e prazo contratual até quando) e lista ordenada das seleções que observam o técnico com a reputação exigida por cada uma.
- Given um roteiro determinístico de comandos em `tests/uj_core.rs`, when o teste UJ-4 executa sobre `data/sample/`, then a reputação do técnico sobe, chega convite de uma seleção menor na Caixa de entrada, o usuário aceita, convoca na data FIFA, o auxiliar assume o clube no conflito de agenda e duas execuções com a mesma seed produzem hash final idêntico.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A view `ProgressoSelecao` consolida dados já mantidos por `Coach` (seleção-alvo fixa e reputação inteira), `Contract` (empregador `Selecao(NationId)` e data de término) e `appointment.rs` (reputação mínima por força e critério de observação por proximidade ou nacionalidade), ordenando observadoras por `(reputacao_exigida, nation_id)` para saída determinística.

```rust
#[derive(Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProgressoSelecaoDto {
    pub alvo: NationRefDto,
    pub reputacao_atual: u16,
    pub reputacao_exigida: u16,
    pub cargo_ocupado: bool,
    pub ocupado_ate: Option<DateDto>,
    pub observadoras: Vec<SelecaoObservadoraDto>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine national` -- expected: testes unitários dos DTOs e da view `ProgressoSelecao` passam sem warnings
- `cargo test --test uj_core uj_4` -- expected: jornada UJ-4 executa do início ao conflito de agenda com hash `blake3` idêntico entre execuções
- `cargo run -p uaifoot-cli -- bindings --check` -- expected: `app/ui/src/bindings.ts` sincronizado sem diff

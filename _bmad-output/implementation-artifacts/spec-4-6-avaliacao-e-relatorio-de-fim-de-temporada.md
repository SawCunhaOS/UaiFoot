---
title: "Story 4.6: Avaliação e relatório de fim de temporada"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Contrato que vence no dia da Virada (end_date <= data) não gera relatório, perdendo o sinal de renovação para a 4.7.
    evidence: |-
      `relatorios_metas` ignora contratos com `end_date <= world.data`; contratos demitidos também têm end_date no passado, então a distinção precisa de um marcador explícito.
    location: >-
      crates/core/src/competitions/season_rollover.rs
    severity: medium (unverified)
  - summary: >-
      `AvaliacaoRules` sem validação no pack e `relatorios_temporada` nunca é limpo após demissão/saída.
    evidence: |-
      Pesos zerados ou limiares invertidos geram nota 0/comentários contraditórios; relatório antigo permanece com o `club_id` anterior.
    location: >-
      crates/rules/src/career_rules.rs; crates/core/src/apply.rs
    severity: low
  - summary: >-
      Relatório não emite `GameEvent`/item de caixa e a view não é um `ViewRequest`; meta seguinte ignora promoção/rebaixamento até a 4.7.
    evidence: |-
      Só `relatorio_temporada_view` expõe o dado; divisão e meta vêm de antes de acesso/rebaixamento (comentário `ponytail`).
    location: >-
      crates/engine/src/views/career.rs
    severity: low
baseline_revision: 'd5471d4d8dd4c2c842729c8e8cfa3f6856431e27'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Ao final de cada temporada, técnicos empregados precisam receber uma avaliação clara do desempenho frente às metas, comentários estruturados da diretoria e a definição objetiva da meta do novo ano.

**Approach:** Implementar o avaliador anual em `crates/core/src/career/season_eval.rs` executado na etapa `Virada` (após acesso/rebaixamento e Ranking CBF), persistindo o relatório tipado no histórico e expondo-o via `ViewRequest::RelatorioTemporada`.

## Boundaries & Constraints

**Always:** Executar a avaliação na `Virada` exatamente após acesso/rebaixamento e Ranking CBF e antes de aposentadoria/regens e compactação. Usar inteiros escalados (ex.: 0–100 décimos para nota 0,0–10,0) e códigos estruturados para comentários sem strings traduzidas no core. Alimentar renovação contratual e confiança inicial da temporada seguinte a partir da nota.

**Never:** Incluir saúde financeira na nota do marco 0.1 (previsto apenas para o 0.2). Usar `f32`/`f64` para calcular ou armazenar a nota 0–10. Emitir texto livre em português nos comentários da diretoria dentro do `core`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Fim de temporada empregado | Técnico com `Contract` ativo na `Virada` | Gera `SeasonReport` (nota 0–10, comentários, nova meta) e ajusta confiança inicial | N/A |
| Superação expressiva da meta | Título ou acesso acima da expectativa de força | Nota próxima de 10, comentários positivos e bônus de confiança inicial | N/A |
| Técnico desempregado na `Virada` | `Coach` sem contrato ativo ao virar o ano | Não gera relatório de clube; mantém carreira sem pânico | N/A |
| Consulta sem relatório gerado | `ViewRequest::RelatorioTemporada` antes da primeira `Virada` | Retorna resposta vazia/nula explícita sem falhar | `EngineError` apenas se `coach_id` inválido |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- pesos de cumprimento de meta vs expectativa na nota anual e tabela de confiança inicial pós-virada
- `crates/core/src/career/season_eval.rs` -- geração de `SeasonReport`, seleção de comentários estruturados (`BoardCommentCode`), cálculo da nova meta e alimentação da confiança/renovação
- `crates/core/src/cycle.rs` -- invocação na posição fixa da `Virada` após acesso/rebaixamento e Ranking CBF
- `crates/core/src/apply.rs` -- armazenamento do último `SeasonReport` e `Set` exclusivo da confiança inicial na `Virada`
- `crates/engine/src/views/career.rs` -- `ViewRequest::RelatorioTemporada` e DTO `SeasonReportView`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- definir pesos de avaliação anual (meta, expectativa de força) e faixas de confiança inicial -- permitir balanceamento via pack
- [ ] `crates/core/src/career/season_eval.rs` -- calcular nota 0–10 em décimos inteiros (`u8` 0..=100), gerar `Vec<BoardCommentCode>` e definir meta da temporada seguinte -- evitar floats e texto i18n
- [ ] `crates/core/src/career/season_eval.rs` -- calcular ajuste de confiança inicial e sinalizador de predisposição à renovação contratual -- integrar com Stories 4.5 e 4.7
- [ ] `crates/core/src/cycle.rs` -- posicionar `season_eval` na `Virada` após acesso/rebaixamento e Ranking CBF e antes de aposentadoria/regens -- respeitar ordem fixa do ciclo
- [ ] `crates/engine/src/views/career.rs` -- implementar `ViewRequest::RelatorioTemporada` retornando relatório completo pronto para a UI -- cumprir contrato engine-UI
- [ ] `crates/core/tests/` -- testar nota 0–10, comentários, nova meta, ordem da `Virada` e DTO da view -- validar critérios e determinismo

**Acceptance Criteria:**
- Given a `Virada`, when os relatórios rodam na ordem fixa, then cada técnico empregado recebe nota da temporada 0–10 (cumprimento da meta e resultados × expectativa; sem finanças no 0.1), comentários estruturados da diretoria e meta da temporada seguinte.
- Given a geração do relatório, when a UI solicita `ViewRequest::RelatorioTemporada`, then recebe os dados estruturados prontos para exibição, e a nota alimenta a renovação contratual e a confiança inicial do novo ciclo.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 36 findings agrupados por causa — high 0, medium 4, low 8, false 0, maybe-false 0
- findings:
  - `[medium]` `patch` divisão sem classificação final avaliava contra divisão inferior (Edge, Blind) — escolhe a melhor divisão primeiro e pula o clube se não houver classificação
  - `[medium]` `patch` `next_season_goal` nunca era lido de volta (Blind) — `Desempenho.meta` usa a meta do relatório anterior do mesmo clube
  - `[medium]` `patch` filtros de contrato (vencido/futuro/seleção), caso de meio de tabela e meta carregada sem teste (Gap) — 4 testes de Virada
  - `[low]` `patch` meta seguinte podia ser 0 (Edge) — clamp em `[1, clubes]` com teste
  - `[medium]` `defer` contrato vencendo no dia da Virada sem relatório (Edge) — 4.7
  - `[low]` `defer` validação de `AvaliacaoRules`, relatório obsoleto não limpo, sem evento/`ViewRequest`, meta ignora promoção (todas as camadas)
  - `[low]` `reject` dono de campo `Contratos` documentado, nota exata de confiança, custo O(n²) de força, limpezas de código — sem dano atual

## Design Notes

Para manter zero ponto flutuante no core, a nota da temporada é armazenada como `grade_tenths: u8` (`0..=100`, representando `0.0` a `10.0`). Apenas na `Virada` a `Career` tem permissão para emitir o comando `Set` redefinindo a confiança inicial da diretoria para o novo ciclo com base na nota e no perfil da diretoria.

```rust
pub struct SeasonReport {
    pub season_year: u16,
    pub club_id: ClubId,
    pub grade_tenths: u8,
    pub goal_achieved: bool,
    pub comments: Vec<BoardCommentCode>,
    pub next_season_goal: ClubGoal,
    pub renewal_willingness: bool,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine season_eval` -- expected: nota 0–10, comentários, nova meta e `RelatorioTemporada` validados
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings e nenhum uso de float

## Auto Run Result

Status: done

- Resumo: `season_eval` (nota inteira 0–100 décimos, comentários por código, nova meta, predisposição à renovação), integrado ao slot `RelatoriosMetas` da Virada, `World.relatorios_temporada`, confiança inicial por nota e perfil, `relatorio_temporada_view`, save v27.
- Revisão: 3 patches medium e 1 low aplicados; 3 itens adiados; demais rejeitados (ver log).
- Verificação: fmt, clippy -D warnings, `cargo test --workspace` (467 ok), `cargo deny check` passaram.
- Follow-up recomendado: sim — dois patches medium mexeram na seleção de divisão e na meta carregada depois do primeiro review; risco a conferir: relatório de clubes com várias competições e meta herdada entre temporadas.
- Riscos residuais: todos os clubes empregados recebem relatório (não só o do usuário); avaliação usa a divisão de antes do acesso/rebaixamento.

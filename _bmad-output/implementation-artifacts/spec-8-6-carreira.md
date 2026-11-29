---
title: "Story 8.6: Carreira"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-8-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O técnico humano precisa acompanhar em um único lugar sua ficha, os seis atributos evolutivos, contratos vigentes, avaliação da temporada e posição no ranking para decidir renovações ou saída sem caçar dados dispersos.

**Approach:** Expor uma view pura em `crates/engine/src/views/career.rs` sobre `World` e renderizá-la na tela isolada `app/ui/src/screens/carreira/` via `GameClient`, com ações contratuais enviadas por `UserCommand` e protegidas por `ConfirmDialog`.

## Boundaries & Constraints

**Always:** Calcular avaliação, multas e posição no ranking exclusivamente no Rust; usar `Money(i64)` em centavos via `specta`; rotear pedidos de renovação/aumento e demissão por `UserCommand` na etapa `ComandosDoUsuario`; textos `pt-BR` coloquiais sem regionalismos nem "Prancheta"/"sucessor"; alvos ≥ 36 px (44 px nos primários) em 1366×768 HiDPI; respeitar ≤ 2 cliques a partir do `AppShell`.

**Never:** Calcular multas, bônus ou notas na UI; importar `@tauri-apps/*`, Worker ou `localStorage` na tela; expor cursos de licença, prêmios ou troféus do `1.0.0`, nem salários/valores de atletas ou finanças ocultas no `0.1`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Carreira com dupla função | Técnico com contratos `Clube` e `Selecao` ativos | Exibe ficha, 6 atributos (1–20) com `AttributeTooltip`, ambos contratos, nota × esperado e ranking | N/A |
| Pedir renovação ou aumento | Ação a ≤ 2 cliques no cartão do contrato `Clube` | Abre `ConfirmDialog` com impacto/multa; confirmação envia `UserCommand` e registra resposta na Caixa | Bloqueia se já houver pedido pendente na janela (`career.renewal_cooldown`) |
| Pedir demissão | Técnico empregado confirma demissão em `ConfirmDialog` | Encerra vínculo sem pânico, recalcula multa bilateral, aplica estado desempregado e navega conforme fluxo | Recusa via erro tipado se já desempregado (`career.no_active_contract`) |
| Técnico sem contrato ou início | Save recém-criado sem nota fechada | Exibe estado explicativo sem nota final e ranking inicial; botão de demissão oculto ou desabilitado | N/A |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/career.rs` -- `build_career_view(&World)` retornando `CareerViewDto` (atributos, contratos, avaliação, ranking, elegibilidade de ações)
- `crates/core/src/command.rs` -- variantes `PedirRenovacao { contract_id }` e `PedirDemissao { contract_id }` em `UserCommand`
- `crates/core/src/career/offers.rs` -- aplicação determinística de pedido de renovação/aumento e rescisão contratual com multa
- `crates/engine/src/{session.rs, dto.rs}` -- exposição da view `Career` e geração de tipos em `app/ui/src/bindings.ts`
- `app/ui/src/api/useCareer.ts` -- hook TanStack Query chamando `GameClient.view('Career')` e mutações via `send`
- `app/ui/src/screens/carreira/` -- tela isolada com ficha, `MeterBar`, `AttributeTooltip`, cartões de contrato e `ConfirmDialog`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/command.rs` e `crates/core/src/career/offers.rs` -- adicionar e aplicar comandos de pedido de renovação/aumento e demissão -- garantir escrita única em `ComandosDoUsuario`
- [ ] `crates/engine/src/views/career.rs` e `crates/engine/src/dto.rs` -- montar `CareerViewDto` com os 6 atributos, contratos `Clube | Selecao`, nota × esperado e posição no ranking -- manter leitura pura em `engine`
- [ ] `app/ui/src/screens/carreira/` e `app/ui/src/router.tsx` -- implementar rota Carreira com dicas nos 6 atributos, lista de contratos e ações a ≤ 2 cliques com `ConfirmDialog` -- atender `UX-DR36` e acessibilidade
- [ ] `app/ui/src/__tests__/carreira.test.tsx` e `crates/core` -- testar multas, bloqueios de repetição, dupla função e contagem de cliques -- validar determinismo e matriz I/O

**Acceptance Criteria:**
- Given a tela Carreira aberta, when renderiza os dados do `CareerViewDto`, then exibe a ficha do técnico, os 6 atributos (1–20) com `AttributeTooltip`, todos os contratos ativos (salário do técnico, duração, multa, bônus e cláusulas), nota da temporada × esperado e posição no ranking.
- Given um técnico com contrato ativo na tela Carreira, when aciona pedir renovação/aumento ou pedir demissão, then a ação é alcançada em ≤ 2 cliques e abre `ConfirmDialog` detalhando multa e efeito antes de enviar o `UserCommand`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A view separa contratos por tipo (`Clube | Selecao`) para suportar dupla função já no `0.1` sem duplicar componentes. Os textos das cláusulas e bônus vêm de chaves tipadas no DTO e são traduzidos em `app/ui/src/i18n/pt-BR/`.

```rust
pub struct CareerViewDto {
    pub coach: CoachSummaryDto,
    pub attributes: [CoachAttributeDto; 6],
    pub contracts: Vec<CoachContractDto>, // Clube | Selecao, salário, fim, multa, bônus, cláusulas
    pub season_rating: Option<u8>,        // 0..=100 (exibido 0,0..10,0)
    pub expected_rating: Option<u8>,
    pub ranking_position: Option<u32>,
    pub can_request_renewal: bool,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine career` -- expected: testes unitários de renovação, demissão e `CareerViewDto` passam sem warnings
- `pnpm --filter @uaifoot/ui test carreira` -- expected: testes Vitest cobrindo renderização de contratos, tooltips e `ConfirmDialog` passam

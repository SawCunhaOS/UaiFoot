---
title: "Story 11.11: Fechamento do marco 0.3"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-11-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem verificação automatizada de longo prazo e fluxo completo na UI, o mercado e o vestiário do marco 0.3 podem degradar elencos da IA ao longo de décadas ou quebrar na integração entre clube, jogador e empresário.

**Approach:** Estender `uaifoot sim --seasons 20 --report` e `tests/twenty_seasons.rs` para auditar composição mínima, idade e força dos elencos ao fim de cada janela, combinados a um teste E2E em `app/ui/e2e/` cobrindo a negociação em duas etapas e à regressão integral dos marcos 0.1 e 0.2.

## Boundaries & Constraints

**Always:** Determinismo estrito entre `1×N` threads, Linux/Windows e WASM (AD-3); aritmética inteira sem `float`/`HashMap`/I/O em `uaifoot-core`; tempo por dia ≤ 100 ms no desktop; mutações apenas via `apply.rs` e `UserCommand` (AD-2); validação no `uaifoot-cli` antes da UI; textos da UI em `pt-BR` sem regionalismos.

**Never:** Relaxar thresholds de elenco mínimo para forçar aprovação em testes; usar rede ou mocks que mascarem falhas do motor em E2E; introduzir mecânicas de marcos futuros (0.4+); deixar `unwrap()` ou valores indefinidos em código ou relatório.


**Decision (Plausibilidade 0.3):** Exigir em 20 temporadas que `100%` dos clubes ativos fechem cada janela com `≥ 23` profissionais (`3 GOL, 8 DEF, 7 MEI, 5 ATA`) e idade média da liga entre `23` e `29` anos.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Simulação 20 temporadas | `uaifoot sim --seasons 20 --report` com pack padrão | Todos os clubes fecham cada janela com ≥ 23 profissionais (`3 GOL/8 DEF/7 MEI/5 ATA`), 7 juniores, idade média 23–29 e hash determinístico | N/A |
| Negociação E2E completa | UI aberta em janela ativa com orçamento válido | Usuário envia proposta ao clube, recebe aceite na Caixa, fecha salário/luvas/multa com empresário e atleta integra o elenco na data | N/A |
| Violação de elenco ou orçamento | Clube da IA fecha janela com < 23 profissionais ou saldo inconsistente | Relatório registra clube, janela e métrica violada e encerra comando com código de saída diferente de zero | Erro estruturado `SimReportViolation` na CLI |
| Regressão de determinismo | Mesma seed executada em `1` thread vs `N` threads e `golden_save` | Hashes `blake3` idênticos dia a dia e saves anteriores migrados/lidos sem erro | Falha imediata do teste `determinism` / `golden_save` |

</frozen-after-approval>


## Code Map

- `crates/cli/src/cmd_sim.rs` -- adiciona métricas de fechamento de janela (elenco mínimo, idade, força e desvios) ao comando `--seasons 20 --report`
- `tests/twenty_seasons.rs` -- valida invariantes de mercado, contratos, satisfação e distribuição demográfica em 20 temporadas
- `tests/determinism.rs` -- verifica hash `blake3` idêntico entre execução single-thread, `parallel` e alvo WASM
- `tests/ten_seasons.rs` -- garante que os critérios anteriores do marco 0.2 permanecem verdes
- `tests/golden_save.rs` -- verifica compatibilidade e migração de `SimState` após alterações de contrato e mercado
- `app/ui/e2e/market_negotiation.spec.ts` -- testa fluxo E2E completo: Contratações → proposta ao clube → Caixa → negociação com jogador e empresário → Elenco

## Tasks & Acceptance

**Execution:**
- [ ] `crates/cli/src/cmd_sim.rs` -- coletar e imprimir auditoria por janela (contagem `GOL/DEF/MEI/ATA`, juniores, média/desvio de idade e força) no `--report` -- fornecer evidência objetiva do NFR-11
- [ ] `tests/twenty_seasons.rs` -- implementar asserções de janela fechada, idade/força plausíveis e zero colapso financeiro em 20 temporadas -- automatizar fechamento no `cargo test`
- [ ] `app/ui/e2e/market_negotiation.spec.ts` -- implementar teste Playwright cobrindo proposta ao clube, resposta na Caixa, negociação com empresário e atualização de folha/elenco -- validar integração completa do 0.3
- [ ] `tests/determinism.rs` e `tests/ten_seasons.rs` -- executar bateria completa com `1×N` threads, `golden_save` e `architecture_lints` -- garantir que marcos 0.1 e 0.2 seguem verdes

**Acceptance Criteria:**
- Given `uaifoot sim --seasons 20 --report`, when executado por 20 temporadas completas, then todo clube ativo fecha cada janela com elenco mínimo válido (`≥ 23` profissionais `3 GOL/8 DEF/7 MEI/5 ATA` + `7` juniores) e distribuição de idade e força dentro dos limites documentados.
- Given a interface web/desktop conectada ao motor real, when o usuário realiza uma negociação completa (proposta ao clube → aceite na Caixa → acordo com jogador e empresário), then o teste E2E passa e exibe o impacto correto no elenco, orçamento e folha.
- Given a suíte de regressão do repositório, when executada após os ajustes do 0.3, then `determinism`, `golden_save`, `ten_seasons`, `architecture_lints` e `twenty_seasons` passam sem alertas nem variação de hash.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O relatório de `cmd_sim.rs` consolida snapshots apenas no dia de fechamento de cada janela anual sem alterar o estado do `World`, mantendo o coletor externo ao `uaifoot-core` para preservar `Cycle` e orçamento de tempo por dia. O teste Playwright dirige o `GameClient` real via `WorkerClient` ou host Tauri sem atalhos de estado.

```rust
pub struct WindowAuditSummary {
    pub season: u16,
    pub window_index: u8,
    pub clubs_below_minimum: u32,
    pub avg_age_tenths: u16,
    pub avg_overall_tenths: u16,
    pub world_hash: [u8; 32],
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- sim --seasons 20 --report` -- expected: saída 0, 0 clubes abaixo do mínimo e idade/força nos limites
- `cargo test --test twenty_seasons --test ten_seasons --test determinism --test golden_save --test architecture_lints` -- expected: todos os testes aprovados sem desvios
- `pnpm --dir app/ui exec playwright test e2e/market_negotiation.spec.ts` -- expected: fluxo completo clube → jogador → empresário aprovado

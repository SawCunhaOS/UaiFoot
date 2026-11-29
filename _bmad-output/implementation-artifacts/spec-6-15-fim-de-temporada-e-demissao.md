---
title: "Story 6.15: Fim de temporada e demissão"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A virada anual e a demissão do técnico são marcos emocionais da carreira que precisam de síntese clara e encaminhamento imediato para o próximo passo, sem ficarem perdidos na caixa de entrada.

**Approach:** Expor `SeasonEndView` e `DismissalView` a partir de `crates/engine/src/views/career.rs` e construir rotas dedicadas em `app/ui/src/screens/fim-temporada/` e `app/ui/src/screens/demissao/` acionadas pelos eventos de `Virada` e demissão.

## Boundaries & Constraints

**Always:**
- Todos os dados (nota `0–10`, comentários da diretoria, meta seguinte, campeões, acessos, rebaixamentos, craque, seleção do campeonato, multa e impacto na reputação) vêm do motor em `uaifoot-engine`.
- A tela de demissão leva diretamente à rota de novas propostas (`propostas/`).
- Respeitar contraste AA, navegação por teclado, zero scroll horizontal em `1366×768` e textos coloquiais de boleiro em `app/ui/src/i18n/pt-BR/career.json`.

**Never:**
- Calcular nota, multa ou impacto na reputação na UI.
- Exibir indicadores de finanças/caixa fora do escopo do marco `0.1` na tela de fim de temporada (multa contratual da demissão vem formatada de `Money(i64)` pelo motor).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Virada com clube ativo | Evento de `Virada` concluída com avaliação da diretoria | Abre `fim-temporada/` com nota `0–10`, comentários, meta seguinte, campeões, acessos/rebaixamentos, craque e seleção | N/A |
| Virada desempregado | Técnico sem clube na data da `Virada` | Mostra resumo da temporada (campeões, acessos, rebaixamentos, prêmios) sem bloco de diretoria/meta | N/A |
| Demissão por baixa confiança | Confiança `< 15` pós-proteção dispara demissão | Abre `demissao/` com multa rescisória (`Money`), variação de reputação e CTA direto para `propostas/` | N/A |
| Navegação sem evento ativo | Acesso direto à rota sem payload pendente | Redireciona ou exibe estado vazio seguro com retorno ao `Início` | Fallback sem pânico |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/career.rs` -- `SeasonEndView` (nota, chaves de comentário da diretoria, meta seguinte, resumo de competições, craque e seleção) e `DismissalView` (clube, multa `Money`, delta de reputação)
- `crates/engine/src/dto.rs` & `app/ui/src/bindings.ts` -- DTOs `specta` expostos pelo `GameClient`
- `app/ui/src/router.tsx` -- rotas `/fim-temporada` e `/demissao` integradas aos interruptores de `useAdvance.ts`
- `app/ui/src/screens/fim-temporada/FimTemporadaScreen.tsx` -- resumo anual estruturado com `ClubCrest`, prêmios e ação de continuar carreira
- `app/ui/src/screens/demissao/DemissaoScreen.tsx` -- card de demissão com multa, impacto na reputação e botão direto para `/propostas`
- `app/ui/src/i18n/pt-BR/career.json` -- mensagens da diretoria, rótulos de avaliação, prêmios e demissão

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/career.rs` -- implementar projeções `SeasonEndView` e `DismissalView` lendo resultados da `Virada` e de `career/confidence.rs` -- manter regras no motor
- [ ] `app/ui/src/screens/fim-temporada/FimTemporadaScreen.tsx` -- renderizar nota, comentários da diretoria, meta seguinte, campeões, acessos, rebaixamentos, craque e seleção do campeonato -- cumprir UX-DR42
- [ ] `app/ui/src/screens/demissao/DemissaoScreen.tsx` & `app/ui/src/router.tsx` -- renderizar multa recebida, efeito na reputação e encaminhar direto para `/propostas` -- cumprir UX-DR43 e UJ-3
- [ ] `app/ui/src/__tests__/career-transitions.test.tsx` -- testar `Virada` (com e sem clube), demissão e navegação para propostas com axe -- cobrir matriz I/O

**Acceptance Criteria:**
- Given a `Virada`, when a temporada fecha, then a tela de fim de temporada mostra a nota da temporada, comentários da diretoria, a meta seguinte, campeões, acessos, rebaixamentos, craque e seleção do campeonato.
- Given uma demissão, when ela acontece, then a tela mostra a multa recebida e o efeito na reputação e leva direto às novas propostas.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

As mensagens da diretoria são emitidas como chaves/parâmetros determinísticos para que `pt-BR/career.json` produza variação coloquial sem que o motor dependa de textos fixos.

```rust
pub struct DismissalView {
    pub club_id: ClubId, pub severance_cents: i64,
    pub reputation_before: u8, pub reputation_after: u8, pub reason_key: String,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine career_views` -- expected: `SeasonEndView` e `DismissalView` serializam corretamente após `Virada` e demissão
- `pnpm --filter @uaifoot/ui test career-transitions` -- expected: telas de fim de temporada e demissão, CTA para propostas e checagem axe passam

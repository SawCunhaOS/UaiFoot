---
title: "Story 6.8: Propostas e escolha do clube"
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

**Problem:** Após criar o técnico no modo carreira ou livre, o jogador precisa comparar ofertas reais de clubes ou escolher livremente uma equipe para assumir o cargo e iniciar a rotina diária.

**Approach:** Implementar `app/ui/src/screens/propostas/` consumindo `OffersView` / lista de clubes de `uaifoot-engine` e enviando `UserCommand` de aceitar, negociar, recusar ou escolher clube (modo livre) via `GameClient.jogo.send`.

## Boundaries & Constraints

**Always:** Exibir 3–5 propostas lado a lado com escudo (`ClubCrest`), divisão, meta, salário, duração, multa, bônus, orçamento e exclusividade; suportar Aceitar, Negociar e Recusar; mostrar estado "aguardando a próxima leva" com atalho para avançar o tempo quando todas forem recusadas; no modo livre, listar clubes filtráveis por divisão e UF; redirecionar para o Início após aceitação com próximo jogo, meta e elenco prontos.

**Never:** Permitir seleção no modo carreira de clube sem proposta ativa; formatar moeda fora do padrão `Money(i64)` em centavos vindo do DTO; ocultar efeitos contratuais antes de enviar comando.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Carreira com 3–5 ofertas | `OffersView` com propostas válidas (Série D / estaduais) | Cards comparativos com todos os campos e botões Aceitar, Negociar, Recusar | N/A |
| Negociar proposta | Usuário ajusta termos permitidos e envia `UserCommand::NegociarProposta` | Motor retorna contraproposta ou recusa determinística atualizando o card | Toast i18n se contraproposta falhar |
| Recusar todas ofertas | Lista ativa fica vazia no modo carreira | Exibe painel "aguardando a próxima leva" e botão para avançar tempo | N/A |
| Modo livre | `mode == Livre` no dia 0 | Lista completa de clubes com filtros por divisão e UF e botão Assumir | `EngineError` se `ClubId` inválido |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/career.rs` -- `OffersView`, `ClubOfferDto` e `FreeModeClubDto` com filtros de divisão e UF
- `crates/core/src/career/offers.rs` -- geração de 3–5 propostas iniciais, negociação e contratação dia 0
- `crates/core/src/command.rs` -- comandos `AceitarProposta`, `NegociarProposta`, `RecusarProposta` e `EscolherClubeLivre`
- `app/ui/src/screens/propostas/PropostasScreen.tsx` -- alterna visão de comparação (carreira) e catálogo filtrável (modo livre)
- `app/ui/src/screens/propostas/OfferCompareGrid.tsx` -- cards lado a lado com `ClubCrest`, termos contratuais e ações
- `app/ui/src/screens/propostas/FreeModePicker.tsx` -- filtros por divisão e UF e seleção de qualquer clube

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/career.rs` -- projetar `OffersView` contendo ofertas completas, estado de fila vazia e lista de clubes por divisão/UF no modo livre -- evitar lógica de filtro pesado no cliente
- [ ] `app/ui/src/screens/propostas/OfferCompareGrid.tsx` -- implementar comparação lado a lado (escudo, divisão, meta, salário, duração, multa, bônus, orçamento, exclusividade) e ações Aceitar/Negociar/Recusar -- cumprir FR-3 e UX-DR39
- [ ] `app/ui/src/screens/propostas/FreeModePicker.tsx` -- construir seleção filtrável por divisão e UF para modo livre -- garantir escolha de qualquer clube no dia 0
- [ ] `app/ui/src/__tests__/propostas.test.tsx` -- testar 3–5 ofertas, recusa total ("aguardando a próxima leva"), modo livre por UF/divisão e transição ao Início -- validar fluxo UJ-1

**Acceptance Criteria:**
- Given 3–5 propostas no modo carreira, when a tela abre, then mostra lado a lado escudo, divisão, meta, salário, duração, multa, bônus, orçamento e exclusividade com Aceitar, Negociar e Recusar, e recusar todas mostra "aguardando a próxima leva" com opção de avançar o tempo.
- Given o modo livre, when o usuário escolhe o clube com filtros de divisão e UF e aceita, then entra no Início com próximo jogo, meta da diretoria e elenco carregados.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Todas as decisões de proposta disparam `GameClient.jogo.send` e invalidam as queries de carreira e `HomeView` para que a transição ao Início já encontre o clube vinculado:

```ts
export async function acceptOffer(offerId: string): Promise<void> {
  await gameClient.jogo.send({ type: 'AceitarProposta', data: { offerId } });
  await queryClient.invalidateQueries({ queryKey: ['game'] });
  await router.navigate({ to: '/inicio' });
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core career::offers` -- expected: geração de 3–5 ofertas, negociação e modo livre passam
- `pnpm --filter @uaifoot/ui test propostas` -- expected: testes de comparação, recusa total e filtros do modo livre passam

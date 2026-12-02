---
title: "Story 6.8: Propostas e escolha do clube"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: '4453527eb9d23739ef9a9ccff8314edf73d79679'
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

### 2026-12-02 — Review pass
- verdicts: 11 achados (agrupados por causa raiz; 4 camadas) — high 0, medium 10, low 1, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` `run()` engole o erro e o diálogo/formulário fecha como se tivesse dado certo — 2 camadas; o caminho de erro do `ConfirmDialog` fica morto e os termos digitados se perdem.
  - `[medium]` `[patch]` Aceitar/escolher + `avancarDia` não é atômico; `assumir` grava `activeClub` sem confirmar `has_club` — 3 camadas. Corrigir: reler a view antes de `setSession`/navegar; se o avanço falhar, atualizar a view e avisar que a decisão já foi registrada.
  - `[medium]` `[patch]` Estados com grade vazia (livre sem clubes/escolha pendente; carreira sem ofertas) e "aguardando próxima leva" com resposta já na fila — Criar painéis explícitos de espera/escolha registrada.
  - `[medium]` `[patch]` Motor sem validação da negociação e sem testes de `negociarProposta`, do formato serde dos 4 comandos e dos caminhos de erro (id inválido, `escolherClube` em carreira) — Spec proíbe escolher clube em carreira sem proposta; verificar e testar.
  - `[medium]` `[patch]` Formulário de negociação: anos fora de 1–4, orçamento vazio vira 0, centavos não múltiplos de 100 — Montar opções de anos pela oferta, exigir orçamento preenchido, formatar com `toFixed(2)`.
  - `[medium]` `[patch]` Modo livre descarta o técnico enviado no pedido (`(_, Livre)` casa `Some(coach)`) — Confirmado em `novo_jogo.rs:184`. Corrigir: `(None, Livre)`.
  - `[medium]` `[patch]` `regras_carreira()` com erro vira lista vazia em silêncio — Propagar o erro.
  - `[medium]` `[defer]` Sem retorno de contraproposta/recusa no card após negociar (só refetch) — Exige o motor devolver o desfecho da negociação à UI; tratar com a evolução do mercado (Épico 11).
  - `[medium]` `[defer]` Aceitar/escolher exige `avancarDia` e o Início só aparece depois de 1 dia simulado — Semântica do motor (contrato nasce ao rodar o dia); decisão de produto se deve haver aplicação imediata.
  - `[medium]` `[defer]` Duas definições de "tem contrato" (`has_club` vs `sem_contrato`) em técnico livre com contrato vencido — Cenário raro; unificar quando houver contratos vencidos no modo livre.
  - `[low]` `[reject]` Datas ISO, diálogo mostra só multa do técnico, `aria-label` duplicado, flag `failed` persistente, chaves `nav.json` mortas, testid ausente em loading/erro, shim de userEvent, contagem 3–5 não verificada na UI — Cosmético ou sem dano demonstrado; contagem 3–5 é garantida pelo core.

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

## Auto Run Result

Status: done
Review: 4 camadas em 2026-12-02 (diff completo via `rtk proxy`); triagem no Review Triage Log.
Patches aplicados: erro engolido em `run()`, aceitar/escolher + avançar não atômicos (releitura de `hasClub` antes de navegar), painéis de espera/escolha registrada (`pendingResponse`), validação e testes de `negociarProposta` e do formato serde dos 4 comandos, formulário de negociação, técnico do modo livre, erro de `regras_carreira`.
Deferidos: retorno de contraproposta/recusa no card, aceitação imediata sem `avancarDia`, duas definições de "tem contrato".
Verification: cargo fmt/clippy -D warnings, cargo test --workspace (577 ok), bindings --check, app/src-tauri clippy+test (19 ok), tsc, eslint, vitest (157 ok).
Follow-up review recommended: false.
Residual risks: o Início só aparece após 1 dia simulado (semântica do motor); mudança de comportamento: modo livre agora cria técnico padrão "Treinador" quando não há ficha.

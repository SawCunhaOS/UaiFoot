---
title: "Story 7.6: Pré-jogo"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      As jornadas e2e que avançam o tempo não tratam a rota `/partida` em dia de jogo.
    evidence: |-
      `uj3-dismissal.spec.ts` e `tauri-journeys.spec.ts` clicam só em avançar; não foram executadas.
    location: >-
      app/ui/e2e
    severity: medium
  - summary: >-
      O pré-jogo não foi verificado em navegador ou janela real (teclado, contraste AA, 1366×768, `preMatch` e `iniciarPartida` pelo host).
    evidence: |-
      Os testes usam jsdom com cliente simulado ou chamam o motor direto.
    location: >-
      app/ui/src/screens/partida/PreMatchScreen.tsx
    severity: medium
baseline_revision: '91c4ff4fd4f2c42d798b43512eb4cf50abff54b2'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Ao atingir uma data de jogo do usuário, o jogador precisa comparar sua escalação com a provável formação do adversário e decidir ajustes táticos finais antes do apito inicial.

**Approach:** Expor um DTO de pré-jogo em `crates/engine/src/views/match_live.rs` alimentado pelo estado `PreMatch(match_id)` da sessão e renderizar a tela de confronto em `app/ui/src/screens/partida/` dentro do `MatchShell`, com acesso direto a `/tatica` e disparo da partida ao vivo.

## Boundaries & Constraints

**Always:** Manter cálculo de força média, XI provável do adversário e sequência recente exclusivamente em `crates/engine/src/views/match_live.rs`; exportar tipos via `specta` para `app/ui/src/bindings.ts` (`camelCase`); abrir `PlayerDrawer.tsx` ao clicar em qualquer nome de atleta; garantir operação completa por teclado, contraste AA, `1366×768` sem scroll horizontal e textos em `app/ui/src/i18n/pt-BR/match.json`.

**Never:** Calcular força ou prever escalação rival na UI; persistir ou simular o minuto 1 antes do comando Iniciar; incluir scout pago, mercado, clima dinâmico ou dados de lesões adversárias além do público; usar float ou `HashMap` no núcleo.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Dia de jogo do usuário | `advance()` retorna `PreMatch(match_id)` | Rota navega para pré-jogo exibindo XI do usuário, formação, força média, últimos 5 jogos e provável XI rival | N/A |
| Ajuste tático pré-apito | Usuário clica em "Ajustar tática" | Navega para `/tatica` no `AppShell`, aplica `DefinirEscalacao` e retorna ao pré-jogo mantendo `PreMatch` ativo | N/A |
| Partida neutra / sem histórico | Clube adversário sem jogos prévios na temporada | Lista de últimos jogos exibe estado vazio padronizado (`match.pre.noHistory`) sem quebrar layout | N/A |
| Escalação inválida antes do apito | Usuário tenta iniciar com titular suspenso/lesionado | Botão Iniciar fica bloqueado com banner explicativo e atalho direto para corrigir em `/tatica` | `EngineError::InvalidLineup` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/match_live.rs` -- `PreMatchView`, força média e XI provável do adversário
- `crates/engine/src/dto.rs` -- DTOs `PreMatchDto` e `ClubFormSummaryDto` derivados com `specta`
- `app/ui/src/bindings.ts` -- bindings TypeScript gerados pelo `uaifoot` CLI
- `app/ui/src/api/useAdvance.ts` -- transição automática para `/partida` ao receber `PreMatch`
- `app/ui/src/screens/partida/PreMatchScreen.tsx` -- visualização comparativa, atalho para Tática e botão Iniciar
- `app/ui/src/components/TacticalGrid.tsx` -- exibição da disposição tática do XI e abertura de `PlayerDrawer`
- `app/ui/src/components/ClubCrest.tsx` -- escudos dos clubes mandante e visitante
- `app/ui/src/i18n/pt-BR/match.json` -- chaves `match.pre.*` externalizadas

## Tasks & Acceptance

**Execution:**
- [x] `crates/engine/src/views/match_live.rs` -- implementar projeção `PreMatchDto` com XI do usuário, formação, força média, últimos resultados e provável XI rival -- centralizar cálculos no engine
- [x] `crates/engine/src/dto.rs` -- registrar DTOs `PreMatchDto` e subtipos `specta` e regenerar `app/ui/src/bindings.ts` -- manter contrato único desktop/web
- [x] `app/ui/src/screens/partida/PreMatchScreen.tsx` -- implementar tela comparativa dentro de `MatchShell`, botão "Ajustar tática", botão "Iniciar" e integração com `PlayerDrawer` -- entregar fluxo pré-apito
- [x] `crates/engine/tests/` e `app/ui/src/__tests__/PreMatchScreen.test.tsx` -- testar projeção determinística, retorno de `/tatica` e bloqueio de escalação inválida -- garantir regressão zero

**Acceptance Criteria:**
- Given `PreMatch`, when a tela de pré-jogo abre, then mostra minha escalação e a provável escalação do adversário (formação, força média, últimos jogos, XI com força), com atalho para a Tática e o botão Iniciar.
- Given clique em qualquer atleta do XI próprio ou adversário, when acionado por mouse ou teclado, then abre `PlayerDrawer.tsx` com retorno de foco ao fechar.

## Implementation Notes

- Pré-jogo = dia aberto sem passo jogado (`GameSession::pre_jogo`). Só ali `UserCommand::DefinirEscalacao` vale na hora: grava no clube, reinscreve as partidas da data e entra no log como `Send`; os demais comandos seguem recusados e o `MatchDayBanner` do `AppShell` explica e leva de volta.
- `IniciarPartida` (`UserCommandDto`) joga o primeiro passo; recusa com `EngineError::InvalidLineup` se a escalação definida tem titular impedido e há 11 aptos para corrigir (e o time é o clube do usuário). Fora disso vale a troca automática (AD-16).
- `advance_step` no pré-jogo devolve `preMatch` de novo; com a bola rolando ainda joga o dia até o fim, até a Story 7.7. `AvancarDia` segue a mesma regra de `advance_step`; `pular_partida` e `match_step` não passam pelo bloqueio. Nenhuma intervenção ao vivo, salvo a resposta a lesão, vale antes do primeiro passo.
- A view `preMatch` é `null` sem dia aberto; com `started`, a rota mostra a partida em andamento com "Jogar até o fim".
- Os specs e2e (`uj3-dismissal`, `tauri-journeys`) não tratam a rota `/partida` no avanço; não foram atualizados nem executados.

## Spec Change Log

## Review Triage Log

### 2026-12-03 — Review pass
- verdicts: 45 findings — high 1, medium 15, low 29, false 0, maybe-false 0
- findings:
  - `[low]` `[reject]` Seleção ou elenco sem 11 aptos não bloqueiam Iniciar — bloquear deixaria o usuário sem saída; vale a troca automática (AD-16).
  - `[low]` `[patch]` Nomes no aviso de bloqueio não abriam a ficha — cada nome é botão.
  - `[low]` `[reject]` `InvalidLineup` mostra aviso genérico e é reutilizado — a tela bloqueia antes pelo `canStart`.
  - `[low]` `[reject]` Depois do apito não há tela ao vivo — Story 7.7.
  - `[low]` `[patch]` Rota ignorava o `matchId` — redireciona para a partida aberta.
  - `[low]` `[reject]` Grade do pré-jogo e da Tática podem usar conjuntos de regras diferentes — o pack tem um conjunto.
  - `[medium]` `[patch]` `AvancarDia` jogava a partida sem pré-jogo — só joga o dia com a bola rolando.
  - `[low]` `[reject]` Adições além do intento (aviso, campo só leitura, estado iniciado) — servem o fluxo pedido.
  - `[low]` `[reject]` Condição do adversário vai no DTO — não é dado de lesão e a tela não a mostra.
  - `[medium]` `[patch]` Ajuste de tática e rodízio no pré-jogo sem teste — teste no motor.
  - `[medium]` `[patch]` Bloqueios do adversário não verificados — teste.
  - `[medium]` `[patch]` Exceções ao bloqueio sem teste — testes.
  - `[medium]` `[defer]` Teclado, contraste AA e 1366×768 sem verificação em navegador real — Story 7.10.
  - `[medium]` `[defer]` `preMatch` e `iniciarPartida` não exercitados num host real — Story 7.10.
  - `[medium]` `[patch]` Ocultação de bloqueios do adversário sem teste — adicionado.
  - `[medium]` `[patch]` Caminhos sem correção e seleção sem teste — adicionados.
  - `[medium]` `[patch]` "Jogar até o fim" nunca exercitado — teste.
  - `[medium]` `[patch]` Apito recusado sem teste de UI — teste.
  - `[medium]` `[patch]` Gols sofridos e adversário não conferidos — asserções.
  - `[low]` `[patch]` Fallback web de `preMatch` não exercitado — chave nas listas.
  - `[low]` `[patch]` Texto do aviso com partida iniciada não verificado — teste.
  - `[low]` `[patch]` Asserção vazia de reinscrição — substituída pela troca de posições.
  - `[low]` `[patch]` Título do teste de avanço prometia a contagem — asserção.
  - `[low]` `[patch]` Rota ignorava o `matchId` — redirecionamento testado.
  - `[high]` `[patch]` Lesão no primeiro minuto reabria o pré-jogo e permitia novo apito, apagando a lesão — `pre_jogo` exige não haver resposta pendente de rodar.
  - `[low]` `[patch]` Intervenções ao vivo antes do apito eram descartadas ao reabrir o dia — recusadas.
  - `[low]` `[patch]` Correção comparava com 11 fixo — usa `jogadores_em_campo`.
  - `[medium]` `[patch]` `AvancarDia` jogava a partida sem Iniciar — corrigido.
  - `[low]` `[reject]` "Jogar até o fim" termina na tela vazia — há link para o Início; Stories 7.7 e 7.9 substituem.
  - `[low]` `[reject]` Motivo do bloqueio não aparece na partida iniciada — itens urgentes não surgem com o dia aberto na prática.
  - `[medium]` `[defer]` Jornadas e2e não tratam a rota `/partida` — Story 7.10.
  - `[low]` `[patch]` `matchId` ignorado — redireciona.
  - `[low]` `[reject]` Decisão por pênaltis aparece como empate — convenção de sequência de jogos.
  - `[low]` `[reject]` Condição exata do adversário enviada ao cliente — não é dado de lesão.
  - `[low]` `[patch]` Aviso prometia mudanças com `canAdjust` falso — texto próprio.
  - `[low]` `[reject]` `lineupBlockReason` é texto livre — formato dado pelo spec.
  - `[low]` `[reject]` `onAssignSlot` opcional — o único uso sem ele é o modo leitura.
  - `[medium]` `[patch]` Lacunas de teste na tela e no motor — adicionados.
  - `[low]` `[patch]` URL com outra partida — redireciona.
  - `[low]` `[patch]` Aviso com seleção — texto próprio.
  - `[low]` `[reject]` Grade da partida diferente da tela de tática — pack com um conjunto de regras.
  - `[low]` `[patch]` Intervenção aceita no pré-jogo seria perdida — recusada.
  - `[medium]` `[patch]` `AvancarDia` contornava o bloqueio do apito — corrigido.
  - `[low]` `[reject]` Sair durante "Jogar até o fim" permite outro avanço — os pedidos são seriais e o segundo é clique do usuário.
  - `[low]` `[reject]` Pênaltis como "Empate" — convenção.

## Design Notes

O engine resolve a provável escalação do adversário deterministicamente a partir da tática atual da IA em `World` sem mutar estado de partida. A tela não importa `screens/tatica/`; apenas navega via `router.tsx` e revalida a query de pré-jogo ao retornar.

```rust
#[derive(Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreMatchDto {
    pub match_id: u32,
    pub competition_name: String,
    pub home: PreMatchClubDto,
    pub away: PreMatchClubDto,
    pub can_start: bool,
    pub lineup_block_reason: Option<String>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine pre_match` -- expected: testes de `PreMatchDto` e bloqueio de escalação passam
- `pnpm --filter uaifoot-ui test PreMatchScreen` -- expected: suíte Vitest passa sem warnings de acessibilidade

## Auto Run Result

Status: done

**Resumo:** tela de pré-jogo em `/partida/<id>` com os dois times (formação, força média, últimos jogos, XI), atalho para a Tática com efeito imediato na partida aberta, bloqueio do apito com titular impedido e botão Iniciar.

**Arquivos:**
- `crates/engine/src/views/match_live.rs`, `dto.rs`, `error.rs`, `session.rs`, `views/tactics.rs` — view `preMatch`, `IniciarPartida`, escalação no pré-jogo.
- `crates/core/src/match_sim/live.rs` — nenhuma intervenção antes do apito.
- `app/ui/src/{screens/partida, components/MatchDayBanner.tsx, components/TacticalGrid.tsx, api, router.tsx, i18n, theme}` e testes.

**Revisão:** patches: 1 `high` (lesão no primeiro minuto reabria o pré-jogo); `medium` — `AvancarDia` e lacunas de teste; `low` — rota, aviso, nomes clicáveis, regras de campo. 3 entradas adiadas, em 2 itens sobre verificação em host real. Rejeitados:
  - (low) Seleção ou elenco sem 11 aptos não bloqueiam Iniciar — bloquear deixaria o usuário sem saída; vale a troca automática (AD-16).
  - (low) `InvalidLineup` mostra aviso genérico e é reutilizado — a tela bloqueia antes pelo `canStart`.
  - (low) Depois do apito não há tela ao vivo — Story 7.7.
  - (low) Grade do pré-jogo e da Tática podem usar conjuntos de regras diferentes — o pack tem um conjunto.
  - (low) Adições além do intento (aviso, campo só leitura, estado iniciado) — servem o fluxo pedido.
  - (low) Condição do adversário vai no DTO — não é dado de lesão e a tela não a mostra.
  - (low) "Jogar até o fim" termina na tela vazia — há link para o Início; Stories 7.7 e 7.9 substituem.
  - (low) Motivo do bloqueio não aparece na partida iniciada — itens urgentes não surgem com o dia aberto na prática.
  - (low) Decisão por pênaltis aparece como empate — convenção de sequência de jogos.
  - (low) Condição exata do adversário enviada ao cliente — não é dado de lesão.
  - (low) `lineupBlockReason` é texto livre — formato dado pelo spec.
  - (low) `onAssignSlot` opcional — o único uso sem ele é o modo leitura.
  - (low) Grade da partida diferente da tela de tática — pack com um conjunto de regras.
  - (low) Sair durante "Jogar até o fim" permite outro avanço — os pedidos são seriais e o segundo é clique do usuário.
  - (low) Pênaltis como "Empate" — convenção.

**Revisão de acompanhamento recomendada:** sim — a definição de "pré-jogo" foi corrigida a partir de um estado construído em teste, e o fluxo de dia de jogo não foi exercitado em navegador nem na janela Tauri.

**Verificação (após os patches):** `cargo fmt --check`, `clippy -D warnings` (workspace e desktop), `cargo test --workspace` (648 passaram, 3 ignorados), `cargo deny check`, `pre_match` (8), testes do `app/src-tauri` (30), `tsc`, `eslint` e `vitest` (289) — todos passaram.

**Riscos residuais:** sem conferência visual em 1366×768 nem de contraste; e2e não atualizados nem executados; WASM não reconstruído; camisa, caixa de entrada e opções seguem recusados durante o dia de jogo.


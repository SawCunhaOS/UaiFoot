---
title: "Story 7.7: Tela da rodada ao vivo"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Uma lesão pendente no minuto do apito, ou vista após sair e voltar, não é avisada na tela ao vivo.
    evidence: |-
      O aviso vive no estado de `useMatchClock` e `MatchLiveDto` não expõe a pendência; o próximo passo aplica a política padrão.
    location: >-
      app/ui/src/api/useMatchLive.ts
    severity: medium
  - summary: >-
      As jornadas e2e não percorrem o dia de jogo e a fixture `uj3-low-confidence.uaifoot` está em formato de save antigo.
    evidence: |-
      Na suíte Chromium os dois testes de UJ-3 falham ao importar a fixture (formato 35, esperado 37).
    location: >-
      app/ui/e2e
    severity: medium
  - summary: >-
      Contraste AA e tamanho dos alvos das telas de partida não têm verificação automatizada.
    evidence: |-
      Só houve um roteiro temporário com axe, removido após a execução.
    location: >-
      app/ui/src/screens/partida
    severity: medium
baseline_revision: 'ba73ebea6c36575b06c1df8e46038901f4ca12a1'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O usuário precisa acompanhar sua partida em tempo real com narração variada, transparência sobre revisões do VAR, estatísticas e placares simultâneos da rodada sem bloquear a interface.

**Approach:** Construir a tela ao vivo sobre `MatchShell.tsx` consumindo `MatchLiveDto` via `match_step(Minuto | Fim)` em um loop de relógio controlado pelo host (`1×`/`2×`/`4×`), montando as frases na UI com `textRng.ts` e `pt-BR/match.json` a partir dos `GameEvent` estruturados.

## Boundaries & Constraints

**Always:** Manter o relógio `1×`/`2×`/`4×` apenas no host/UI; enviar `match_step(Until)` via `GameClient` sem travar o main thread; montar frases exclusivamente via `app/ui/src/i18n/textRng.ts` e `pt-BR/match.json` a partir de `GameEvent` (variante no passado, IDs e números); preservar paridade idêntica entre assistir minuto a minuto e "Pular para o resultado"; combinar texto, número e ícone em badges e barras.

**Never:** Sortear ou formatar narração dentro de `uaifoot-core`; permitir `save()` enquanto `MatchState` estiver aberto; usar timers no núcleo Rust; exibir dados sem contraste AA ou abaixo de `36 px` nos alvos (`44 px` nos controles principais).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Avanço contínuo 1×/2×/4× | Relógio ativo com partida em andamento | Dispara `match_step(Minuto)` no ritmo escolhido, atualiza placar, minuto, fase, barra, estatísticas e jogos paralelos | N/A |
| Modo "Todas as partidas" (grade simultânea) | Usuário alterna visualização entre "Minha partida" e "Rodada simultânea" | Exibe todos os jogos da rodada em grade ao vivo (escudos, placar, autores de gols, cartões vermelhos e minuto), destacando o jogo do usuário; **somente a partida do usuário permite intervenções** (outros jogos são somente leitura) | Tentativa de comando em outra partida é recusada pelo engine |
| Revisão do VAR | `GameEvent` com variante de checagem/decisão VAR | Bloco destacado exibe selo "VAR em análise", segundos gastos na checagem e decisão final confirmada/anulada | N/A |
| Pular para o resultado | Clique em "Pular para o resultado" | Chama `match_step(Fim)` uma vez, conclui todas as partidas da data e abre tela pós-jogo | N/A |
| Tentativa de saída / salvamento | Clique em Sair com jogo aberto | Exibe aviso de saída para gestão mantendo partida pendente sem permitir `save()` até concluir | `ConfirmDialog.tsx` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/match_live.rs` -- `MatchLiveDto`, estatísticas e placares paralelos da rodada
- `crates/engine/src/session.rs` -- `match_step` e bloqueio de `save()` durante partida aberta
- `app/ui/src/layouts/MatchShell.tsx` -- layout tela cheia com barra de placar, controles de tempo e saída
- `app/ui/src/screens/partida/LiveMatchScreen.tsx` -- feed de narração, filtro Completa / Importantes e painéis laterais
- `app/ui/src/screens/inicio/` -- card "Próximo jogo" exibindo botão "Rodada ao vivo" em dia de partida
- `app/ui/src/api/useAdvance.ts` -- roteamento para pré-jogo ao receber `PreMatch`
- `app/ui/src/i18n/textRng.ts` -- seleção determinística de variação de frase por evento
- `app/ui/src/i18n/pt-BR/match.json` -- templates de narração, badges e rótulos do VAR

## Tasks & Acceptance

**Execution:**
- [x] `crates/engine/src/views/match_live.rs` -- expor `MatchLiveDto` com placar, minuto, fase, `events`, estatísticas (posse, finalizações, no alvo, escanteios, faltas, cartões) e `parallelMatches` -- fornecer estado completo da rodada
- [x] `app/ui/src/layouts/MatchShell.tsx` e `app/ui/src/screens/partida/LiveMatchScreen.tsx` -- implementar cabeçalho com escudos, barra de progresso, Iniciar/Pausar, `1×`/`2×`/`4×`, Pular, Sair, filtro e painéis laterais -- entregar HUD ao vivo
- [x] `app/ui/src/i18n/textRng.ts` e `app/ui/src/i18n/pt-BR/match.json` -- implementar montagem de narração por `GameEvent` com destaque de VAR ("VAR em análise", tempo e decisão) -- separar idioma do engine
- [x] `app/ui/src/screens/inicio/` e `app/ui/src/api/useAdvance.ts` -- ligar `PreMatch` à navegação automática e ao botão "Rodada ao vivo" no Início -- garantir acesso em ≤ 2 cliques

**Acceptance Criteria:**
- Given o layout de partida, when o jogo roda, then mostra placar com escudos, minuto, fase, barra de progresso, Iniciar/Pausar, velocidade 1×/2×/4×, "Pular para o resultado" e Sair, com narração i18n via `textRng.ts`, filtro Completa / Só lances importantes e badges com texto.
- Given Avançar recebendo `PreMatch`, when chega o dia do jogo, then a UI leva ao pré-jogo e o card Próximo jogo do Início exibe "Rodada ao vivo".
- Given um lance revisado pelo VAR, when aparece na narração, then destaca "VAR em análise", tempo de checagem e decisão.
- Given os painéis laterais, when o jogo roda, then exibem posse, finalizações, no alvo, escanteios, faltas, cartões e placares dos outros jogos da rodada atualizando juntos.
- Given o alternador de visualização na tela ao vivo ("Minha partida" / "Todas as partidas"), when o usuário escolhe "Todas as partidas", then vê todos os jogos da rodada rodando simultaneamente em grade (escudos, placares, autores de gols, expulsões e minuto, com seu jogo destacado) podendo intervir **somente na própria partida** (os demais jogos ficam em modo somente leitura).

## Implementation Notes

- `ViewKey::MatchLive` (`match_live_dto`) serve o dia aberto ou o último encerrado ao vivo (`GameSession::dia_encerrado`, fora do `SimState`, descartado no próximo `advance`); é o pós-jogo mínimo até a Story 7.9.
- Hosts ganharam `match_step`. No protocolo, `End` joga o dia até fechar (`pular_partida`); as pausas de intervalo e lesão valem para `Minutes(n)`. `GameSession::match_step` não mudou.
- `advance_step` e `AvancarDia` não jogam mais o dia aberto; saiu o "Jogar até o fim".
- Posse: contador `MatchState::posse` no core (minutos com a bola). `MatchState` não é persistido, então o formato do save não muda.
- "No alvo" conta gols e defesas difíceis, o único registro de defesa que o motor emite.
- Os specs e2e não foram alterados. Na suíte Chromium, os dois testes de UJ-3 falham ao importar a fixture `uj3-low-confidence.uaifoot` (formato v35, esperado v37); os outros 12 passam.

## Spec Change Log

## Review Triage Log

### 2026-12-03 — Review pass
- verdicts: 53 findings — high 0, medium 23, low 30, false 0, maybe-false 0
- findings:
  - `[low]` `[reject]` O ramo "VAR confirmou" não é alcançável — checagem silenciosa não é revisão e o motor só emite revisões.
  - `[low]` `[reject]` "VAR em análise" aparece junto da decisão, sem suspense — o evento chega já decidido.
  - `[low]` `[reject]` Sem controles de intervenção na tela — Story 7.8.
  - `[low]` `[reject]` Recusa em "outra partida" testada com atletas alheios — o comando não carrega partida.
  - `[low]` `[reject]` Paridade entre os dois caminhos da UI sem teste — a paridade é provada no motor.
  - `[low]` `[patch]` Confirmação de saída valia no pré-jogo — só com a bola rolando.
  - `[low]` `[reject]` Voltar do navegador não confirma — a partida segue pendente de qualquer forma.
  - `[low]` `[reject]` Asserção de zero saves usa mock — a recusa é testada no motor e no host.
  - `[low]` `[reject]` Pós-jogo é um painel mínimo e transições saem dele — notas são da Story 7.9.
  - `[low]` `[reject]` Grade não testa escudos nem minuto — cosmético.
  - `[medium]` `[defer]` Contraste AA e tamanho dos alvos sem teste automatizado — Story 7.10.
  - `[low]` `[reject]` Barras de progresso com número ao lado — o texto está presente.
  - `[low]` `[reject]` Botões secundários usam o alvo mínimo global — dentro dos 36 px.
  - `[medium]` `[patch]` Chaves de narração sem verificação de cobertura — teste cruza eventos e `match.json`.
  - `[medium]` `[patch]` Adaptadores TS de `matchStep` sem teste — adicionados.
  - `[low]` `[reject]` Mudanças além do intento (botão no Início, filtro, fim do atalho) — pedidas pelo spec ou removem o paliativo.
  - `[medium]` `[defer]` Lesão pendente no apito ou após sair e voltar não é avisada — o DTO precisa expô-la; Story 7.8.
  - `[low]` `[reject]` Aviso e destino do pós-jogo vivem no estado do hook — só ao sair e voltar; o item urgente segue na caixa.
  - `[medium]` `[patch]` Transição de carreira perdida ao sair durante um passo — sempre seguida.
  - `[medium]` `[patch]` Relógio corria com a ficha aberta — suspenso.
  - `[low]` `[patch]` Aviso de saída no pré-jogo — corrigido.
  - `[low]` `[reject]` Segundo controlador de avanço no card do Início — o dia aberto é idempotente no motor.
  - `[medium]` `[patch]` `match_step` do host iniciava a partida sem bloqueio de escalação — mesma verificação do apito.
  - `[low]` `[reject]` Confirmação de VAR inalcançável — ver acima.
  - `[low]` `[patch]` Cartões de comissão fora dos lances importantes — incluídos.
  - `[low]` `[reject]` Sem controles de intervenção — Story 7.8.
  - `[medium]` `[patch]` Posse sem teste direto — comparada ao contador.
  - `[medium]` `[patch]` Demais estatísticas mal verificadas — comparadas aos eventos.
  - `[medium]` `[patch]` Ramos da tela sem teste — adicionados.
  - `[low]` `[reject]` View refeita a cada passo com toda a rodada — manteve o ritmo a 4× no navegador; medir se pesar.
  - `[medium]` `[defer]` e2e não atualizados e fixture UJ-3 em formato antigo — Story 7.10.
  - `[medium]` `[patch]` Host iniciava a partida em pré-jogo sem `IniciarPartida` — bloqueio aplicado.
  - `[medium]` `[patch]` Passo enfileirado rodava depois de Sair — não roda.
  - `[medium]` `[patch]` Demissão ou fim de temporada perdidos com a tela fechada — transição seguida.
  - `[low]` `[patch]` Falha de releitura desmontava a tela — erro só sem dados.
  - `[medium]` `[defer]` Lesão no minuto do apito sem aviso — junto da entrada da 7.8.
  - `[low]` `[patch]` Aviso de saída no pré-jogo — corrigido.
  - `[low]` `[patch]` Diálogo de saída ficava aberto com o dia fechado — fecha.
  - `[low]` `[reject]` "Continuar" perde o destino ao sair e voltar — raro; item segue na caixa.
  - `[low]` `[reject]` `avancarDia` das propostas não avança com a partida rolando — exige propostas abertas no meio do jogo.
  - `[low]` `[reject]` Dia de jogo de seleção sem botão no Início — o avanço e o aviso de dia de jogo levam à partida.
  - `[medium]` `[patch]` Releitura após passo sem teste — adicionado.
  - `[medium]` `[patch]` Transições e interrupção no fechamento sem teste — adicionados.
  - `[medium]` `[patch]` Pausa por lesão e passo recusado sem teste — adicionados.
  - `[low]` `[patch]` Velocidade inicial das configurações sem teste — adicionado.
  - `[medium]` `[patch]` Adaptadores de host sem teste TS — adicionados.
  - `[medium]` `[patch]` Posse não observada — teste contra `MatchState::posse`.
  - `[medium]` `[patch]` Estatísticas e expulsões sem asserção — comparadas por lado.
  - `[medium]` `[patch]` Contrato de eventos e VAR sem teste — DTO fixado e cobertura de narração.
  - `[medium]` `[patch]` Mock de pré-jogo contradizia o contrato — devolve `started: false`.
  - `[low]` `[patch]` Redirecionamento com partida rolando sem teste — adicionado.
  - `[low]` `[patch]` "AO VIVO" e aviso antes do apito — corrigidos.
  - `[low]` `[reject]` "Continuar" depende do estado do hook — raro.

## Design Notes

O timer do host vive em um hook React e agenda a próxima chamada `match_step(Minuto)` somente após a resolução da anterior, evitando fila acumulada no `WorkerClient` ou `TauriClient`.

```typescript
export interface MatchClockState {
  running: boolean;
  speed: 1 | 2 | 4;
  filter: 'all' | 'important';
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine match_live` -- expected: snapshot de estatísticas e placares paralelos validado
- `pnpm --filter uaifoot-ui test LiveMatchScreen` -- expected: narração, VAR, filtro e velocidades passam no Vitest

## Auto Run Result

Status: done

**Resumo:** tela da rodada ao vivo com relógio 1×/2×/4× no host, narração em pt-BR, bloco do VAR, estatísticas, placares paralelos, grade "Todas as partidas", "Pular para o resultado", saída com confirmação, pós-jogo mínimo e botão "Rodada ao vivo" no Início.

**Arquivos:**
- `crates/core/src/match_sim/{state.rs, minute.rs, laws.rs}` — contador de posse.
- `crates/engine/src/{views/match_live.rs, dto.rs, session.rs, session_live_tests.rs}` — view `matchLive` e passos pelo host.
- `crates/web/src/lib.rs`, `app/src-tauri/src/*` — `match_step_json`.
- `app/ui/src/{screens/partida/LiveMatchScreen.tsx, api/useMatchLive.ts, client, i18n, layouts/MatchShell.tsx, screens/inicio, theme}` e testes.

**Revisão:** patches `medium` — bloqueio de escalação no host, transições e passos após sair, relógio sob a ficha, lacunas de teste; `low` — aviso de saída antes do apito, diálogo, erro de releitura, cartões de comissão. 0 `high`. 4 entradas adiadas em 3 itens. Rejeitados:
  - (low) O ramo "VAR confirmou" não é alcançável — checagem silenciosa não é revisão e o motor só emite revisões.
  - (low) "VAR em análise" aparece junto da decisão, sem suspense — o evento chega já decidido.
  - (low) Sem controles de intervenção na tela — Story 7.8.
  - (low) Recusa em "outra partida" testada com atletas alheios — o comando não carrega partida.
  - (low) Paridade entre os dois caminhos da UI sem teste — a paridade é provada no motor.
  - (low) Voltar do navegador não confirma — a partida segue pendente de qualquer forma.
  - (low) Asserção de zero saves usa mock — a recusa é testada no motor e no host.
  - (low) Pós-jogo é um painel mínimo e transições saem dele — notas são da Story 7.9.
  - (low) Grade não testa escudos nem minuto — cosmético.
  - (low) Barras de progresso com número ao lado — o texto está presente.
  - (low) Botões secundários usam o alvo mínimo global — dentro dos 36 px.
  - (low) Mudanças além do intento (botão no Início, filtro, fim do atalho) — pedidas pelo spec ou removem o paliativo.
  - (low) Aviso e destino do pós-jogo vivem no estado do hook — só ao sair e voltar; o item urgente segue na caixa.
  - (low) Segundo controlador de avanço no card do Início — o dia aberto é idempotente no motor.
  - (low) Confirmação de VAR inalcançável — ver acima.
  - (low) Sem controles de intervenção — Story 7.8.
  - (low) View refeita a cada passo com toda a rodada — manteve o ritmo a 4× no navegador; medir se pesar.
  - (low) "Continuar" perde o destino ao sair e voltar — raro; item segue na caixa.
  - (low) `avancarDia` das propostas não avança com a partida rolando — exige propostas abertas no meio do jogo.
  - (low) Dia de jogo de seleção sem botão no Início — o avanço e o aviso de dia de jogo levam à partida.
  - (low) "Continuar" depende do estado do hook — raro.

**Revisão de acompanhamento recomendada:** sim — o ciclo do relógio com saída durante um passo foi corrigido e testado só com cliente simulado; o WASM não foi reconstruído nem o teste em navegador repetido depois das correções.

**Verificação (após os patches):** `cargo fmt --check`, `clippy -D warnings` (workspace e desktop), `cargo test --workspace` (653 passaram, 3 ignorados), `cargo deny check`, `match_live` (6), testes do `app/src-tauri` (30), `tsc`, `eslint` e `vitest` (316) — todos passaram. Antes dos patches, um roteiro temporário no Chrome (1366×768, WASM real) percorreu o dia de jogo sem violações AA nas telas ao vivo.

**Riscos residuais:** e2e UJ-3 falham por fixture em formato antigo; janela Tauri, Firefox e WebKit não conferidos; "No alvo" conta só gols e defesas difíceis; pós-jogo some ao recarregar.


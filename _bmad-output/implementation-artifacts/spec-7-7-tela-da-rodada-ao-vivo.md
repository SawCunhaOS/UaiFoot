---
title: "Story 7.7: Tela da rodada ao vivo"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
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
- [ ] `crates/engine/src/views/match_live.rs` -- expor `MatchLiveDto` com placar, minuto, fase, `events`, estatísticas (posse, finalizações, no alvo, escanteios, faltas, cartões) e `parallelMatches` -- fornecer estado completo da rodada
- [ ] `app/ui/src/layouts/MatchShell.tsx` e `app/ui/src/screens/partida/LiveMatchScreen.tsx` -- implementar cabeçalho com escudos, barra de progresso, Iniciar/Pausar, `1×`/`2×`/`4×`, Pular, Sair, filtro e painéis laterais -- entregar HUD ao vivo
- [ ] `app/ui/src/i18n/textRng.ts` e `app/ui/src/i18n/pt-BR/match.json` -- implementar montagem de narração por `GameEvent` com destaque de VAR ("VAR em análise", tempo e decisão) -- separar idioma do engine
- [ ] `app/ui/src/screens/inicio/` e `app/ui/src/api/useAdvance.ts` -- ligar `PreMatch` à navegação automática e ao botão "Rodada ao vivo" no Início -- garantir acesso em ≤ 2 cliques

**Acceptance Criteria:**
- Given o layout de partida, when o jogo roda, then mostra placar com escudos, minuto, fase, barra de progresso, Iniciar/Pausar, velocidade 1×/2×/4×, "Pular para o resultado" e Sair, com narração i18n via `textRng.ts`, filtro Completa / Só lances importantes e badges com texto.
- Given Avançar recebendo `PreMatch`, when chega o dia do jogo, then a UI leva ao pré-jogo e o card Próximo jogo do Início exibe "Rodada ao vivo".
- Given um lance revisado pelo VAR, when aparece na narração, then destaca "VAR em análise", tempo de checagem e decisão.
- Given os painéis laterais, when o jogo roda, then exibem posse, finalizações, no alvo, escanteios, faltas, cartões e placares dos outros jogos da rodada atualizando juntos.
- Given o alternador de visualização na tela ao vivo ("Minha partida" / "Todas as partidas"), when o usuário escolhe "Todas as partidas", then vê todos os jogos da rodada rodando simultaneamente em grade (escudos, placares, autores de gols, expulsões e minuto, com seu jogo destacado) podendo intervir **somente na própria partida** (os demais jogos ficam em modo somente leitura).

## Implementation Notes

## Spec Change Log

## Review Triage Log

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

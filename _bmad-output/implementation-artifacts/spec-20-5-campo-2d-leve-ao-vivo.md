---
title: "Story 20.5: Campo 2D leve na tela ao vivo (guiado por GameEvent)"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-20-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Acompanhar partidas apenas por texto agrada em sessões rápidas, mas muitos jogadores querem enxergar o desenho tático do time, a movimentação dos lances, expulsões e comemorações de gol de forma visual sem sacrificar a leveza e o determinismo do UaiFoot.

**Approach:** Implementar: (1) modo **ultrarrápido** (sem alocação de telemetria visual) mantido para todas as demais partidas da rodada (IA × IA) e no "Pular"; (2) **telemetria visual efêmera** opcional emitida apenas para a partida acompanhada ao vivo (`setor_ataque`, `origem_passe`/`destino_passe`, `tipo_finalizacao`, usando sub-stream isolado para nunca alterar placar nem hash de save); e (3) o componente `LivePitch2D.tsx` (HTML5 `<canvas>` a 60 fps, baseado em `Docs/prototipo-campo-2d.html`) consumindo esses detalhes em `MatchLiveDto`.

## Boundaries & Constraints

**Always:** Manter toda a animação 2D exclusivamente na camada UI/React (zero mudança em `uaifoot-core` e zero impacto no determinismo ou no hash de save); respeitar paridade idêntica entre assistir no Campo 2D e clicar em "Pular para o resultado"; exibir:
- 22 discos numerados nas cores dos uniformes posicionados conforme formação e postura (atualizando suavemente quando o usuário muda tática/postura);
- **Gol:** pausa visual de 3 segundos no relógio da UI, card central com nome + número do jogador, escudo + nome do clube e minuto, e chuva de confetes nas cores do clube que marcou;
- **Demais lances:** banners claros para escanteio, falta, grande defesa, VAR (com segundos), substituição, cartão amarelo (mini-cartão 🟨 sobre o disco) e expulsão (remove imediatamente o disco do campo e exibe 🟥 no placar);
- **Intervalo (45'):** pausa automática exigindo confirmação do usuário para iniciar o 2º tempo (liberando ajustes táticos e substituições durante o intervalo);
- **Rodada em paralelo:** tabela de jogos em paralelo e Classificação ao vivo visíveis simultaneamente, permitindo intervenções somente na partida do usuário.

**Never:** Introduzir simulação física 2D no `uaifoot-core`; alterar resultados conforme o modo de visualização; manter jogador expulso desenhado no campo; bloquear o botão "Pular para o resultado" durante os 3s de comemoração.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Gol na partida do usuário | `GameEvent::Gol` em `match_step` | Pausa visual de 3s, card com jogador/clube/minuto e confetes nas cores do clube; retoma automaticamente após 3s | "Pular" encerra imediatamente sem esperar 3s |
| Expulsão (vermelho direto ou 2º amarelo) | `GameEvent::CartaoVermelho` | Banner de expulsão, remove a bolinha do jogador do `<canvas>` imediatamente e adiciona 🟥 no placar | Jogador expulso não aparece em lances nem substituições |
| Intervalo (45') | Minuto 45 alcançado | Pausa o relógio, exibe card de intervalo com placar parcial e botão "Confirmar e iniciar 2º tempo"; controles táticos seguem liberados | Só retoma após confirmação do usuário |
| Escanteio / Falta / Defesa / VAR / Substituição | `GameEvent` correspondente | Move bola/jogadores para a zona do lance e exibe banner claro com clube e jogador envolvidos | N/A |
| Alternar visualização | "Campo 2D" / "Todas as partidas simultâneas" | Alterna sem reiniciar o relógio nem perder eventos; jogos paralelos e Live Table seguem atualizando | N/A |

</frozen-after-approval>

## Code Map

- `Docs/prototipo-campo-2d.html` -- protótipo de referência aprovado pelo autor
- `app/ui/src/screens/partida/LivePitch2D.tsx` -- renderizador `<canvas>` 60 fps (campo, 22 discos, rastro da bola, confetes, badges de amarelo e remoção de expulsos)
- `app/ui/src/screens/partida/LiveMatchScreen.tsx` -- integração do alternador Campo 2D / Todas as partidas simultâneas, pausa de 3s no gol, confirmação do 2º tempo no intervalo, banners de eventos e painel lateral com jogos em paralelo + Live Table

## Tasks & Acceptance

**Execution:**
- [ ] `app/ui/src/screens/partida/LivePitch2D.tsx` -- implementar `<canvas>` 60 fps fiel ao protótipo `Docs/prototipo-campo-2d.html` consumindo `MatchLiveDto` -- manter zero regra de simulação no frontend
- [ ] `app/ui/src/screens/partida/LiveMatchScreen.tsx` -- integrar comemoração de gol (3s + confetes + card jogador/clube), banners de falta/escanteio/defesa/VAR/cartões/substituição, confirmação obrigatória do 2º tempo no intervalo e painel de jogos paralelos + Live Table -- entregar experiência completa
- [ ] `app/ui/src/__tests__/` -- testar remoção do disco em expulsão, pausa de 3s no gol (cancelada no Pular), bloqueio no intervalo até confirmação e paridade de hash com modo texto -- garantir confiabilidade

**Acceptance Criteria:**
- Given a tela ao vivo no modo **Campo 2D**, when ocorrem gols, escanteios, faltas, defesas, VAR, cartões amarelos e expulsões, then cada lance é sinalizado com clareza no campo, gols pausam 3s com card (jogador + time) e confetes, expulsões removem o disco do campo e o intervalo (45') exige confirmação para iniciar o 2º tempo.
- Given o modo **Campo 2D** ativo, when comparado ao modo texto ou "Pular para o resultado" com a mesma seed e comandos, then o resultado e o hash do save são 100% idênticos.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Protótipo interativo validado e aprovado em `Docs/prototipo-campo-2d.html`. A opção de visualização padrão (Campo 2D vs. Narração vs. Todas as partidas) pode ser salva em `GameClient.settings`.

## Verification

**Commands:**
- `pnpm --filter @uaifoot/ui test LivePitch2D` -- expected: renderização, expulsão removendo disco, pausa de 3s no gol e confirmação do 2º tempo passam
- `cargo test -p uaifoot-core -- determinism` -- expected: zero alteração no determinismo do core

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html` e `Docs/prototipo-campo-2d.html`)
- Usar `Docs/prototipo-final-uaifoot.html` (integrado à carreira) e `Docs/prototipo-campo-2d.html` como referência canônica do Campo 2D 60 fps.
- Incluir telemetria de passe (linha tracejada azul + ponta de seta), rastro da bola, física anti-sobreposição entre discos, ícone de cartão amarelo no disco, `🟥` no placar ao expulsar, comemoração de gol (3s + confetes) e abertura do Vestiário de intervalo aos `45'`.

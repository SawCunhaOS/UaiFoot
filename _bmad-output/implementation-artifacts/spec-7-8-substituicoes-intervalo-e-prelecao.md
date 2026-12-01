---
title: "Story 7.8: Substituições, intervalo e preleção"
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

**Problem:** Durante uma partida ao vivo, o técnico precisa reagir ao desgaste, às lesões e ao placar fazendo substituições dentro das regras, ajustando formação/postura e realizando a preleção no intervalo.

**Approach:** Conectar a aba/modal "Substituições e tática" sobre `MatchShell` aos comandos determinísticos `SubstituirJogador`, `AlterarTaticaAoVivo`, `PrelecaoIntervalo` e `DecidirLesaoSemTrocas` em `crates/core`, expondo limites de trocas/paradas, resumo do intervalo e reações vindas do motor.

## Boundaries & Constraints

**Always:** Aplicar todas as trocas, mudanças táticas, preleções e decisão de sacrifício via `engine.send(UserCommand)` e `crates/core/src/apply.rs`; respeitar `LawsDef` (padrão 5 trocas em 3 paradas, intervalo livre, `+1`/`+1` na prorrogação, sem retorno e W.O. `< 7` atletas); suportar drag-and-drop, clique origem→destino e teclado (setas + `Enter`) nas substituições; calcular efeitos e reações individuais da preleção exclusivamente em `uaifoot-core`.

**Never:** Permitir retorno de jogador substituído ou exceder paradas/trocas configuradas; aplicar penalidade de sacrifício (`-40%`) ou sorteio de reação na UI; pular pausa obrigatória em lesão que exija troca.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Substituição válida em pausa | Arrasta ou seleciona reserva para titular (`paradasRestantes > 0` ou intervalo) | Atualiza XI, decrementa trocas (e parada se bola rolando), exibe resumo da regra e retoma partida | N/A |
| Intervalo e preleção | Partida pausa automaticamente aos 45'+ | Abre resumo do 1º tempo, permite mudar formação/postura, escolher preleção (Elogiar, Intensidade, Calma) e mostra efeito + reação individual do motor | N/A |
| Lesão sem trocas disponíveis | Titular se lesiona com `trocasRestantes == 0` | Partida pausa em diálogo obrigatório: "Seguir no sacrifício" (`-40%` de rendimento) ou "Ficar com 10" | N/A |
| Limite de trocas/paradas esgotado | Comando de troca com 0 trocas ou 0 paradas fora do intervalo | Recusa substituição mantendo estado íntegro e exibindo motivo pela regra vigente | `CoreError::SubLimitReached` |

</frozen-after-approval>

## Code Map

- `crates/core/src/command.rs` -- variantes `UserCommand` de troca, tática ao vivo, preleção e sacrifício
- `crates/core/src/apply.rs` -- validação determinística e aplicação em `MatchState`
- `crates/core/src/match_sim/laws.rs` -- contagem de trocas/paradas, prorrogação `+1`/`+1`, sacrifício `-40%` e W.O. `< 7`
- `crates/engine/src/views/match_live.rs` -- banco com condição/força, contador de trocas/paradas, resumo do intervalo e reações da preleção
- `app/ui/src/screens/partida/TacticsSubPanel.tsx` -- interface "Substituições e tática" sobre `TacticalGrid.tsx` e lista do banco
- `app/ui/src/screens/partida/HalftimeOverlay.tsx` -- resumo do intervalo, postura/formação e escolha de preleção
- `app/ui/src/components/ConfirmDialog.tsx` -- diálogo de decisão para lesão sem trocas disponíveis
- `app/ui/src/i18n/pt-BR/match.json` -- rótulos das regras, preleções e reações de atletas

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/{command.rs, apply.rs, match_sim/laws.rs}` -- implementar comandos e regras de troca/parada, preleção com reação determinística e lesão sem trocas (`-40%` ou 10 em campo) -- garantir determinismo e integridade das Leis
- [ ] `crates/engine/src/views/match_live.rs` e `dto.rs` -- expor contadores, regras ativas, resumo de intervalo e eventos de reação da preleção -- alimentar UI sem lógica local
- [ ] `app/ui/src/screens/partida/{TacticsSubPanel.tsx, HalftimeOverlay.tsx}` -- implementar trocas por drag/clique/teclado, controle de banco, formação/postura, preleção e modal de lesão -- cumprir UX-DR e acessibilidade
- [ ] `tests/determinism.rs` e `app/ui/src/__tests__/HalftimeAndSubs.test.tsx` -- testar troca, preleção, intervalo grátis, sacrifício e limite de paradas -- assegurar paridade replay

**Acceptance Criteria:**
- Given uma pausa ou intervalo, when abre "Substituições e tática", then permite arrastar reserva sobre titular (ou clique/teclado), mostrando banco com condição e força, contador de trocas/paradas e regras de substituição visíveis.
- Given o intervalo, when exibido, then mostra resumo, mudança de formação e postura e preleção (Elogiar, Cobrar mais intensidade, Pedir calma) com efeito e reação de jogador vindos do engine.
- Given lesão sem trocas disponíveis, when o jogo pausa, then o usuário escolhe "seguir no sacrifício" (`−40%`) ou ficar com 10.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda intervenção durante a partida grava um `UserCommand` com `(data, etapa, minuto)` no log de replay antes de `MatchStep` avançar o minuto seguinte, garantindo reprodutibilidade exata em `uaifoot replay`.

```rust
pub enum TeamTalkOption {
    Praise,
    DemandIntensity,
    AskCalm,
}

pub enum InjuryNoSubsChoice {
    PlayThroughPain, // -40% rendimento no motor
    PlayWithTen,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core match_sim::laws` -- expected: limites 5/3, intervalo livre, `+1`/`+1` e sacrifício `-40%` passam
- `pnpm --filter uaifoot-ui test HalftimeAndSubs` -- expected: fluxo drag/teclado, preleção e diálogo de lesão passam

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html`)
- **Prancheta de substituições estilo Brasfoot:** exibir mapa visual do campo com os 11 titulares posicionados na formação atual, cada card com tag colorida de posição (`GOL/ZAG/LAT/VOL/MEI/ATA`), camisa, força, gols/cartões e barra de cansaço ao vivo (`⚡%`). Ao selecionar um titular (`SAINDO`), o banco de reservas ordenado por posição destaca automaticamente a compatibilidade (`Natural`, `Adaptado`, `Improvisado −25%`).
- **Vestiário unificado no Intervalo (`45'`):** reunir Preleção, Postura, Formação, Mapa de Cansaço e Banco no mesmo modal.
- **Preleção desacoplada do 2º tempo:** clicar em *Motivar / Cobrar / Calma* apenas aplica e destaca a preleção mantendo o jogo pausado no intervalo. Permitir minimizar o vestiário para consultar a Live Table; o 2º tempo só inicia ao clicar explicitamente em **Confirmar e Iniciar 2º Tempo**.

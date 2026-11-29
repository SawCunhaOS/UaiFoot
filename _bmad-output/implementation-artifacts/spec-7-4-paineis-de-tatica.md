---
title: "Story 7.4: Painéis de tática"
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

**Problem:** Posicionar atletas na grade não basta sem controles para escolher formação, postura, marcação, concentração de ataques, funções individuais, capitão, cobradores de bola parada e automações de escalação/rodízio.

**Approach:** Completar os comandos táticos e rotinas determinísticas de escalação automática e rodízio em `crates/core/src/tactics.rs`, expor força do time e opções em `crates/engine/src/views/tactics.rs` e construir a tela `app/ui/src/screens/tatica/` além do atalho "Ajustar tática" no card "Próximo jogo" em `screens/inicio/`.

## Boundaries & Constraints

**Always:** Calcular força do time, sugestão de escalação automática pela condição e rodízio (`< 70%`) exclusivamente no core/engine; exigir `ConfirmDialog.tsx` antes de aplicar escalação automática ou rodízio; enviar alterações por `UserCommand` único em `apply.rs`; manter ligação direta de no máximo 2 cliques a partir do card "Próximo jogo" no Início.

**Never:** Criar heurísticas de escalação ou força do time no React; importar componentes internos de `screens/inicio/` a partir de `screens/tatica/` ou vice-versa; alterar táticas fora de `ComandosDoUsuario` ou partida ao vivo autorizada.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Abertura da tela Tática | Acesso pelo menu ou pelo botão "Ajustar tática" | Exibe os 6 painéis: Formação/estilo (força do time), Postura, Marcação, Ataques, Capitão/cobradores, Jogador selecionado e Banco | N/A |
| Reordenação de pênaltis | Cliques em `↑` / `↓` na lista de cobradores | Envia `UserCommand` e persiste nova ordem determinística de cobradores | N/A |
| Escalação automática ou rodízio | Usuário clica em "Escalação automática" ou "Sugestão de rodízio" | Abre `ConfirmDialog`; ao confirmar, aplica escalação por condição (`< 70%` poupado no rodízio) | Cancelar mantém escalação atual |
| Instrução individual | Seleção de atleta na grade e troca de função/instrução | Atualiza painel Jogador selecionado e recalcula força/familiaridade na View | N/A |
| Elenco sem 11 aptos no rodízio | Menos de 11 atletas com condição `>= 70%` | Preenche vagas restantes pelos mais condicionados disponíveis e sinaliza na prévia | N/A |

</frozen-after-approval>

## Code Map

- `crates/core/src/tactics.rs` -- formação, postura, marcação, foco de ataques, funções individuais, capitão, cobradores (`C`, `FAL`, `ESC`, ordem de pênaltis), escalação automática e rodízio `< 70%`
- `crates/core/src/{command.rs, apply.rs}` -- comandos táticos (`DefinirTatica`, `AplicarEscalacaoAutomatica`, `AplicarRodizio`)
- `crates/engine/src/views/tactics.rs` -- cálculo da força do time, lista de banco/reservas e prévias para confirmação
- `crates/engine/src/views/home.rs` -- inclusão do estado necessário ao botão "Ajustar tática" no card Próximo jogo
- `app/ui/src/screens/tatica/TaticaScreen.tsx` -- composição dos painéis, `TacticalGrid`, `ConfirmDialog` e links para `PlayerDrawer`
- `app/ui/src/screens/inicio/InicioScreen.tsx` -- botão "Ajustar tática" no card Próximo jogo

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/{tactics.rs, command.rs, apply.rs}` -- implementar todos os campos táticos, lista ordenada de pênaltis, `FAL`/`ESC`/`C` e rotinas de escalação automática/rodízio `< 70%` -- garantir efeito real e determinístico na simulação
- [ ] `crates/engine/src/views/tactics.rs` -- expor força do time calculada no engine e recomendações de rodízio -- eliminar duplicação no cliente
- [ ] `app/ui/src/screens/tatica/TaticaScreen.tsx` -- implementar os painéis Formação e estilo, Postura, Marcação, Concentrar ataques, Capitão e cobradores (`↑↓`, `C`, `FAL`, `ESC`), Jogador selecionado e Banco e reservas com `ConfirmDialog` -- atender FR-16 e UX-DR30
- [ ] `app/ui/src/screens/inicio/InicioScreen.tsx` -- adicionar botão "Ajustar tática" no card Próximo jogo navegando para `/tatica` -- cumprir atalho `≤ 2` cliques
- [ ] `crates/core/src/tactics.rs` e `app/ui/src/__tests__/TaticaScreen.test.tsx` -- testar cobranças, `ConfirmDialog`, rodízio `< 70%` e navegação do Início -- validar matriz I/O

**Acceptance Criteria:**
- Given a tela Tática aberta, when renderizada, then exibe Formação e estilo (força do time vinda do engine), Postura, Marcação, Concentrar ataques, Capitão e cobradores (`↑↓`, `C`, `FAL`, `ESC`), Jogador selecionado (função e instruções) e Banco e reservas.
- Given os botões Escalação automática e Sugestão de rodízio (`< 70%` de condição), when acionados e confirmados no `ConfirmDialog`, then aplicam a escalação calculada pelo engine.
- Given o card Próximo jogo na tela Início, when o usuário aciona "Ajustar tática", then navega diretamente à tela Tática.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O comando de rodízio calcula um plano determinístico antes da aplicação e expõe na View os atletas substituídos para o `ConfirmDialog` detalhar a troca ao usuário antes de confirmar.

```rust
pub struct TacticsConfig {
    pub formation_id: FormationId,
    pub mentality: Mentality,
    pub pressing: PressingLevel,
    pub attack_focus: AttackFocus,
    pub captain: PlayerId,
    pub free_kick_taker: PlayerId,
    pub corner_taker: PlayerId,
    pub penalty_order: Vec<PlayerId>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine tactics_panels` -- expected: força do time, ordem de pênaltis e rodízio `< 70%` passam
- `pnpm --filter @uaifoot/ui test TaticaScreen` -- expected: painéis, `ConfirmDialog` e botão no Início passam no Vitest

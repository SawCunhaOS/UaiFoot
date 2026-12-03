---
title: "Story 7.4: Painéis de tática"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Remover marcações em atletas que passem a ser do próprio clube antes de validar a escalação.
    evidence: |-
      `check_escalacao` recusa marcar jogador do clube; só alcançável quando houver transferências.
    location: >-
      crates/core/src/tactics.rs
    severity: low
baseline_revision: 'e14ec21f64e6f73afa4d4e3a4cbf95f2d91e4585'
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
- [x] `crates/core/src/{tactics.rs, command.rs, apply.rs}` -- implementar todos os campos táticos, lista ordenada de pênaltis, `FAL`/`ESC`/`C` e rotinas de escalação automática/rodízio `< 70%` -- garantir efeito real e determinístico na simulação
- [x] `crates/engine/src/views/tactics.rs` -- expor força do time calculada no engine e recomendações de rodízio -- eliminar duplicação no cliente
- [x] `app/ui/src/screens/tatica/TaticaScreen.tsx` -- implementar os painéis Formação e estilo, Postura, Marcação, Concentrar ataques, Capitão e cobradores (`↑↓`, `C`, `FAL`, `ESC`), Jogador selecionado e Banco e reservas com `ConfirmDialog` -- atender FR-16 e UX-DR30
- [x] `app/ui/src/screens/inicio/InicioScreen.tsx` -- adicionar botão "Ajustar tática" no card Próximo jogo navegando para `/tatica` -- cumprir atalho `≤ 2` cliques
- [x] `crates/core/src/tactics.rs` e `app/ui/src/__tests__/TaticaScreen.test.tsx` -- testar cobranças, `ConfirmDialog`, rodízio `< 70%` e navegação do Início -- validar matriz I/O

**Acceptance Criteria:**
- Given a tela Tática aberta, when renderizada, then exibe Formação e estilo (força do time vinda do engine), Postura, Marcação, Concentrar ataques, Capitão e cobradores (`↑↓`, `C`, `FAL`, `ESC`), Jogador selecionado (função e instruções) e Banco e reservas.
- Given os botões Escalação automática e Sugestão de rodízio (`< 70%` de condição), when acionados e confirmados no `ConfirmDialog`, then aplicam a escalação calculada pelo engine.
- Given o card Próximo jogo na tela Início, when o usuário aciona "Ajustar tática", then navega diretamente à tela Tática.

## Implementation Notes

- `DefinirTatica`, `AplicarEscalacaoAutomatica` e `AplicarRodizio` são variantes de `UserCommandDto`; o motor calcula a escalação e grava um único `UserCommand::DefinirEscalacao`, que já carrega a tática inteira (`command.rs`/`apply.rs` sem mudança). A `Escalacao` existente faz o papel do `TacticsConfig` das Design Notes.
- FAL passou a ter efeito: parte das faltas fora da área vira cobrança direta (`minute.rs`). Isso muda a simulação (gols por jogo neutro 3,13 -> 3,21; bandas de calibragem OK): `FORMAT_VERSION` 35 -> 36, `save-v36` e `virada-session.hash` regenerados.
- O card Próximo jogo já tinha o link "Ajustar tática"; só ganhou teste.

## Spec Change Log

## Review Triage Log

### 2026-12-03 — Review pass
- verdicts: 46 findings — high 0, medium 14, low 30, false 2, maybe-false 0
- findings:
  - `[medium]` `[patch]` Reordenar pênaltis era recusado com titular salvo lesionado — o ajuste descarta quem não é titular, com teste.
  - `[medium]` `[patch]` Rodízio dava o reserva descansado por ordem de escalação — o mais cansado escolhe primeiro.
  - `[low]` `[reject]` Reserva pouco mais condicionado e mais fraco entra — o spec pede os mais condicionados.
  - `[low]` `[reject]` Prévia diz que fica quem sai sem substituto — só com menos de 11 aptos, quando o comando é recusado; exigiria novo campo.
  - `[medium]` `[patch]` Pares da prévia arbitrários e saída perdida — pareamento por célula e prévia pelas mudanças líquidas.
  - `[low]` `[reject]` Confirmação não lista perdas de função, capitão e cobradores — exigiria ampliar o DTO da prévia.
  - `[low]` `[reject]` Escalação que não se ajusta derruba a tela — exige célula de outro conjunto de regras ou elenco sem aptos; extremo.
  - `[low]` `[defer]` Adversário marcado que passe ao clube do usuário trava os comandos — depende de transferências, ainda inexistentes.
  - `[low]` `[patch]` Lista de pênaltis sem ordem definida pode divergir do cobrador em jogo — texto de ajuda corrigido.
  - `[low]` `[reject]` Painel do jogador selecionado não acompanha arrasto nem troca — o clique seleciona; sincronizar exigiria mais estado.
  - `[low]` `[patch]` Foco de teclado perdido a cada mudança — controles não são mais desabilitados; mudanças são ignoradas enquanto pendente.
  - `[low]` `[reject]` Mensagem de falha genérica — mapear motivos exigiria novo contrato.
  - `[medium]` `[patch]` Cobrança direta de falta sem teste de comportamento — partida simulada atribui o chute ao designado.
  - `[medium]` `[patch]` Teste do motor quase não verificava as automações — comparação com a escalação salva.
  - `[low]` `[reject]` Força pode saturar em 100 e a geral é média simples — escolha de projeto; sem dano demonstrado no pack.
  - `[low]` `[reject]` Registro do spec divergente do código — a correção seria editar o spec.
  - `[medium]` `[patch]` Painel lista titular que o ajuste retira e a reordenação é recusada — ids filtrados.
  - `[low]` `[patch]` Cadeia de substituições perdia a saída do inelegível — mudanças líquidas.
  - `[low]` `[reject]` Menos de 11 aptos gera prévia enganosa — extremo; comando recusado.
  - `[low]` `[reject]` Escalação salva sem nenhum apto falha a view — extremo.
  - `[low]` `[reject]` Célula só de outro conjunto de regras falha a força — packs usam a mesma grade.
  - `[low]` `[defer]` Marcação em jogador que entra no clube — depende de transferências.
  - `[low]` `[patch]` Ordem de pênaltis exibida pode divergir do batedor — texto corrigido.
  - `[low]` `[patch]` Gol de falta direta anulável por impedimento — não passa mais pela revisão.
  - `[low]` `[patch]` A dica afirmava que a lista é a ordem do motor — texto corrigido.
  - `[medium]` `[patch]` Cobrador designado não verificado em partida — teste de 40 seeds.
  - `[medium]` `[patch]` Instruções e marcação sem verificação de ida e volta — testes no motor e na UI.
  - `[medium]` `[patch]` Comandos de rodízio e automática só verificados por não falhar — asserções da escalação salva.
  - `[medium]` `[patch]` Goleiro por goleiro e prioridade do mais cansado sem teste — casos adicionados.
  - `[medium]` `[patch]` Ajustes táticos e preservação na automática sem asserção — casos adicionados.
  - `[low]` `[patch]` `trocas` pareava por ordem de lista — por célula.
  - `[low]` `[reject]` Prévia diz que fica quem é retirado sem substituto — extremo; exigiria novo campo.
  - `[low]` `[patch]` Saída de inelegível sumia da prévia do rodízio — mudanças líquidas.
  - `[low]` `[patch]` Ordem exibida difere do cobrador em jogo — texto corrigido.
  - `[low]` `[reject]` Rodízio só troca por reserva mais condicionado e goleiro por goleiro — piorar a condição ou pôr linha no gol não atende o intento.
  - `[low]` `[patch]` Pares da prévia automática sem relação de posição — por célula.
  - `[false]` `[reject]` Falta direta altera simulação e versão do save — a tarefa pede efeito real e determinístico na simulação.
  - `[low]` `[reject]` Listas de postura, estilo, função e instrução fixas na UI — enums fixos; não há cálculo no React.
  - `[low]` `[reject]` UI testada só com view montada à mão — a serialização do motor é testada em Rust.
  - `[false]` `[reject]` Persistência dos pênaltis em save/load sem teste — vai na `Escalacao`, coberta pelos goldens de save.
  - `[medium]` `[patch]` Recalcular após mudar função ou instrução sem teste — ida e volta testada.
  - `[low]` `[patch]` Outros controles sem teste na UI — comandos testados.
  - `[low]` `[reject]` Escalação resultante não vista na tela após confirmar — verificada no motor.
  - `[medium]` `[patch]` Aplicação pela condição só verificada por não falhar — escalação comparada à prévia.
  - `[low]` `[patch]` Aviso `tired` e linha de quem segue titular sem teste — casos adicionados.
  - `[medium]` `[patch]` Efeito do cobrador de falta sem teste — partida simulada.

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

## Auto Run Result

Status: done

**Resumo:** painéis de tática (formação e estilo com força do time, postura, marcação, foco de ataques, capitão e cobradores, jogador selecionado, banco), escalação automática e rodízio com confirmação, e cobrança direta de falta na simulação.

**Arquivos:**
- `crates/core/src/{tactics.rs, tactics/tests.rs, lib.rs, match_sim/minute.rs, match_sim/state.rs}` — ajustes táticos, automática, rodízio, força do time e falta direta.
- `crates/engine/src/{dto.rs, views/tactics.rs, views/home.rs}` — comandos `definirTatica`, `aplicarEscalacaoAutomatica`, `aplicarRodizio` e `panel` na view.
- `crates/save/src/format.rs`, `tests/golden/*`, `tests/golden_save.rs` — `FORMAT_VERSION` 36 e goldens.
- `app/ui/src/{screens/tatica, components/TacticalGrid.tsx, api/useTactics.ts, client, bindings.ts, i18n}` e testes.

**Revisão:** patches por entrada: `medium` — reordenação de pênaltis com titular lesionado, prioridade do rodízio, pareamento da prévia, lacunas de teste (falta direta, instruções, automações, ajustes táticos); `low` — falta direta sem anulação por impedimento, texto dos cobradores, foco de teclado, testes de UI. 0 `high`. 1 item adiado. Rejeitados:
  - (low) Reserva pouco mais condicionado e mais fraco entra — o spec pede os mais condicionados.
  - (low) Prévia diz que fica quem sai sem substituto — só com menos de 11 aptos, quando o comando é recusado; exigiria novo campo.
  - (low) Confirmação não lista perdas de função, capitão e cobradores — exigiria ampliar o DTO da prévia.
  - (low) Escalação que não se ajusta derruba a tela — exige célula de outro conjunto de regras ou elenco sem aptos; extremo.
  - (low) Painel do jogador selecionado não acompanha arrasto nem troca — o clique seleciona; sincronizar exigiria mais estado.
  - (low) Mensagem de falha genérica — mapear motivos exigiria novo contrato.
  - (low) Força pode saturar em 100 e a geral é média simples — escolha de projeto; sem dano demonstrado no pack.
  - (low) Registro do spec divergente do código — a correção seria editar o spec.
  - (low) Menos de 11 aptos gera prévia enganosa — extremo; comando recusado.
  - (low) Escalação salva sem nenhum apto falha a view — extremo.
  - (low) Célula só de outro conjunto de regras falha a força — packs usam a mesma grade.
  - (low) Prévia diz que fica quem é retirado sem substituto — extremo; exigiria novo campo.
  - (low) Rodízio só troca por reserva mais condicionado e goleiro por goleiro — piorar a condição ou pôr linha no gol não atende o intento.
  - (false) Falta direta altera simulação e versão do save — a tarefa pede efeito real e determinístico na simulação.
  - (low) Listas de postura, estilo, função e instrução fixas na UI — enums fixos; não há cálculo no React.
  - (low) UI testada só com view montada à mão — a serialização do motor é testada em Rust.
  - (false) Persistência dos pênaltis em save/load sem teste — vai na `Escalacao`, coberta pelos goldens de save.
  - (low) Escalação resultante não vista na tela após confirmar — verificada no motor.

**Revisão de acompanhamento recomendada:** sim — a cobrança direta de falta traz valores de balanceamento novos (8% das faltas fora da área, conversão base de 6%) medidos pela calibragem antes do ajuste do impedimento, e as temporadas longas (testes ignorados) não foram rodadas.

**Verificação (após os patches):** `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` (628 passaram, 3 ignorados), `cargo deny check`, `tactics_panels` (10), testes do `app/src-tauri` (29), `tsc`, `eslint` e `vitest` (276) — todos passaram.

**Riscos residuais:** saves anteriores (formato 35) deixam de abrir; não houve e2e, reconstrução do WASM nem conferência visual em 1366×768.


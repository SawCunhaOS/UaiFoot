---
title: "Story 7.3: Campo tático em grade"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      O id da formação não é atualizado após movimentos livres na grade e continua usado em `fator_encaixe`.
    evidence: |-
      `mover_na_grade` mantém `e.formation`; o painel de formação é a story 7.4.
    location: >-
      crates/core/src/tactics.rs
    severity: low
  - summary: >-
      Conferir na story 7.8 o que `TacticalGrid` precisa para o quadro de substituições ao vivo.
    evidence: |-
      O componente é reutilizável pelas props, mas não há segundo consumidor.
    location: >-
      app/ui/src/components/TacticalGrid.tsx
    severity: low
baseline_revision: 'b760dbe4b17538829fed0543e8852558bb74d7a6'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O usuário precisa posicionar os 11 titulares em um campo em grade cuja dimensão vem do `RuleSet`, enxergando imediatamente a posição real da célula, a perda de familiaridade e impedimentos médicos ou disciplinares.

**Approach:** Implementar a resolução de posição e familiaridade na grade em `crates/core/src/tactics.rs` com `UserCommand::DefinirEscalacao`, projetar `TacticsView` em `crates/engine/src/views/tactics.rs` e construir `app/ui/src/components/TacticalGrid.tsx` com suporte completo a arrastar-e-soltar, clique origem→destino e navegação por setas + `Enter`.

## Boundaries & Constraints

**Always:** Ler as dimensões da grade e penalidades de familiaridade de `crates/rules/src/player_rules.rs` (natural `0%`, adaptado `~10%`, improvisado `~25%`); aplicar alterações apenas via `DefinirEscalacao` (AD-2) com pontos-base inteiros (AD-3); bloquear atletas suspensos ou lesionados com motivo claro e acessível; reutilizar `TacticalGrid.tsx` também nas substituições ao vivo (Story 7.8).

**Never:** Calcular familiaridade ou penalidade na UI; implementar posicionamento separado com/sem bola no marco 0.1; permitir soltar jogador indisponível em célula titular.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Movimentação por drag ou teclado | Jogador apto movido para célula de `PD` sendo `MEI` natural | `DefinirEscalacao` atualiza célula; `TacticsView` retorna familiaridade e etiqueta `improvisado −25%` | N/A |
| Troca entre dois titulares | Origem célula A e destino célula B ocupada | Permuta ambos os titulares atomicamente no mesmo comando | N/A |
| Seleção por setas + Enter | Usuário navega na grade por teclado e confirma origem/destino | Alinha ao mesmo `DefinirEscalacao`, atualizando badge de posição real da célula | N/A |
| Atleta suspenso ou lesionado | Tentativa de arrastar/selecionar atleta indisponível para o campo | Bloqueia soltura no grid e exibe motivo exato (ex.: suspenso / lesionado N dias) | Bloqueio preventivo + feedback i18n |
| Célula fora dos limites da grade | Coordenada além da dimensão configurada no `RuleSet` | Core rejeita comando sem alterar escalação | `CoreError::InvalidGridCell` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/player_rules.rs` -- dimensão configurável da grade tática e tabela de familiaridade
- `crates/core/src/tactics.rs` -- mapeamento célula → posição real (`GOL..CA`), cálculo inteiro de familiaridade e validação de disponibilidade
- `crates/core/src/{command.rs, apply.rs}` -- `UserCommand::DefinirEscalacao` e atualização determinística do time titular
- `crates/engine/src/views/tactics.rs` -- retorno da grade, células ocupadas, posição real e familiaridade por titular
- `app/ui/src/components/TacticalGrid.tsx` -- grade interativa (drag-and-drop, clique origem→destino, setas + `Enter`, bloqueio visual/ARIA)
- `app/ui/src/i18n/pt-BR/tactics.json` -- textos de familiaridade (`natural`, `adaptado`, `improvisado`) e motivos de bloqueio

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/src/{tactics.rs, command.rs, apply.rs}` -- mapear células do `RuleSet` para as 12 posições reais, calcular perda inteira (`0% / ~10% / ~25%`) e impedir titular suspenso ou lesionado -- garantir integridade tática no core
- [x] `crates/engine/src/views/tactics.rs` -- expor células da grade, posição da célula e penalidade de familiaridade formatável -- alimentar `TacticalGrid.tsx`
- [x] `app/ui/src/components/TacticalGrid.tsx` -- implementar arrastar-e-soltar, clique origem→destino, navegação por setas + `Enter` e indicador de bloqueio com motivo -- cumprir FR-16 e UX-DR25
- [x] `crates/core/src/tactics.rs` e `app/ui/src/__tests__/TacticalGrid.test.tsx` -- testar permuta, familiaridade `−25%`, teclado e bloqueio de suspenso/lesionado -- validar matriz I/O

**Acceptance Criteria:**
- Given o campo em grade dimensionado pelo `RuleSet`, when o usuário arrasta um jogador ou escolhe origem e destino por clique ou setas + `Enter`, then a posição real da célula é aplicada via `DefinirEscalacao` e a View devolve a familiaridade correspondente (ex.: `"improvisado −25%"`).
- Given um atleta suspenso ou lesionado, when o usuário tenta posicioná-lo no campo, then a ação é bloqueada e o motivo exato é exibido.

## Implementation Notes

- `posicao_na_grade`, a familiaridade e o bloqueio de inelegíveis já existiam; o core ganhou `mover_na_grade`, `escalacao_prevista`, `elegivel` e `CoreError::InvalidGridCell`.
- A UI envia `UserCommandDto::DefinirEscalacao { playerId, cell }`; o engine monta a escalação completa (fila, gravada ou automática) e grava via `UserCommand::DefinirEscalacao`. A view já reflete o comando na fila.
- Ao mover, outros titulares que ficaram inelegíveis são trocados pelo melhor apto (AD-16); sem isso, dois lesionados travariam qualquer mudança.
- A tela `/tatica` (`screens/tatica/TaticaScreen.tsx`) substitui o placeholder; o DTO é `TacticsBoardView` (`ViewKey::Tactics`).

## Spec Change Log

## Review Triage Log

### 2026-12-03 — Review pass
- verdicts: 41 findings — high 0, medium 11, low 27, false 3, maybe-false 0
- findings:
  - `[medium]` `[patch]` Atleta mandado ao banco podia voltar em outra vaga — `ajustar` passou a excluí-lo da reposição, com teste.
  - `[low]` `[reject]` Movimento troca outros inelegíveis, capitão e cobradores sem avisar — regra AD-16, o campo mostra o resultado; avisar exigiria novo retorno do motor.
  - `[low]` `[reject]` Elenco com menos de 11 aptos não salva — situação extrema; aceitar escalação curta exigiria nova regra.
  - `[low]` `[defer]` O id da formação não muda após movimentos livres e segue usado em `fator_encaixe` — painel de formação é a story 7.4.
  - `[low]` `[reject]` Primeiro movimento grava a escalação automática — é o efeito de definir a escalação; voltar ao automático seria nova função.
  - `[low]` `[patch]` Arrasto cancelado deixava o atleta guardado — `onDragEnd` limpa.
  - `[low]` `[reject]` Mensagem de recusa genérica e persistente — a UI bloqueia os casos comuns antes; mapear erros exigiria novo contrato.
  - `[low]` `[patch]` Clique durante gravação limpava a seleção sem efeito — retorno antecipado.
  - `[low]` `[patch]` Rótulos acessíveis omitiam camisa, posição e condição; `aria-pressed` em célula vazia — corrigido.
  - `[low]` `[reject]` Links de nome somam paradas de tab — necessários para abrir a ficha por teclado (story 7.2).
  - `[low]` `[reject]` Célula não mostra condição nem posição natural; familiaridade sem cor — o texto informa; não é exigido.
  - `[low]` `[reject]` Motivo do bloqueio duplica regra de `apto` — hoje consistente; unificar exigiria nova API no core.
  - `[medium]` `[patch]` Lacunas de teste no comando, bloqueios e UI — testes adicionados.
  - `[low]` `[patch]` Arrasto obsoleto após cancelamento — `onDragEnd`.
  - `[low]` `[reject]` Menos de 11 aptos gera recusa genérica — extremo; ver linha equivalente.
  - `[medium]` `[patch]` Atleta recém-reservado retorna em vaga de inelegível — excluído da reposição.
  - `[low]` `[reject]` Célula fora da grade da tela aparece como banco — os packs usam a mesma grade; exigiria estado novo.
  - `[low]` `[patch]` Destino escolhido com gravação pendente descartava a seleção — retorno antecipado.
  - `[low]` `[reject]` Lesionado e suspenso mostra só a lesão — exigiria lista de motivos no DTO.
  - `[medium]` `[patch]` `definirEscalacao` nunca passava pelo despacho do motor — teste de sessão.
  - `[medium]` `[patch]` Asserções de nada enviado rodavam antes do envio — flush e mensagem `benchOnEmpty`.
  - `[medium]` `[patch]` Recusa e atualização da view sem teste — casos adicionados.
  - `[low]` `[patch]` `Escape` não observado — caso adicionado.
  - `[medium]` `[patch]` Motivos de bloqueio não verificados no motor — Lesionado, Convocado e ForaDoClube testados.
  - `[medium]` `[patch]` Caminho serializado e sem clube da view não exercitado — `serialize_view` testado.
  - `[medium]` `[patch]` Rota `/tatica` sem verificação — teste em `shell-shortcuts`.
  - `[low]` `[patch]` Fallback `tactics` do worker sem teste — asserção adicionada.
  - `[low]` `[patch]` Arrasto obsoleto (outros achados) — `onDragEnd`.
  - `[low]` `[reject]` Permuta com bloqueado repõe outro atleta na origem — o bloqueado não pode ficar no campo (AD-16).
  - `[low]` `[reject]` Primeiro movimento grava a escalação automática inteira — esperado ao definir.
  - `[low]` `[reject]` Grade vem do conjunto `padrao` — o spec não define regra por competição e a UI não gera célula fora dele.
  - `[false]` `[reject]` Regras extras de banco em célula vazia e gol vazio — necessárias para manter 11 titulares com goleiro.
  - `[false]` `[reject]` Percentual arredondado no motor — vem de pontos-base inteiros do `RuleSet`, como exigido.
  - `[low]` `[reject]` Só um motivo de bloqueio exibido — exigiria lista no DTO.
  - `[medium]` `[patch]` Arrastar-e-soltar bloqueado pelo manipulador nativo do Tauri no Windows — `dragDropEnabled: false`.
  - `[low]` `[patch]` `improvisado −25%` sem teste de ponta no motor — asserção adicionada.
  - `[low]` `[patch]` Atualização do distintivo após movimento sem teste — caso adicionado.
  - `[medium]` `[patch]` Caminho completo do comando sem teste — teste de sessão.
  - `[false]` `[reject]` `Enter` simulado por clique — o alvo é um `<button>` nativo.
  - `[low]` `[patch]` Bloqueios `convocado`/`foraDoClube` sem teste — asserções no motor.
  - `[low]` `[defer]` Reuso na story 7.8 é só estrutural — o quadro de substituições é daquela story.

## Design Notes

Cada célula da grade traduz `(col, row)` para uma `PositionCode` segundo a matriz configurada no `RuleSet`, e `TacticalGrid.tsx` abstrai os três modos de entrada (pointer drag, clique duplo-passo e setas + `Enter`) sobre um único callback `onAssignSlot(source, target)`.

```rust
pub enum FamiliarityTier {
    Natural,      // 0% perda
    Adapted,      // ~10% perda
    Improvised,   // ~25% perda
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine tactical_grid` -- expected: familiaridade, limites de célula e bloqueio de indisponíveis passam
- `pnpm --filter @uaifoot/ui test TacticalGrid` -- expected: drag, clique origem→destino e setas + `Enter` passam no Vitest

## Auto Run Result

Status: done

**Resumo:** tela `/tatica` com o campo em grade (`TacticalGrid`): arrastar-e-soltar, clique origem→destino e setas + `Enter`, familiaridade e bloqueios vindos do motor.

**Arquivos:**
- `crates/core/src/{tactics.rs, tactics/tests.rs, error.rs, lib.rs}` — `mover_na_grade`, `escalacao_prevista`, `elegivel`, `InvalidGridCell`.
- `crates/engine/src/{dto.rs, views/tactics.rs, views/squad.rs}` — `TacticsBoardView`, `ViewKey::Tactics`, comando `DefinirEscalacao` e testes.
- `app/ui/src/{components/TacticalGrid.tsx, screens/tatica/TaticaScreen.tsx, api/useTactics.ts, i18n, router.tsx, theme/global.css, client, bindings.ts}` e testes.
- `app/src-tauri/tauri.conf.json` — `dragDropEnabled: false`.

**Revisão:** patches por entrada: `medium` — reservado que voltava ao time, arrastar-e-soltar no Windows, lacunas de teste do comando/views/UI; `low` — arrasto obsoleto, clique durante gravação, rótulos acessíveis, testes menores; 0 `high`. 2 itens adiados. Rejeitados:
  - (low) Movimento troca outros inelegíveis, capitão e cobradores sem avisar — regra AD-16, o campo mostra o resultado; avisar exigiria novo retorno do motor.
  - (low) Elenco com menos de 11 aptos não salva — situação extrema; aceitar escalação curta exigiria nova regra.
  - (low) Primeiro movimento grava a escalação automática — é o efeito de definir a escalação; voltar ao automático seria nova função.
  - (low) Mensagem de recusa genérica e persistente — a UI bloqueia os casos comuns antes; mapear erros exigiria novo contrato.
  - (low) Links de nome somam paradas de tab — necessários para abrir a ficha por teclado (story 7.2).
  - (low) Célula não mostra condição nem posição natural; familiaridade sem cor — o texto informa; não é exigido.
  - (low) Motivo do bloqueio duplica regra de `apto` — hoje consistente; unificar exigiria nova API no core.
  - (low) Menos de 11 aptos gera recusa genérica — extremo; ver linha equivalente.
  - (low) Célula fora da grade da tela aparece como banco — os packs usam a mesma grade; exigiria estado novo.
  - (low) Lesionado e suspenso mostra só a lesão — exigiria lista de motivos no DTO.
  - (low) Permuta com bloqueado repõe outro atleta na origem — o bloqueado não pode ficar no campo (AD-16).
  - (low) Primeiro movimento grava a escalação automática inteira — esperado ao definir.
  - (low) Grade vem do conjunto `padrao` — o spec não define regra por competição e a UI não gera célula fora dele.
  - (false) Regras extras de banco em célula vazia e gol vazio — necessárias para manter 11 titulares com goleiro.
  - (false) Percentual arredondado no motor — vem de pontos-base inteiros do `RuleSet`, como exigido.
  - (low) Só um motivo de bloqueio exibido — exigiria lista no DTO.
  - (false) `Enter` simulado por clique — o alvo é um `<button>` nativo.

**Revisão de acompanhamento recomendada:** sim — o arrastar-e-soltar no desktop (em especial Windows) não foi testado em janela real, e não houve e2e nem conferência visual da tela.

**Verificação (após os patches):** `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` (618 passaram, 3 ignorados), `cargo deny check`, `tactical_grid` (4), testes do `app/src-tauri` (29), `tsc`, `eslint` e `vitest` (258) — todos passaram.

**Riscos residuais:** o WASM precisa ser reconstruído (`pnpm wasm:build`) antes de abrir `/tatica` no navegador; cada movimento acrescenta um comando à fila até o dia avançar.


---
title: "Story 7.1: Elenco"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      A visão de tática lê a numeração gravada, e o Elenco mostra a prevista com a fila.
    evidence: |-
      crates/engine/src/views/tactics.rs usa club.numeracao; nenhum consumidor na UI hoje.
    location: >-
      crates/engine/src/views/tactics.rs
    severity: medium
  - summary: >-
      Limites de rodízio e amarelos saem do conjunto "padrao", não do conjunto da próxima partida.
    evidence: |-
      Mesmo padrão de views/player.rs; só diverge com pack que use outro conjunto com limites diferentes.
    location: >-
      crates/engine/src/views/squad.rs
    severity: low
  - summary: >-
      cargo deny falha porque pin-project-lite 0.2.18 foi retirada (yanked).
    evidence: |-
      Cargo.lock não foi alterado por esta story; resolve com cargo update -p pin-project-lite.
    location: >-
      Cargo.lock
    severity: medium
baseline_revision: '0979bb1b2690b93f203da54671b5619819dd7d86'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O usuário precisa inspecionar o grupo profissional e os juniores do clube em uma única visão confiável para comparar condição, moral, força e impedimentos disciplinares ou médicos antes de escalar ou ajustar a numeração.

**Approach:** Expor uma `SquadView` dedicada em `crates/engine/src/views/squad.rs` sobre `GameClient` e renderizá-la na tela `app/ui/src/screens/elenco/` dentro de `AppShell.tsx`, aplicando trocas de camisa via `UserCommand` determinístico em `crates/core/src/{command.rs, apply.rs, tactics.rs}`.

## Boundaries & Constraints

**Always:** Manter cálculos de força, média de estrelas e situação exclusivamente no engine/core em pontos-base inteiros (AD-3); mutar numeração somente via `engine.send(UserCommand)` por etapa-barreira (AD-2); sincronizar DTOs `camelCase` em `app/ui/src/bindings.ts` via `specta` (AD-5); garantir layout `1366×768` sem scroll horizontal, contraste AA, alvos `≥ 36 px` e todos os textos em `app/ui/src/i18n/pt-BR/*.json`.

**Never:** Calcular médias ou potenciais no TypeScript; exibir colunas de contrato, salário, valor de mercado, satisfação ou ações de mercado no marco 0.1; gerar insatisfação por troca de camisa; importar outras telas a partir de `screens/elenco/`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Abertura da tela Elenco | Clube do usuário com profissionais e juniores | Abas Profissionais/Juniores, filtro `Todos/GOL/DEF/MEI/ATA`, ordenação `Nº/Força/Idade/Condição` e todas as colunas | N/A |
| Atleta júnior | Aba Juniores selecionada | Exibe faixa qualitativa de potencial via chave i18n em vez de valor exato | N/A |
| Troca de camisa livre | `DefinirNumero { player_id, numero: 10 }` com 10 vago | Atualiza camisa do atleta e invalida query da tela | N/A |
| Permuta de camisa ocupada | `DefinirNumero` para número já usado por colega | Permuta automaticamente os números entre os dois atletas do elenco | N/A |
| Dados inválidos na troca | Número fora de `1..=99` ou atleta de outro clube | Rejeita comando sem mutar estado e mantém número anterior | `CoreError` mapeado para toast i18n |

</frozen-after-approval>

## Code Map

- `crates/core/src/command.rs` -- variante `UserCommand::DefinirNumero` e `OrderKey` estável
- `crates/core/src/apply.rs` -- validação de dono e aplicação determinística da numeração
- `crates/core/src/tactics.rs` -- permuta automática de números em uso no elenco
- `crates/engine/src/views/squad.rs` -- montagem de `SquadView`, profissionais/juniores e situação textual
- `crates/engine/src/dto.rs` -- DTOs `SquadView` e `SquadPlayerRow` com derivação `specta`
- `app/ui/src/api/useSquad.ts` -- hooks de leitura e mutação de numeração via `GameClient`
- `app/ui/src/screens/elenco/ElencoScreen.tsx` -- abas `PillTabs`, `DataTable`, `MeterBar`, `StarRating` e editor de `Nº`
- `app/ui/src/i18n/pt-BR/squad.json` -- chaves de situação, características e faixas de potencial

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/src/{command.rs, apply.rs, tactics.rs}` -- implementar `DefinirNumero` com faixa `1..=99` e permuta automática -- garantir escrita única determinística
- [x] `crates/engine/src/views/squad.rs` -- projetar profissionais, juniores (faixa qualitativa), força, média ★, condição, moral, `C`, até 2 características e situação -- evitar lógica no frontend
- [x] `app/ui/src/screens/elenco/ElencoScreen.tsx` -- implementar abas, filtros por posição, ordenação, cliques no nome para `PlayerDrawer` e edição inline de `Nº` -- atender UX-DR29 e acessibilidade
- [x] `crates/core/src/tactics.rs` e `app/ui/src/__tests__/ElencoScreen.test.tsx` -- testar permuta, rejeição de camisa inválida, filtros, ordenação e ausência de colunas de contrato/mercado -- validar matriz I/O

**Acceptance Criteria:**
- Given a tela Elenco aberta, when o usuário alterna Profissionais/Juniores, filtra por `Todos/GOL/DEF/MEI/ATA` e ordena por `Nº/Força/Idade/Condição`, then vê Nº, Pos, Jogador (`C` e traços), Caract., Idade, Força, Média ★, Condição (número + barra), Moral e Situação textual sem colunas de contrato, salário, satisfação ou mercado.
- Given a aba Juniores, when renderizada, then cada atleta exibe faixa qualitativa de potencial em `pt-BR`.
- Given a coluna `Nº`, when o usuário altera a camisa para um número em uso, then `UserCommand` permuta os dois números deterministicamente no core.

## Implementation Notes

- `DefinirNumero` is the former `UserCommand::DefinirNumeracao`, renamed in place (same variant index and fields `clube`, `jogador`, `numero`, so the save format is unchanged). It now swaps instead of rejecting a number in use; a holder swapped with an unnumbered player ends up without a number. `UserCommandDto::DefinirNumero { playerId, numero }` carries no club: the engine resolves the user's club.
- `send` only enqueues, so `SquadView` projects the numbering (`numeracao_prevista`) and captain as they will be once the queue is applied.
- Assumed definitions: "dúvida" = fit but below `condicao_rodizio`; "pendurado" = one yellow from suspension; average rating shows `s/n` below `min_jogos_media_temporada`.
- `PlayerDrawer` is a minimal shell (summary only, no deep link) for Story 7.2; `DataTable` is a plain native table for Story 8.1 to extend. Traits are shown in the `Caract.` column; the `Jogador` column has the name and `C`.

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 30 findings — high 0, medium 11, low 15, false 4, maybe-false 0
- findings:
  - `[low]` `[defer]` intent: número gravado só muda na barreira; tática pode divergir — adiado (visão de tática).
  - `[low]` `[reject]` intent: permuta sem número anterior deixa o dono sem camisa — consequência direta da permuta.
  - `[low]` `[reject]` intent: um único toast para qualquer recusa — o spec pede toast i18n; mapear variantes adiciona superfície.
  - `[low]` `[reject]` intent: nenhum teste liga o motor real à tela — as jornadas e2e exercitam o WASM real.
  - `[medium]` `[patch]` intent: 1366×768 e AA não demonstrados — verificados com axe e largura em Chrome nos temas escuro e claro; contraste da aba no tema claro corrigido.
  - `[medium]` `[patch]` verification: asserções de player_view removidas — restauradas.
  - `[medium]` `[patch]` verification: capitão sem teste no motor — coberto, salvo e na fila.
  - `[medium]` `[patch]` verification: precedência de situação e mínimo de jogos sem teste — casos adicionados.
  - `[medium]` `[patch]` verification: valores e ordem da view sem asserção — adicionados.
  - `[medium]` `[patch]` verification: teste de ordenação não distinguia idade de força — fixture ajustada.
  - `[medium]` `[patch]` verification: estados sem clube e erro de carga sem teste — adicionados.
  - `[low]` `[patch]` verification: fallback `squad` do worker sem teste — incluído no laço.
  - `[medium]` `[patch]` verification: foco perdido após trocar a camisa — botão usa aria-disabled; teste novo.
  - `[low]` `[defer]` verification: tactics_view diverge — mesmo adiado.
  - `[low]` `[defer]` edge: conjunto de regras diferente de padrao — adiado.
  - `[low]` `[reject]` edge: amarelos_suspensao = 1 com zero amarelos mostra Apto — marcar o elenco inteiro como pendurado seria ruído; o pack padrão usa 3.
  - `[low]` `[patch]` edge: pos e setor contraditórios sem posição natural — setor deriva da posição escolhida.
  - `[medium]` `[patch]` edge: foco no corpo após Enter — corrigido acima.
  - `[low]` `[reject]` edge: entrada não numérica descartada sem aviso — raro, exige ramo novo.
  - `[medium]` `[patch]` edge: asserções removidas de player_view — restauradas.
  - `[low]` `[reject]` blind: sair do campo descarta a edição — comportamento intencional documentado no componente.
  - `[false]` `[reject]` blind: regras ausentes produzem valores errados — um mundo carregado sempre tem conjunto de regras.
  - `[low]` `[reject]` blind: Duvida esconde Pendurado — a view mostra só a situação mais grave, por desenho.
  - `[low]` `[patch]` blind: segundo main aninhado — trocado por div.
  - `[low]` `[reject]` blind: semântica de abas do PillTabs — componente anterior à story.
  - `[false]` `[reject]` blind: botão da camisa sem largura mínima — a regra global de button já define min-width.
  - `[low]` `[reject]` blind: gaveta omite fatos — a ficha completa é a Story 7.2.
  - `[low]` `[reject]` blind: data-status sem CSS — ícone e texto já distinguem sem depender de cor.
  - `[false]` `[reject]` blind: renomear o comando quebra saves — o formato grava o índice da variante, inalterado.
  - `[false]` `[reject]` blind: faltam confirmações na permuta — o spec pede permuta automática.


## Design Notes

`SquadView` separa duas coleções ordenadas deterministicamente (`professionals` e `youth`) e envia apenas chaves de situação e potencial para o i18n, preservando a separação estrita do marco 0.1 sem campos financeiros.

```rust
pub struct SquadPlayerDto {
    pub id: PlayerId,
    pub shirt_number: Option<u8>,
    pub pos: PositionCode,
    pub name: String,
    pub is_captain: bool,
    pub traits: Vec<TraitId>,
    pub age: u8,
    pub overall: u8,
    pub avg_rating_tenths: Option<u16>,
    pub condition: u8,
    pub morale: u8,
    pub status_tag: SquadStatusDto,
    pub potential_band: Option<PotentialBandDto>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine squad` -- expected: testes de permuta de camisa e `SquadView` passam
- `pnpm --filter @uaifoot/ui test ElencoScreen` -- expected: suíte Vitest passa sem warnings de i18n ou acessibilidade

## Auto Run Result

Status: done

- Implementação: SquadView no engine, comando DefinirNumero com permuta, tela Elenco.
- Ajuste visual pedido pelo usuário, no mesmo commit, comparando com Docs/prototipo-final-uaifoot.html: estrutura do shell (ícones, escudo, tema, rodapé), cabeçalhos, tabela com ordenação no cabeçalho e busca, Início, Caixa de entrada, Calendário, Novo jogo, tela inicial em `/`; correções de temporada, próximo compromisso, datas ISO, plural e prazo de item respondido.
- Desvio do protótipo mantido por causa do spec: filtros GOL/DEF/MEI/ATA e nenhuma coluna de contrato ou salário.
- Verificação: fmt, clippy, cargo test (610 passam, 3 ignorados), vitest (238), typecheck, lint, Playwright em Chrome do sistema (14), axe e largura nas telas alteradas. cargo deny falha (ver deferred). Firefox, WebKit e tauri-driver não rodaram.
- Revisão de acompanhamento recomendada: o ajuste visual não passou pelos revisores.

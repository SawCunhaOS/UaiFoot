---
title: "Story 7.8: Substituições, intervalo e preleção"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Sem troca manual no intervalo, as substituições automáticas por cansaço ainda mudam o time do usuário ao iniciar o 2º tempo.
    evidence: |-
      Comportamento da Story 7.5 que mantém iguais o dia assistido e o pulado; precisa de decisão de produto.
    location: >-
      crates/core/src/match_sim/minute.rs
    severity: medium
baseline_revision: 'b05e9ccd41d59cb985e33d400c6453fd7a5983b6'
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
- [x] `crates/core/src/{command.rs, apply.rs, match_sim/laws.rs}` -- implementar comandos e regras de troca/parada, preleção com reação determinística e lesão sem trocas (`-40%` ou 10 em campo) -- garantir determinismo e integridade das Leis
- [x] `crates/engine/src/views/match_live.rs` e `dto.rs` -- expor contadores, regras ativas, resumo de intervalo e eventos de reação da preleção -- alimentar UI sem lógica local
- [x] `app/ui/src/screens/partida/{TacticsSubPanel.tsx, HalftimeOverlay.tsx}` -- implementar trocas por drag/clique/teclado, controle de banco, formação/postura, preleção e modal de lesão -- cumprir UX-DR e acessibilidade
- [x] `tests/determinism.rs` e `app/ui/src/__tests__/HalftimeAndSubs.test.tsx` -- testar troca, preleção, intervalo grátis, sacrifício e limite de paradas -- assegurar paridade replay

**Acceptance Criteria:**
- Given uma pausa ou intervalo, when abre "Substituições e tática", then permite arrastar reserva sobre titular (ou clique/teclado), mostrando banco com condição e força, contador de trocas/paradas e regras de substituição visíveis.
- Given o intervalo, when exibido, then mostra resumo, mudança de formação e postura e preleção (Elogiar, Cobrar mais intensidade, Pedir calma) com efeito e reação de jogador vindos do engine.
- Given lesão sem trocas disponíveis, when o jogo pausa, then o usuário escolhe "seguir no sacrifício" (`−40%`) ou ficar com 10.

## Implementation Notes

- O motor da 7.5 ja tinha os comandos (`ComandoAoVivo`: troca, tatica, postura, prelecao, sacrificio, sair sem reposicao); `TeamTalkOption`/`InjuryNoSubsChoice` das Design Notes sao `Prelecao` e as duas ultimas variantes. Novo no core: `CoreError::SubLimitReached`, a formacao ao vivo redistribui quem esta em campo, e a fala escolhida fica no estado.
- Hosts: `UserCommandDto::AoVivo { command: LiveCommandDto }`; `MatchLiveDto.userTeam` traz campo, banco, limites, lesao pendente e vestiario.
- Lesao pendente abre decisao obrigatoria (tambem apos sair e voltar, ou no minuto do apito); no intervalo, `Iniciar` e `Pular` ficam bloqueados ate o vestiario confirmar o 2o tempo.
- Verificacao: `cargo fmt/clippy/test/deny`, `bindings --check`, `tsc`, `eslint`, `vitest`, `vite build`. Sem passada manual em navegador/desktop.

## Spec Change Log

## Review Triage Log

### 2026-12-03 — Review pass
- verdicts: 40 findings — high 0, medium 18, low 22, false 0, maybe-false 0
- findings:
  - `[low]` `[reject]` Os nomes de comando do intento não existem; a tela reusa `ComandoAoVivo` da 7.5 — mesma função.
  - `[low]` `[reject]` A pausa obrigatória por lesão é garantida pela UI; no motor um novo passo aplica a política padrão — é o desenho da 7.5 que iguala assistir e pular, e a UI agora lê a pendência da view.
  - `[low]` `[reject]` Motivo da recusa vem dos contadores na UI e a recusa do motor é genérica — a UI bloqueia antes com a regra vigente.
  - `[medium]` `[patch]` Teclado não atravessa banco e campo — o foco passa ao campo após escolher o reserva.
  - `[low]` `[reject]` Fechar o painel não retoma uma partida pausada e a troca não solta o relógio — o relógio volta ao estado anterior.
  - `[low]` `[reject]` Explicação das preleções é texto fixo — o efeito e a reação vêm do motor.
  - `[low]` `[reject]` Elegibilidade na lesão inclui paradas e banco vazio, e as saídas sem troca aparecem mesmo com troca — escolhas válidas pelas Leis.
  - `[low]` `[reject]` UI testada com cliente simulado e sem passada real — jornada de ponta a ponta é a 7.10.
  - `[low]` `[reject]` Modal em vez de aba e rótulo "um a menos" — o rótulo vale também com o time já reduzido.
  - `[medium]` `[patch]` Diálogo obrigatório focava a escolha irreversível — foco no próprio diálogo.
  - `[medium]` `[patch]` Respostas à lesão duplicáveis ou conflitantes — um envio pendente por vez.
  - `[low]` `[patch]` Dois caminhos de erro diferentes na lesão — um só.
  - `[medium]` `[patch]` Comando recusado não relia a view — relê.
  - `[low]` `[patch]` Texto das regras somava o bônus da prorrogação duas vezes — corrigido.
  - `[low]` `[patch]` Troca oferecida na lesão do primeiro minuto da prorrogação sem parada — calculada sobre o minuto que vai rodar.
  - `[low]` `[patch]` Texto "só no intervalo" errado quando o intervalo conta parada — corrigido.
  - `[medium]` `[patch]` Quem entrava perdia a vaga, o papel e as bolas paradas numa mudança posterior — herdados.
  - `[low]` `[reject]` Preleção não vale para quem entra depois — é quando a fala acontece.
  - `[medium]` `[patch]` Setas não levavam do banco ao campo, com `preventDefault` indevido — corrigido.
  - `[medium]` `[patch]` Dados do cartão escondidos de leitores de tela e `meter` dentro de botão — ligados por `aria-describedby`.
  - `[low]` `[reject]` Arrastar titular sobre reserva não funciona — a matriz pede reserva sobre titular.
  - `[low]` `[patch]` Dias de lesão nunca exibidos — exibidos.
  - `[medium]` `[patch]` Lacunas de teste de reposicionamento, determinismo, recusas e nome do lesionado — cobertas.
  - `[low]` `[patch]` Painel ficava marcado como aberto após lesão ou intervalo — reiniciado.
  - `[low]` `[patch]` Troca recusada oferecida na prorrogação — mesma correção.
  - `[low]` `[reject]` Segunda lesão no mesmo minuto oferece o reserva já usado — exige duas lesões do time no mesmo minuto.
  - `[low]` `[patch]` Lesionado em atendimento não podia ser trocado pela UI — permitido.
  - `[medium]` `[patch]` Decisão de lesão clicável duas vezes — bloqueada.
  - `[medium]` `[patch]` Recusa na resposta à lesão deixava o diálogo preso a uma view velha — relê.
  - `[medium]` `[patch]` Painel aberto pausando o relógio sem teste — adicionado.
  - `[medium]` `[patch]` Botões da lesão com troca disponível sem teste — adicionados.
  - `[medium]` `[patch]` `Postura` e `SairSemReposicao` pelo DTO sem teste — adicionados.
  - `[medium]` `[patch]` Mudança de formação sem teste de estilos — adicionado.
  - `[medium]` `[patch]` Reposicionamento sem teste de sacrifício, preleção e time reduzido — adicionado.
  - `[medium]` `[patch]` `can_substitute` do motor sem teste — adicionado.
  - `[low]` `[patch]` Recusa de troca nos pênaltis sem teste — adicionado.
  - `[low]` `[patch]` Setas no banco sem teste — adicionado.
  - `[medium]` `[patch]` Recusa de lesão e de preleção sem teste — adicionados.
  - `[low]` `[reject]` Foco pode saltar ao fechar a ficha aberta de dentro do modal — correção maior que o incômodo.
  - `[medium]` `[defer]` Substituições automáticas por cansaço ainda podem mudar o time do usuário ao iniciar o 2º tempo — decisão de produto.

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

## Auto Run Result

Status: done

**Resumo:** substituições, formação e postura ao vivo, vestiário do intervalo com preleção e reações do motor, e decisão obrigatória em lesão.

**Arquivos:**
- `crates/core/src/{error.rs, tactics.rs, match_sim/}` — erro de limite, redistribuição na formação, herança de vaga, prévia da troca na lesão.
- `crates/engine/src/{dto.rs, views/match_live.rs}` — comandos ao vivo pelo host e visão do time do usuário.
- `app/ui/src/{screens/partida/, components/, api/useMatchLive.ts, i18n, theme}` — painel, vestiário, diálogo de lesão e teclado.

**Revisão:** patches `medium` — foco e envio único no diálogo de lesão, releitura após recusa, herança de vaga, teclado, leitores de tela, lacunas de teste; `low` — textos das regras, prorrogação, dias de lesão. 0 `high`. 1 adiado. Rejeitados:
  - (low) Os nomes de comando do intento não existem; a tela reusa `ComandoAoVivo` da 7.5 — mesma função.
  - (low) A pausa obrigatória por lesão é garantida pela UI; no motor um novo passo aplica a política padrão — é o desenho da 7.5 que iguala assistir e pular, e a UI agora lê a pendência da view.
  - (low) Motivo da recusa vem dos contadores na UI e a recusa do motor é genérica — a UI bloqueia antes com a regra vigente.
  - (low) Fechar o painel não retoma uma partida pausada e a troca não solta o relógio — o relógio volta ao estado anterior.
  - (low) Explicação das preleções é texto fixo — o efeito e a reação vêm do motor.
  - (low) Elegibilidade na lesão inclui paradas e banco vazio, e as saídas sem troca aparecem mesmo com troca — escolhas válidas pelas Leis.
  - (low) UI testada com cliente simulado e sem passada real — jornada de ponta a ponta é a 7.10.
  - (low) Modal em vez de aba e rótulo "um a menos" — o rótulo vale também com o time já reduzido.
  - (low) Preleção não vale para quem entra depois — é quando a fala acontece.
  - (low) Arrastar titular sobre reserva não funciona — a matriz pede reserva sobre titular.
  - (low) Segunda lesão no mesmo minuto oferece o reserva já usado — exige duas lesões do time no mesmo minuto.
  - (low) Foco pode saltar ao fechar a ficha aberta de dentro do modal — correção maior que o incômodo.

**Revisão de acompanhamento recomendada:** sim — a herança de vaga e a prévia da troca na lesão mexem na simulação ao vivo e não passaram por nova revisão.

**Verificação (após os patches):** `cargo fmt --check`, `clippy -D warnings` (workspace e desktop), `cargo test --workspace` (661 passaram, 3 ignorados), `cargo deny check`, `match_sim::laws` (24), testes do `app/src-tauri` (30), `tsc`, `eslint` e `vitest` (335) — todos passaram.

**Riscos residuais:** sem passada em navegador ou desktop; a vaga é herdada só na próxima intervenção e a braçadeira não é transferida; na formação nova os atletas são alocados célula a célula.

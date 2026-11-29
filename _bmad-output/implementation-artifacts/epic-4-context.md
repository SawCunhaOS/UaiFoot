# Epic 4 Context: Carreira do técnico

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 4 implementa no core determinístico, nas regras configuráveis e no engine o ciclo completo da carreira de técnicos humanos e da IA, além da infraestrutura de decisões pendentes (caixa de entrada e política padrão) e eventos estruturados (prioridades e feed). Entrega ficha validada com previsão de reputação, propostas, contratos, confiança de diretoria e torcida até alerta, ultimato e demissão, avaliação anual, troca de clube, dança das cadeiras da IA e ranking mensal, provando por comandos no core que a carreira funciona antes de existir UI.

## Stories

- Story 4.1: Técnico e ficha
- Story 4.2: Caixa de entrada e política padrão
- Story 4.3: Eventos, prioridade e feed
- Story 4.4: Propostas iniciais de clubes
- Story 4.5: Confiança, alerta, ultimato e demissão
- Story 4.6: Avaliação e relatório de fim de temporada
- Story 4.7: Contrato e troca de clube do técnico
- Story 4.8: Dança das cadeiras da IA
- Story 4.9: Ranking nacional de técnicos
- Story 4.10: Jornadas UJ-1 e UJ-3 verificadas no core

## Requirements & Constraints

- **Ficha e reputação inicial:** Usuário e IA compartilham `Coach` (`controle: Usuario | Ia`). Validam-se limites e 30 pontos exatos em 6 atributos 1–20 (tática, leitura de jogo, motivação, gestão de elenco, desenvolvimento, negociação), dados pessoais, estado natal, passado como atleta + posição, licença CBF (`C`/`B`/`A`/`Pro`), estilo, formação preferida, pretensões, apresentação (sem efeito na simulação) e seleção-alvo opcional. Reputação inicial combina passado, licença e atributos com pesos configuráveis; sem passado, saem só Série D e estaduais. Previsão de reputação responde sem criar o mundo.
- **Caixa de entrada e eventos:** Decisões com prazo são `InboxItem` com urgência e opções válidas: urgentes pendentes bloqueiam `advance()` sem simular nada; vencidos no fim do dia usam uma única `politica_padrao` (válida também em partidas puladas, pausas sem ação e delegações). Eventos estruturados têm prioridade `Interrompe`, `Feed` ou `Silencioso` pelas opções do save (padrões do pack). `Interrompe` sempre para o avanço — inclusive multi-dia — só após fechar atomicamente o dia. O feed pagina e filtra (clube, competição, tipo) as temporadas atual e anterior, excluindo `Silencioso` do ticker.
- **Propostas, contratos e trocas:** Modo carreira gera 3–5 propostas compatíveis por reputação, estilo × perfil, salário × orçamento e bônus do estado natal; negociar gera contraproposta, recusar todas avança até nova leva e aceitar firma contrato no dia seguinte expirando as demais. Modo livre no dia 0 assume qualquer clube com contrato padrão. Contratos definem `Clube` ou `Selecao` (máximo um de cada), 1–4 anos, salário, multas bilaterais, bônus, orçamento, autonomia e eventual exclusividade (veda seleção). Trocar empregado exige multa (negociável) e reduz fidelidade; pedir demissão cobra multa (salvo cláusula de saída) após confirmação.
- **Confiança, avaliação e ranking:** Diretoria e torcida (0–100) mudam por resultados × meta/expectativa, sequência e clássicos, pelo perfil da diretoria (paciente, exigente, política) e títulos/acessos recentes; 6 primeiras rodadas protegidas, salvo goleadas seguidas. Diretoria < 50 gera alerta com meta curta; < 30, ultimato; < 15 ou ultimato falho, demissão com multa paga e nova leva. Torcida < 30 gera protesto semanal, queda de público e perda na diretoria. Na virada anual saem nota 0–10, comentários estruturados e nova meta. Todo dia 1º, o ranking recalcula técnicos (vitórias ponderadas, títulos, acessos, superação; 2 últimas temporadas pesam mais e desempatam), atualizando reputação e salário de mercado. A IA demite/contrata pelas mesmas regras e repõe técnicos gerados quando escassos.
- **Marco 0.1 e determinismo:** Finanças/base na confiança e nota, multas no caixa e aposentados técnicos entram no 0.2; orçamento ativo no 0.3; evolução, cursos e prêmios no 1.0.0. Mesma seed e comandos exigem hash idêntico em 1×N threads e Linux/Windows/WASM (dia cheio ≤ 100 ms, temporada ≤ 30 s desktop).

## Technical Decisions

- **Módulos canônicos:** Regras serde puras em `crates/rules/src/career_rules.rs` (`uaifoot-rules`, zero lógica). Núcleo em `crates/core/src/` (`uaifoot-core`): `entities/{coach.rs, contract.rs}`, `inbox.rs` (`InboxItem`, `politica_padrao`, `Delegacao`), `events.rs` (`GameEvent`, `GameEventKind`, `EventPriority`) e `career/{mod.rs, profile.rs, offers.rs, confidence.rs, season_eval.rs, ai_coaches.rs, ranking.rs}` (`progression.rs` no 1.0.0). Engine síncrono em `crates/engine/src/{session.rs, dto.rs}` e Views puras em `crates/engine/src/views/{inbox.rs, feed.rs, coaches.rs, career.rs}`. Testes em `tests/uj_core.rs` sobre `data/sample/`.
- **Escrita única e ciclo:** Sistemas leem `&World` e emitem `Vec<Command>`, ordenados por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissao_local)` e aplicados só em `crates/core/src/apply.rs`. Ciclo (`crates/core/src/cycle.rs`): `ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → MonthStart → Virada`. `Career` é dona exclusiva do emprego de técnicos; ranking roda em `MonthStart`; avaliação/metas em `Virada` (após acesso/rebaixamento e Ranking CBF, antes de aposentadoria/regens e compactação).
- **Estado, IDs e determinismo:** Confiança e reputação mudam só por comandos delta (`checked_*`/saturação; `Set` só pelo dono na `Virada`). `CoachId`, `ContractId` e `InboxItemId` (`u32` em `Arena<Id, T>`) nascem só em `apply` via contadores monotônicos do `SimState` (`TmpRef(n)` no lote, sem reúso). Sem float, `HashMap`/`HashSet`, I/O, relógio ou `unsafe` no core; usar `Money(i64)` em centavos, pontos-base inteiros, `BTreeMap`/`IndexMap`, `NameTable`/`NameId` e `SeedTree::stream` (`ChaCha8`/`SplitMix64`, `SystemTag` dedicada). `SimState` usa `postcard` sem `tag`/`untagged`/`flatten`/`skip_serializing_if` (mudanças incrementam `format_version` e `bindings.ts` via `specta`). Domínio em português sem acento; `GameEventKind` no passado só com IDs/números (texto/i18n exclusivo da UI).

## Cross-Story Dependencies

- **Ordem interna (`4.1`..`4.10`):** `4.1`, `4.2` e `4.3` são independentes. `4.4` depende de `4.1`–`4.3`. `4.5`, `4.6` e `4.9` dependem de `4.4` e `4.2`/`4.3`. `4.7` e `4.8` dependem de `4.4`–`4.6` e `4.9`. `4.10` valida `4.1`–`4.9` em `tests/uj_core.rs`.
- **Outros épicos:** Requer Épico 1 (`World`, `Arena`, `SeedTree`, `Command`/`apply`, `SimState`), Épico 2 (resultados, força) e Épico 3 (calendário, classificações, `Virada`). Alimenta Épico 5 (convites de seleção, seleção-alvo, exclusividade, `Delegacao`), Épicos 6/8 (telas via `GameClient`), Épico 10 (finanças/aposentados no 0.2) e Épico 14 (cursos/prêmios no 1.0.0).

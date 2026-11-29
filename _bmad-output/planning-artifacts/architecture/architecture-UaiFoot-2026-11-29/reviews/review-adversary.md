---
title: 'Revisão adversarial — Architecture Spine UaiFoot'
target: ../ARCHITECTURE-SPINE.md
context: ../../../prds/prd-UaiFoot-2026-11-29/prd.md
date: '2026-11-29'
method: 'pares de unidades (épicos/features feitos por agentes diferentes) que obedecem a todos os ADs ao pé da letra e mesmo assim saem incompatíveis'
---

# Revisão adversarial — Architecture Spine UaiFoot

## Como ler

Cada buraco descreve **duas unidades** um nível abaixo do spine (épicos/features construídos por agentes diferentes), mostra que **ambas cumprem todos os ADs como estão escritos** e explica onde divergem. Em seguida vem a severidade e a **menor regra nova ou endurecida** que fecha o buraco. A numeração `AD-16+` é sugestão; várias regras cabem como uma linha a mais num AD existente.

Severidade:
- **crítica** — quebra NFR-2 (hash/determinismo) ou NFR-8 (replay) de forma silenciosa, ou deixa duas implementações do mesmo laço central;
- **alta** — incompatibilidade certa entre épicos, divergência web × desktop ou perda de estado do usuário;
- **média** — retrabalho provável, ambiguidade de dono ou comportamento estranho, sem quebrar o determinismo;
- **baixa** — ambiguidade de semântica que um teste pega cedo.

## Resumo

| Severidade | Qtd |
| --- | --- |
| crítica | 6 |
| alta | 15 |
| média | 13 |
| baixa | 4 |
| **total** | **38** |

| # | Buraco | Sev. |
| --- | --- | --- |
| H1 | Partida do usuário: `advance` simula ou `match_step` simula? | crítica |
| H2 | Intervenções ao vivo como parâmetro de `match_step`, fora do log | crítica |
| H3 | RNG com estado / stream compartilhado entre sistemas | crítica |
| H4 | Alocação de ID para entidades criadas no meio do jogo | crítica |
| H5 | Semântica da etapa: snapshot único × sequencial; origem do `seq` | crítica |
| H6 | Mudança de opções do save fora do log de comandos | crítica |
| H7 | Interrupção no meio do dia × fronteira de dia | alta |
| H8 | Dois donos do mesmo campo (lesão, moral, emprego do técnico IA) | alta |
| H9 | `Set` absoluto × delta em acumuladores (caixa, reputação, confiança) | alta |
| H10 | Técnico do usuário × técnicos IA no mesmo tipo; auxiliar | alta |
| H11 | Política padrão para decisão não tomada (pular, pausa sem ação, item vencido) | alta |
| H12 | Escopo do `content_hash` | alta |
| H13 | Gatilho do autosave e pureza de `save()` | alta |
| H14 | Log de replay só com `UserCommand` | alta |
| H15 | Views "calculadas pelo host" = duas implementações | alta |
| H16 | `advance` multi-dia: uma chamada × laço do host | alta |
| H17 | Transporte: JSON (Tauri) × `serde-wasm-bindgen` (Worker) | alta |
| H18 | Itens respondíveis como evento × como entidade | alta |
| H19 | Ordem de carga do pack e internação de nomes | alta |
| H20 | Pack depois da criação: regras e formatos futuros embutidos? | alta |
| H21 | Relações duplicadas e índices serializados no `World` | alta |
| H22 | Eventos por push × pull; feed persistido ou não | média |
| H23 | Escudos/assets depois da criação e remoção (FR-23) | média |
| H24 | `id` textual não opaco × lista de exclusão | média |
| H25 | Emprego em seleção × contrato de clube | média |
| H26 | Efeito de convocação/suspensão/lesão: dia D × D+1 | média |
| H27 | Jogadores e clubes estrangeiros: gerados onde e quando | média |
| H28 | Bloqueio por urgentes: engine × UI | média |
| H29 | Configurações globais e slots de save: quem é o dono | média |
| H30 | Editor de packs fora do protocolo | média |
| H31 | Float temporário que decide um sorteio | média |
| H32 | Convenção de tag serde contraditória e `postcard` | média |
| H33 | Duas partidas do usuário no mesmo dia (dupla função) | média |
| H34 | Virada de temporada e compactação do histórico | média |
| H35 | Precedência VAR/RuleSet: pack × opção do save | baixa |
| H36 | RNG de UI usado fora da narração; quem gera a seed aleatória | baixa |
| H37 | Ficha do técnico e clube inicial: opção de `new_game` × comando | baixa |
| H38 | Ranking mensal × propostas no dia 1 | baixa |

---

## Buracos críticos

### H1 — Partida do usuário: `advance` simula ou `match_step` simula?

- **Unidade A:** épico "Avanço do tempo" (FR-8). Implementa o ciclo do dia do AD-2: a etapa `MatchDay` simula **todas** as partidas do dia, incluindo a do usuário, com `for_match(id)`. A rodada ao vivo apenas "reproduz" os eventos já gerados.
- **Unidade B:** épico "Rodada ao vivo" (FR-13). Usa `match_step(...)` (AD-4) para avançar minuto a minuto um `MatchState` aberto, porque o usuário precisa trocar jogador no intervalo e isso muda o resto da partida.
- **Como divergem:** com A, a substituição no intervalo não pode mudar nada (a partida já acabou) ou obriga a re-simular a partir do minuto 45 — o que dá um resultado diferente do que o `advance` gravou. Com B, o `MatchDay` precisa **pular** a partida do usuário, e não há regra que diga quando ela fecha (antes de `PostMatch`? no dia seguinte?). Os dois obedecem AD-2 e AD-4. Também não está dito se dá para salvar com uma partida aberta, nem se os outros jogos da rodada correm junto ou já estão prontos.
- **Severidade:** crítica.
- **Regra proposta (AD-16 — Dia de jogo do usuário):** quando o dia D tem partida do usuário, `advance` para **antes** da etapa `MatchDay` de D, com `AdvanceOutcome::PreMatch(match_id)`. `MatchDay` de D roda partida por partida como `MatchState` (estado do `World`, serializável); `match_step(until_minute)` avança **todas** as partidas do dia juntas até `until_minute`; "pular para o resultado" = `match_step(Fim)`. As etapas `PostMatch..DayReport` de D só rodam quando todas as partidas do dia terminam. `save()` com partida aberta é proibido (o host salva antes do pré-jogo ou depois do fim).

### H2 — Intervenções ao vivo como parâmetro de `match_step`, fora do log

- **Unidade A:** engine/protocolo. Como AD-4 lista `match_step(...)` sem argumentos fixos, o agente faz `match_step(MatchStepArgs { subs, tatica, postura, preleção, ... })`.
- **Unidade B:** save/replay (AD-9, AD-14). Grava no save e no relatório de erro o "log de `UserCommand`" exatamente como manda o AD-9.
- **Como divergem:** troca, tática, postura e preleção não são `UserCommand` e não passam por `send`, então não entram no log. `uaifoot replay` reproduz uma partida sem as trocas e o hash diverge. A letra dos ADs permite isso.
- **Severidade:** crítica.
- **Regra proposta (endurece AD-4/AD-9):** `match_step` recebe **só** `until: MatchMinute | Fim`. Toda intervenção é `UserCommand` enviada por `send` e carimbada pelo engine com `(date, match_id, minuto_atual_do_engine)`. O engine aplica a intervenção no minuto em que ele está, não no minuto que a UI exibe. Se a UI pede uma troca vendo o minuto 63 e o engine já está no 66, a troca vale do 66 em diante e esse minuto fica no log. O ritmo 1×/2×/4× só decide quando o host chama `match_step`, nunca o que acontece.

### H3 — RNG com estado / stream compartilhado entre sistemas

- **Unidade A:** `CareerSystem` (FR-3/FR-5) usa `SeedTree::for_club(id)` para sortear propostas e demissões de técnicos IA.
- **Unidade B:** sistema `Club` (FR-25/FR-26, 0.2) usa o mesmo `for_club(id)` para lesão em treino e receitas.
- **Como divergem:** o AD-3 lista os caminhos (`for_match`, `for_club`, `for_competition`), mas não diz se o RNG é derivado **por chamada** ou se é um stream **com posição salva**. Se for stream: (a) a posição depende de quantos números o outro sistema consumiu, então adicionar uma etapa no 0.2 muda os resultados do 0.1 com a mesma seed; (b) sob `rayon`, dois closures que consomem `for_competition(id)` numa ordem diferente quebram o hash entre 1 e N threads. Se for derivado sem estado com o mesmo caminho: os dois sistemas recebem **os mesmos números**, o que cria correlação (o clube que perde receita é sempre o que sofre lesão).
- **Severidade:** crítica.
- **Regra proposta (endurece AD-3):** o RNG é **sem estado e nunca salvo**: `SeedTree::stream(seed, Sistema::TAG, propósito, date, entity_id[, minuto])` cria um ChaCha8 novo por chamada. Cada sistema tem uma `TAG` única e constante (registrada num enum em `core`). Um closure paralelo só usa streams derivados da sua entidade. Adicionar um sistema não muda o stream de nenhum outro.

### H4 — Alocação de ID para entidades criadas no meio do jogo

- **Unidade A:** regens anuais (FR-24, 0.2), criados pelo sistema `Career`/`Club` dentro de `par_map_sorted`.
- **Unidade B:** jogadores estrangeiros gerados na convocação (FR-7), técnicos IA vindos de aposentados (FR-3), `MatchId` de mata-mata sorteado no dia (AD-7), `ContractId`, clubes estrangeiros (FR-33).
- **Como divergem:** o AD-8 só define a alocação **do pack** (ordem do `id` textual). No meio do jogo, um agente lê `world.next_player_id` dentro do sistema (que só tem `&World`), e dois sistemas na mesma etapa geram o **mesmo** ID. Outro agente aloca dentro de `apply`. Outro usa `hash(seed, contexto)`. Os três obedecem AD-2 e AD-3. Os comandos seguintes do mesmo lote (assinar contrato com o regen recém-criado) não têm como se referir a um ID que ainda não existe. Como o `for_match(id)` depende do `MatchId`, uma diferença na ordem de alocação muda todos os resultados.
- **Severidade:** crítica.
- **Regra proposta (AD-17 — Criação de entidades):** só `apply` aloca IDs, a partir de um contador monotônico por tipo que fica no `World` (serializado), na ordem de `order_key`. IDs nunca são reutilizados (aposentado/excluído fica com o ID dele). Um sistema que cria entidades emite `Command::Create { tmp: TmpRef(n), .. }`, e os comandos do mesmo lote se referem a `TmpRef(n)`. `apply` resolve o `TmpRef` para o ID real. Fixtures e `MatchId` de uma rodada são criados todos juntos, na ordem `(competição, fase, chave)`.

### H5 — Semântica da etapa: snapshot único × sequencial; origem do `seq`

- **Unidade A:** autor do laço do dia (engine/core). Dentro de uma etapa, todos os sistemas leem o **mesmo** `&World`. Os comandos são juntados, ordenados por `order_key` e aplicados no fim da etapa.
- **Unidade B:** autor do 0.3 (Mercado). Entende "cada sistema é uma etapa" e espera que `Market` veja o resultado de `PostMatch` (o que é verdade) **e** que dois subsistemas de `Market` (rumores → propostas) se vejam.
- **Como divergem:** o AD-2 não diz se uma etapa pode ter vários sistemas nem se um vê o efeito do outro. Diz `order_key = (etapa, tipo, id_entidade, seq)` "total e estável", mas não diz **quem gera o `seq`**. Se o `seq` for o índice no `Vec` de cada sistema, dois sistemas da mesma etapa que emitem o mesmo `tipo` para a mesma entidade empatam, e a ordem passa a ser a do `sort` (instável) ou da concatenação (depende do paralelismo). Se o `seq` vier de um `AtomicU32`, ele depende do escalonamento.
- **Severidade:** crítica.
- **Regra proposta (endurece AD-2):** cada etapa é uma **barreira**: os sistemas da etapa leem o snapshot do início da etapa, os comandos são juntados e ordenados, e são aplicados antes da próxima etapa. Quem precisa ver o efeito de outro sistema vira **etapa própria** na lista. `order_key = (etapa, tipo, id_entidade, sistema_tag, idx_emissão_local)`; `seq` nunca vem de contador compartilhado. O `sort` é estável e uma chave duplicada é bug (`debug_assert`).

### H6 — Mudança de opções do save fora do log de comandos

- **Unidade A:** tela de Configurações (FR-36). Altera "VAR por competição", "nível de caos" e "o que interrompe" por uma chamada de host ou de `GameClient` dedicada (`setSaveOptions`), porque "configuração não é jogada".
- **Unidade B:** replay/determinismo (AD-9, AD-14, AD-15). O log contém `UserCommand`. As opções vão no save só como estado atual.
- **Como divergem:** VAR e caos mudam o resultado das partidas. As opções de interrupção mudam o ponto em que o avanço para, e portanto o momento em que comandos e respostas padrão (FR-8) são aplicados. Num replay a partir do último autosave, o valor da opção na hora da gravação é o valor **atual**, e não o que vigorava em cada dia do log, então o hash diverge. O AD-6 diz que a prioridade vem "das opções do save" e não diz como elas mudam.
- **Severidade:** crítica.
- **Regra proposta (endurece AD-2/AD-9):** toda opção **ajustável do save** só muda por `UserCommand::DefinirOpcao`, aplicado na etapa "comandos do usuário" e registrado no log. A opção é campo do `World`. As opções globais (FR-36) nunca são lidas pelo core.

---

## Buracos altos

### H7 — Interrupção no meio do dia × fronteira de dia

- **Unidade A:** engine `advance`. Para no primeiro `Command::Emit` com prioridade `Interrompe`, mesmo que seja na etapa `Market`, e devolve o controle (o usuário quer ver a proposta "na hora").
- **Unidade B:** save (AD-9). Serializa "o mundo atual" sem nenhum marcador de etapa.
- **Como divergem:** um save feito depois de uma parada no meio do dia, quando carregado, recomeça o dia (e repete `Market`) ou pula para o dia seguinte (e perde `Club..DayReport`). Nos dois casos o hash fica diferente do de quem simulou direto (NFR-2).
- **Severidade:** alta.
- **Regra proposta (endurece AD-4):** o dia é atômico. Eventos `Interrompe` emitidos durante o dia D só param o avanço **depois** do `DayReport` de D. A única parada dentro do dia é a `PreMatch` de H1, que fica antes de qualquer etapa de D (a etapa "comandos do usuário" de D roda quando o usuário sai do pré-jogo).

### H8 — Dois donos do mesmo campo

- **Unidade A:** `MatchDay`/`PostMatch` grava `Player.lesao` (lesão em jogo) e suspensões. `CareerSystem` demite e contrata técnicos IA (FR-3, "dança das cadeiras").
- **Unidade B:** `Club` (0.2/0.4) grava `Player.lesao` (lesão em treino, FR-25) e, com a diretoria (FR-26/0.4), demite técnico por finanças/confiança.
- **Como divergem:** o AD-2 garante que só `apply` escreve, mas não diz **quem é dono** de cada campo. Duas etapas escrevem `lesao`: a regra "maior valor" de uma descarta a outra, ou uma soma e a outra sobrescreve. Duas etapas demitem o mesmo técnico no mesmo dia, gerando duas vagas, duas levas de propostas e dois eventos `TecnicoDemitido`.
- **Severidade:** alta.
- **Regra proposta (AD-18 — Dono por campo):** uma tabela em `core` (doc + teste) liga cada campo mutável de cada entidade à **única etapa** que emite comandos de escrita para ele. Outra etapa que queira influenciar esse campo emite um comando de **pedido** (`PedidoDemissao`, `LesaoOcorrida`), que o dono consome na sua próxima execução. Emprego de técnico (clube e seleção) é de `Career`; condição física e lesão são de uma etapa `Saude`.

### H9 — `Set` absoluto × delta em acumuladores

- **Unidade A:** `PostMatch` (bicho, premiação, FR-14) emite `AjustarCaixa { delta }`.
- **Unidade B:** `Club` (relatório mensal, FR-26) recalcula e emite `DefinirCaixa { valor }`. Para reputação e confiança acontece o mesmo: um sistema define o valor e outro soma.
- **Como divergem:** se os dois caem no mesmo dia, a ordem por `order_key` decide qual efeito some. As duas formas obedecem AD-2 ("conflito por regra fixa no `Command`"), mas a regra de conflito "maior valor" não faz sentido para soma de dinheiro.
- **Severidade:** alta.
- **Regra proposta:** acumuladores compartilhados (caixa `Money`, reputação, confiança, moral, satisfação) mudam **só** por comando delta, com aritmética `checked_*` e saturação documentada. O `Set` absoluto é exclusivo do dono do campo (H8), e só na virada de temporada.

### H10 — Técnico do usuário × técnicos IA no mesmo tipo; auxiliar

- **Unidade A:** `CareerSystem`. Como "técnicos da IA são do mesmo tipo", aplica a lógica de decisão (aceitar proposta, pedir demissão) a **todos** os `Coach`.
- **Unidade B:** Caixa de entrada (FR-3/FR-8). Assume que as decisões do usuário só chegam por `UserCommand`.
- **Como divergem:** a IA aceita uma proposta **pelo usuário**, ou a escalação do clube do usuário é refeita pelo `MatchDay` (escalação IA) por cima da escalação que ele montou. O "auxiliar" da dupla função (FR-6) não existe no modelo (ER sem auxiliar), então um épico cria um `Coach` auxiliar e outro usa uma flag "IA no clube do usuário".
- **Severidade:** alta.
- **Regra proposta:** `Coach.controle: Usuario | Ia`. Todo sistema pula a **decisão** em entidades controladas pelo usuário. O que o clube do usuário faz sem comando vem só da política padrão de H11. O auxiliar não é uma entidade: é `Delegacao { clube, motivo }` no `World`, e com ela o clube passa a ser decidido pela política padrão.

### H11 — Política padrão para decisão não tomada

- **Unidade A:** rodada ao vivo. Num "pular para o resultado", lesão sem troca → a IA do usuário faz a troca.
- **Unidade B:** rodada assistida. Pausa automática na lesão (FR-13). Se o usuário só clica "continuar", o time **segue com 10** (UJ-2) ou o jogador fica "no sacrifício".
- **Como divergem:** o mesmo jogo, sem nenhuma intervenção, tem resultados diferentes conforme a UI pulou ou assistiu, e a escolha de pular nem entra no log. O mesmo acontece com itens vencidos da Caixa de entrada ("regra padrão", FR-8) e com o clube delegado ao auxiliar.
- **Severidade:** alta.
- **Regra proposta:** existe **uma** função `politica_padrao(&World, decisao_pendente) -> Command` em `core`. Ela é usada em toda decisão do usuário que não chegou: pular partida, pausa sem ação, item vencido e clube delegado. Assistir ou pular nunca muda o estado (teste: `match_step(1)` ×90 == `match_step(Fim)`, com o mesmo hash).

### H12 — Escopo do `content_hash`

- **Unidade A:** save. Faz o hash do `World` serializado, que inclui opções, feed, índices em cache e o log desde o último autosave (tudo está "no save").
- **Unidade B:** teste de determinismo (AD-15). Compara simulação direta × salvar-carregar-continuar (NFR-2).
- **Como divergem:** na simulação direta, o log tem tudo desde o último autosave. No caminho carregado, o log começa vazio, e o hash diverge mesmo com o mundo idêntico. A frequência de autosave (opção sem efeito na simulação) também entra no hash. O AD-9 diz "mundo serializado" e não define o que é mundo.
- **Severidade:** alta.
- **Regra proposta (endurece AD-9):** `content_hash = hash(postcard(SimState))`. `SimState` é o tipo exato com tudo que influencia a simulação: mundo, histórico, resumos, opções **que afetam a simulação** e contadores de ID. O log de comandos, a frequência de autosave, o nome do slot, timestamps, a versão do app e os caches ficam fora do `SimState`. O hash é uma função fixa e documentada (ex.: BLAKE3 ou SipHash com chave zero), nunca `DefaultHasher`.

### H13 — Gatilho do autosave e pureza de `save()`

- **Unidade A:** host desktop. Faz autosave a cada 5 minutos de relógio, chamando `save()`.
- **Unidade B:** host web. Faz autosave a cada N dias de jogo. A implementação de `save()` no engine zera o log e roda uma compactação "barata" do histórico.
- **Como divergem:** se `save()` muda o estado (zera log, compacta), o momento do autosave muda o mundo, o que quebra NFR-2 e diferencia web de desktop. Gatilho por relógio torna o relatório de erro (último autosave + log) impossível de reproduzir por dia de jogo. "Autosave sem pausar" (FR-20) também é ambíguo: `save()` roda na thread do engine, entre passos.
- **Severidade:** alta.
- **Regra proposta (endurece AD-4/AD-9):** `save(&self)` não muda o `SimState`. O autosave é decidido pelo engine: `AdvanceOutcome.autosave_devido` aparece depois do `DayReport` do dia em que `dias_desde_autosave >= opcao`. O host só grava os bytes. A troca de segmento do log de replay é feita pelo engine nesse mesmo ponto e é igual nas duas plataformas.

### H14 — Log de replay só com `UserCommand`

- **Unidade A:** engine. Registra `UserCommand` (AD-9 diz literalmente "log de `UserCommand`").
- **Unidade B:** CLI `replay` (AD-14). Precisa reexecutar a sessão.
- **Como divergem:** o resultado depende também de **quando** cada comando foi aplicado: depois de quantos `advance` e com qual `AdvanceMode`, e de quantos `match_step` com qual `until`. Sem isso o replay aplica todos os comandos no mesmo dia. O `replay` vai inventar uma heurística diferente da do engine.
- **Severidade:** alta.
- **Regra proposta:** o log é a sequência de **todas as entradas mutantes do engine**: `Entrada::{Send(UserCommand), Advance(Modo), MatchStep(Until)}`, cada uma com `(date, etapa)` carimbados pelo engine. `replay` = `load(save)` seguido de reaplicar as entradas. Um teste no CI faz o replay de uma sessão gravada e compara o hash.

### H15 — Views "calculadas pelo host" = duas implementações

- **Unidade A:** `app/src-tauri`. Implementa `view_tabela`, `view_elenco` lendo `&World` no host (AD-5: "Views são calculadas pelo host entre passos").
- **Unidade B:** `crates/web`. Implementa as mesmas Views de novo no wrapper wasm.
- **Como divergem:** zonas da tabela, elegibilidade e notas saem de duas implementações (AD-6 exige que tudo venha pronto numa View), e a tabela fica diferente entre web e desktop. O AD-4 já tem `view(ViewRequest)` no engine, mas o AD-5 dá a entender que é o host que calcula.
- **Severidade:** alta.
- **Regra proposta (corrige AD-5):** toda View é calculada **só** em `uaifoot-engine::view` (ou `core::view`), como função pura de `(&World, ViewRequest)`. O host só transporta. Snapshot `insta` por View no CI nativo e no wasm.

### H16 — `advance` multi-dia: uma chamada × laço do host

- **Unidade A:** host web. Chama `advance(AteProximoJogo)` uma vez. O engine simula 9 dias seguidos dentro do Worker, e a UI não tem progresso nem cancelamento.
- **Unidade B:** host desktop. Faz um laço `advance(UmDia)`, emite progresso por dia e deixa cancelar.
- **Como divergem:** os pontos de autosave, de parada por urgentes e de leitura de View entre dias mudam por plataforma, e "Carregamentos longos mostram progresso" (FR-18) só vale no desktop. As duas formas obedecem AD-4.
- **Severidade:** alta.
- **Regra proposta (endurece AD-4):** cada chamada de `advance` simula **no máximo um dia** (ou fecha um pré-jogo) e devolve `Continua | Para(motivo)`. Os modos "até o próximo jogo" e "até data" são **laços do host** sobre essa chamada, com o critério de parada calculado pelo engine. O laço vive num helper compartilhado do engine (`run_until(modo, &mut impl FnMut(Progresso) -> Controle)`), usado pelos dois hosts.

### H17 — Transporte: JSON (Tauri) × `serde-wasm-bindgen` (Worker)

- **Unidade A:** `TauriClient`. `invoke` serializa com `serde_json`: um `i64` vira `number`, um `BTreeMap<ClubId, _>` vira objeto com chave string.
- **Unidade B:** `WorkerClient`. Usa `serde-wasm-bindgen` por desempenho: um `i64` pode virar `BigInt`, um mapa vira `Map` do JS e `Option::None` vira `undefined` em vez de `null`.
- **Como divergem:** os dois satisfazem "fronteira só serde" (AD-5) e o mesmo `bindings.ts`, mas a UI recebe formas diferentes: `Money` como `bigint` × `number`, `Map` × objeto. Uma tela funciona numa plataforma e quebra na outra, exatamente o que o AD-5 queria evitar.
- **Severidade:** alta.
- **Regra proposta (endurece AD-5):** os dois transportes carregam a **mesma string JSON**, produzida por `serde_json` no engine. O Worker faz `postMessage(string)` e o `GameClient` faz `JSON.parse` nos dois adaptadores. Nos DTOs: nada de `i64`/`u64` sem limite (`Money` vai como `number` com teto `2^53` validado no engine, ou como string), mapas vão como `Vec<(K, V)>` ou objeto de chave string, e `Option` vai como `null`. Um teste de contrato roda a mesma View pelos dois adaptadores e compara.

### H18 — Itens respondíveis como evento × como entidade

- **Unidade A:** épico Feed/Notificações. Modela proposta, convite e ultimato como `GameEvent` com prioridade `Interrompe` (AD-6), e a resposta é `UserCommand::Responder { evento_seq }`.
- **Unidade B:** épico Caixa de entrada/Propostas. Modela `Proposta` como entidade do `World` com prazo, negociação e regra padrão no vencimento.
- **Como divergem:** o `seq` de evento não é estável entre save e load, e o evento não tem prazo nem estado. As duas unidades criam duas fontes da verdade para "propostas pendentes".
- **Severidade:** alta.
- **Regra proposta:** tudo que pede resposta do usuário é **entidade** do `World` com ID tipado (`InboxItemId`, ou `PropostaId`/`ConviteId`), prazo e estado. O `GameEvent` apenas aponta para ela. O `UserCommand` de resposta referencia o ID da entidade, nunca um `seq` de evento.

### H19 — Ordem de carga do pack e internação de nomes

- **Unidade A:** CLI/Tauri. Lê `data/brasil-2027/` com `read_dir` (ordem do sistema de arquivos) e passa os arquivos ao `uaifoot-pack` nessa ordem.
- **Unidade B:** Worker web. Baixa um bundle com os arquivos na ordem do manifesto do build.
- **Como divergem:** o AD-8 fixa a ordem dos **IDs** (pelo `id` textual), mas a `NameTable` aloca `NameId` na ordem de inserção, e listas internas (competições, regras) seguem a ordem dos arquivos. Com o mesmo pack e a mesma seed, o `World` sai diferente entre plataformas e o hash diverge. O CI só pega se os dois hosts forem testados com o mesmo loader.
- **Severidade:** alta.
- **Regra proposta (endurece AD-8/AD-12):** o pack distribuído é **um único arquivo** (`.uaipack`, um arquivo `tar` ou `postcard` com entradas ordenadas por caminho). `uaifoot-pack` recebe `BTreeMap<CaminhoRelativo, Vec<u8>>` e percorre tudo em ordem lexicográfica. A internação de nomes acontece depois da alocação de IDs, na ordem dos IDs. O `SaveHeader` guarda o `pack_hash` (hash do pack inteiro) além do `pack_id`.

### H20 — Pack depois da criação: regras e formatos futuros embutidos?

- **Unidade A:** competições (AD-7). Guarda no `World` só as `CompetitionDef` vigentes e, na virada de temporada, relê o pack para pegar as `valid_from` seguintes (a Série C 24→28 está no pack).
- **Unidade B:** save (AD-8: "pack lido só na criação"; glossário: save autossuficiente).
- **Como divergem:** A obedece AD-7 e lê o pack "na criação de cada temporada". Isso quebra a importação do save em outra plataforma ou versão com outro pack (FR-17, FR-21: "pack novo vale só para novos saves"). B nem sabe que precisa copiar tudo.
- **Severidade:** alta.
- **Regra proposta (endurece AD-8):** o `World` embute, na criação, **todo** `RuleSet` e **todas** as `CompetitionDef` com todas as faixas `valid_from`/`valid_until`, o calendário, as cores e padrões de uniforme e o `id` textual de origem de cada entidade. Depois de `new_game`, nenhum código lê bytes de pack. Teste: carregar um save com o pack ausente.

### H21 — Relações duplicadas e índices serializados no `World`

- **Unidade A:** elenco/tática. Guarda `Club.elenco: Vec<PlayerId>` para listar rápido.
- **Unidade B:** contratos (ER: `PLAYER ||--o| CONTRACT`, `CLUB ||--o{ CONTRACT`). A verdade é o contrato, e uma transferência (0.3) atualiza só o `Contract`.
- **Como divergem:** o jogador aparece em dois elencos ou em nenhum. Se o índice for serializado, ele entra no hash. Se for reconstruído no load, pode ficar numa ordem diferente da que tinha antes do save, e o hash de salvar-carregar-continuar diverge.
- **Severidade:** alta.
- **Regra proposta:** cada relação tem **uma** representação canônica no `World` (o lado indicado no ER). Índices inversos são `#[serde(skip)]`, reconstruídos em ordem determinística (ID crescente) no `load` e por `apply` depois de cada comando que mexe na relação. Nenhum índice entra em `SimState` (H12).

---

## Buracos médios

### H22 — Eventos por push × pull; feed persistido ou não

- **Unidade A:** `TauriClient` recebe eventos por push (`game-events`, AD-5), fora de ordem em relação à resposta de `invoke`.
- **Unidade B:** `WorkerClient` devolve os eventos dentro da resposta de `advance`. Além disso, um dos dois guarda o feed só na memória da UI.
- **Como divergem:** a ordem de invalidação do TanStack Query muda por plataforma, e depois de um `load` o feed está vazio numa plataforma e cheio na outra.
- **Severidade:** média.
- **Regra proposta:** eventos voltam **só** no retorno de `advance`/`match_step` (pull). Push fica restrito a progresso, que não é dado de jogo. O feed é histórico do `World`, com retenção definida (por exemplo, a temporada atual mais a anterior) e lido por `ViewRequest::Feed`.

### H23 — Escudos/assets depois da criação e remoção (FR-23)

- **Unidade A:** UI. Carrega `assets/escudos/<club_id>.png` do pack **atual** da instalação, usando o `id` textual.
- **Unidade B:** save. Guarda só IDs numéricos (AD-8), e o pack de um release novo removeu ou trocou um escudo (FR-23).
- **Como divergem:** a UI não tem como mapear o `ClubId` numérico para um arquivo. Um save antigo, aberto numa versão nova, mostra um escudo de outro release ou o fallback. Um regen ou clube estrangeiro (FR-33) não tem escudo.
- **Severidade:** média.
- **Regra proposta:** o `World` guarda `origem: Option<Slug>` e as cores de cada clube (H20). A View entrega `escudo: { pack_hash, slug } | Gerado { cores, padrao }`. O host resolve a imagem só se tiver o pack com aquele `pack_hash`, e cai no escudo gerado caso contrário. Imagens nunca vão no save.

### H24 — `id` textual não opaco × lista de exclusão

- **Unidade A:** data-builder. Gera os slugs a partir do nome (`cruzeiro`, `jog-cruzeiro-0007`), como no exemplo do AD-8.
- **Unidade B:** a remoção a pedido (FR-23) troca o nome por um fictício, mas o slug (nome de arquivo, caminho do escudo, chave de exclusão) continua com o nome real.
- **Como divergem:** o dado real continua no pack. Se o slug for renomeado, a ordem dos IDs muda (AD-8 aloca por ordem textual) e a exclusão deixa de casar no release seguinte.
- **Severidade:** média.
- **Regra proposta:** slugs de **pessoas** são opacos e estáveis (`jog-000123`, vindo do ID da fonte ou de um contador persistente no cache do builder). Slugs de clube podem ser legíveis, mas `exclusoes.ron` se refere à **identidade da fonte** (ex.: o QID do Wikidata), e o builder troca slug, nome, cores e escudo de uma vez.

### H25 — Emprego em seleção × contrato de clube

- **Unidade A:** seleções (FR-6). Usa `Nation.tecnico: Option<CoachId>` (ER: `NATION ||--o| COACH`).
- **Unidade B:** carreira/ranking. Considera "empregado" quem tem `Contract`, e o `Contract` só tem clube (ER: `CLUB ||--o{ CONTRACT`).
- **Como divergem:** o técnico de seleção sem clube conta como desempregado num sistema e empregado no outro. Demissão, metas e reputação de seleção (FR-6: independentes) ficam duplicadas.
- **Severidade:** média.
- **Regra proposta:** `Contract.empregador: Clube(ClubId) | Selecao(NationId)`. Um técnico pode ter no máximo um contrato de cada tipo. `Nation.tecnico` é índice derivado (H21).

### H26 — Efeito de convocação, suspensão e lesão: dia D × D+1

- **Unidade A:** a convocação do usuário é `UserCommand`, aplicada na etapa 1 do dia D, e desfalca o clube já no `MatchDay` de D.
- **Unidade B:** a convocação das seleções IA roda em `Career` (depois de `MatchDay`) e só vale em D+1. A suspensão gerada em `PostMatch` vale ou não para um jogo no mesmo dia, dependendo de quem escreveu.
- **Como divergem:** o usuário e a IA têm regras de disponibilidade diferentes, e os épicos de partida e de convocação assumem coisas diferentes.
- **Severidade:** média.
- **Regra proposta:** disponibilidade de jogador (convocação, suspensão, lesão, retorno) tem `desde: Date`. Ela é sempre gravada como **D+1**, venha de onde vier, e o `MatchDay` só lê `desde <= hoje`.

### H27 — Jogadores e clubes estrangeiros: gerados onde e quando

- **Unidade A:** data-builder. Gera os estrangeiros no pack (geração determinística com seed fixa, FR-22).
- **Unidade B:** core. Gera os estrangeiros sob demanda, na primeira data FIFA, com a seed do save (FR-7).
- **Como divergem:** dois geradores, duas distribuições de nível. O mundo inicial (e o tempo de `new_game`) muda conforme o épico que entrar primeiro.
- **Severidade:** média.
- **Regra proposta:** escolher **um**. Sugestão: o core gera tudo em `new_game` (seed do save, `SeedTree` com a tag `GeracaoInicial`) a partir de parâmetros de força por seleção que vêm do pack. O data-builder não gera jogador estrangeiro. Depois da criação, só a renovação anual (regens) cria novos, por H4.

### H28 — Bloqueio por urgentes: engine × UI

- **Unidade A:** UI. Desabilita o botão Avançar quando há urgentes (FR-8).
- **Unidade B:** engine. Aceita `advance` mesmo assim. A CLI e o `replay` avançam por cima dos urgentes.
- **Como divergem:** o replay aplica a regra padrão num item que o usuário não podia pular. Um atalho de teclado (Espaço) que chama `advance` direto, sem passar pelo botão, fura o bloqueio só numa das telas.
- **Severidade:** média.
- **Regra proposta:** `advance` devolve `Bloqueado(Vec<InboxItemId>)` sem simular nada, e a UI só reflete esse retorno.

### H29 — Configurações globais e slots de save: quem é o dono

- **Unidade A:** UI. Guarda tema, idioma e velocidade da rodada em `localStorage` (funciona na webview do Tauri também), e o nº de threads num arquivo do host.
- **Unidade B:** host web. A lista, a exportação e a importação de saves são feitas na thread principal por IndexedDB, enquanto o Worker grava o autosave no mesmo banco.
- **Como divergem:** as configurações ficam divididas entre dois lugares no desktop (o nº de threads precisa existir antes de o engine subir). Há dois escritores no IndexedDB, com transações que podem se sobrepor durante importação mais autosave. O `GameClient` não tem operações de armazenamento, então cada tela inventa as suas.
- **Severidade:** média.
- **Regra proposta:** o `GameClient` ganha `settings.get/set` e `saves.list/load/save/delete/export/import`. No desktop, o host Tauri é dono (arquivo na pasta de config do `directories`). Na web, o Worker é o **único** que acessa o IndexedDB, e as configurações globais ficam num store `settings` do mesmo banco. A UI nunca acessa `localStorage`/IndexedDB direto, só para o que é estado de UI efêmero (Zustand).

### H30 — Editor de packs fora do protocolo

- **Unidade A:** editor (FR-35). Usa `uaifoot-pack` direto da UI, mas a UI só fala com o engine (AD-1/AD-5), então cria um canal Tauri à parte e, na web, um segundo Worker.
- **Unidade B:** novo jogo. Espera `new_game(pack_bytes)` vindo de um pack embutido.
- **Como divergem:** o editor fica com protocolo e armazenamento próprios por plataforma, e os packs do usuário não têm onde morar nem como entrar no `new_game`. Entidades novas no editor recebem slugs que colidem.
- **Severidade:** média.
- **Regra proposta:** o protocolo do engine ganha uma sessão `PackSession` (`open_pack`, `edit(PackEdit)`, `pack_view`, `export_pack`) no mesmo `GameClient`. O armazenamento de packs do usuário é do host (H29). Slugs novos são alocados pelo `uaifoot-pack` (`usr-<tipo>-<n>`).

### H31 — Float temporário que decide um sorteio

- **Unidade A:** motor de partida. Calcula a probabilidade em `f64` temporário (a convenção permite "float em variável temporária que não vira estado") e compara com `rng.gen::<f64>()`.
- **Unidade B:** determinismo. Supõe que só o estado importa.
- **Como divergem:** o float não é estado, mas **decide** o estado. Funções como `powi`, `mul_add` e conversões de crates de terceiros não têm garantia bit a bit entre x86 e wasm. A convenção e o AD-3 parecem dizer coisas diferentes.
- **Severidade:** média.
- **Regra proposta (endurece AD-3):** no crate `core`, `clippy::float_arithmetic` e `float_cmp` ficam em `deny`. Probabilidade é inteiro em pontos-base, e o sorteio é `rng.gen_range(0..10_000) < p_bp`. Float só existe em `engine::view` (exibição) e na UI.

### H32 — Convenção de tag serde contraditória e `postcard`

- **Unidade A:** protocolo. Lê "tag externa `{"type": ...}`" e usa `#[serde(tag = "type")]`, que no serde é tag **interna**.
- **Unidade B:** outro épico lê "tag externa" e usa o padrão do serde (`{"Variante": {...}}`). Um terceiro aplica `tag = "type"` também em `Command`/tipos do `World`, que vão para o save em `postcard`.
- **Como divergem:** o `bindings.ts` sai com formas mistas, e o `postcard` não desserializa enums com tag interna (exige `deserialize_any`), então o save quebra no load.
- **Severidade:** média.
- **Regra proposta (corrige a convenção):** DTOs do protocolo usam `#[serde(tag = "type", content = "data")]` (adjacente) ou `tag = "type"` (interna), mas um só, escrito literalmente. Tipos que vão para o save **nunca** usam atributos de tag nem `untagged`/`flatten`. Um teste de ida e volta em `postcard` cobre todos os tipos do `SimState`.

### H33 — Duas partidas do usuário no mesmo dia (dupla função)

- **Unidade A:** rodada ao vivo (H1). Abre um `PreMatch` por partida do usuário.
- **Unidade B:** seleções (FR-6). "Em conflito de agenda, o auxiliar comanda o clube" sem dizer quem decide o conflito nem quando.
- **Como divergem:** o engine para duas vezes no mesmo dia, ou escolhe a partida pela ordem do `MatchId`, ou a UI pergunta, e a escolha não fica no log.
- **Severidade:** média.
- **Regra proposta:** no máximo **uma** partida ao vivo por dia. Num conflito, a seleção tem prioridade e o clube vai para `Delegacao` (H10), definida na etapa `Career` do dia anterior, a menos que um `UserCommand::EscolherPartida` (registrado no log) diga outra coisa.

### H34 — Virada de temporada e compactação do histórico

- **Unidade A:** competições. Considera virada a data da última partida da Série A.
- **Unidade B:** save. Compacta o histórico (AD-9) em `Aggregate` no dia 1º de janeiro. Nesse dia, o `DayReport` ainda se refere a fixtures já compactadas.
- **Como divergem:** o Ranking CBF (FR-10), o relatório de fim de temporada (FR-4) e a nota da temporada são calculados com dados já compactados, ou antes da hora. Nenhum AD define o que é "virada".
- **Severidade:** média.
- **Regra proposta:** a data de virada vem do pack (`calendario.virada`). Existe uma etapa nomeada `Virada`, **depois** do `DayReport`, só nesse dia: ranking, relatórios, metas e compactação, nessa ordem. A compactação é o último passo.

---

## Buracos baixos

### H35 — Precedência VAR/RuleSet: pack × opção do save

- **Unidade A:** a partida lê `RuleSet.var` do pack.
- **Unidade B:** as opções do save lêem "VAR por competição" (FR-12).
- **Como divergem:** não há regra que diga quem ganha, nem se a opção "desligado" pode **ligar** o VAR numa competição em que o pack não tem VAR.
- **Severidade:** baixa.
- **Regra proposta:** `efetivo = opcao_save.unwrap_or(pack)`. A opção só pode ligar o VAR onde o `RuleSet` o declara disponível.

### H36 — RNG de UI usado fora da narração; quem gera a seed aleatória

- **Unidade A:** UI. Usa o "RNG local de UI" (AD-6) também para gerar a "seed aleatória" do novo jogo e para desempatar a "sugestão de rodízio".
- **Unidade B:** novo jogo. Espera a seed no `new_game`.
- **Como divergem:** com o `Math.random`, a seed tem menos entropia que 64 bits. O desempate da sugestão muda a cada render.
- **Severidade:** baixa.
- **Regra proposta:** o RNG de UI só pode ser importado por `i18n/` (regra de lint por caminho). A seed aleatória vem do host (`getrandom`/`crypto.getRandomValues`, u64) e aparece no assistente antes de criar o save.

### H37 — Ficha do técnico e clube inicial: opção de `new_game` × comando

- **Unidade A:** assistente de novo jogo. Passa a ficha (FR-2) e o clube escolhido no modo livre como `opções` de `new_game`.
- **Unidade B:** carreira. Trata a ficha e o aceite da primeira proposta como `UserCommand` no dia 0.
- **Como divergem:** com o mesmo pack e a mesma seed, os dois caminhos geram mundos iniciais diferentes (as propostas iniciais são sorteadas antes ou depois da ficha), e um replay a partir da criação não fecha.
- **Severidade:** baixa.
- **Regra proposta:** `new_game(pack, seed, opcoes_fixas, ficha)`. A ficha é fixa do save (FR-36). A escolha de clube, mesmo no modo livre, é `UserCommand` do dia 0.

### H38 — Ranking mensal × propostas no dia 1

- **Unidade A:** o ranking de técnicos (FR-5) é recalculado em `Aggregate` no dia 1.
- **Unidade B:** as propostas (`Career`) do dia 1 rodam antes de `Aggregate` e usam o ranking do mês anterior. O épico de propostas assume o ranking novo.
- **Como divergem:** o resultado é determinístico, mas cada épico supõe uma semântica e os testes de aceite de um quebram o do outro.
- **Severidade:** baixa.
- **Regra proposta:** cada valor agregado (ranking, médias, reputação derivada) diz no tipo quando foi calculado (`calculado_em: Date`). Uma etapa que lê um agregado lê o do snapshot da etapa (H5). O PRD aceita "ranking do dia 1" como o novo valor a partir do dia 2.

---

## O que o spine já acerta (preservar)

- **AD-2 + AD-3** como pilar (escrita única e RNG derivado da seed) é a base certa. Quase todos os buracos acima são **especificação incompleta** desse pilar, e não uma escolha errada.
- **AD-4** (engine síncrono, threads do host) elimina de saída a maior fonte de divergência entre web e desktop.
- **AD-10** (`rayon` atrás de um único helper e de uma feature) e o **teste de hash 1×N×Windows×WASM no CI (AD-15)** pegam a maior parte de H3, H5 e H19 assim que aparecerem, desde que o teste use os dois loaders reais de pack e uma sessão com live match e replay.
- **AD-8** (alocação por ordem de `id` textual) e **AD-12** (um único artefato de pack) já fecham metade de H19. Falta só fixar a ordem de internação e o formato de arquivo único.

## Ordem sugerida de correção

1. H5, H3, H4 (o laço do dia e o RNG) — antes do primeiro sistema do 0.1.
2. H1, H2, H7, H11, H14 (partida ao vivo, fronteira de dia e replay) — antes do épico de rodada ao vivo.
3. H6, H12, H13 (opções, hash, autosave) — antes do épico de save.
4. H15, H16, H17, H22, H29 (protocolo e transporte) — antes da primeira tela.
5. Os demais, no épico que os toca.

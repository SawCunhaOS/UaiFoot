# Revisão de reconciliação — ARCHITECTURE-SPINE × PRD / addendum / reconcile-arquitetura

- **Spine:** `ARCHITECTURE-SPINE.md` (draft, 2026-11-29)
- **Comparado com:** `prd.md` (final), `addendum.md`, `reconcile-arquitetura.md` §4
- **Data:** 2026-11-29
- **Escopo:** o que não chegou ao spine (FR/NFR com implicação arquitetural sem AD, convenção ou item adiado), requisitos discretos e contradições com o PRD. O spine não foi alterado.

Severidade: **alta** (contradiz o PRD ou deixa NFR/FR explícito sem fundação; retrabalho caro se descoberto tarde), **média** (decisão que cada épico vai tomar de um jeito diferente se o spine não fixar), **baixa** (detalhe, rastreabilidade).

**Totais:** 5 alta · 12 média · 10 baixa (27 achados).

---

## 1. Status do reconcile-arquitetura §4 no spine

| §4 | Tema | Situação no spine | Achado |
| --- | --- | --- | --- |
| 1 | Engine com threads nativas | Coberto (AD-4) | R3 (fila de chamadas bloqueia a UI) |
| 2 | `rayon` no navegador | Coberto (AD-10, Deferred) | — |
| 3 | `zstd` binding C | Coberto (AD-9, `lz4_flex` [ASSUMPTION]) | R6 (descompressão de entrada não confiável) |
| 4 | Gravação atômica / IndexedDB / `persist()` | Parcial (AD-9 chama `persist()`) | R17 (negação/cota e aviso ao usuário) |
| 5 | Ponte de tipos | Coberto (AD-5, `specta`) | — |
| 6 | CI: wasm32, hash no WASM, e2e web | Parcial: wasm e hash no AD-15; Playwright só na Stack, fora dos portões | R16 |
| 7 | Relatório de erro na web | Coberto (AD-14) | R12 (pânico no Worker/thread) |
| 8 | Pack real no release, imagens, campo `source` | Coberto (AD-8, AD-12) | R11 (formato de distribuição do pack), R1 (escudos × save autossuficiente) |
| 9 | CSP web × COOP/COEP × WASM | Parcial (`wasm-unsafe-eval` no AD-13) | R10 (GitHub Pages não define cabeçalhos) |
| 10 | Meta de memória no navegador | **Ausente** | R4 |

---

## 2. Achados — alta

### R1 (alta) — Save "autossuficiente" contradiz escudos que ficam só no pack
- **PRD:** §3 Glossário: "Save — estado completo de uma carreira; autossuficiente (não depende do pack depois de criado)". FR-17: save de uma plataforma abre na outra. FR-21: "Pack novo vale só para novos saves". FR-23: remoção troca o escudo no próximo release.
- **Spine:** AD-8 põe escudos em `assets/escudos/<club_id>.png` do pack e diz que "o pack é lido só na criação do save"; AD-9 não inclui imagens no save. A UI precisa do escudo durante todo o jogo, então o save passa a depender dos assets do pack em tempo de jogo. Um save importado numa versão com outro pack (ou depois de uma exclusão) mostra o escudo errado ou de outro clube.
- **Menor correção:** no AD-8/AD-9, escolher e escrever uma regra: (a) o save embute os escudos usados (seção `assets` fora do `content_hash`, custo estimado de alguns MB, dentro do NFR-4); ou (b) os assets são indexados por `pack_id`, o host procura `assets/<pack_id>/escudos/<id>.png` e, se não achar, usa o escudo gerado pelas cores. Nesse caso, corrigir o glossário do PRD ("autossuficiente exceto imagens").

### R2 (alta) — Derivação do `SeedTree` não garante "carregar continua com o mesmo RNG"
- **PRD:** FR-20 ("carregar continua do mesmo dia com o mesmo RNG"), NFR-2 (salvar-carregar-continuar = simular direto).
- **Spine:** AD-3 define caminhos fixos `for_match(id)`, `for_club(id)`, `for_competition(id)`. `for_match` é usado uma vez. `for_club`/`for_competition`, chamados todos os dias, ou repetem a mesma sequência a cada dia (o caminho não tem data) ou guardam estado do stream, e o spine não diz que esse estado vai no save. Os dois caminhos levam a bug: aleatoriedade repetida ou hash diferente depois de carregar.
- **Menor correção:** no AD-3, fixar que todo stream deriva de `(seed, data, etapa, sistema, id_entidade)` e é descartado no fim da etapa, e que nenhum estado de RNG persiste entre dias. Se algum precisar persistir, ele vai no `World` serializado. Acrescentar ao AD-15 um teste "salvar no dia D, carregar, avançar K dias = avançar D+K direto".

### R3 (alta) — "A UI nunca espera a simulação" não está garantido pelo AD-4
- **PRD:** NFR-1 ("A UI nunca espera a simulação"), FR-8 ("avançar até o próximo jogo"), FR-18 ("Carregamentos longos mostram progresso").
- **Spine:** AD-4 diz que a regra vale porque o engine não roda na thread de renderização. Mas o host **serializa** as chamadas e `advance(AdvanceMode)` roda até um evento interruptor. Um "avançar até o próximo jogo" de vários dias (ou uma temporada, até 2 min na web) segura a fila: `view()`, pausa e cancelamento esperam o fim. A tela não congela, mas fica sem dados, sem progresso e sem cancelamento.
- **Menor correção:** no AD-4, mudar o contrato para `advance` processar **um dia por chamada** (ou um limite de dias), com o laço "até interruptor" no host. Entre dias, o host atende `view()`, publica um evento de progresso (`dia atual / alvo`) e verifica cancelamento. O resultado continua determinístico porque o corte é por dia.

### R4 (alta) — Sem orçamento de memória; meta do navegador ausente (§4.10)
- **PRD:** NFR-1 "memória ≤ 1 GB" (desktop). reconcile §4.10 pede uma meta específica do navegador.
- **Spine:** nenhum AD, convenção ou item adiado fala de memória. O `wasm32` tem teto de 4 GB de endereço, e as abas costumam morrer bem antes. O `World` com dezenas de milhares de jogadores + 2 temporadas de histórico + o buffer do save serializado + o buffer comprimido existem ao mesmo tempo no Worker durante o autosave.
- **Menor correção:** acrescentar ao AD-9 ou ao AD-10 (ou a um novo AD curto) metas como "desktop ≤ 1 GB RSS; Worker web ≤ X MB de heap wasm [ASSUMPTION, ex.: 512 MB]" e a regra de que `save()` não guarda mais de uma cópia intermediária (serializar direto num writer de compressão em streaming). Medir com `uaifoot bench` no portão do R16.

### R5 (alta) — Autosave "sem pausar" não tem dono nem caminho fora da simulação
- **PRD:** FR-20 ("o jogo faz autosave sem pausar"), FR-36 (frequência de autosave ajustável por save), NFR-4 (save de até 50 MB).
- **Spine:** AD-4 expõe `save() -> Vec<u8>` e AD-9 diz que quem grava é o host. Fica sem definição: (1) quem decide **quando** salvar (o engine conhece a opção do save; o host conhece o relógio); (2) serializar e comprimir dezenas de MB roda na thread do engine e para o avanço; (3) a gravação (rename, transação no IndexedDB) roda em qual thread.
- **Menor correção:** no AD-4/AD-9, fixar: (a) o engine sinaliza `AdvanceOutcome::AutosaveDue` segundo a opção do save, em fronteira de dia (determinístico, entra no log); (b) o host pega os bytes e grava **fora** da thread do engine (thread de I/O no desktop; no Worker, a transação do IndexedDB é assíncrona e não bloqueia o próximo `advance`); (c) o custo de `save()` entra no orçamento do NFR-1 (ex.: ≤ 200 ms desktop) e é medido no R16.

---

## 3. Achados — média

### R6 (média) — Save e pack importados são entrada não confiável
- **PRD:** FR-17/FR-20 (importar `.uaifoot`), FR-35 (editor e packs abertos, que vão circular entre usuários), §6 (open source).
- **Spine:** AD-13 trata só de rede e CSP. Não há regra para desserializar bytes de terceiros: `lz4_flex` com tamanho no prefixo pode alocar gigabytes (bomba de descompressão); `postcard` pode desserializar `World` com IDs fora das arenas (pânico por índice); PNG gigante no pack.
- **Menor correção:** no AD-9 e no AD-8, adicionar: limite de tamanho descomprimido (ex.: 256 MB) checado antes de alocar; validação estrutural pós-carga (toda referência de ID existe, mesma função do `pack validate`) antes de entregar o `World` ao engine; limite de dimensão e tamanho de imagem no pack. O erro vira chave i18n (convenção de Erros).

### R7 (média) — Capabilities do Tauri restritas à pasta de saves contradizem exportar/importar e pasta configurável
- **PRD:** FR-17 (exportar/importar arquivo), FR-36 (pasta de saves configurável no desktop), NFR-8 (relatório de erro).
- **Spine:** AD-13 limita "diálogo/arquivo restrito à pasta de saves". Exportar para Downloads, importar de um pendrive ou trocar a pasta de saves exige acesso fora dela.
- **Menor correção:** no AD-13, escrever: acesso fixo só à pasta de saves configurada; fora dela, só caminhos escolhidos pelo usuário no diálogo nativo (escopo concedido por arquivo). Sem `fs` amplo.

### R8 (média) — Listas grandes e busca global sem contrato de View
- **PRD:** FR-18 (tabelas com colunas, ordenação, filtros, comparação; busca global Ctrl+K), NFR-1 ("UI nunca espera"); reconcile P6 (milhares de linhas sem travar).
- **Spine:** a Stack traz TanStack Table/Virtual, mas nenhuma convenção diz que listas grandes são paginadas ou janeladas no engine. Sem isso, uma tela vai pedir a `View` com 30 mil jogadores por `postMessage`/`invoke`, e a serialização e a cópia travam as duas pontas. A busca global precisa de um índice de nomes, e o spine não diz onde ele fica.
- **Menor correção:** linha nova em Consistency Conventions: "listas com mais de N linhas [ex.: 200] usam `ViewRequest` com `{ sort, filter, offset, limit }`; ordenação e filtro rodam no host sobre `&World`; a UI renderiza com TanStack Virtual". A busca vira `ViewRequest::Busca { texto, limit }` sobre a `NameTable`, com índice montado no load e fora do estado salvo.

### R9 (média) — Onde vive o estado persistente de UI e as configurações globais
- **PRD:** FR-18 (filtros salvos, lista de observados, colunas escolhidas), FR-36 (globais: idioma, tema, velocidade, threads, pasta; no navegador em armazenamento local).
- **Spine:** a convenção de UI diz "estado só de UI em Zustand" (memória). Não define: (a) se observados e filtros são por save (e então entram no save, dentro ou fora do `content_hash`) ou globais; (b) onde o desktop guarda as configurações globais (arquivo `config.toml` na pasta de config do `directories`?).
- **Menor correção:** no AD-9, acrescentar uma seção `ui_prefs` ao save, **fora** do `content_hash`, gravada como opaca pelo host, para observados e filtros por save. Na convenção de UI: configurações globais ficam em `config.toml` na pasta de config (desktop) e em `localStorage` (web), lidas pelo host e nunca pelo core.

### R10 (média) — Offline na web e cabeçalhos de segurança com GitHub Pages
- **PRD:** NFR-3 ("funciona sem internet após carregado/instalado"); reconcile §4.9.
- **Spine:** AD-13 exige CSP restritiva e a Stack assume GitHub Pages [ASSUMPTION]. O GitHub Pages não deixa definir cabeçalhos HTTP: a CSP só pode ir por `<meta>` (sem `frame-ancestors`/report), e COOP/COEP (multithread adiado) seriam impossíveis sem Service Worker. Também não há Service Worker/precache: recarregar a aba sem internet não abre o jogo, e o pack real (dezenas de MB) é baixado de novo.
- **Menor correção:** no AD-13, (a) declarar CSP via `<meta>` enquanto o host for o Pages e registrar a limitação; (b) decidir entre um Service Worker que faz precache de app + wasm + pack versionado por hash (offline de verdade) e escrever no PRD "offline só dentro da sessão carregada". No Deferred (multithread), anotar que COOP/COEP exige mudar de host ou usar Service Worker.

### R11 (média) — Formato de distribuição do pack (arquivo único, tamanho, compressão)
- **Addendum:** "pack real precisa ser servido como asset estático do site; considerar tamanho e compressão". FR-35 (editor salva no formato de pack aberto).
- **Spine:** AD-8 diz que o `uaifoot-pack` recebe "bytes/árvore de arquivos", e o formato em disco é uma pasta com `.ron`/`.json`/`.png`. Para o Worker buscar o pack, o instalador embutir e o editor web **salvar** o pack (navegador não grava pastas), é preciso um contêiner de arquivo único. O spine não diz qual.
- **Menor correção:** no AD-8, definir o artefato distribuído como um arquivo único (ex.: `brasil-2027.uaipack` = tar sem compressão + `lz4`, ou zip "store"), gerado pelo release (AD-12) a partir da pasta canônica; `uaifoot-pack` lê os dois. O editor exporta nesse formato (download na web).

### R12 (média) — Ciclo de vida do engine no Worker/thread: recarregar, múltiplas abas, pânico
- **PRD:** FR-20 (save nunca corrompido), NFR-8, FR-17.
- **Spine:** não trata de (a) recarregar/fechar a aba, que mata o Worker e perde tudo desde o último autosave, sem aviso; (b) duas abas com o mesmo save gravando no IndexedDB (a segunda sobrescreve a primeira); (c) pânico residual (índice, overflow em debug) que derruba o Worker ou a thread do engine. O AD-14 proíbe `unwrap`, mas não define o que a casca faz quando o engine morre.
- **Menor correção:** no AD-4/AD-14: aviso `beforeunload` quando houver progresso não salvo; Web Locks API com uma trava por slot de save (a segunda aba abre somente leitura ou recusa); `console_error_panic_hook` no wasm e `catch_unwind` na thread nativa; ao detectar a morte do engine, a UI oferece "gerar relatório" (AD-14) e "recarregar último autosave".

### R13 (média) — Save e relatório sem versão de simulação
- **PRD:** NFR-8 (o relatório reproduz o bug), §2.1 JTBD ("reproduzir um mundo pela seed para desafiar amigos").
- **Spine:** o `SaveHeader { format_version, pack_id, seed, content_hash }` não registra a versão do jogo/engine. Um mesmo `format_version` pode ter simulação diferente entre releases, e `uaifoot replay` em outro binário diverge sem dizer por quê. Seed compartilhada só reproduz com a mesma versão do jogo e o mesmo `pack_id`.
- **Menor correção:** no AD-9, acrescentar `game_version` (semver + git sha) ao `SaveHeader`; no AD-14, `replay` avisa ou recusa quando a versão diverge. Na UI, a "seed para compartilhar" mostra `seed + pack_id + versão`.

### R14 (média) — Seed aleatória e `getrandom` no `wasm32`
- **PRD:** FR-1 (seed informada ou aleatória).
- **Spine:** AD-3 proíbe RNG global, mas não diz quem gera a seed "aleatória" nem como a seed digitada vira número. `rand`/`rand_chacha` 0.10 com features padrão puxam `getrandom`, que no `wasm32-unknown-unknown` não compila sem backend configurado. O build web quebra, ou alguém liga `getrandom` no core.
- **Menor correção:** no AD-3: o core usa `rand`/`rand_chacha` com `default-features = false` (sem `os_rng`/`thread_rng`); a seed aleatória é gerada **pelo host** (OS RNG no nativo, `crypto.getRandomValues` na web) e entra em `new_game` como `u64`; seed digitada como texto é convertida por hash estável documentado.

### R15 (média) — Intervenções da rodada ao vivo no log de comandos
- **PRD:** FR-13 (pausa, trocas, tática, preleção, "pular para o resultado"), NFR-2, NFR-8.
- **Spine:** AD-4 tem `match_step` e AD-9 guarda o log de `UserCommand`. Fica sem regra: (a) troca ou preleção no intervalo é um `UserCommand` com `(match_id, minuto)`; (b) o resultado da partida não depende de velocidade, pausa ou "pular" (o host não pode ter um caminho "simular resto" diferente de N×`match_step`); (c) como as outras partidas do dia avançam enquanto a do usuário está pausada.
- **Menor correção:** no AD-4, escrever: toda intervenção é `UserCommand::Intervir { match, minuto, ... }`, entra no log e só vale na fronteira de minuto. "Pular" = repetir `match_step` sem render. As demais partidas do dia são simuladas na etapa `MatchDay` independentemente da do usuário (sem interação), e só a apresentação dos placares acompanha o relógio da UI.

### R16 (média) — Portões de desempenho, estabilidade e tamanho de save ausentes do AD-15
- **PRD:** NFR-1 (orçamentos), NFR-4 (≤ 50 MB em 30 temporadas), SM-2 (10 temporadas sem erro), SM-4; reconcile §4.6 (e2e web).
- **Spine:** AD-15 cobre determinismo e calibragem. `criterion`, Playwright e `tauri-driver` aparecem só na Stack. Nenhum portão mede tempo de dia/temporada/novo jogo/load, tamanho do save, 10 temporadas sem erro, memória (R4) nem e2e.
- **Menor correção:** acrescentar ao AD-15 um job de release (ou noturno) com `uaifoot bench --pack real`: 10 temporadas sem erro; tempo por dia cheio, por temporada, novo jogo e load contra NFR-1 (com tolerância); 30 temporadas com save ≤ 50 MB; pico de memória. E2E Playwright (web) e `tauri-driver` no fluxo UJ-1/UJ-2 antes do release.

### R17 (média) — `persist()` negado e cota do IndexedDB
- **PRD:** FR-20 ("o jogo pede armazenamento persistente e **avisa** quando o navegador pode apagar dados, sugerindo exportar").
- **Spine:** AD-9 só "chama `navigator.storage.persist()`". Não trata o retorno `false` (comum no Firefox/Safari sem interação), `QuotaExceededError` com vários saves de 50 MB, nem o aviso.
- **Menor correção:** no AD-9 (parte web): guardar o resultado de `persist()` e de `storage.estimate()`; se a persistência for negada ou a cota estiver acima de X%, mostrar aviso permanente com "Exportar save". Erro de cota na gravação mantém o save anterior intacto (a transação aborta) e mostra o erro como chave i18n.

---

## 4. Achados — baixa

### R18 (baixa) — Acessibilidade e tela sem convenção verificável
- **PRD:** NFR-5 (nada só por cor, contraste AA, escala de fonte, teclado completo, alvos 36/44 px), FR-16 (alternativa por clique/teclado ao arrastar), NFR-6 (mínimo 1366×768, HiDPI).
- **Spine:** só `shortcuts.ts` e `theme/tokens.ts`.
- **Menor correção:** na convenção de UI: tokens de tamanho de alvo e escala de fonte em `rem`; todo componente arrastável tem ação equivalente por teclado; `axe` nos e2e Playwright (R16). No Tauri, `minWidth/minHeight` 1366×768. Escudos com ≥ 2× a maior exibição ou em SVG.

### R19 (baixa) — Deep links e histórico
- **PRD:** FR-18 (todo nome abre a ficha; voltar e histórico); reconcile P8.
- **Spine:** "uma pasta por rota", sem forma de URL.
- **Menor correção:** na convenção de UI: rotas por entidade (`/jogador/:id`, `/clube/:id`, `/partida/:id`) com ID numérico do save; hash routing no GitHub Pages; ao recarregar sem engine vivo, a rota leva a "carregar save" (liga com R12).

### R20 (baixa) — "Nível de caos" adiado, mas FR-36 é do marco 0.1
- **PRD:** FR-1/FR-36 listam o nível de caos como opção ajustável do save no 0.1 (definição em aberto, §12.4).
- **Spine:** Deferred: "entra quando o PRD definir".
- **Menor correção:** no Deferred, reservar já o campo `caos: u8` (0–100, padrão fixo) nas opções do save e em `RuleSet`, ainda sem efeito; a semântica fica para depois.

### R21 (baixa) — Item adiado que não está no PRD
- **Spine:** Deferred "Modo Campo da rodada ao vivo". O PRD final (FR-13) não tem Modo Campo; o reconcile P3 sugeriu, mas não foi adotado.
- **Menor correção:** marcar como "fora do PRD; só se o UX propuser e o PRD aceitar", para não virar escopo implícito.

### R22 (baixa) — Capability map incompleto
- **Spine:** o mapa não tem NFR-4 (tamanho do save) e trata NFR-5/NFR-6 como "convenções de UI" que não existem em detalhe.
- **Menor correção:** linha "NFR-4 Tamanho do save → save (compactação na virada) → AD-9, AD-15/R16"; ligar NFR-5/6 à convenção do R18.

### R23 (baixa) — Restrições do data-builder fora do spine
- **PRD/addendum:** FR-21 (Wikipédia e BID da CBF não são fontes), FR-22 (relatório de cobertura e conflitos; patrocinadores e árbitros sempre fictícios), §7 (nada do Brasfoot), addendum (User-Agent identificado, lotes de 30, `Retry-After`, intermediário `.csv.gz`).
- **Spine:** AD-12 cobre fases e release, não as fontes.
- **Menor correção:** no AD-12: lista fechada de fontes no `fetch` (allowlist); `build` gera `relatorio-cobertura` como artefato do release; o gerador marca patrocinadores e árbitros com `source = "gerado"` obrigatório (o `pack validate` falha se vierem de fonte externa).

### R24 (baixa) — Metas web e hardware de referência não registrados
- **PRD:** NFR-1 [ASSUMPTION] web (temporada ≤ 2 min, dia ≤ 500 ms); reconcile P11 (hardware de referência).
- **Spine:** a suposição está só no `.memlog.md`.
- **Menor correção:** no AD-10 ou no Deferred (multithread web), citar as metas web e o hardware de referência do bench (R16) como gatilho objetivo de "a meta web falhou".

### R25 (baixa) — Geração de nomes por nacionalidade
- **PRD:** FR-7 (jogadores do exterior com nomes fictícios por nacionalidade), FR-24 (regens), FR-33 (clubes estrangeiros gerados).
- **Spine:** não diz se a geração acontece no data-builder (pack) ou no `new_game`/core (seed), nem onde ficam as listas de nomes.
- **Menor correção:** no AD-7: listas de nomes por nacionalidade são dados de pack (`nomes/<NAT>.json`); a geração em jogo usa o `SeedTree` e interna na `NameTable`.

### R26 (baixa) — Regra do addendum sobre `Mutex` não chegou
- **Addendum:** "`Mutex` só com justificativa".
- **Menor correção:** no AD-3, acrescentar `Mutex`/`RwLock` proibidos no core (`disallowed_types`), já que o paralelismo passa por `par_map_sorted`.

### R27 (baixa) — Visual gerado (escudo de fallback, camisas, bandeiras)
- **PRD:** §7 (camisas e bandeiras desenhadas; escudo gerado quando não houver real), FR-21 (cores e padrão de uniforme vêm do pack).
- **Spine:** AD-8 cita o fallback, mas não diz quem desenha.
- **Menor correção:** na convenção de UI: um componente determinístico desenha escudo de fallback, camisa e bandeira em SVG a partir das cores e do padrão que chegam na `View` (sem RNG e sem imagem gerada no core).

---

## 5. Contradições spine × PRD (resumo)

| Achado | Spine | PRD |
| --- | --- | --- |
| R1 | Escudos só no pack; pack lido só na criação | Save autossuficiente, não depende do pack |
| R3 | AD-4 afirma que a UI nunca espera só por rodar fora da thread de render | NFR-1 + FR-18 (progresso) exigem resposta durante o avanço longo |
| R7 | Tauri restrito à pasta de saves | Exportar/importar arquivo e pasta configurável |
| R21 | Deferred cita Modo Campo | FR-13 só tem narração |

## 6. O que já está bom (preservar)

- AD-4 + AD-5 resolvem a maior quebra do doc-fonte (threads nativas × WASM) com um único protocolo e dois transportes.
- AD-3 + AD-15 transformam o NFR-2 em lints e num teste de hash cruzado que inclui o navegador.
- AD-9 isola armazenamento no host com bytes idênticos entre plataformas e decide a compressão em Rust puro antes do 0.1.
- AD-12 fecha o ciclo pack real → exclusões → validate → um artefato só para desktop e web.

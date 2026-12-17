---
name: 'UaiFoot'
type: architecture-spine
purpose: build-substrate
altitude: initiative
paradigm: 'functional core / imperative shell (ports & adapters) com escrita única por Command/apply'
scope: 'UaiFoot inteiro do 0.1 ao 1.0.0: core Rust determinístico, engine, pack/save, UI web + desktop, CLI de ferramenta, data-builder, release e deploy'
status: final
created: '2026-11-29'
updated: '2026-12-16'
binds: [FR-1..FR-36, FR-50, NFR-1..NFR-8]
sources:
  - _bmad-output/planning-artifacts/prds/prd-UaiFoot-2026-11-29/prd.md
  - _bmad-output/planning-artifacts/prds/prd-UaiFoot-2026-11-29/addendum.md
  - Docs/Prancheta — Arquitetura do código em Rust.md
  - _bmad-output/planning-artifacts/ux-designs/ux-UaiFoot-2026-12-03/DESIGN.md
  - _bmad-output/planning-artifacts/ux-designs/ux-UaiFoot-2026-12-03/EXPERIENCE.md
companions: []
---

# Architecture Spine — UaiFoot

## Design Paradigm

**Functional core / imperative shell** (ports & adapters). O **core** é uma função pura e determinística `(World, entradas, seed) → (World', eventos)`. Ele não sabe nada de arquivo, rede, relógio, thread nem UI. Tudo que tem efeito colateral fica na **casca**: os hosts (CLI e o jogo Bevy em `game/`, no desktop e no wasm).

| Camada | Crates / pastas | Pode fazer | Não pode fazer |
| --- | --- | --- | --- |
| Regras (tipos) | `crates/rules` | tipos serde das regras configuráveis | lógica de simulação |
| Core | `crates/core` | mundo, sistemas, partida, competições, política padrão | I/O, relógio, thread, texto, float |
| Formatos | `crates/pack`, `crates/save` | `.uaipack` → `World`, `SimState` ↔ bytes | tocar disco/IndexedDB (só bytes) |
| Engine | `crates/engine` | passos do dia, partida ao vivo, Views, protocolo, laço `run_until` | criar thread, canal ou timer |
| Hosts | `crates/cli`, `game/` (AD-29) | I/O, threads, armazenamento, configurações globais | regra de jogo, calcular View |
| UI | `game/` (Bevy, AD-29) | apresentação, i18n, montar texto | calcular regra, tocar `World` |

## Invariants & Rules

```mermaid
graph LR
  rules[uaifoot-rules]
  core[uaifoot-core] --> rules
  pack[uaifoot-pack] --> core
  pack --> rules
  save[uaifoot-save] --> core
  engine[uaifoot-engine] --> core
  engine --> pack
  engine --> save
  cli[uaifoot-cli] --> engine
  db[data-builder] --> pack
  game[game/ host Bevy, workspace próprio] --> engine
```

```mermaid
sequenceDiagram
  participant H as Host (laço run_until)
  participant E as Engine
  H->>E: advance()
  alt urgentes pendentes
    E-->>H: Bloqueado(itens)
  else dia D tem partida do usuário
    E-->>H: PreMatch(match_id)
    loop ritmo 1x/2x/4x (relógio do host)
      H->>E: send(intervenção) opcional
      H->>E: match_step(until)
      E-->>H: eventos
    end
    E-->>H: DiaFechado(eventos, autosave_devido)
  else dia comum
    Note over E: Comandos → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → [MonthStart] → [Virada]
    E-->>H: DiaFechado(eventos, autosave_devido) ou Para(interruptor)
  end
```

### AD-1 — Dependências numa direção só, core sem I/O [ADOPTED]

- **Binds:** all
- **Prevents:** a lógica de jogo vazar para hosts/UI, ou o core puxar I/O e deixar de compilar para `wasm32` ou de ser determinístico.
- **Rule:** o grafo acima é fechado: nenhuma seta nova sem mudar este AD. `uaifoot-core` depende só de `rules` dentro do projeto. Os lints `disallowed_methods`/`disallowed_types` do `clippy.toml` do core banem `std::fs`, `std::net`, `std::time`, `std::thread` e crates de I/O. Onde um lint não cobrir um módulo inteiro, um teste de grep no CI cobre. Hosts e UI só falam com o `engine`.
- **Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`): saíram as arestas `web -> engine` (crate `uaifoot-web`) e `app/src-tauri -> engine`, junto com o `app/`. A UI é o host `game/` do AD-29, fora do workspace de `crates/`, que depende só de `uaifoot-engine`.

### AD-2 — Escrita única por `Command`/`apply`, em etapas-barreira [ADOPTED, endurecido]

- **Binds:** core (todos os sistemas), FR-3..FR-35
- **Prevents:** dois sistemas mutarem o mesmo campo por caminhos diferentes, a ordem de escrita depender do escalonamento, e efeitos de calendário (mês, temporada) espalhados.
- **Rule:**
  - Sistemas implementam `System: Sync`, leem `&World` e devolvem `Vec<Command>`. Só `apply(&mut World, Command)` tem `&mut World`.
  - **Cada etapa é uma barreira.** Todos os sistemas da etapa leem o snapshot do início dela. Os comandos são juntados, ordenados com sort estável por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissão_local)` e aplicados antes da próxima etapa. Chave duplicada é bug (`debug_assert`). Nenhum `seq` vem de contador compartilhado.
  - O ciclo do dia é fixo: `ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → MonthStart (dia 1) → Virada (data de virada do calendário do pack)`. Processamento mensal (ranking de técnicos, relatório financeiro) só em `MonthStart`. Processamento de temporada só em `Virada`, nesta ordem: acesso/rebaixamento → Ranking CBF → relatórios e metas → aposentadoria/regens → novas `CompetitionDef` → compactação do histórico (por último). Sistema novo entra como etapa nomeada nesta lista.
  - **O dia é atômico.** Um evento `Interrompe` emitido no dia D só para o avanço depois de `DayReport`/`Virada` de D.
  - **Dono por campo.** Uma tabela em `core` (doc + teste) liga cada campo mutável de cada entidade à única etapa que emite escrita para ele. Outra etapa que precise influenciar o campo emite um comando-pedido (`PedidoDemissao`, `LesaoOcorrida`), que o dono consome. O emprego de técnico (clube e seleção) é de `Career`.
  - **Acumuladores compartilhados** (caixa, reputação, confiança, moral, satisfação) mudam só por comando **delta**, com aritmética `checked_*`/saturação documentada. Um `Set` absoluto só vale para o dono do campo, na `Virada`.
  - Mudanças de disponibilidade de jogador (convocação, suspensão, lesão, retorno) têm `desde: Date` e valem sempre a partir de D+1.

### AD-3 — Determinismo bit a bit em todas as plataformas [ADOPTED, endurecido]

- **Binds:** core, pack, save, engine; NFR-2, FR-1, FR-20
- **Prevents:** hashes diferentes entre 1×N threads, Linux × Windows × navegador, salvar-carregar × simular direto e assistir × pular; streams de RNG correlacionados entre sistemas; resultados que mudam com `cargo update`.
- **Rule:**
  - **RNG sem estado, nunca salvo.** Cada sorteio usa `SeedTree::stream(seed_do_save, SystemTag, propósito, data, id_entidade[, minuto]) → ChaCha8` novo. `SystemTag` é um enum único em `core::rng`: uma variante por sistema/uso, nunca reutilizada nem renumerada. Um closure paralelo só usa streams da sua entidade. A semente vem de `from_seed` sobre uma derivação fixa (SplitMix64 encadeado), nunca de `seed_from_u64` de biblioteca. A amostragem de intervalo é própria do core, sobre `next_u32`/`next_u64`; `gen_range` e as distribuições do `rand` não são usados. Um teste de vetor dourado congela a saída.
  - **Sem float no core.** `clippy::float_arithmetic` e `float_cmp` ficam em `deny` em `uaifoot-core`. Probabilidades vão em pontos-base inteiros (`rng.below(10_000) < p_bp`); curvas e transcendentais viram tabelas. Float só em `engine::view` (exibição) e na UI.
  - `HashMap`/`HashSet`/`hashbrown`/`ahash` são banidos por `disallowed_types` em core/pack/save/engine. Use `BTreeMap`, `IndexMap` ou `Vec` ordenado. Reduções paralelas só com inteiros.
  - `rand_chacha`, `postcard`, `lz4_flex`, `ron` e `blake3` ficam com versão exata (`=`). Upgrade de qualquer um é mudança de formato (AD-18).
  - Lints de workspace: `unsafe_code = "forbid"`, clippy `unwrap_used`/`expect_used`/`panic`/`todo`/`dbg_macro`/`print_stdout` = deny.

### AD-4 — Engine é um loop de passos puro; threads e ritmo são do host [endurecido]

- **Binds:** engine, hosts; NFR-1, FR-8, FR-13, FR-17, FR-18, FR-20
- **Prevents:** engine que só roda no desktop, duas implementações do avanço ou da partida, partidas assistidas com resultado diferente de partidas puladas, e intervenções que somem do replay.
- **Rule:**
  - `uaifoot-engine` só tem chamadas síncronas: `new_game(pack_bytes, seed, opcoes_fixas, ficha_tecnico)`, `load(bytes)`, `send(UserCommand)`, `advance() -> AdvanceOutcome`, `match_step(until: Minuto | Fim)`, `view(ViewRequest) -> View`, `save(&self) -> SaveBytes`. Não cria thread, canal nem timer.
  - `advance` simula **no máximo um dia**. Devolve `Bloqueado(Vec<InboxItemId>)` sem simular nada se houver urgente pendente, `PreMatch(match_id)` antes do `MatchDay` de um dia com partida do usuário, ou `DiaFechado { eventos, autosave_devido }` / `Para(interruptor)`. "Até o próximo jogo" e "até a data X" são o helper `engine::run_until(modo, progresso)`, que é o único laço multi-dia e é usado por todos os hosts. Ele emite progresso e aceita cancelamento entre dias.
  - **Partida ao vivo.** Depois de `PreMatch`, o `MatchDay` de D roda como `MatchState` (estado do `World`). `match_step(until)` avança **todas** as partidas do dia juntas; pular = `match_step(Fim)`. `PostMatch..` só roda quando todas terminam. Toda intervenção (troca, tática, postura, preleção, "seguir no sacrifício") é `UserCommand` via `send`, aplicada no minuto atual do engine. Sem intervenção, `match_step(1)`×N e `match_step(Fim)` dão o mesmo hash. No máximo uma partida ao vivo por dia (AD-16).
  - `save(&self)` não muda o estado. `save` com partida aberta é recusado. O autosave é decidido pelo engine (`autosave_devido` depois do dia em que `dias_desde_autosave >= opção`); o host só grava. O host nativo roda o engine numa thread própria; o host web, num Web Worker. A UI nunca chama o engine na thread de renderização. Ritmo 1×/2×/4× é relógio do host e só decide **quando** chamar `match_step`.

### AD-5 — Um protocolo, dois transportes, Views só no engine [endurecido]

- **Binds:** engine, hosts, UI; FR-17..FR-20, FR-35, FR-36
- **Prevents:** telas que funcionam numa plataforma e não na outra, DTOs com forma diferente por transporte, Views calculadas em dois lugares e cada tela inventando seu acesso a saves e configurações.
- **Rule:**
  - A fronteira UI↔jogo é uma interface TypeScript `GameClient` com dois adaptadores: `TauriClient` (`invoke`) e `WorkerClient` (`postMessage`). Ela tem quatro grupos: jogo (`send`, `advance`/`runUntil`, `matchStep`, `view`, `newGame`), `saves` (`list/save/load/delete/import/export`), `settings` (`get/set` das configurações globais) e, no 1.0.0, `pack` (`open/edit/view/export` do editor). Nenhuma tela importa `@tauri-apps/*`, o Worker, `localStorage` ou IndexedDB.
  - **Os dois transportes carregam a mesma string JSON produzida por `serde_json` no engine.** O `GameClient` faz `JSON.parse` nos dois. Nos DTOs: `u64` (seed, hashes) vai como string; `Money` vai como `number` em centavos, com |valor| < 2^53 validado no engine; mapas vão como lista de pares ou objeto com chave string; `None` vai como `null`. Um teste de contrato passa a mesma View pelos dois adaptadores e compara.
  - **Toda View é calculada só em `uaifoot-engine::view`,** como função pura de `(&World, ViewRequest)`. O host só transporta. Listas grandes (jogadores, busca Ctrl+K) são paginadas/filtradas no engine (`offset`, `limit`, `filtro`, `ordem`).
  - Eventos de jogo voltam só no retorno de `advance`/`match_step` (pull). Push fica restrito a progresso. O feed é histórico do `World` (temporada atual + anterior), lido por `ViewRequest::Feed`.
  - Tipos TS gerados por `specta` + `specta-typescript` em `app/ui/src/bindings.ts` (gerado, nunca editado). O CI falha se o arquivo estiver desatualizado.
  - **Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`): o `GameClient`, os dois transportes, o `bindings.ts` e o `specta` saíram junto com o `app/` e o `uaifoot-web`. O host `game/` chama o engine direto em Rust; continuam valendo as Views só no engine e os DTOs serializados por `serde_json` (`serialize_view`).

### AD-6 — Core emite eventos estruturados; texto e regra nunca na UI [ADOPTED]

- **Binds:** core, UI; FR-13, FR-19, NFR-7
- **Prevents:** narração/feed gerados em dois lugares, regra duplicada em TS, textos impossíveis de traduzir.
- **Rule:** o core emite `GameEvent { date, minute, seq, priority, kind }`, em que `kind` só tem tipo + IDs + números. A UI monta a frase a partir do catálogo i18n e sorteia a variação de texto com um RNG local que só `i18n/` pode importar. A UI não deriva nenhum número de regra: zona, nota, confiança e elegibilidade vêm prontos na View. A prioridade `Interrompe | Feed | Silencioso` é decidida no core, a partir das opções do save.

### AD-7 — Regras e competições são dados [ADOPTED]

- **Binds:** rules, core, pack; FR-9, FR-10, FR-12, FR-33
- **Prevents:** competições escritas à mão, e formatos que só mudam recompilando.
- **Rule:** toda competição é uma `CompetitionDef` declarativa (`stages: League | Knockout | Playoff | Final`, `entrants: Fixed | FromOutcome | CbfRanking | StateQualifiers`, desempates, premiação, `valid_from`/`valid_until`), interpretada por **um único** motor genérico. As Leis e os limites ficam em `RuleSet`. Formato novo vira dado ou variante nova do enum em `rules`, nunca um módulo por competição. VAR efetivo = `opção_do_save.unwrap_or(pack)`, e a opção só liga o VAR onde o `RuleSet` o declara disponível. `pack validate` rejeita ciclos e vagas sem origem. Fixtures e `MatchId` de uma rodada/sorteio são criados juntos, na ordem `(competição, fase, chave)`.

### AD-8 — Pack: identidade estável, arquivo único, lido só na criação [endurecido]

- **Binds:** pack, data-builder, save, hosts; FR-21..FR-23, FR-35
- **Prevents:** IDs que mudam entre releases (a exclusão atinge a pessoa errada), `World` diferente por ordem de leitura de arquivos, saves que dependem do pack instalado e escudo errado em save antigo.
- **Rule:**
  - Toda entidade do pack tem `id` textual estável e as referências são por esse `id`. Para pessoas, o slug é opaco e derivado do identificador da fonte (`jog-<fonte>-<id>`, ex.: QID do Wikidata); para clubes, pode ser legível (`cruzeiro`). Registros gerados recebem um slug derivado de seed + caminho, nunca da posição numa lista.
  - O pack distribuído é **um arquivo** `<nome>.uaipack` (tar sem compressão, entradas em ordem lexicográfica de caminho). `uaifoot-pack` recebe `BTreeMap<Caminho, Vec<u8>>` e percorre tudo em ordem. IDs numéricos são alocados em ordem de `id` textual, e os nomes são internados depois, em ordem de ID. `manifest.ron` traz `schema_version` (versão desconhecida é recusada com mensagem clara) e `pack_id = <nome>@<data>+<blake3 do conteúdo>`.
  - Em `new_game`, o `World` embute **tudo** o que a simulação vai usar: todo `RuleSet`, todas as `CompetitionDef` com todas as faixas de validade, calendário, cores/uniformes e `origem: Option<Slug>` de cada entidade. O core também gera ali jogadores e clubes estrangeiros (FR-7, FR-33), com `SystemTag::GeracaoInicial` e parâmetros de força do pack; o data-builder não gera estrangeiros. Depois de `new_game`, nenhum código lê bytes de pack. Teste: carregar um save sem o pack presente.
  - Escudos ficam em `assets/escudos/<slug>.png` [ASSUMPTION: PNG] dentro do `.uaipack` e **nunca** vão para o save. A View entrega `Escudo::Pack { pack_id, slug } | Gerado { cores, padrao }`. O host resolve a imagem se tiver aquele `pack_id`; senão, usa o escudo gerado.
  - Todo registro gerado pelo data-builder tem `source`. Pack e save importados são entrada não confiável: limite de tamanho descomprimido, IDs validados e erro em vez de pânico.

### AD-9 — Save: `SimState` canônico, bytes iguais, gravação pelo host [endurecido]

- **Binds:** save, engine, hosts; FR-20, FR-36, NFR-2, NFR-4, NFR-8
- **Prevents:** saves que não abrem na outra plataforma, hash que muda por metadados, replay que não reproduz, corrupção ao fechar no meio, duas abas gravando o mesmo save.
- **Rule:**
  - `SimState` é o tipo exato com tudo que influencia a simulação: mundo, contadores de ID, histórico recente (2 temporadas), resumos antigos e opções ajustáveis do save. **Fora dele:** log, nome de slot, timestamps, versão do app, índices/caches (`#[serde(skip)]`, reconstruídos em ordem de ID no `load` e pelo `apply`). Cada relação tem uma representação canônica (o lado do ER); índices inversos não são serializados.
  - O arquivo `.uaifoot` tem `SaveHeader { format_version, app_version, pack_id, seed, content_hash }`, mais `SimState` e o log de replay, serializados com `postcard` e comprimidos com `lz4_flex` (safe). `content_hash = blake3(postcard(SimState))`.
  - O **log de replay** são todas as entradas mutantes do engine desde o último autosave: `Send(UserCommand) | Advance | MatchStep(until)`, carimbadas com `(data, etapa, minuto)`. `uaifoot replay` é `load` seguido de reaplicar o log.
  - Opções ajustáveis do save (VAR, nível de caos, interrupções, frequência de autosave) só mudam por `UserCommand::DefinirOpcao`. O core nunca lê configurações globais.
  - Tipos do `SimState` não usam atributos serde `tag`/`untagged`/`flatten`/`skip_serializing_if`. Um teste de ida e volta em `postcard` cobre todos.
  - **Desktop:** grava num temporário, faz `sync_all` e depois `rename`, na pasta de `directories` (ou na pasta configurada), e mantém os 2 últimos autosaves. **Web:** o Worker é o único dono do IndexedDB e grava cada save numa única transação, com Web Locks por save (uma aba dona por vez) e `navigator.storage.persist()`. Compressão e escrita rodam fora da thread do engine.
  - Nos 0.x, um `format_version` diferente é recusado com mensagem. A partir do 1.0.0 há migrações em cadeia `vN→vN+1`, cada uma com teste e backup do original.

### AD-10 — Paralelismo só nativo; web single-thread [endurecido]

- **Binds:** core, engine, hosts; NFR-1, NFR-2
- **Prevents:** build web dependendo de nightly e cross-origin isolation, e código paralelo que só compila numa plataforma.
- **Rule:** `rayon` fica atrás da feature `parallel` (opcional, ligada só nos hosts nativos), usado por um único helper do core (`par_map_sorted`) que cai em iteração sequencial sem a feature. Nenhum sistema chama `rayon` direto. O build `wasm32` compila só o `game/` (workspace próprio) ou `-p uaifoot-engine` (nunca `--workspace`, por causa da unificação de features; antes da emenda de 2026-12-16 era `-p uaifoot-web`), com o toolchain estável fixado, em uma thread só. O nº de threads é configuração global do host nativo.

### AD-11 — Nome UaiFoot no código

- **Binds:** all
- **Prevents:** metade do código `prancheta-*` e metade `uaifoot-*`.
- **Rule:** crates `uaifoot-{rules,core,pack,save,engine,cli}` + `data-builder` (o `uaifoot-web` saiu na emenda de 2026-12-16) e o host `uaifoot-game` em `game/`; binário `uaifoot`; save `.uaifoot`; pack `.uaipack`. "Prancheta" não aparece em código novo.

### AD-12 — Pack real só em artefatos de release

- **Binds:** data-builder, CI/release; FR-21..FR-23
- **Prevents:** dado real no histórico do Git, packs diferentes entre desktop e web, e um pedido de remoção que não chega ao release seguinte.
- **Rule:** o Git versiona só o pack fictício `data/sample/`, usado por todos os testes. `data/generated/` e o cache ficam no `.gitignore`. O data-builder tem duas fases: `fetch` (rede, com cache) e `build` (offline e determinística). O job de release roda `build`, aplica `exclusoes.ron` (chaveada pelo **identificador da fonte**, que troca nome, slug, cores e escudo de uma vez), roda `uaifoot pack validate` e produz **um** `.uaipack`, usado sem alteração no instalador e no site. Release sem `pack validate` verde não publica.

### AD-13 — Segurança, offline e entrega web

- **Binds:** hosts, UI, deploy; NFR-3, FR-17, FR-20
- **Prevents:** conteúdo remoto em tempo de jogo, permissões excessivas no desktop, site que não abre offline e deploy web que inutiliza carreiras salvas.
- **Rule:**
  - Nenhum `fetch` para fora da origem em tempo de jogo; fontes, ícones, escudos e pack são locais. O core não tem rede. O `data-builder` entra em toda distribuição desktop que o `release.yml` gera (ao lado do executável no `.tar.gz` do Linux e no `.zip` do Windows, em `/usr/lib/uaifoot` no `.deb` e em `{app}` no instalador Inno Setup) só como importador local do Brasfoot, chamado pelo `game/` (AD-29 não deixa o `game/` depender dele); ele não busca nada na rede em tempo de jogo, e a web não o inclui. (Emenda de 16/12/2026, frente E9, aprovada pelo usuário; conferida com o workflow em 17/12/2026, frente RL, que agora também instala o `.exe` em silêncio e confere os arquivos no CI.)
  - **Pack da distribuição:** desktop e web embutem o mesmo `.uaipack` (`game/build.rs`). Sem configuração é o fictício de `data/sample`; com `UAIFOOT_PACK_URL` e `UAIFOOT_PACK_SHA256` (variável ou segredo do repositório) a release baixa o pack de dados reais, confere o SHA-256 e a atribuição `licencas.txt` do `data-builder build` (`scripts/pack-release.sh`) e embute esse. Um pack convertido do Brasfoot nunca entra: não tem a atribuição e é recusado.
  - **Tauri 2** (superado pelo AD-29: o desktop é o `game/` em Bevy, sem webview; fica como registro): capabilities mínimas (comandos do jogo + diálogo de arquivo para exportar/importar + pasta de saves/config). A CSP do Tauri é `script-src 'self' 'wasm-unsafe-eval'`, sem `unsafe-inline` para script.
  - **Web:** a mesma CSP vai por `<meta>`, porque a hospedagem estática não define cabeçalhos (GitHub Pages). O Worker é servido da mesma origem e roda sem CSP própria (limitação aceita). Um Service Worker faz precache, por versão, de HTML/JS/WASM/`.uaipack`/fontes, e uma versão nova só ativa num reload confirmado pelo usuário. Cada release fica em `/vX.Y.Z/` na mesma origem, e a raiz redireciona para a última. Assim um save 0.x antigo continua jogável na versão dele. Como o deploy do GitHub Pages troca o site inteiro, cada release guarda o seu site em `uaifoot-X.Y.Z-web.tar.gz` no GitHub Release, e o `release.yml` remonta o site com todas as versões a cada release (`scripts/build-web.sh --release X.Y.Z`). O Service Worker de cada versão tem o escopo dela e só apaga os próprios caches. Caminhos relativos no `index.html`, no `manifest.webmanifest` e no `sw.js` (o Vite saiu com o AD-29).

### AD-14 — Erros e logs

- **Binds:** all; NFR-8
- **Prevents:** pânico derrubando o jogo e relatórios de erro que não reproduzem o bug.
- **Rule:** `thiserror` em core/pack/save/engine e `anyhow` só nos hosts e no data-builder. Os hosts usam `tracing`: no desktop, arquivo rotativo; na web, buffer em memória. Pânico no Worker vira erro tratado no `WorkerClient`, que oferece o relatório. O relatório é um zip com último autosave + log de replay + log de `tracing`: no desktop vai para a pasta de saves; na web é um download gerado no cliente.

### AD-15 — Portões de verificação no CI

- **Binds:** all; NFR-1, NFR-2, NFR-4, SM-1, SM-2
- **Prevents:** regressões de determinismo, calibragem ou desempenho descobertas só ao fim de um marco.
- **Rule:**
  - **Todo PR:** GitHub Actions em `ubuntu-latest` e `windows-latest` roda `fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `cargo deny check`, `pack validate` em `data/sample`, build do app Tauri, `bindings.ts` atualizado e o teste de save dourado (AD-18).
  - **Job wasm:** compila `-p uaifoot-web` e roda o teste de determinismo em Chrome e Firefox headless (`wasm-bindgen-test`, `wasm-bindgen-cli` na mesma versão exata). Uma sessão de referência (seed fixa, N dias, uma partida ao vivo com intervenção, salvar-carregar-continuar e replay do log) dá hash igual em Linux com 1 thread (pool forçado), Linux N, Windows N e WASM.
  - `uaifoot calibrate` (10 mil partidas, faixas de FR-11) é obrigatório antes de merge em `main` quando o diff toca `core/match` ou `rules`.
  - **Semanal e antes de release:** `criterion` + `uaifoot bench` contra NFR-1, tamanho de save de 30 temporadas (NFR-4) e memória (desktop ≤ 8 GB (era 1 GB; decisão de 17/12/2026: o jogo roda com 2 GB e pode chegar a 8 GB); Worker web ≤ 2 GB (era 512 MB [ASSUMPTION]; decisão do usuário em 17/12/2026, para caber o pack full do Brasfoot)), além de 10 temporadas sem erro (critério do 0.1).
  - Telas passam em 360×800, 844×390, 768×1024 e 1366×768: nenhum elemento interativo fora de alcance (medido pelos retângulos, não só por `scrollWidth`) e screenshot comparado. O e2e do desktop roda um novo jogo sem `UAIFOOT_PACKS_DIR`.
  - Playwright e2e roda em Chromium, Firefox e WebKit; tauri-driver roda no WebView2 (Windows) e no WebKitGTK (Linux).
  - **Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`): saem do CI o build do app Tauri, o `bindings.ts`, os jobs `ui` e `desktop` (pnpm, Playwright, tauri-driver) e o crate `uaifoot-web`. O job wasm roda o mesmo teste de determinismo em Chrome e Firefox a partir do `game/` (`game/tests/determinismo_wasm.rs`, `wasm-bindgen-test` num Web Worker); o job `wasm-budgets` do `perf.yml` compila `-p uaifoot-engine` para `wasm32`. As jornadas e2e são as do `game/` (frente M), com o roteiro `UAIFOOT_SCRIPT`.

### AD-16 — Decisões do usuário: entidades, controle e política padrão

- **Binds:** core, engine, UI; FR-3, FR-4, FR-6, FR-8, FR-13, FR-19
- **Prevents:** a IA decidir pelo usuário, dois modelos de "proposta pendente" (evento × entidade) e resultados diferentes conforme a decisão não tomada caiu em "pular", "pausa sem ação" ou "item vencido".
- **Rule:**
  - `Coach.controle: Usuario | Ia`. Os sistemas pulam a **decisão** de entidades controladas pelo usuário.
  - Tudo que pede resposta (proposta, convite, ultimato, pedido) é entidade do `World` com ID tipado (`InboxItemId`), prazo e estado. O `GameEvent` só aponta para ela, e a resposta é `UserCommand` com esse ID.
  - Existe **uma** `politica_padrao(&World, decisao) -> Command` em `core`, usada em toda decisão que não chegou: partida pulada, pausa sem ação, item vencido e clube delegado.
  - O auxiliar não é entidade: é `Delegacao { clube, motivo }` no `World`. Em conflito de agenda, a seleção tem prioridade e o clube vai para delegação, definida na etapa `Career` do dia anterior, salvo `UserCommand::EscolherPartida`.
  - `Contract.empregador: Clube(ClubId) | Selecao(NationId)`, no máximo um de cada tipo por técnico.
  - A ficha do técnico e as opções fixas entram em `new_game`. A escolha do clube, inclusive no modo livre, é `UserCommand` do dia 0. A seed aleatória vem do host (`getrandom`/`crypto.getRandomValues`, u64).

### AD-17 — Criação de entidades e IDs

- **Binds:** core, pack, save; FR-7, FR-24, FR-27, FR-33
- **Prevents:** dois sistemas gerando o mesmo ID, IDs que dependem da ordem de execução e comandos sem como se referir a uma entidade recém-criada.
- **Rule:** só `apply` aloca IDs, a partir de contadores monotônicos por tipo que ficam no `SimState`, na ordem de `order_key`. Um sistema que cria entidade emite `Command::Create { tmp: TmpRef(n), .. }`, e os comandos do mesmo lote usam `TmpRef(n)`, que o `apply` resolve. IDs nunca são reutilizados: aposentado ou excluído fica com o seu.

### AD-18 — Versões e release

- **Binds:** all, CI/release, deploy; FR-20, FR-21, PRD §10
- **Prevents:** um campo novo num tipo do `World` quebrar saves em silêncio, e desktop e web do mesmo release saírem diferentes.
- **Rule:**
  - Semver único no workspace e na UI. A tag `vX.Y.Z` dispara o job de release, e os 0.x saem como GitHub pre-release.
  - `format_version` é incrementado em **toda** mudança de layout do `SimState` ou de versão de crate fixado no AD-3. Um teste de save dourado (sessão de `data/sample` → bytes e hash commitados) falha se o layout mudar sem incremento. `schema_version` do pack segue a mesma regra para o schema do pack.
  - Desktop (`.msi`, `.AppImage`, `.deb`) e web de um release saem do mesmo commit e do mesmo `.uaipack`. A tela "Sobre" mostra a versão e o `pack_id`.

### AD-28 — Uma UI adaptativa, paridade entre alvos [ADOPTED 2026-12-03, SUPERSEDED em parte pelo AD-29]

> A partir de 2026-12-15 a UI é o host Bevy do AD-29. Valem daqui só os objetivos (sem segunda base de UI, tela que cabe em qualquer janela, nada escondido por `overflow`).
>
> **Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`): o `app/` saiu do repositório, e as regras abaixo sobre `app/ui`, CSS, `nav/sections.ts`, `capabilities` do `GameClient` e Tauri deixam de valer; ficam só como histórico. As faixas de tela e o arranjo compacto valem como o AD-29 os define, e o pack vai embutido no build web do `game/` (`scripts/build-web.sh`) e junto do executável no desktop.

- **Binds:** UI, hosts, testes; FR-17, FR-18, FR-50, NFR-5, NFR-6
- **Prevents:** uma segunda base de UI para celular, telas que só funcionam numa largura, desktop que difere da web e testes verdes com conteúdo cortado.
- **Rule:**
  - Há um único `app/ui`, com as mesmas rotas e hooks nos três alvos. Não existe app móvel separado nem rota exclusiva de celular; o que muda é o arranjo.
  - Faixas: celular `< 600 px`; intermediária `600–1023 px` ou altura `< 500 px`; desktop `≥ 1024 px`. Os limites vivem em um só lugar (`theme/`). Preferir CSS (media e container queries); JS só quando a árvore de componentes muda.
  - A navegação nas três faixas deriva de `nav/sections.ts`; seção sem tela pronta não é exibida.
  - `overflow` oculto nunca esconde conteúdo: o layout se reorganiza.
  - Diferenças entre hosts passam por `capabilities` do `GameClient`, nunca por detecção de plataforma na tela.
  - O pack distribuído vai junto de cada host: precache na web e recurso empacotado no Tauri. `UAIFOOT_PACKS_DIR` é só um override.
  - Ícones são SVG locais; movimento respeita `prefers-reduced-motion`.

### AD-29 — A UI é um host Bevy nativo (`game/`) [ADOPTED 2026-12-15]

- **Binds:** UI, hosts, CI; FR-17, FR-18, FR-49, FR-50, NFR-5, NFR-6; substitui o AD-28 em parte e a camada visual do AD-27 (v1.1.0)
- **Prevents:** duas UIs vivas divergindo, um host que fura o grafo AD-1 e uma UI sem portão no CI.
- **Rule:**
  - A UI é o binário `uaifoot-game` em `game/`, com Bevy 0.20, num workspace próprio. Assim o Bevy fica fora do `cargo deny` e do grafo de `crates/`. Ele depende só de `uaifoot-engine`, como o `cli`, e é um host: lê Views do engine e manda comandos, sem regra nem texto de domínio próprio além dos rótulos de tela.
  - O contrato visual é `Docs/prototipo-final-uaifoot.html`. As telas seguem o protótipo em layout, cores, tipografia e atalhos.
  - Toda ação tem botão e atalho: o componente `Hotkey` liga a tecla ao mesmo `Action` do botão, e `?` lista os atalhos.
  - Qualquer janela a partir de 960×600 mostra tudo sem corte:
    - A UI se reescala por `UiScale = min(w/1366, h/800)`, com piso para que o texto nunca fique abaixo de 12 px efetivos.
    - Abaixo de 1240 px lógicos de largura entra o arranjo compacto: barra lateral só com ícones e painéis empilhados.
    - A raiz usa `Vw`/`Vh` com `overflow: clip`, e o conteúdo rola em vez de ser escondido.
  - O campo 2D ao vivo do AD-27 é desenhado no Bevy (`game/src/pitch.rs`), sobre a mesma telemetria efêmera. A bola segue o portador.
  - O host pode usar relógio e `std::time` (AD-1 só proíbe isso no core); por isso `game/clippy.toml` não herda as proibições do `clippy.toml` da raiz.
  - Portões do CI (job `game`, Linux e Windows): `cargo fmt --manifest-path game/Cargo.toml --check`, `cargo clippy --manifest-path game/Cargo.toml --locked --all-targets -- -D warnings` e `cargo test --manifest-path game/Cargo.toml --locked`.
  - Verificação visual: o roteiro `UAIFOOT_SCRIPT` (teclas, esperas e capturas em `game/target/shots/`) e o tamanho de janela `UAIFOOT_SIZE`.
  - O `app/` (React/Tauri) continua no repositório até a paridade terminar e depois é removido inteiro. *(Feito na **Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`).)*
- **Web e celular (decidido em 2026-12-15):**
  - A versão web é o mesmo `game/` compilado para `wasm32-unknown-unknown` e publicada como site estático no GitHub Pages, por um job de CI.
  - O celular usa só o navegador, com o mesmo build: arranjo para 360×640 (NFR-6) e instalação como PWA. Não há app de loja.
  - Na web, os saves ficam no IndexedDB do navegador, com exportar e importar arquivo para backup e para levar ao desktop. O acesso a arquivo (`std::fs`) do engine e do host passa por uma interface de armazenamento com uma implementação por alvo; o core não muda.
  - O pack publicado no site é só um pack com dados redistribuíveis (exemplo ou real com fonte, FR-21 a FR-23). Packs gerados pelo importador do Brasfoot nunca são publicados; o usuário importa o próprio `.uaipack`.
  - O `uaifoot-web` e o protocolo `GameClient` do AD-5 são aposentados e removidos junto com o `app/`. Isso tira a aresta `web -> engine` do AD-1. *(Feito na **Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`); o teste de determinismo no navegador mora em `game/tests/determinismo_wasm.rs`.)*

## Consistency Conventions

| Concern | Convention |
| --- | --- |
| Idioma do código | Termos de domínio em português sem acento (`rebaixamento`, `convocacao`, `Escalacao`); infraestrutura em inglês (`World`, `Command`, `Arena`); comentários em português. |
| IDs | Newtypes `u32` por entidade (`PlayerId`, `ClubId`, `CoachId`, `CompetitionId`, `MatchId`, `NationId`, `RefereeId`, `ContractId`, `InboxItemId`); entidades em `Arena<Id, T>`; nunca `Rc`/`RefCell`/referência entre entidades. |
| Números no estado | `Money(i64)` em centavos; atributos `u8` 1–99; percentuais em inteiros (0–100 ou pontos-base); `Date` próprio do jogo; zero float no core (AD-3). |
| Strings | Nomes internados (`NameTable`/`NameId`) no `World`; DTOs de View levam strings resolvidas. |
| DTOs do protocolo | `#[serde(rename_all = "camelCase")]`; enums com `#[serde(tag = "type", content = "data")]` (adjacente), escrito literalmente; regras numéricas do AD-5. Tipos do `World` nunca cruzam a fronteira. |
| Eventos | Um `GameEventKind` por fato de domínio, no passado (`GolMarcado`, `TecnicoDemitido`); chave i18n `events.<kind>.<variante>`. |
| Erros | Um `enum Error` por crate com `thiserror`; erros mostrados ao usuário viram chave i18n na UI. |
| Pack em disco (fonte) | `.ron` para regras, competições e calendário; `.json` para clubes (com elenco), estádios e seleções; nome de arquivo = `id`; empacotado em `.uaipack` (AD-8). |
| UI | *(Até a emenda de 2026-12-16, para o `app/ui`; hoje vale o AD-29.)* Uma pasta por rota em `screens/`; tela nunca importa outra tela; dados via hooks `api/` (TanStack Query) sobre `GameClient`; Zustand só para estado efêmero de UI; atalhos num registro único `shortcuts.ts`; tokens em `theme/tokens.ts`; listas longas com TanStack Virtual; toda entidade tem rota/deep link; contrato visual e de comportamento em `ux-designs/ux-UaiFoot-2026-12-03/`; faixas e paridade pelo AD-28. |
| Navegadores | As 2 últimas versões de Chrome, Firefox e Safari (build wasm do `game/`). |
| Testes | Fixtures só de `data/sample`; `proptest` para invariantes (dinheiro conservado, elenco mínimo, 3/1/0); `insta` para Views; pack real só no job de release. |
| Mudança de formato | Mudança em tipo público do core atualiza, na mesma mudança, os DTOs, o schema do pack e o `format_version` (AD-18); a partir do 1.0.0, também a migração com teste. |

## Stack

| Name | Version |
| --- | --- |
| Rust (stable, `rust-toolchain.toml`) | 1.100.1, edition 2024 |
| Alvos | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`, `wasm32-unknown-unknown` |
| rand_chacha (ChaCha8; `rand` com `default-features = false`) | =0.10.x (fixar exata no 0.1) |
| rayon (feature `parallel`, só nativo) | 1.x |
| serde / serde_json / ron | 1.x / 1.x / =0.12.3 |
| postcard | =1.2.0 |
| lz4_flex (features safe) | =0.14.0 |
| blake3 | =1.x (fixar exata no 0.1) |
| wasm-bindgen / wasm-bindgen-cli (pin em `game/Cargo.toml`) | =0.2.130 |
| thiserror / anyhow / tracing | 2.x / 1.x / 0.1.x |
| UI | Bevy 0.20 (`game/`, AD-29); a pilha React/Tauri/Vite saiu na emenda de 2026-12-16 |
| Testes | cargo test, proptest, insta, criterion, wasm-bindgen-test |
| CI / hospedagem | GitHub Actions; GitHub Pages |

## Structural Seed

```mermaid
graph TB
  subgraph Desktop["Desktop (instalador Windows / .deb / executáveis)"]
    G1[game/ Bevy] --> EN1[engine + rayon]
    G1 --> FS[(saves + config<br/>sync_all + rename)]
  end
  subgraph Browser["Navegador - GitHub Pages + Service Worker (PWA)"]
    G2[game/ Bevy wasm32] --> EN2[engine, uma thread]
    G2 --> IDB[(IndexedDB: saves)]
  end
  CLI[uaifoot CLI: calibrate, pack validate, replay, bench] --> EN3[engine]
  subgraph Release["Release (tag vX.Y.Z, GitHub Actions)"]
    DB[data-builder build offline] --> EX[exclusoes.ron] --> PV[pack validate] --> PK[(brasil-2027.uaipack)]
  end
  PK --> Desktop
  PK --> Browser
```

```mermaid
erDiagram
  NATION ||--o{ CLUB : sedia
  CLUB ||--o{ CONTRACT : "emprega (Clube)"
  NATION ||--o{ CONTRACT : "emprega (Selecao)"
  PLAYER ||--o| CONTRACT : assina
  COACH ||--o{ CONTRACT : assina
  COMPETITION ||--o{ FIXTURE : agenda
  FIXTURE ||--|| MATCH : gera
  CLUB }o--o{ COMPETITION : disputa
  INBOX_ITEM }o--|| COACH : "pede decisão de"
  USER_CAREER ||--|| COACH : controla
```

```text
uaifoot/
  Cargo.toml  rust-toolchain.toml  clippy.toml  deny.toml  CLAUDE.md
  crates/
    rules/  core/  pack/  save/  engine/   # AD-1
    cli/                                   # calibrate, validate, replay, bench
    data-builder/                          # fetch | build; curated/, exclusoes.ron
  game/                                    # UI: host Bevy, desktop e wasm (AD-29)
  data/sample/                             # pack fictício (Git)
  data/generated/                          # pack real (.gitignore)
  tests/                                   # integração, determinismo, save dourado
```

## Capability → Architecture Map

**Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`): `app/ui` e `GameClient` saíram do mapa; a UI de cada linha é o host `game/`.

| Capability / Area | Lives in | Governed by |
| --- | --- | --- |
| FR-1, FR-2, FR-36 Novo jogo, ficha, configurações | engine `new_game`; globais no host `game/` | AD-4, AD-5, AD-9, AD-16 |
| FR-3..FR-6 Carreira, propostas, confiança, ranking, seleção | core etapa `Career` / `MonthStart` | AD-2, AD-16 |
| FR-7, FR-33 Convocação, estrangeiros, continentais | core (`new_game` gera estrangeiros) + `CompetitionDef` | AD-7, AD-8, AD-17 |
| FR-8 Avanço, interruptores, urgentes | engine `advance` / `run_until` | AD-4, AD-16 |
| FR-9, FR-10 Competições, Ranking CBF | core motor genérico; `Virada` | AD-2, AD-7 |
| FR-11, FR-12, FR-14 Partida, Leis/VAR, notas | core `match` (máquina de estados, `Truth` × decisão do árbitro) | AD-3, AD-7, AD-15 |
| FR-13 Rodada ao vivo | engine `match_step` + `game/` | AD-4, AD-6, AD-16 |
| FR-15, FR-16 Jogadores, tática | core + `game/` | AD-2, AD-6 |
| FR-17, FR-18 Mesma UI, telas, listas, deep links | `game/` + `engine::view` | AD-5, AD-13, AD-29 |
| FR-19 Feed | core eventos + histórico + i18n do `game/` | AD-5, AD-6 |
| FR-20 Salvar/carregar/exportar | save + hosts | AD-9, AD-13, AD-18 |
| FR-21..FR-23 Pack real, data-builder, remoção | data-builder + release | AD-8, AD-12 |
| FR-24..FR-32 Mundo vivo, mercado, clube | core: etapas existentes + `Virada` | AD-2, AD-3, AD-17 |
| FR-34 Cursos, prêmios, histórico | core `Career` + resumos no `SimState` | AD-2, AD-9 |
| FR-35 Editor de packs | `game/` → engine → `uaifoot-pack` | AD-5, AD-8 |
| NFR-1 Desempenho e memória | hosts + CLI `bench` | AD-4, AD-10, AD-15 |
| NFR-2 Determinismo | todo o core | AD-3, AD-9, AD-15 |
| NFR-3 Offline/segurança | `game/` (desktop e wasm), Service Worker | AD-13 |
| NFR-4 Tamanho do save | `Virada` (compactação) + save | AD-2, AD-9, AD-15 |
| NFR-5..NFR-7 Acessibilidade, tela, idioma | `game/` | AD-6, AD-28, AD-29 |
| FR-50 Interface adaptável | `game/` (`UiScale`, arranjo compacto) + pack embutido no build | AD-13, AD-29 |
| NFR-8 Reproduzir bugs | log de replay + CLI `replay` | AD-9, AD-14 |

## Deferred

- **Multithread no navegador** (`wasm-bindgen-rayon`, COOP/COEP): só quando a meta web de NFR-1 falhar ou os atomics do wasm estabilizarem. Exige outro host com cabeçalhos ou `coi-serviceworker`. O AD-10 não muda o resultado.
- **Assinatura de código e auto-update do desktop:** fora até o 1.0.0 (SmartScreen aceito pelo PRD).
- **Cadeia de migração de save:** começa no 1.0.0 (AD-9). Nos 0.x o formato muda livremente, com incremento obrigatório (AD-18).
- **Esquema de cada `View`, `Command` e `UserCommand`:** é de cada épico. Os ADs 2, 4 e 5 fixam a forma.
- **Modo Campo da rodada ao vivo:** fica para o `bmad-ux`. Layout e comportamento: `ux-designs/ux-UaiFoot-2026-12-03/`.
- **Instalação como PWA e app nativo de celular:** fora do 0.1.
- **Licença do código e fonte/formato final dos escudos:** questões abertas do PRD. O AD-8 fixa caminho e fallback.
- **Definição do "nível de caos":** entra como inteiro em `RuleSet`/opções do save, alterado por `DefinirOpcao`, quando o PRD definir.
- **Domínio próprio e CDN:** nenhum no 1.0.0. Analytics/telemetria: nunca (NFR-3).

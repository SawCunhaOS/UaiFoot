# UaiFoot — Addendum ao PRD

Conteúdo técnico e de contexto que não cabe no PRD. Fonte principal: `Docs/Prancheta — Arquitetura do código em Rust.md` (extrato em `extract-arquitetura-rust.md`, Parte B).

## Decisões técnicas herdadas dos docs

- Core em Rust (workspace com 8 crates), mundo em arena com IDs tipados e sem float no estado; ciclo do dia em etapas fixas; ponto único de escrita (`Command`/`apply`).
- RNG por árvore de seeds (`ChaCha8`), derivado de seed + ID; proibidos `static mut`, `unsafe` e RNG global; `Mutex` só com justificativa.
- Paralelismo com `rayon`; comunicação UI↔core por canais; ponte Tauri por snapshot de views + `tauri-specta`.
- Pack em RON/JSON; save em `postcard` + `zstd`, com gravação atômica e migração versionada com backup.
- UI: React + TypeScript, `i18next` (pt-BR primeiro), tema claro/escuro.
- Teste obrigatório: mesma seed com 1 e N threads ⇒ mesmo hash de save; comparação Linux × Windows no CI.

## Restrições de determinismo (base do NFR-2)

- Competições declarativas (`CompetitionDef` / `EntrySource`): o formato é dado, não código.
- Proibido iterar `HashMap` em ordem não definida, salvar float no estado e usar `exp`/`ln`/`pow` de ponto flutuante na simulação; há lints dedicados.
- O texto de narração e do feed é montado na UI a partir de eventos estruturados (o core não gera texto).

## Implicações da decisão "também no navegador" (nova, não coberta pelos docs)

- O core precisa compilar para `wasm32` com a mesma lógica; a UI React é compartilhada entre web e Tauri.
- Multithread no navegador exige Web Workers + `SharedArrayBuffer` (site com cross-origin isolation: COOP/COEP) ou um modo single-thread; o determinismo 1×N já garante resultado igual.
- Persistência web: IndexedDB (ou OPFS) para saves; exportar/importar arquivo para levar o save entre web e desktop.
- O pack real precisa ser servido como asset estático do site; considerar tamanho e compressão.
- Ponte de comandos: no desktop via Tauri; na web, chamada direta ao WASM — ambas abstraídas atrás da mesma interface de comandos.
- Premissas da arquitetura original que quebram na web: thread nativa + `crossbeam`/`Arc` no engine; `rayon` em WASM exige nightly/atomics; `zstd` é binding C; gravação atômica e `directories` não existem no IndexedDB; `tauri-specta` só serve ao Tauri; CI sem build WASM.
- Direção sugerida: engine como loop puro + adaptadores nativo/web; build web single-thread na 0.1; compressão em Rust puro; tipos TS via `specta`/`ts-rs`; CI com build WASM e teste de hash no navegador; `navigator.storage.persist()`.
- O pipeline de release passa a rodar o data-builder e a empacotar o pack (com escudos) nos instaladores e no site; o formato do pack precisa suportar imagens e o campo de fonte.

## Dados reais

- Fontes: Wikidata (CC0), openfootball/south-america (CC0), transfermarkt-datasets (arquivo CC0, dados raspados — sujeitos aos termos do Transfermarkt) e escudos (fonte a definir).
- Decisão do usuário (2026-11-29): distribuir o pack real completo (nomes, escudos, técnicos, jogadores), aceitando o risco; mitigação por lista de exclusão.
- Pendências de dados: 8 consultas SPARQL não executadas; rebaixados da Série A; campeão da Copa do Brasil; 12º clube da Sul-Sudeste; estaduais AP/MT/MS/RN; 235 clubes do Ranking CBF.
- Formato intermediário: CSV (`.csv.gz`); DuckDB rejeitado pelo custo de build.
- Build reproduzível: `fetch` (rede, com cache) separado de `build` (offline; mesmo cache ⇒ mesmo pack). Endpoint do Wikidata: `User-Agent` identificado, lotes de 30, respeitar `Retry-After`.
- Casamento de jogadores entre fontes em ordem definida no doc de dados; filtros de vínculo antigo no Wikidata (sem data de saída).

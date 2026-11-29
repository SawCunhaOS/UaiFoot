# Epic 9 Context: Pack real e release

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 9 entrega o pipeline do pack real 2027 e a infraestrutura de release do UaiFoot para fechar o marco `0.1`. Reúne curadoria dos dados pendentes, `data-builder` em coleta cacheada (`fetch`) e geração determinística offline (`build`), escudos reais com fallback vetorial, anonimização via `exclusoes.ron`, release multiplataforma e certificação final do candidato — convertendo o motor validado sobre dados fictícios num jogo distribuível no desktop e navegador com clubes, técnicos e elencos reais brasileiros, sem dados de terceiros no Git e com paridade bit a bit entre plataformas.

## Stories

- Story 9.1: Levantamento dos dados pendentes
- Story 9.2: data-builder `fetch`
- Story 9.3: data-builder `build`
- Story 9.4: Escudos reais com fallback
- Story 9.5: Lista de exclusão e processo de remoção
- Story 9.6: Pipeline de release
- Story 9.7: Fechamento do marco 0.1

## Requirements & Constraints

- **Fontes e vedações legais:** Apenas Wikidata (CC0), `openfootball/south-america` (CC0) e `transfermarkt-datasets` (opcional, só cache local) alimentam o pipeline; Wikipédia e BID da CBF são proibidos, e fotos de atletas ou marcas reais de patrocinadores nunca entram no pack.
- **Curadoria 2027:** Dados curados registram a fonte e fecham formato/vagas dos 27 estaduais (incluindo AP, MT, MS, RN), pontuação dos 235 clubes do Ranking CBF e metodologia (ou fórmula provisória marcada), rebaixados da Série A, campeão da Copa do Brasil, 12º clube da Sul-Sudeste e as 8 consultas SPARQL executadas (IDs/dados de clubes, elencos, estaduais, 211 seleções FIFA masculinas, nomes por país com peso, inspiração de árbitros e técnicos livres).
- **Coleta incremental (`fetch`):** Consultas ao Wikidata usam `User-Agent` do projeto sem dados pessoais, lotes de 30 e respeito a `Retry-After` em cache ignorado pelo Git; reexecutar baixa só itens faltantes ou expirados.
- **Elencos e proveniência (`build`):** Cobre ~160 clubes nacionais (divisão vinda da curadoria 2027, nunca do Wikidata) e estaduais, filtra vínculos antigos, descarta ambíguos em relatório de conflitos, emite relatório de cobertura (% real por clube) e grava `source` em cada registro. Lacunas usam seed fixa garantindo 23 profissionais (`3/8/7/5`) + 7 juniores por clube, além de árbitros e patrocinadores sempre fictícios; estrangeiros do exterior são gerados pelo core em `new_game`.
- **Escudos e exclusão:** Definida a fonte de escudos, grava `assets/escudos/<slug>.png` com fonte registrada e fallback por cores/uniforme, nunca indo ao save. Entradas em `exclusoes.ron` (pelo ID da fonte) trocam nome, slug, cores, escudo e imagem por fictícios no próximo build, com pedido documentado no `README.md` e issue template.
- **Release atômico e Git limpo:** O Git versiona só `data/sample/`; o pack real nunca é commitado. Releases `0.x` saem como GitHub *pre-release* (sem assinatura nem migração de saves), exigem `pack validate` verde, empacotam um único `brasil-2027.uaipack` do mesmo commit em `.msi`, `.AppImage`, `.deb` e `/vX.Y.Z/` no GitHub Pages (raiz redirecionando à última versão) e exibem a licença definida no repositório e na tela Sobre.
- **Pronto do `0.1` e marca:** Sob os limites estáticos do `0.1` (sem evolução, transferências ou finanças dinâmicas), o candidato roda 10 temporadas sem erro, mantém `calibrate` (10 mil jogos) nas faixas (favorito 55–60%V / ~20%E / 20–25%D; 2,8–3,3 gols/jogo; mandante ~45%), iguala o hash da sessão de referência em Linux `1T`/`NT`, Windows e navegador, cumpre o `bench` (desktop 8T: dia ≤100ms, temporada ≤30s, novo jogo ≤3s, carregar ≤2s, RAM ≤1GB; web 1T: dia ≤500ms, temporada ≤2min, Worker ≤512MB), passa nas 5 suítes e2e nas duas plataformas e bane `"Prancheta"`, `"Brasfoot"` e `"sucessor"` em código, UI e textos distribuídos.

## Technical Decisions

- **Camadas e crates:** `crates/data-builder` usa `crates/pack` (`uaifoot-pack`) e fica fora da distribuição; validação e métricas usam `crates/cli` (`uaifoot`: `cmd_validate.rs`, `cmd_sim.rs`, `cmd_replay.rs`, `cmd_calibrate.rs`, `cmd_bench.rs`). Usa-se `anyhow` em `data-builder`/`cli` e `thiserror` em `pack`/`core`, sob `unsafe_code = "forbid"` e `deny` em `unwrap_used`, `expect_used`, `panic` e `todo`.
- **Caminhos canônicos:** `crates/data-builder/src/{main.rs, fetch.rs, normalize.rs, generate.rs, crests.rs, exclusions.rs, build.rs}`, `crates/data-builder/curated/`, `crates/data-builder/exclusoes.ron`, `.gitignore` (`.cache/`, `data/generated/`), `README.md`, `LICENSE`, `.github/ISSUE_TEMPLATE/remocao-dados.yml` e `.github/workflows/release.yml`.
- **Determinismo e intermediários:** `transfermarkt-datasets` usa `.csv.gz` (`csv` + `flate2`), sem DuckDB. Banem-se `HashMap`/`HashSet` por `BTreeMap` ordenado por ID textual, e `rand_chacha` (`ChaCha8`, versão `=`) usa seed fixa (`2027`), gerando mesmo `.uaipack` e `pack_id` para o mesmo cache.
- **Casamento e slugs:** `normalize.rs` casa atletas por: (1) `P2446` = `player_id`, (2) nome `deunicode` minúsculo + nascimento, (3) nome único no clube (colisões vão a `conflitos.csv` e ficam fora). Pessoas usam `jog-<fonte>-<id>`, clubes usam slug legível e gerados derivam de `seed + caminho`.
- **Arquivo `.uaipack` e saves autônomos:** `crates/pack/src/{manifest.rs, archive.rs, schema.rs, validate.rs, loader.rs, writer.rs}` grava tar sem compressão em ordem lexicográfica (`.ron` para manifesto, regras, competições, rankings e `calendario-2027.ron`; `.json` para clubes, seleções, estádios, árbitros e patrocinadores; `assets/escudos/<slug>.png`), com `schema_version` e `pack_id = <nome>@<data>+<blake3>`. `new_game` embute tudo em `World` por ordem de slug, desacoplando `.uaifoot` do pack; `crates/engine` emite `Escudo::Pack { pack_id, slug } | Gerado { cores, padrao }`.
- **Pipeline e suítes:** `.github/workflows/release.yml` compila Tauri (`parallel`) e WASM (`-p uaifoot-web`, nunca `--workspace`, single-thread) com `app/ui/public/sw.js` em `/vX.Y.Z/`, validado por `tests/{architecture_lints.rs, determinism.rs, golden_save.rs, ten_seasons.rs, uj_core.rs}`, `app/ui/e2e/` (Playwright) e `tauri-driver`.

## Cross-Story Dependencies

- **Ordem interna (`9.1 → 9.7`):** `9.1` entrega `curated/` e SPARQL para `9.2` (`fetch.rs` → `.cache/`) e `9.3` (`normalize.rs`, `generate.rs`, `build.rs`). `9.4` (`crests.rs`, bloqueada até decisão da fonte de escudos) e `9.5` (`exclusions.rs`, `exclusoes.ron` e docs) plugam-se em `9.3` em paralelo. `9.6` (`.github/workflows/release.yml` e `LICENSE`, pendente da licença) integra `9.3–9.5` + `pack validate`; `9.7` certifica o candidato de `9.6`.
- **Interfaces externas:** Consome `crates/{rules,core,pack,save,engine,cli,web}`, `app/src-tauri`, `ClubCrest.tsx` e `app/ui/src/screens/sobre/`; sustenta releases `0.2–1.0.0`, editor de packs (`1.0.0`, via slugs estáveis e `source`) e mundo vivo (`0.2`), mercado (`0.3`), clube (`0.4`) e continentais (`0.5`).

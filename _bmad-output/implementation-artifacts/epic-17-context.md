# Epic 17 Context: Editor avançado, patches e importador Brasfoot no PC (0.7)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 17 entrega o marco **0.7** — último marco antes do lançamento estável **1.0.0**. Em conjunto com as Stories `15.1–15.4` (núcleo do editor de packs), ele ativa o botão **Editor** na tela inicial, consolida o suporte visual a escudos e camisas PNG opcionais, cria o fluxo de **patches/overlays (`.uaipatch`) e planilhas CSV** para atualizações rápidas de mercado, viradas de temporada e novas regras, e entrega na versão **PC (Tauri)** o importador direto da pasta do Brasfoot tanto para **base de dados** (`.ban`, `.cfg`, `.ces` e PNGs) quanto para **saves** (`sav/*.info` + `sav/*.sb19`).

## Stories

- Story 17.1: Assets PNG opcionais (escudos e camisas) no pack e no editor *(suporte base em `crates/pack` já implementado)*
- Story 17.2: Patches/overlays de atualização e edição por planilha (CSV)
- Story 17.3: Importador da base do Brasfoot integrado no PC (Tauri) *(CLI em `crates/data-builder` já implementado)*
- Story 17.4: Importador de saves do Brasfoot no PC (Tauri)
- Story 17.5: Fechamento do marco 0.7 (Editor e Importador prontos para 1.0.0)

## Requirements & Constraints

- **Assets PNG opcionais com fallback:** `.uaipack` aceita `assets/escudos/<id>.png`, `assets/escudos-mini/<id>.png` e `assets/camisas/<id>-<1|2|3>.png` (validados por assinatura PNG e referência a clube/seleção). Na ausência de PNG, a UI usa o fallback procedural pelas `cores`/`uniformes`.
- **Atualizações leves pela comunidade:** Criadores podem distribuir patches (transferências, sobe/desce, novas regras ou só assets) sem reenviar um pack completo de 25–228 MB, além de editar elencos em planilha CSV (`export-csv`/`import-csv`) e desempacotar packs (`uaifoot pack unpack`).
- **Importador Brasfoot em Rust puro (zero JVM) no PC:** A versão desktop lê a pasta do Brasfoot em modo somente leitura:
  - **Base de dados:** `teams/*.ban` (`e.t`, `e.g`), `conf_ligas_nacionais/*.cfg` (`est.ConfigLigaType`), `conf_estadual/*.ces` (`est.ConfigEstadualType`) e PNGs (`escudos`, `escudosMini`, `camisas`, `camisas2`, `camisas3`, `selecoes/`).
  - **Saves:** `sav/<nome>.info` (`est.InfoArquivoSalvoType`) e `sav/<nome>.sb19` (`best.f`), fotografando ano, divisões, elencos pós-transferências e clube do técnico humano em um `.uaipack` de snapshot + um `.uaifoot` jogável.
- **Segurança e determinismo:** Todos os arquivos importados são entrada não confiável; leitura em background sem travar a UI (`ProgressModal`); zero `unsafe`/`unwrap`/`expect`/`panic`/`HashMap`; teto `MAX_UNPACKED_BYTES` (256 MiB) respeitado.

## Technical Decisions

- **Grafo fechado AD-1:** `crates/pack` já expõe `Pack.assets`, `Pack::escudo`, `Pack::escudo_mini`, `Pack::camisa` e re-exporta tipos de schema/regras para `data-builder` (`data-builder -> uaifoot-pack`). Para reutilizar o importador Brasfoot no app desktop (Tauri) sem violar AD-1, o código de importação vive no host desktop ou em utilitário compartilhado dentro dos limites do grafo aprovado (ou invocado como serviço de host no Tauri).
- **Protocolo Java Serialization v5:** `crates/data-builder/src/java_ser.rs` implementa o leitor determinístico em Rust puro usado tanto para `.ban`/`.cfg`/`.ces` quanto para `sav/*.info` e `sav/*.sb19`.
- **Mapeamento Brasfoot confirmado pelo `.exe`:** Características `best.aq.qM` (`0..3` goleiro: Colocação, Defesa Penalty, Reflexo, Saída Gol; `4..13` linha: Armação, Cabeceio, Cruzamento, Desarme, Drible, Finalização, Marcação, Passe, Resistência, Velocidade); reputação `0..5` (`best.aq.pZ`); posições `0..4` (`gk/lat/zag/meia/ata`); lado `0..1` (`D/E`).
- **Patches determinísticos:** `PatchManifest` + arquivos de delta aplicados sobre um `Files` (`BTreeMap<String, Vec<u8>>`) de um `.uaipack` base, recalculando `pack_id` via `blake3` e validando tudo com `uaifoot-pack::build`.

## UX & Interaction Patterns

- **Integração na tela inicial:** O marco `0.7` ativa o botão **Editor** na tela inicial (`screens/tela-inicial/`), levando para `screens/editor-pack/` (com abas Clubes, Jogadores/Mercado, Escudos & Camisas, Competições, Regras e Patches).
- **Assistente de Importação Brasfoot (PC):** Disponível no desktop via botão "Importar do Brasfoot" no Editor e em Novo jogo, com seletor de pasta nativo Tauri, escolha de modo (**Base de dados** ou **Save**), filtros de países/assets e `ProgressModal` cancelável. No navegador, o botão de pasta local fica oculto com orientação para importar `.uaipack`/`.uaipatch` já gerados.

## Cross-Story Dependencies

- **Ordem interna (`17.1..17.5`):** `17.1` estende o editor (`15.2`) com upload/prévia de PNGs sobre o suporte já pronto em `crates/pack`; `17.2` adiciona `unpack`, CSV e patches; `17.3` integra o importador de base Brasfoot ao Tauri; `17.4` adiciona o leitor de saves `best.f` (dependendo de um fixture `.info`/`.sb19` real); `17.5` fecha o marco `0.7` integrando `15.1–15.4` e `17.1–17.4`.
- **Interfaces externas:** Depende do marco `0.6` (Épico 16 — tela inicial e repositório local de packs/saves) e das Stories `15.1–15.4` (núcleo do editor). Entrega o ecossistema completo de edição/importação para o fechamento da `1.0.0` (`15.5–15.6`).

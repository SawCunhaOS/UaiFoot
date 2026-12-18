# Architecture Spine — UaiFoot v1.1.0

> Extensão arquitetural compatível com `architecture-UaiFoot-2026-11-29/ARCHITECTURE-SPINE.md`. Preserva integralmente o grafo fechado **AD-1**, o determinismo bit a bit (**NFR-2**) e a escrita única via `apply.rs`.

## 1. Invariantes Preservados

- **AD-1 (Grafo fechado):** Nenhuma nova aresta interna entre crates (`rules`, `core`, `pack`, `save`, `engine`, `cli`, `web`, `data-builder`).
- **Determinismo:** Zero floats, zero `HashMap`/`HashSet`, zero I/O ou relógio em `core`/`pack`/`save`/`engine`. Toda coleção indexada usa `BTreeMap`/`BTreeSet`/`Arena`/`Vec` ordenado.
- **Migração `1.0.0 → 1.1.0`:** Todo campo novo em `SimState`/`World` tem valor padrão determinístico na função pura de migração em `crates/save/src/migration.rs` (com backup automático no host antes de sobrescrever).

## 2. Decisões Arquiteturais da v1.1.0

### AD-19 — Países ativos (`active_nations`) no `World`
- `FixedSaveOptions` recebe `paises_ativos: Vec<NationId>` (na migração de saves `1.0.0`, preenchido automaticamente com o país principal do pack, ex.: Brasil).
- Em `new_game`, o motor carrega clubes e competições apenas dos países presentes em `paises_ativos` (mais seleções e adversários continentais necessários), mantendo memória e tempo de simulação proporcionais ao subconjunto escolhido.
- Cada competição declara sua própria `virada: DiaDoAno` (opcional, com fallback para `calendario.virada`), permitindo coexistência de temporadas jan–dez (América do Sul) e ago–mai (Europa) no mesmo `World`.

### AD-20 — Transferências internacionais e carreira multi-país
- `Career` avalia propostas de qualquer clube cujo `pais` esteja em `active_nations`, ponderando idioma/região (bônus para país natal ou continente) e reputação/licença.
- `Market` executa negociações entre clubes de quaisquer países ativos respeitando a janela aberta do clube comprador e o limite de estrangeiros da competição de destino.

### AD-21 — Leilão determinístico (`crates/core/src/market/auction.rs`)
- Nova estrutura `Auction` no `World` (vazia na migração `1.0.0 → 1.1.0`):
  - `id: AuctionId`, `player: PlayerId`, `seller: Option<ClubId>`, `min_bid: Money`, `current_bid: Option<(ClubId, Money)>`, `deadline: Date`.
- Lances do usuário chegam via `UserCommand::PlaceAuctionBid { auction_id, amount }`; lances da IA são emitidos na etapa `Market` com `order_key` determinístico. No fechamento do prazo, o maior lance vence e dispara o fluxo normal de contrato/transferência.

### AD-22 — Peneiras anuais (`crates/core/src/living_world/tryouts.rs`)
- Na data configurada em `club_rules.rs` (uma vez por temporada), `Youth` gera uma lista determinística de candidatos via `SeedTree::stream(seed, SystemTag::Peneira, ..)` (3 a 5 jovens de 16–20 anos, com chance configurável de nacionalidade estrangeira proporcional ao nível da base/CT).
- Emite `InboxItem::Peneira { candidatos }` para o usuário selecionar quais entram na base sub-21 (`UserCommand::SelectTryoutCandidates`), com política padrão automática se vencer o prazo.

### AD-23 — Live Table derivada na camada `engine`
- A classificação ao vivo durante `MatchDay` nunca muta a tabela oficial no `World` antes de `PostMatch`: `crates/engine/src/views/match_live.rs` projeta uma tabela temporária somando os placares parciais em andamento sobre a tabela vigente, garantindo zero efeito colateral e paridade com "Pular para o resultado".

### AD-24 — Presets de dificuldade (`DifficultyPreset`) e Rivalidades
- `DifficultyPreset` (`Classico | Desafiador | Personalizado`) aplica multiplicadores inteiros em pontos-base (fadiga, duração de lesões, agressividade da IA de mercado e rigor da diretoria) no `RuleSet` embutido em `new_game`, preservando determinismo.
- `Club.rivais: Vec<ClubId>` (opcional no pack com `#[serde(default)]`) alimenta modificadores de público, moral, confiança e flag `is_derby` nos eventos de partida.

### AD-25 — Recordes históricos compactos (`World.recordes`)
- Estrutura leve `RecordsBook` (`BTreeMap<ClubId, ClubRecords>` e `BTreeMap<CompetitionId, CompetitionRecords>`) atualizada incrementalmente em `PostMatch` e `Virada`, nunca podada na compactação de histórico.

### AD-26 — Táticas portáveis e `i18n` multi-idioma
- `TacticPreset` (JSON validado como entrada não confiável) mapeia apenas formação, estilo, postura, marcação, foco e funções por slot de grade (sem IDs de jogador), aplicando-se de forma segura a qualquer elenco. *(**Emenda 2026-12-17** (decisão do usuário de 16/12/2026, registrada na frente FE): o arquivo (`TaticaPortavel` em `crates/core/src/tactics.rs`) guarda os `PlayerId` de cada lugar, do capitão e dos batedores como **preferência opcional**: se o jogador está no elenco de quem importa, vai para aquele lugar; senão, o lugar vira escolha automática. Assim a tática volta inteira no mesmo save e continua valendo em qualquer outro clube. No desktop o jogador escolhe o arquivo no diálogo nativo, entre os que houver; na web, no seletor de arquivo.)*
- `app/ui/src/i18n/{pt-BR,en,es}/` compartilha exatamente o mesmo conjunto de chaves validado por teste automatizado no CI. *(**Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`): o catálogo agora é `game/i18n/*.tsv`, uma coluna por idioma.)*

### AD-27 — Campo 2D visual leve em HTML5 `<canvas>` (`LivePitch2D.tsx`) + Telemetria detalhada só na partida acompanhada
- **Modo ultrarrápido para as demais partidas (IA × IA):** todas as partidas paralelas da rodada rodam sem alocar telemetria visual, mantendo o orçamento de desempenho multi-país (≤ 100–150 ms/dia).
- **Telemetria detalhada efêmera na partida acompanhada:** apenas para a partida assistida ao vivo pelo usuário, `step_minute` pode emitir opcionalmente um trace visual efêmero (nunca persistido no `SimState`/`.uaifoot`, derivado de sub-stream isolado para não alterar o RNG da simulação) contendo `setor_ataque` (Esquerda/Meio/Direita), `origem_passe`/`destino_passe` (`PlayerId`), `tipo_finalizacao` (Cabeceio/ChuteLonge/CaraACara) e zona de posse. Assim, **assistir detalhado** e **Pular para o resultado** produzem **exatamente o mesmo placar e o mesmo hash de save**.
- **Camada visual** *(substituída pelo AD-29 do SPINE base: o campo agora é desenhado no host Bevy, em `game/src/pitch.rs`, com as mesmas regras abaixo. **Emenda 2026-12-16** (decisão do usuário de 16/12/2026: adiantar a remoção do `app/`): o `LivePitch2D.tsx` saiu com o `app/`; o caminho abaixo é histórico.)* **(`app/ui/src/screens/partida/LivePitch2D.tsx`):** `<canvas>` 60 fps baseado no protótipo aprovado em `Docs/prototipo-campo-2d.html` — 22 discos numerados nas cores dos uniformes, remoção imediata do disco em expulsão, indicador de amarelo no disco, pausa visual de 3s com confetes no gol (pulável em "Pular"), pausa obrigatória no intervalo (45') e banners para todos os eventos relevantes.

## 3. Impacto em Crates

| Crate | Mudança na v1.1.0 |
|---|---|
| `uaifoot-rules` | `virada` por competição, parâmetros de `AuctionRules` e `TryoutRules` em `club_rules.rs` |
| `uaifoot-core` | `active_nations`, virada por competição, `market/auction.rs`, `living_world/tryouts.rs` |
| `uaifoot-pack` | Sem quebra de schema (campos novos com `#[serde(default)]`); packs multi-país do `data-builder` já funcionam direto |
| `uaifoot-save` | Incrementa `format_version` + migração `v1_0_0_to_v1_1_0` testada sobre o save dourado `1.0.0` |
| `uaifoot-engine` | Views de seleção de países, leilão e peneira + novos `UserCommand` DTOs |
| `game/` (era `app/ui` até a emenda de 2026-12-16) | Seletor de países no Novo jogo, aba Leilão em Contratações, modal de Peneira na Base/Caixa |

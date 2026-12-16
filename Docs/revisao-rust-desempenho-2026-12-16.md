# Revisão Rust: desempenho, memória e threads (16/12/2026)

Revisão somente leitura de `crates/*` e `game/`, feita com a skill `rust-best-practices` (cap. 3, "Performance Mindset": medir antes de mexer). Nenhum código do repositório foi alterado. Complementa os relatórios de boas práticas (`revisao-rust-best-practices-2026-12-16.md`) e de async (`revisao-rust-async-2026-12-16.md`); os achados deles são citados, não repetidos.

## Como foi medido

Máquina: Linux x86_64, 24 núcleos. Tudo em `--release`. Os números variam ~10% entre execuções; abaixo vai a média de 2 a 4 rodadas.

1. **`uaifoot bench`** (CLI, pack `data/sample`), com 1 e 8 threads.
2. **Sonda fora do repo** (`scratchpad/perf`, depende de `uaifoot-engine` por caminho). Ela imita o laço do jogo com o pack que o `game/` embute (`game/target/sample.uaipack`, 4,1 MB):
   - carreira com técnico, aceita a 1ª proposta, responde ao que bloqueia;
   - 420 dias com `advance_step`, as views da tela e 2.942 minutos ao vivo (`match_step` + `live_table_view`);
   - `clone`/`drop` do `SimState` e de cada campo do `World`, `save()` e `content_hash()`.
   - Roda com e sem a feature `parallel`, e com `RAYON_NUM_THREADS` = 1, 2, 4 e 24.
3. **`perf record`** do `uaifoot bench` (uma temporada) e do `game/` em debug, com o roteiro `UAIFOOT_SCRIPT` e `XDG_DATA_HOME` temporário (o roteiro chegou à partida ao vivo).
4. **Build wasm** (`--release --target wasm32-unknown-unknown`, alvo temporário fora do repo), feito três vezes:
   - como está;
   - com `opt-level = "s"`;
   - sem `strip`, para atribuir o código por crate.
   Depois, `wasm-bindgen 0.2.130` e gzip -9. O `wasm-opt` não está instalado localmente; no CI ele roda.

### Números de base

| Medida | 1 thread | com `parallel` |
|---|---|---|
| `bench`: novo jogo / carregar | 87 ms / 4 ms | 88 ms / 5 ms |
| `bench`: dia cheio (108 jogos) | 62 ms | 40 ms (8 thr.) |
| `bench`: temporada | 12,0 s | 11,4 s (8 thr.) |
| Sonda: `advance_step`, média do dia (p95 / máx.) | 19,5 ms (29 / 70) | 18,4 ms com 24 thr.; 18,8 ms com 4 |
| Sonda: `SimState.clone()` + `drop` | 5,2 + 3,3 ms | igual (não é paralelo) |
| Sonda: `live_table_view` por minuto ao vivo | 6,5 ms (p95 12,6) | 6,2 ms |
| Sonda: `match_step` de 1 minuto | 1,1 ms | 1,0 ms |
| Sonda: `session.save()` (fim da temporada) | 30 a 34 ms | — |
| Views da tela (`home_view` / `inbox_dto` / `day_digest_view` / `offers_view`) | 0,36 / 0,05 / 0,09 / 0,01 ms | — |
| `agenda_do_mundo` | 1,1 ms | — |
| RSS máximo | 74 a 87 MB | 105 MB (4 thr.), 186 MB (24 thr.) |
| Save | 1,0 MB no início, 2,6 MB no fim da temporada | — |
| wasm depois do `wasm-bindgen` | 48,3 MB (gzip 11,1 MB) | com `opt-level="s"`: 35,4 MB (gzip 8,5 MB) |

**Para onde vai o tempo de uma temporada** (perf do `bench`, 1 thread):

- ~40% em `malloc`/`free`/`memmove`, quase tudo no clone e no drop diários do `World`.
- ~10% percorrendo `BTreeMap<MatchId, Fixture>` inteiro.
- O resto se espalha pelos sistemas (`MercadoDia`, `DailyRecovery`, `Treinos` ~1,7% cada) e pela simulação das partidas.

---

## O que já está bom (manter)

- **Views baratas.** Nenhuma view da tela inicial passa de 0,4 ms. O motor não é o gargalo do redesenho, salvo a tabela ao vivo (achado 2).
- **Paralelismo determinístico num só lugar** (`core/src/parallel.rs`, `par_map_sorted`). Já cobre as partidas do dia (`cycle.rs:309`), os sistemas de cada etapa (`cycle.rs:107`), o minuto ao vivo (`live.rs:191,251`) e a IA do mercado (`mercado/ia.rs:244`). Não falta ponto óbvio para paralelizar: o custo que sobra é serial por natureza (achado 1).
- **Folga grande nos tetos do NFR-1.** Dia cheio 62 ms contra 100 ms, temporada 12 s contra 30 s, RSS 87 MB contra 1.024 MB, save ≤ 2,6 MB.
- **LZ4 no save** (`save/src/format.rs:69`). É rápido; o custo do save está em outro lugar (achado 3).
- **Avanço fatiado por quadro** (`game/src/main.rs:2061`) e partida ao vivo em passos de 1 minuto (`match_step` em ~1 ms). A UI não precisa de thread.
- **Temporadas antigas podadas na virada** (`core/src/apply.rs:1266`). O save e o `partidas` não crescem sem limite entre temporadas.
- **Atalhos já marcados com `ponytail:`** exatamente nos pontos que a medição confirmou: `session.rs:351` (clone por dia), `session.rs:530` (clone no save) e `competitions/mod.rs:119` (agenda por dia).

---

## Achados, por ganho para o jogador

### 1. O mundo inteiro é clonado e descartado a cada dia; metade é o histórico de notas (alto)

- **Onde:**
  - `crates/engine/src/session.rs:354` (`advance`): `let mut world = self.state.world.clone()` a cada dia, com `ponytail:`. O mesmo em `:201` (escalação ao vivo) e `:411` (fim do dia ao vivo).
  - O que pesa: `crates/core/src/competitions/calendar.rs:507`, `pub notas: Vec<PlayerMatchRating>`, e `:501`, `pub regras: String`, em cada `Fixture`.
- **Medida:**
  - clone de 5,2 ms e drop de 3,3 ms, ou seja, **~8,5 ms dos ~19,5 ms do dia (~43%)**;
  - por campo, `partidas` sozinho leva 3,5 ms dos 6,4 ms do clone. No fim da temporada são 5.866 jogos, 104.703 notas e 402.167 itens de extrato, com uma `Vec` por nota (`items`) e uma `String` por jogo (`regras`);
  - depois vêm `jogadores` (0,6 ms), `nomes` (0,3 ms) e `gestao` (0,15 ms).
  - O custo cresce ao longo da temporada (p95 de 29 ms), porque as notas se acumulam até a virada.
- **Por que importa:**
  - é o maior custo fixo de cada "+1 dia", no desktop e no wasm;
  - o mesmo clone se repete em `live_table_view` (achado 2) e em `save()` (achado 3);
  - o `parallel` não ajuda nisso (achado 5).
- **Menor correção:** as notas são escritas uma vez (`core/src/apply.rs:311`, `fixture.notas = notas`) e depois só lidas. Trocar `notas: Vec<PlayerMatchRating>` por `notas: std::sync::Arc<[PlayerMatchRating]>`:
  - o clone vira só um incremento de contador;
  - os leitores (`.iter()`, `.len()`) continuam iguais;
  - a escrita fica `fixture.notas = notas.into()`;
  - exige `serde` com a feature `rc`.
  - O `Arc` não está em `clippy.toml` nem em `CORE_IDENTS` (`tests/architecture_lints.rs:33`). Postcard serializa `Arc<[T]>` igual a `Vec<T>`, então o formato do save e o `content_hash` não mudam e os golden saves ficam iguais.
  - Opcional, no mesmo passo: `regras: String` por jogo virar o id interno do conjunto (há um só por save hoje), o que tira 5.866 alocações por clone.
- **Ganho estimado:**
  - −4 a −5 ms por dia (~25%), mais no fim da temporada;
  - a temporada de ~12 s cai para ~9 a 10 s;
  - corta o mesmo tanto na tabela ao vivo e no save.
  - Confirmar com `uaifoot bench` e `cargo bench -p uaifoot-engine`.
- **Risco:** baixo. Determinismo intacto, sem mutação compartilhada. A troca maior que o `ponytail:` sugere (desfazer ou arenas copy-on-write no lugar do clone) só vale se o bench ainda pedir depois disso.

### 2. A tabela ao vivo clona o `SimState` a cada minuto (alto na partida ao vivo)

- **Onde:**
  - `crates/engine/src/views/competitions.rs:599` (`let mut agora = state.clone()`);
  - chamada por `game/src/screens.rs:5879` a cada `rebuild`;
  - o `rebuild` roda a cada minuto (`main.rs:2130`), ou seja, a cada 0,55 s, 0,25 s ou 0,08 s conforme a velocidade.
- **Já apontado** no achado 8 de boas práticas, que pedia "medir antes". **Medido:**
  - **6,5 ms por minuto** (p95 12,6 ms, máx. 17,8 ms);
  - o resto do minuto custa ~1,6 ms (`match_step` 1,1 ms + `match_live_dto` 0,24 ms × 2);
  - na velocidade máxima são ~80 ms de CPU por segundo só para a tabela;
  - no wasm, sem threads e 2 a 3× mais lento, isso dá um quadro perdido a cada minuto de jogo.
- **Menor correção** (a mesma do relatório anterior): clonar só o `registro` da liga e calcular a tabela sobre ele, sem copiar o mundo. Se `league_table_view` exigir `&SimState`, extrair a parte que só lê o registro numa função interna. Com o achado 1, o clone que sobrar já fica ~50% mais barato.
- **Ganho estimado:** de 6,5 ms para menos de 0,5 ms por minuto ao vivo.
- **Risco:** baixo. O teste `live_table_counts_the_running_match` (`game/src/career.rs:1688`) já cobre o resultado.

### 3. `save()` clona o estado e serializa duas vezes (médio)

- **Onde:**
  - `crates/engine/src/session.rs:532`: `SaveFile::new(self.state.clone(), ..)`, com `ponytail:`;
  - `crates/save/src/format.rs:50`: `SaveFile::new` calcula `compute_content_hash`, que é `postcard` + `blake3`;
  - `format.rs:64`: `encode` serializa o mesmo estado de novo com `postcard`.
- **Medida:** `save()` leva **30 a 34 ms** no fim da temporada, assim divididos:
  - clone + drop: ~8 ms;
  - `content_hash`: 7,4 ms;
  - o resto é a segunda serialização, o LZ4 e o clone do log.
  - No jogo, o autosave (`game/src/career.rs:692-707`) soma a leitura do save antigo e a gravação do `.bak`, tudo no quadro.
  - O relatório de async (achado 5) deixou essa mudança para "se medir mais que ~16 ms". **Mede ~2× isso.**
- **Menor correção:**
  - `encode` recebe `&SimState` emprestado, em vez de um `SaveFile` dono do estado;
  - o hash sai do mesmo `raw`: `raw = postcard(state)`, `hash = blake3(&raw)` e depois `raw.extend(postcard(log))`. Os bytes são os mesmos, então o formato não muda.
- **Ganho estimado:** de ~32 ms para ~12 a 15 ms por autosave (a cada 7 dias) e por "Salvar". Fica abaixo de um quadro de 60 Hz no desktop, sem precisar de thread.
- **Risco:** baixo. Os golden saves e `decode` conferem que o hash bate.

### 4. Durante o avanço, a árvore de UI é refeita a cada quadro e repete as mesmas views (médio)

- **Onde:**
  - `game/src/main.rs:2092`: `advance_frame` marca `dirty` em todo quadro, e o `rebuild` (`main.rs:2136-2167`) despawna e recria a raiz inteira;
  - por redesenho de um `shell`, `c.home()` roda 3 vezes (topbar `screens.rs:943`, hub `:2620`, ticker via `world_feed` `:1338`), `c.blocking()` (o `inbox_dto` inteiro) roda 2 vezes e `world_feed` chama `day_digest` 7 vezes (`:1347-1351`).
- **Medida:**
  - o motor gasta ~2 ms por redesenho, sendo 3 × 0,36 + 7 × 0,09 + 2 × 0,05 ms;
  - o custo do Bevy (despawn, spawn, layout taffy, texto parley, `clip_polygon`) não foi isolado. No perf do jogo, `clip_polygon`, o layout e o texto juntos dão ~9% das amostras, num cenário leve.
  - Como um dia (~20 ms) já estoura o orçamento de 12 ms, hoje sai um dia e um redesenho completo por quadro.
- **Menor correção:**
  - (a) calcular `HomeView` e `blocking` uma vez por `rebuild` e passá-los adiante, por exemplo num campo `Option<HomeView>` preenchido no topo do `rebuild` ou num argumento a mais de `shell`;
  - (b) com o ritmo da fase 2 (0,25 s por dia comum), o redesenho por quadro some sozinho: marcar `dirty` só quando um dia fechou.
  - Para medir o lado do Bevy antes de qualquer refatoração maior (atualizar só os nós que mudam), basta ligar `FrameTimeDiagnosticsPlugin` + `LogDiagnosticsPlugin` atrás de uma variável de ambiente.
- **Ganho estimado:** ~1,5 ms por redesenho no desktop, 3 a 5 ms no wasm. O ganho no Bevy não foi medido.
- **Risco:** baixo para (a) e (b). Trocar o despawn total por atualização parcial é um risco alto e só vale com medida.

### 5. `parallel` no desktop: ganho pequeno na média, e a pool padrão custa memória (médio-baixo)

- **Onde:** `game/Cargo.toml:20`. A recomendação de ligar o `parallel` é o achado 4 de async e a fase 2 de `Docs/pendencias.md`.
- **Medida:**
  - no dia típico do jogo, 19,5 → 18,8 ms com 4 threads e 18,4 ms com 24 (só −4 a −6%), porque o clone do achado 1 é serial;
  - no dia cheio do `bench` o ganho é real: 62 → 40 ms (8 threads);
  - a pool global do rayon sobe com uma thread por núcleo: o RSS vai de 84 MB (1 thread) para 105 MB (4) e 186 MB (24), e ainda disputa os núcleos com as pools do Bevy (`multi_threaded`).
- **Menor correção:** ligar a feature só fora do wasm, como o relatório de async propõe, **e** limitar a pool no `main` nativo:

  ```rust
  rayon::ThreadPoolBuilder::new()
      .num_threads(4.min(n))
      .build_global()
  ```

  Isso exige `rayon` como dependência nativa do `game/`. Fazer **depois** do achado 1, que rende mais.
- **Ganho estimado:** −35% nos dias cheios (os que mais travam o quadro), ~5% na média.
- **Risco:** baixo. Determinismo coberto por `tests/determinism.rs` (de 1 a N threads).

### 6. wasm: o build web não otimiza para tamanho (médio, para o download)

- **Onde:** `game/Cargo.toml` (`[profile.release]`: `lto`, `codegen-units = 1`, `strip`, sem `opt-level`) e `scripts/build-web.sh`.
- **Medida:**
  - depois do `wasm-bindgen`, **48,3 MB (gzip 11,1 MB)**, dos quais 41 MB de código e 7 MB de dados;
  - com `opt-level = "s"`: **35,4 MB (gzip 8,5 MB), −27% bruto e −23% no download**;
  - por crate (build sem `strip`): Bevy ~70% do código (`bevy_ecs` 7,3 MB, `bevy_render` 4,7 MB, `bevy_ui` 3,7 MB, `wgpu` + `naga` 3,1 MB), `uaifoot_core` 2,7 MB, `uaifoot_game` 2,1 MB, `engine` + `pack` + `save` 2,6 MB;
  - dos 7 MB de dados, 4,1 MB são o pack de exemplo embutido (`career.rs:588`), que comprime para 0,4 MB no gzip e por isso quase não pesa no download.
  - O `wasm-bindgen` avisa que o `strip = true` apaga a seção `target_features`, e então ele não detecta os recursos do wasm.
- **Menor correção:**
  - um perfil só para a web, com `[profile.web]`, `inherits = "release"` e `opt-level = "s"`, usado por `build-web.sh` (`--profile web`). O nativo continua em `opt-level = 3`;
  - nesse perfil, `strip = false`, deixando o `wasm-opt --strip-debug` remover os nomes depois do `wasm-bindgen`, como o aviso pede.
  - Opcional: testar sem a feature `2d_bevy_render`. Não há `Sprite` no `game/`, e o `bevy_sprite` ocupa 0,9 MB, mas é preciso confirmar que a UI e a `Camera2d` continuam renderizando.
- **Ganho estimado:** −2,6 MB no download comprimido, ou mais com `"z"`. O CPU no wasm pode ficar 5 a 15% mais lento com `"s"`: medir o "+1 dia" no navegador antes de fixar.
- **Risco:** baixo e reversível.

### 7. Vários sistemas percorrem todos os jogos todo dia (médio-baixo)

- **Onde:** `partidas_do_dia` (`core/src/competitions/calendar.rs:514`) e outros 12 laços `world.partidas.iter()` em código de produção, entre eles:
  - `living_world/recovery.rs:126`, `mercado/sistema.rs:677`, `gestao/financas.rs:720` e `gestao/estadio.rs:730`, que filtram pela data de hoje;
  - `mercado/ofertas.rs:338` (`barrado_na_competicao`, uma varredura por oferta);
  - `mercado/satisfacao.rs:117` (`minutos`, uma varredura por jogador do clube do usuário).
- **Medida:** ~10% das amostras da temporada estão em `btree::Iter<MatchId, Fixture>`, perto de 2 ms por dia. Com o pack completo do Brasfoot (seção 7 de `Docs/pendencias.md`) o número de jogos multiplica.
- **Menor correção:** os jogos de hoje como dado do dia, e não como varredura:
  - o mais simples é `partidas_do_dia` virar a única varredura e os sistemas que filtram "hoje" receberem esse resultado;
  - o mais completo é um índice `BTreeMap<Date, Vec<MatchId>>` no `World`, mantido pelo `apply` onde jogos são criados, removidos ou remarcados.
  - Para `minutos` e `barrado_na_competicao`, uma passada que conta todos os jogadores de uma vez em vez de uma por jogador.
- **Ganho estimado:** −1,5 a −2 ms por dia hoje; mais com packs grandes.
- **Risco:** médio. Um índice no `World` precisa ficar coerente em todo `Command` que mexe em `partidas`, e um teste de propriedade deveria comparar o índice com a varredura.

### 8. `agenda_filtrada` recalculada todo dia (baixo)

- **Onde:** `crates/core/src/competitions/mod.rs:119-130`, com `ponytail:` ("recalculada a cada dia... guardar no World se o perfil apontar").
- **Medida:** `agenda_do_mundo` leva 1,1 ms. No perf da temporada, `agendar` e os `BTreeSet<&str>` dele dão ~2%, cerca de 0,5 a 1 ms por dia. A tela Calendário (`engine/src/views/calendar.rs:75,413`) também a recalcula a cada redesenho.
- **Menor correção:** só se o achado 7 for feito e isso aparecer no topo. A agenda muda só na virada; guardá-la no `World` na virada, ou calcular uma vez por temporada no sistema.
- **Ganho estimado:** ~0,5 a 1 ms por dia.
- **Risco:** baixo.

### 9. No wasm, packs e saves ficam inteiros na RAM e são copiados a cada leitura (baixo hoje, alto com packs grandes)

- **Onde:**
  - `game/src/web.rs:33`: o `CACHE` guarda todos os arquivos do IndexedDB, e o `read` (`:189`) devolve `b.clone()`;
  - `game/src/career.rs:732-760` (`pack_pngs`): lê o pack inteiro, desempacota todos os arquivos e copia os PNGs (`files.get(..).cloned()`);
  - `main.rs:2190-2230` decodifica todos os escudos e camisas como `Image` de uma vez.
- **Medida:** não medido no navegador. Pelo código, o pico ao abrir um save é ~3× o tamanho do pack (cache + cópia + arquivos desempacotados), mais todas as texturas decodificadas. Com o pack de exemplo (4 MB, sem PNG) isso não importa. Com um pack importado de 34 a 228 MB (`data/generated/brasfoot-*.uaipack`), o pico no wasm passa do teto de 512 MB do NFR-1.
- **Menor correção:**
  - o `Storage` devolver uma fatia emprestada não cabe na trait síncrona atual. O mínimo é `pack_pngs` desempacotar só o que começa com `assets/` e soltar o resto em seguida;
  - carregar os escudos sob demanda (os da tela atual) só se aparecer na prática;
  - registrar com `ponytail:` o teto dos packs aceitos na web.
- **Ganho estimado:** só com packs grandes. Hoje, nada.
- **Risco:** baixo.

### 10. Itens pequenos (baixo, registrar e seguir)

- **`NameTable` guarda cada nome duas vezes** (`core/src/names.rs:18-19`, `Vec<String>` + `BTreeMap<String, NameId>`). O clone leva 0,3 ms por dia e a memória dos nomes dobra. Correção: o índice guarda o id e busca por `names[id]` (busca binária sobre um `Vec<NameId>` ordenado), ou o índice nem entra no save e é reconstruído no `load`. Ganho pequeno, portanto só se mexer na área.
- **`match_step` clona o `DiaAberto` a cada passo** (`engine/src/session.rs:374`). A medida é 1,1 ms por minuto, aceitável. Nenhuma ação.
- **`advance_frame`** (`main.rs:2070`) confere o orçamento de 12 ms só depois de um dia. Com dias de ~20 ms o orçamento nunca corta nada, como o relatório de async (achado 4) já descreveu. O ritmo da fase 2 substitui esse laço; com ele, o orçamento só importa no modo "Instantâneo".
- **`must_choose_offer` monta o `offers_view` duas vezes por dia** (`career.rs:1412`, `:1426`). Leva 10 µs, então nenhuma ação.

---

## Onde mais threads ajudariam (e onde não)

| Caso | Thread? | Por quê |
|---|---|---|
| Partidas do dia, sistemas da etapa, minuto ao vivo, IA do mercado | Já paralelo (`par_map_sorted`) | Determinístico e testado |
| Clone e drop do mundo por dia | Não | É cópia de memória serial. A correção é não copiar (achado 1) |
| Varreduras de `partidas` | Não | Indexar sai mais barato que paralelizar (achado 7) |
| Autosave no desktop | Só se ainda passar de 16 ms depois do achado 3 | `autosave_snapshot` (`session.rs:508`) já existe para isso |
| `rebuild` da UI | Não | O Bevy exige `Commands` no sistema; o ganho está em recalcular menos (achado 4) |
| wasm | Não há threads (sem COOP/COEP) | Só fatiar e cortar custo: os achados 1, 2 e 3 valem em dobro aqui |

---

## Ordem sugerida

1. Achado 1 (`Arc` nas notas), depois o 2 (tabela ao vivo) e o 3 (save sem clone e com um só postcard). São três mudanças pequenas no motor, sem mudar o formato do save, que cortam ~25% do dia, ~90% do custo do minuto ao vivo e ~55% do autosave.
2. Achado 4 (views uma vez por `rebuild`) junto com o ritmo da fase 2.
3. Achado 5 (`parallel` com pool de 4) e achado 6 (perfil `web` com `opt-level = "s"`).
4. Achados 7 e 8 só se o `bench` com um pack grande pedir.

Medir antes e depois com `uaifoot bench --pack data/sample --threads 1` e `cargo bench -p uaifoot-engine`. Para o jogo, ligar o diagnóstico de tempo de quadro do Bevy num roteiro `UAIFOOT_SCRIPT` com `u:Space:30`.

## Top 6

1. O `World` é clonado e descartado todo dia (~8,5 ms de ~19,5 ms). Metade disso são as notas dos jogos; usar `Arc<[PlayerMatchRating]>` corta ~25% do dia (`engine/src/session.rs:354`, `core/src/competitions/calendar.rs:507`).
2. A tabela ao vivo clona o `SimState` a cada minuto: 6,5 ms. Passaria a menos de 0,5 ms (`engine/src/views/competitions.rs:599`).
3. `save()` clona o estado e serializa duas vezes: ~32 ms. Passaria a ~12 a 15 ms (`engine/src/session.rs:532`, `save/src/format.rs:50,64`).
4. Durante o avanço a UI é refeita a cada quadro, com `home_view` 3× e `day_digest` 7× por redesenho: −1,5 ms por redesenho (`game/src/main.rs:2092`, `screens.rs:943,1338,2620`).
5. `parallel` no desktop rende só 5% na média, mas −35% nos dias cheios. Limitar a pool a 4 threads (RSS 105 MB contra 186 MB com 24) (`game/Cargo.toml:20`).
6. wasm sem `opt-level = "s"`: 48 → 35 MB, e o gzip de 11,1 → 8,5 MB (`game/Cargo.toml`, `scripts/build-web.sh`).

---

## Medidas complementares (packs reais e navegador)

Feitas em 16/12/2026, à tarde, sem alterar arquivo versionado. Sondas, scripts e logs ficaram em `/tmp/claude-1000/s/263829194921/scratchpad/` (`perf/`, `wprobe/`, `m/`).

**Como foi medido:**

- **Nativo:** `target/release/uaifoot bench` com os packs regenerados em `~/Downloads/Brasfoot/uaipacks/` (`brasfoot-bra`: 830 clubes e 27.181 jogadores; `brasfoot-full`: 8.396 clubes e 290.123 jogadores). A sonda `perf/` (a mesma da primeira rodada: carreira com técnico, views e partidas ao vivo) deu a média, o p95 e o máximo do dia, que o `bench` não imprime.
- **Perfil:** `perf record -g` sobre uma cópia do `uaifoot` com frame pointers (`RUSTFLAGS=-C force-frame-pointers=yes`, `target/perf-fp`, apagada depois). O binário de `target/release` não dá pilhas com `--call-graph dwarf`.
- **Wasm:** a sonda `wprobe/` é um crate fora do repositório. Depende de `uaifoot-engine` e usa o mesmo `[profile.release]` do `game/` (`lto`, `codegen-units = 1`, `strip`), com o `opt-level` trocado por `CARGO_PROFILE_RELEASE_OPT_LEVEL`. Repete o laço do `uaifoot bench` (seed 42, sem técnico, até a 2ª virada), com o pack embutido por `include_bytes!` e o tempo medido por `performance.now()`. Roda no Firefox 162 headless (`wasm-bindgen-test-runner` + `geckodriver`), num Web Worker. Mede **só o motor**, não o redesenho do Bevy.
- **Jogo real no navegador:** o build web atual servido localmente, no Firefox headless via WebDriver, com um `index.html` de teste que expõe o `WebAssembly.Memory`. O seletor de arquivos foi simulado para importar o `brasfoot-bra.uaipack`.
- **Ruído:** outro agente compilava o Bevy na mesma máquina durante parte das rodadas (load de 5 a 19). Por isso as tabelas mostram a mediana ou a faixa, e as rodadas visivelmente contaminadas foram descartadas (estão nos logs).
- **Não medido:**
  - Chrome: há o Chrome 159, mas não há `chromedriver`. Bastaria instalar o driver da mesma versão e rodar a mesma sonda com `CHROMEDRIVER`.
  - `uaifoot bench` com o pack full até o fim: interrompido depois de 36 min (ver 1.1).

### 1. Packs reais no nativo

#### 1.1 `uaifoot bench`

| Pack | Threads | Novo jogo | Carregar | Dia cheio (jogos) | Temporada | RSS pico | `--check-budgets` |
|---|---|---|---|---|---|---|---|
| sample (referência) | 1 | 88–95 ms | 5 ms | 62–63 ms (108) | 11,2–11,5 s | 74 MiB | passa |
| bra | 1 | 182–189 ms | 26–30 ms | 266–281 ms (375) | 53,9–54,3 s | 269 MiB | **falha**: dia cheio > 100 ms, temporada > 30 s |
| bra | 4 | 172–179 ms | 18 ms | 186–209 ms (327–349) | 45,4–48,2 s | 355 MiB | **falha**: os mesmos dois tetos |
| bra | `--wasm` (1) | 183 ms | 20 ms | 294 ms (375) | 53,8 s | 260 MiB | passa nos tetos do wasm (500 ms, 120 s, 512 MiB) |
| full | 4 | — | — | — | não terminou em 36 min | > 1,5 GiB | — |

- Com o pack bra, 4 threads rendem só −11 a −16% na temporada. O custo está em trechos seriais (abaixo).
- O pack full não é jogável hoje: o novo jogo leva 2,2 s e cada dia de janeiro leva ~5 s (sonda, tabela 1.2).

#### 1.2 Sonda: o dia típico, com técnico (1 thread)

| Medida | sample (1ª rodada) | bra (420 dias) | full (30 dias, janeiro) |
|---|---|---|---|
| `advance_step`: média / p50 / p95 / máx. | 19,5 / — / 29 / 70 ms | **94,6 / 83 / 172 / 231 ms** | **5.182 / 5.868 / 8.055 / 8.966 ms** |
| `SimState.clone()` + `drop` por dia | 5,2 + 3,3 ms (~43%) | 17,9 + 11,9 = 29,8 ms (**~31%**) | 106 + 65 = 171 ms (**~3%**) |
| Clone do `World` no fim, por campo | `partidas` 3,5 de 6,4 ms | `partidas` 12,6, `jogadores` 7,0, `nomes` 1,2 de 23,8 ms | `jogadores` 54, `nomes` 26, `gestao` 6,8, `clubes` 5,3, `partidas` 5,0 de 107 ms |
| Notas acumuladas (itens de extrato) | 104.703 (402.167) | 312.872 (1,18 milhão) | 46.349 em 30 dias |
| `live_table_view` por minuto ao vivo | 6,5 ms (p95 12,6) | **29,1 ms** (p95 38,9, máx. 49,8) | 172 ms (p95 196) |
| `match_step` de 1 minuto (p50) | 1,1 ms | 1,1 ms | 5,3 ms |
| `session.save()` | 30–34 ms | **105 ms** em média, 141 ms no máx. (`content_hash` 31,7 ms) | 689 ms (`content_hash` 123 ms) |
| Save no fim | 2,6 MB | 7,9 MB | 36,7 MB em 30 dias |
| `home_view` / `day_digest_view` | 0,36 / 0,09 ms | 2,2 / 0,46 ms | 3,9 / 3,3 ms |
| `agenda_do_mundo` | 1,1 ms | 2,4 ms | 43 ms |
| RSS pico | 74–87 MB | 241 MB | 1,5 GB |

#### 1.3 Para onde vai o tempo (perf)

**Temporada do pack bra** (`bench`, 1 thread, ~26 mil amostras; % inclusivo):

| Onde | % | O que é |
|---|---|---|
| `Career::try_run` → `run_ai_coach_carousel` → `confianca_do_contrato` → `jogos_do_clube` | **31%** | Novo. Para cada clube com técnico da IA, todo dia, `jogos_do_clube` (`core/src/career/confidence.rs:34`) percorre **todo** o `world.partidas`: custo O(clubes × jogos). O laço por clube está em `career/ai_coaches.rs:46-66`, que também procura o contrato varrendo `world.contratos` inteiro por clube (`:54-57`). |
| Clone + drop do `World` (`session.rs:354` e o `commit`) | **30,6%** | Clone 18,2% (`partidas` 6,4%, dos quais `Vec<PlayerMatchRating>::clone` 5,1%; `jogadores` 6,0%) e drop 12,4% (`jogadores` 4,4%, `partidas` 3,9%). |
| `MercadoDia` | 12,2% | Quase todo em `mercado::ia::dia` (9,9%). |
| Ordenação dos comandos (`driftsort`) | 5,7% | |
| `MatchDay` (simular as partidas) | 4,4% | |
| `Treinos`, `Financas`, `DailyRecovery`, `agenda_filtrada` | 2,5 / 2,0 / 1,5 / 1,5% | Os laços do achado 7 e do 8, fora o carrossel, somam pouco. |

**Pack full** (primeiros ~70 s, com novo jogo e dias de janeiro):

- `MercadoDia` 49%. Dentro dele, `regras_do_clube` (`core/src/mercado/ofertas.rs:114`) leva 31%: a cada chamada percorre todas as competições e compara os `participantes` (strings) com a origem do clube. Chega lá via `janela_do_clube` (19,7%) e é chamada por clube e por alvo.
- Carrossel de técnicos: 29%.
- Num trecho mais adiante (20 s de `perf` anexado ao `bench`), 69% das amostras estão em `btree::Iter<MatchId, Fixture>` e 11% em `btree::Iter<CompetitionId, Competition>`.

**O que isso muda no achado 1:**

- Continua grande no pack bra (~30% do dia, 30 ms), mas **deixou de ser o primeiro**: empata com o carrossel. No pack full cai para ~3% do dia; ali o que domina são as varreduras quadráticas.
- O `Arc<[PlayerMatchRating]>` corta só a parte das notas (~5% da temporada no clone, mais a fatia delas no drop): **~−8% no pack bra**, e não os ~25% estimados com o pack de exemplo. No começo da temporada, o clone de `jogadores` pesa tanto quanto o de `partidas`.
- O ganho grande no clone exige a troca que o `ponytail:` já previa (não clonar o `World` por dia: aplicar sobre o mundo e desfazer, ou estruturas persistentes). Isso só vale depois dos dois achados novos abaixo.

### 2. Wasm: tamanho

Build do `game/` com `scripts/build-web.sh`: `--release`, `wasm-bindgen 0.2.130` e `wasm-opt -Oz` (binaryen 120, agora instalado). A coluna "publicado" é o arquivo que vai para o GitHub Pages.

| Build | Linkado (cargo) | Após `wasm-bindgen` | **Publicado** (após `wasm-opt -Oz`) | **gzip -9 do publicado** |
|---|---|---|---|---|
| Atual (`opt-level` 3, `strip = true`) | 54,88 MB | 50,66 MB | **40,69 MB** | **11,07 MB** |
| `opt-level = "s"` (`strip = true`) | 38,50 MB | 35,39 MB | **29,76 MB** (−27%) | **8,62 MB** (−22%, −2,45 MB) |
| Misto: dependências em `"s"`, `uaifoot-*` e o jogo em 3 | 41,79 MB | 38,60 MB | **32,61 MB** (−20%) | **9,49 MB** (−14%, −1,58 MB) |
| Atual com `strip = false` (+ `wasm-opt` sem `-g`) | 74,58 MB | 74,95 MB | 40,70 MB | 11,07 MB |

- **O `wasm-opt -Oz` tira 20% do bruto, mas só 3% do gzip.** O número de 48,3 MB da primeira rodada era o do `wasm-bindgen` sem `wasm-opt`.
- **`strip = false` não custa nada no arquivo publicado**, porque o `wasm-opt` sem `-g` descarta os nomes, e o aviso do `wasm-bindgen` sobre `target_features` some. Vale fazer já.
- O misto foi feito com `--config 'profile.release.package."*".opt-level="s"'` e `--config profile.release.package.uaifoot-{core,engine,pack,save,rules}.opt-level=3`.

**`twiggy`** (build atual com `strip = false` e `wasm-opt -Oz -g`: 60,86 MB com a seção de nomes):

- **Seção de nomes:** 20,2 MB, que sai no publicado.
- **Dados:** 6,8 MB, dos quais 4,1 MB são o pack de exemplo embutido.
- **Código:** ~33,9 MB. Por crate (o primeiro crate no nome do símbolo, então os genéricos contam para o crate de fora):
  - Bevy: 18,1 MB no total, sendo `bevy_ecs` 9,0, `bevy_reflect` 1,5, `bevy_asset` 0,9 e `bevy_render` 0,8;
  - nossos crates: `uaifoot_core` 2,3, `uaifoot_game` 1,3, `uaifoot_pack` 0,64 e `uaifoot_rules` 0,33;
  - outros: `alloc` 1,3, `naga` 1,1, `wgsl_parse` 1,0, `wgpu_core` 0,57, `ron` 0,52, `harfrust` 0,43 e `hashbrown` 0,43.
- **`twiggy top`:**
  - `uaifoot_pack::validate::parse`, 404 KB;
  - um `FunctionSystem` do `bevy_ecs` com `Commands`, 364 KB;
  - `SimState: Deserialize` (postcard), 337 KB, e `SimState: Serialize`, 184 KB;
  - `InputPlugin::build`, 166 KB;
  - o lexer do `wgsl_parse`, 163 KB;
  - `Game::act`, 162 KB;
  - `core::apply::apply`, 157 KB;
  - `pack::loader::load`, 155 KB.
- **`twiggy dominators`:**
  - a tabela de funções indiretas (`table[0]`/`elem[0]`) retém 54,8%, o esperado num app Bevy, em que os sistemas são `dyn`;
  - logo abaixo dela vêm `pack::loader::load` (931 KB), `Game::handle` (747 KB), o parser WGSL (`wgsl_parse` 574 KB, frontend do `naga` 340 KB e `annotate_snippets` 144 KB), `PipelineCache::process_queue` (328 KB), `LogPlugin::build` (301 KB) e `Career::write` (300 KB).
  - Não há um alvo isolado grande: o tamanho é o Bevy inteiro mais o pipeline de shaders do WebGL2.

### 3. Wasm: velocidade (Firefox 162, só o motor)

**Pack de exemplo** (`game/target/sample.uaipack`, o que o build web embute). Mediana de 3 a 8 rodadas por variante, intercaladas:

| Medida | Nativo, 1 thread | Wasm `opt-level` 3 | Wasm `"s"` | Wasm misto | `"s"` contra 3 |
|---|---|---|---|---|---|
| Temporada | 11,2–11,5 s | **10,4 s** (9,6–11,5) | **11,8 s** (10,9–12,7) | 10,9 s (10,0–12,2; 3 rodadas) | **+13 a +16%** |
| Dia, média (2ª temporada) | — | 28,4 ms | 32,1 ms | 29,7 ms | +13% |
| Dia, p95 | — | 55 ms | 67 ms | 61 ms | +20% |
| Dia cheio, máx. | 62–63 ms | 71–83 ms | 87–97 ms | 74–79 ms | +15 a +25% |
| Novo jogo | 88–95 ms | 111–120 ms | 125–126 ms | — | +7% |
| Save no fim (3,4 MB) | — | 71–75 ms | 73–76 ms | — | ~0 |

**Pack bra** (2 rodadas por variante):

| Medida | Nativo, 1 thread (`bench`) | Wasm `opt-level` 3 | Wasm `"s"` | `"s"` contra 3 |
|---|---|---|---|---|
| Temporada | 53,9–54,3 s | 55,8 / 57,9 s | 63,8 / 68,4 s | **+16%** |
| Dia, média (2ª temporada) | ~148 ms | 152 / 158 ms | 174 / 187 ms | +16% |
| Dia, p95 | — | 223 / 227 ms | 262 / 297 ms | +22% |
| Dia cheio, máx. | 266–281 ms | 369–430 ms | 417–426 ms | ~+5% |
| Novo jogo / carregar | 182–189 / 26–30 ms | 243–246 / 28–31 ms | 265 / 26–27 ms | +8% / 0 |
| Save no fim (9,5 MB) | — | 222 / 256 ms | 242 / 277 ms | +8% |

- **O motor no wasm roda na mesma velocidade do nativo com 1 thread**, e não 2 a 3× mais lento como a primeira rodada supunha. O "+1 dia" no navegador custa o mesmo que no desktop sem `parallel`. Hipótese não testada: o custo dominante é alocar e copiar memória, e o alocador do wasm não fica atrás do `malloc` da glibc nesse padrão.
- **Pack full no wasm** (20 dias, `opt-level` 3): novo jogo 2,7 s, carregar 0,37 s e **dia médio 5,2 s** (teto do wasm: 500 ms).
- **No jogo real** (build atual, pack bra importado, os primeiros dias de janeiro): cada "+1 dia" gerou um quadro de 66 a 100 ms (média 72 ms). Não foi medido nos meses com rodada cheia nem com `"s"`.

### 4. Wasm: memória contra o teto de 512 MiB

A memória linear do wasm só cresce, então o último valor é o pico.

| Momento | sample | bra | full |
|---|---|---|---|
| **Sonda (só o motor):** pack embutido no início | 5 MiB | 35 MiB | 172 MiB |
| Sonda: após o novo jogo | 13 MiB | 96 MiB | **490 MiB** |
| Sonda: após 2 temporadas (full: 20 dias) | 52 MiB | 171 MiB | **1.232 MiB** |
| Sonda: após o save final | 66 MiB | 219 MiB | **1.384 MiB** |
| **Jogo real (build web atual):** tela inicial | 40 MiB | 40 MiB | — |
| Jogo real: depois de importar o `.uaipack` | — | **204 MiB** | recusado: o seletor aceita até 64 MiB (`game/src/web.rs:29`) |
| Jogo real: novo jogo | 92 MiB | **238 MiB** | — |
| Jogo real: clube assumido + 6 dias | 104 MiB | **259 MiB** | — |

- **Pack bra:**
  - só importar o pack (34 MB) sobe a memória em ~165 MiB, porque o arquivo existe em várias cópias ao mesmo tempo: o `Vec` do seletor, a validação (que desempacota), o `CACHE` e a gravação no IndexedDB (achado 9);
  - somando o crescimento que a sonda mede numa temporada (+75 MiB até a 2ª virada, mais ~50 MiB de pico no save), o jogo deve passar de ~260 MiB no começo para **~380 MiB no fim da 2ª temporada** (estimativa, não medida no jogo);
  - cabe nos 512 MiB, com ~25% de folga.
- **Pack full:** não cabe. O motor sozinho chega a 490 MiB no novo jogo e a 1,2 GiB em 20 dias, e o seletor já o recusa por tamanho.

### O que muda nas recomendações

1. **`opt-level = "s"` no build web: não adotar como está.**
   - O custo medido foi **+13 a +16% no "+1 dia"** e **+20 a +22% no p95**, igual nos dois packs, para economizar 2,45 MB de download (gzip de 11,07 para 8,62 MB).
   - O download acontece uma vez: o service worker guarda o wasm.
   - O caminho intermediário é o perfil misto (dependências em `"s"`, `uaifoot-*` e o jogo em 3): −1,58 MB no gzip (−14%) e de +0 a +9% no motor, dentro do ruído.
   - Se o download pesar (celular), usar o misto num `[profile.web]` só para a web, depois de confirmar com mais rodadas.
   - Fazer **já**: `strip = false` com o `wasm-opt` do `build-web.sh`. Não muda o tamanho e tira o aviso do `wasm-bindgen`.
2. **Achado 1 (clone diário do `World`): desce para o 3º lugar.**
   - Ainda vale (~30% do dia no pack bra), mas o `Arc` nas notas rende ~8%, e não 25%.
   - Manter na fase 0c, **depois** dos dois achados novos.
3. **Novo achado 11 (alto): o carrossel de técnicos da IA é O(clubes × jogos) por dia.**
   - `jogos_do_clube` (`core/src/career/confidence.rs:34`), chamado por clube em `career/ai_coaches.rs:66`, leva 31% da temporada do pack bra e é a maior parte do custo no full.
   - **Menor correção:** uma passada única por `world.partidas` que agrupe os jogos encerrados por clube (`BTreeMap<ClubId, Vec<Jogo>>`) antes do laço de clubes. Na mesma mudança, indexar o contrato vigente por clube em vez de varrer `world.contratos` (`ai_coaches.rs:54`).
   - É o achado 7 no lugar que mais custa.
4. **Novo achado 12 (alto no pack full): `regras_do_clube` varre todas as competições e compara strings a cada chamada.**
   - 31% do custo no pack full (`core/src/mercado/ofertas.rs:114`).
   - **Menor correção:** montar uma vez por dia (ou na virada) o mapa `ClubId -> RegrasMercado` e consultá-lo.
5. **Achados 2 e 3 sobem.**
   - A tabela ao vivo custa **29 ms por minuto** no pack bra (172 ms no full).
   - O `save()` custa **105 a 141 ms** no nativo e **222 a 256 ms** no wasm.
   - Os dois já estouram um quadro no desktop e travam a partida ao vivo e o autosave no wasm.
6. **Achado 5 (`parallel`): rende menos do que parecia.**
   - No pack bra, 4 threads dão só −11 a −16% na temporada, com +86 MiB de RSS (355 contra 269 MiB).
   - Continua valendo limitar a pool, mas o ganho real vem dos achados 11, 12 e 1.
7. **Achado 9 (cópias do pack no wasm): deixa de ser "baixo hoje".**
   - Importar o pack bra custa ~165 MiB de memória só em cópias.
   - Registrar no jogo que packs acima de ~50 MB não são suportados na web: o full já é recusado pelo seletor, e o motor nem caberia.
8. **Teto do NFR-1 com packs reais.** Com o pack bra, o desktop falha no dia cheio (186 a 281 ms contra 100) e na temporada (45 a 54 s contra 30). Os tetos do wasm passam, mas o dia cheio fica perto do limite (369 a 430 ms contra 500). Rodar `uaifoot bench --pack brasfoot-bra.uaipack --check-budgets` depois dos achados 11, 12 e 1 é o critério de pronto da fase 0c.

**Nova ordem sugerida para a fase 0c:**

1. Achado 11 (carrossel) e achado 12 (`regras_do_clube`).
2. Achado 1 (`Arc` nas notas).
3. Achado 2 (tabela ao vivo).
4. Achado 3 (save).
5. Medir de novo com o pack bra. Se o clone ainda passar de ~20% do dia, aí sim a troca maior do `ponytail:` (não clonar o `World`).

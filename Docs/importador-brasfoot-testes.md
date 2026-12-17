# Importador do Brasfoot: como testar

Teste de ponta a ponta: `crates/data-builder/tests/brasfoot_fixtures.rs`. Ele não usa arquivos do Brasfoot. A base é sintética, gerada por código, e o teste não depende de nada além do que já está no workspace: nenhum crate novo e nenhuma aresta nova entre crates (AD-1).

## Como rodar

```bash
cargo test -p data-builder --test brasfoot_fixtures
```

Um comando só faz tudo:
1. gera a base sintética;
2. roda `data-builder inspect` e `data-builder brasfoot` pelo binário de verdade;
3. valida o `.uaipack` com `uaifoot_pack::load_bytes`;
4. aplica um patch de exemplo, a troca dos goleiros `bf101` e `bf201` entre `bra1` e `bra2`;
5. reempacota com `uaifoot_pack::build` e valida de novo;
6. aplica patches pelo `data-builder patch`, um a um e em cadeia, e confere o `report.json`;
7. exporta para CSV, edita a planilha e reimporta com `import-csv`.

Além disso, o teste confere que:
- o `pack_id` muda depois do patch;
- a base fica intacta;
- importar e aplicar o patch duas vezes dá os mesmos bytes.

Só o teste da base real fica `#[ignore]` (veja abaixo).

## Como gerar dados novos

Toda a base vem de `write_base()`, no próprio teste:
- `squad()`, `team()`, `league()`, `cfg()` e `ces()` montam os objetos;
- `Writer` grava em Java serialization v5, que é o inverso de `java_ser.rs`. Ele usa o mesmo layout dos arquivos reais: classes `e.t`, `e.g`, `est.ArrayLigaType`, `est.ConfigLigaType` e `est.ConfigEstadualType`, `ArrayList` com `writeObject`, arrays `[Z` e `[I` e referências a descritores repetidos.

Para criar um caso novo, acrescente um `T { .. }` (clube) ou um arquivo em `write_base()`.

Depois de rodar o teste, as bases ficam em `target/tmp/brasfoot-fixtures/<teste>/base` e podem ser usadas à mão:

```bash
cargo run -p data-builder -- inspect --input target/tmp/brasfoot-fixtures/e2e/base
cargo run -p data-builder -- brasfoot --input target/tmp/brasfoot-fixtures/e2e/base \
  --output /tmp/teste.uaipack --dump-dir /tmp/teste-dump
```

Conteúdo da base sintética:
- BRA com 2 divisões de 4 clubes e SMR com 1 divisão de 2 (grupos e mata-mata);
- `MG.ces` e `SP.ces`;
- 8 clubes válidos no BRA e 2 no SMR.

Casos de borda:
- `vid` 184;
- elenco sem goleiro;
- `tid` repetido e `tid` 0;
- `hash` 0 e `hash` 10.

Arquivos corrompidos:
- assinatura errada;
- `.ban` truncado;
- raiz que não é objeto;
- `.cfg` com lixo;
- `.ces` truncado.

## Com a instalação real do usuário

Nunca copie arquivos do Brasfoot para o repositório: são dados de terceiros.

```bash
UAIFOOT_BRASFOOT_DIR=~/.wine-brasfoot/drive_c/Brasfoot22-23 cargo test -p data-builder --test brasfoot_fixtures -- --ignored base_real
# outros países: UAIFOOT_BRASFOOT_PAISES=BRA,ARG
# ou direto:
cargo run --release -p data-builder -- inspect --input ~/Downloads/AP
cargo run --release -p data-builder -- brasfoot --input ~/Downloads/AP --output /tmp/bra.uaipack --countries BRA
```

Resultado na base desta máquina (`~/Downloads/AP`, uma base da comunidade, com 8.396 `.ban`, 224 `.cfg` e 27 `.ces`):
- **`inspect`:** 1 arquivo ignorado (`forge_can.ban`, com assinatura inválida) e 4 avisos de elenco inválido, em cerca de 1,3 s;
- **`--countries BRA`:** 830 clubes, 4 competições e 35 MB, em cerca de 1,5 s;
- **todos os países com `--no-assets`:** 8.396 clubes, 588 competições (nacionais e estaduais) e 179 MB, em cerca de 7 s. Os dois packs passam no validador, que também aloca o calendário.

Com fases nas competições, o pack só do Brasil roda 2 temporadas inteiras com `uaifoot sim --pack <pack> --seasons 2` (cerca de 1min45 em release).

## Regulamentos do `.cfg` e do `.ces` (I1 e I2)

A tradução fica em `crates/data-builder/src/competitions.rs`. A semântica exata de `formula` e `desempate` não é documentada, então a interpretação é própria do UaiFoot. O que não tem equivalente vai para o resumo da importação, em "Competicoes em formato simplificado", agrupado por motivo.

| Campo do `.cfg` | Como entra |
|---|---|
| `pais`, `divisao`, `nome`, `nomeDivisao`, `nTimes` | Id `<pais>-div-<n>`, nome e número de clubes (até 80, para caber no calendário) |
| `formula` | 0 = turno e returno; 1 = turno único; outro = turno e returno, com nota |
| `desempate` | 0 = vitórias antes do saldo; 1 = saldo antes das vitórias; outro = padrão, com nota |
| `nGrupos`, `jogosDentroGrupo` | Fase de grupos (dentro do grupo ou cruzada); grupos que não dividem os clubes viram pontos corridos, com nota |
| `numeroTimesMataMata`, `duasVoltasMataMata` | Mata-mata dos primeiros da 1ª fase; ida e volta pela maioria das rodadas (nota se variam); tamanho que não é potência de 2 é ignorado, com nota |
| `melhoresTerceiros` | Coberto: as vagas que não dividem os grupos vêm dos melhores seguintes; nota se o `.cfg` diz que não |
| `classificaPeloGeral` | Nota: a classificação é por grupo |
| `rebaixadosDireto`, `nRebaixados`, `rebaixadoPeloGrupo` | Zonas de rebaixamento e acesso e a `renovacao` entre divisões (quem cai, quem fica, quem sobe); se as contas não fecham, sem troca, com nota |
| `playoffRebaixamento`, `duasVoltasplayoffReb` | Nota: não suportado |
| `vagasSobemPeloMataMata`, `duasVoltasMataMataSobe` | Playoff de acesso (frente FC); com grupos, pela tabela geral (frente S7) |
| `doisTurnos` | Nota: campeão por turno não existe; a tabela é única |
| `valido`, `versaoArquivo` | Metadados do editor do Brasfoot: ignorados |

Competições com até 80 datas jogam com 3 dias entre rodadas (no máximo 36 datas, só nos fins de semana). Acima disso, a janela passa a ter 2 dias entre rodadas, no padrão segunda, quarta e sexta, e cabe até 125 datas de abril a dezembro (36 nos estaduais). Só quando nem assim cabe, a 1ª fase passa a turno único e, se ainda faltar espaço, o mata-mata sai; as duas coisas aparecem como nota.

Cada `.ces` (`id`, e por divisão `formula`, `desempate`, `nRebaixados` e `finaisIdaVolta`) gera os estaduais do Brasil: os clubes do estado, do mais forte ao mais fraco, em divisões de até 12 (mínimo de 4). Cada divisão tem turno único e mata-mata dos 4 primeiros (ou final dos 2), com ida e volta quando `finaisIdaVolta` vale 2, de janeiro a março. A 1ª divisão recebe `estado` = UF, e os clubes do Brasil recebem a UF no `estado`. As inferiores recebem `divisao: Some(5)` (a `divisao_estadual`): sem isso, os clubes delas caíam no `divisao_padrao` (4) e contavam como Série D na TV, nas ofertas e nas metas.

Nenhum clube do estado fica sem jogo (17/12/2026). Uma sobra menor que 6 entra na última divisão montada, se a fórmula dela for de tabela única. A sobra depois das divisões do `.ces` ganha divisões extras com a fórmula da última. Uma sobra de 2 a 5 clubes depois de uma divisão de grupos, que não cresce, joga um campeonato avulso, fora do acesso. Exemplo: o RJ tem 62 clubes = 12 + 12 + 16 + 20 + 2. Tudo isso aparece como nota no resumo. Na base real, eram 52 clubes do Brasil sem competição. Hoje nenhum fica de fora. A `formula` do `.ces` sempre gera nota: o formato é o padrão.

## Calendário e nomes das ligas

- **Virada por país:** as ligas da Uefa jogam de agosto a maio (virada em 30/06), menos as que jogam no ano civil (Escandinávia, Bálticos, Irlanda, Islândia, Ilhas Faroe, Bielorrússia, Cazaquistão e Geórgia). Fora da Uefa, seguem o calendário europeu o Golfo e o Oriente Médio, Índia, Austrália, Tailândia, Malásia, o norte da África e parte da África Ocidental e Oriental, México e América Central. A lista fica em `temporada_cruza_o_ano` (`convert.rs`).
- **Nomes:** o nome genérico do `.cfg` ("1º Divisão", "2° DIvisão", "4ª divisão") e a divisão sem nome viram "Nª Divisão"; o nome próprio fica como veio. Os estaduais saem como "Campeonato Estadual SP" e "Campeonato Estadual SP - 2ª Divisão".
- **Licença mínima:** o pack importado leva as regras padrão de `data/mini`, com `minima_por_divisao` (Série A pede A, Série B pede B) e a `divisao` de cada liga.

## Força dos jogadores (I5)

Fórmula própria em `compute_base_overall` (`convert.rs`), sem fórmula nem constante do Brasfoot:
- o nível do clube dá de 0 a 36 pontos;
- a força do país vai de 0 a 10 e vale o dobro. Ela é o log2 do número de clubes do país na base, mais o número de divisões do `.cfg`;
- cada divisão abaixo da elite tira 3 pontos, até 12. A divisão é aquela em que o clube entrou na importação.

## Patches (`data-builder patch`, 17.2)

Um patch é uma pasta com `patch.ron` e, se precisar, `arquivos/`:

```ron
(
    base_pack_id: "brasfoot@2026-01-01+...",   // `data-builder hash <base.uaipack>`
    base_sha256: "e041...",
    nome: Some("brasfoot-v2"),                 // opcional: novo nome do pack
    data: Some("2026-07-01"),                  // opcional: nova data
    remover: ["assets/escudos/x.png"],
    transferencias: [(jogador: "bf101", para: "bra2")],
    elencos_completos: ["bra3"],               // clubes cuja fonte traz o elenco inteiro
    completar_cotas: true,                     // opcional: fecha as cotas com atletas gerados
)
```

Regras:
- `arquivos/<caminho>` entra no pack no mesmo caminho. Um `clubes/<id>.json` de clube existente é mesclado campo a campo. Sem `elencos_completos`, os jogadores da fonte são atualizados ou acrescentados e os outros ficam: a fonte parcial não conta como saída. O atleta que chega sai do clube de origem;
- o atleta transferido pode estar no profissional ou nos juniores (o junior sobe ao profissional);
- com `elencos_completos`, quem não veio na fonte sai do pack, e o `report.json` lista os ids (`jogadores_removidos`);
- uma saída que deixa o clube abaixo das cotas (3 goleiros, 7 juniores...) recusa o patch, com a dica; com `completar_cotas: true`, o elenco ganha atletas gerados como os do `import-csv --completar-cotas`, contados em `jogadores_gerados`. A opção fica no `patch.ron` para o mesmo patch dar sempre o mesmo pack;
- uma base com outro `pack_id` ou SHA-256 é recusada;
- com `--patch a --patch b`, cada patch confere a saída do anterior, e o resultado é o mesmo de aplicar um de cada vez;
- `report.json` (ou `--report`) traz, por patch, a base e o resultado (`pack_id` e SHA-256), as contagens, os excluídos, os padrões (por exemplo, o elenco anterior mantido), as limitações e a origem de cada campo alterado;
- a saída precisa ser um `.uaipack` diferente da base: o comando nunca grava saves.

```bash
cargo run -p data-builder -- hash base.uaipack
cargo run -p data-builder -- patch --base base.uaipack --patch p1 --patch p2 --output novo.uaipack
```

## Planilhas e unpack

```bash
cargo run -p data-builder -- export-csv base.uaipack planilhas/
# edite planilhas/clubes.csv, jogadores.csv e transferencias.csv (`,` ou `;`)
cargo run -p data-builder -- import-csv planilhas/ editado.uaipack
cargo run -p uaifoot-cli -- pack unpack base.uaipack pasta-vazia/
```

O `jogadores.csv` é a fonte completa dos elencos: uma linha apagada é um atleta que sai. Campos que não são escalares (`posicoes`, `caracteristicas` e `uniformes`) vão como JSON na célula. O `import-csv` valida tudo e recusa um elenco abaixo das cotas, com uma mensagem que diz qual cota faltou. Com `--completar-cotas`, esse elenco ganha atletas gerados como os da importação, na força estimada do elenco (ids `<clube>-cota<n>`), e o comando diz quantos entraram.

## O que está validado e o que falta

| Item | Estado | Onde |
|---|---|---|
| I1: 23 campos do `.cfg` | Validado. Viram fases, zonas e renovação; o resto vai como "formato simplificado" | `i1_cfg_completo_vira_fases_ou_aviso` e testes de `competitions.rs` |
| I2: `.ces` vira estadual | Validado. Estaduais com fases e `estado`, e a UF nos clubes | `i2_ces_gera_estaduais` |
| I3: arquivos com erro no resumo | Validado (`.ban`, `.cfg` e `.ces`, no `inspect` e no `brasfoot`) | `inspect_reporta_corrompidos_e_avisos` |
| I4: aviso de `vid` ≠ 185 e elenco 1+11 | Validado. O elenco é completado com jogadores gerados | idem |
| I5: força com divisão e país | Validado. Mesmo nível em país menor sai mais fraco | `i5_forca_do_pais_pesa` |
| I6: `hash` como faixa de potencial e 0 como desconhecido | Validado | `importa_valida_e_aplica_patch` |
| I7: `tid` como id estável (`bf<tid>`); repetido ou 0 vira `j<seq>` | Validado | idem |
| I8: seleções só com imagens | Comportamento atual (não há o que ler) | — |
| I9: 224 países e 8.396 clubes | Confirmado na base da comunidade desta máquina. A base original tem só `BRA.cfg` e `ESP.cfg` | execução real acima |
| I10: escudos e camisas de reserva | Validado: sem PNG, gera escudo e camisa padrão | `importa_valida_e_aplica_patch` |
| 17.2: novo `pack_id`, base intacta, saída determinística | Validado no patch feito à mão do teste | idem |
| 17.2: `data-builder patch`, hash da base, cadeia e `report.json` | Validado, também na base real (frente S7) | `patch_pelo_data_builder`, `patch_completa_cotas_e_transfere_junior` |
| 17.2: `export-csv`, `import-csv` e `uaifoot pack unpack` | Validado, com o preenchimento opcional de cotas (`--completar-cotas`) | `csv_ida_e_volta`; `unpack_and_build_round_trip` (`crates/cli/tests/pack_cli.rs`): unpack e `pack build` dão os mesmos bytes |
| 17.2: aplicar patch pelo editor de packs | **Falta**. Só existe o caminho pelo `data-builder` | — |

## Patch na base real (frente S7, 17/12/2026)

Base: `brasfoot-bra` importado de `~/Downloads/Brasfoot/AP` (890 clubes, 29.382 atletas, 302 competições). Os packs de teste ficam fora do repositório, na pasta de rascunho da sessão; os de `~/Downloads/Brasfoot/uaipacks/` não foram trocados.

| Teste | Resultado |
|---|---|
| `p1`: 6 transferências (uma de juniores, uma de atleta inexistente, uma para clube inexistente), fonte parcial do Palmeiras (técnico, um atleta atualizado e um novo), remoção de 2 caminhos (um inexistente), nome e data novos | 4 transferências, 3 excluídos com o motivo, 3 padrões, 8 origens no `report.json`; o pack passa no `pack validate` e joga 2 temporadas no `uaifoot sim` |
| `p2` sobre a saída do `p1`: `elencos_completos` do Vasco (sai um atleta, chega um do Botafogo-SP) e uma transferência | o atleta que chega sai do clube de origem; o que não veio na fonte sai do pack e aparece em `padroes` |
| `--patch p1 --patch p2` contra `p1` e depois `p2` | os mesmos bytes (SHA-256 igual) |
| `p2` sobre a base original | recusado: "base recusada" com os dois `pack_id` e SHA-256 |
| 300 transferências de uma vez | cerca de 5 s em release, com 255 atletas gerados para as cotas |

Ajustes no `data-builder patch`, com teste em `patch_completa_cotas_e_transfere_junior`:
- **cotas:** a saída de um dos 3 goleiros do Flamengo recusava o patch inteiro ("GOL: 2 de 3"). Agora a mensagem sugere `completar_cotas: true`, e com ele o elenco ganha atletas gerados, contados em `jogadores_gerados`;
- **juniores:** a transferência só procurava no profissional; o junior era excluído como "não está em outro clube";
- **fonte completa:** quem saía do pack por não estar em `elencos_completos` não aparecia no relatório.

Limites que ficam:
- os atletas sem `tid` único e os gerados (95% dos ids do `brasfoot-bra`) têm id da sequência da importação (`j<n>`). Um patch vale só para a base do hash dele; reimportar outra base (ou outra lista de países) muda os ids;
- a data nova precisa vir antes do início da primeira competição (o validador recusa `2026-02-01` porque a Supercopa começa em 25/01).

## Estaduais e playoff (frente S7)

- **Grupos:** o Brasfoot não sorteia; os grupos saem por potes, pela força (`f.s.j`), e o Paulista usa os grupos padrão (`best.aq.sO`). Na base real, os 16 clubes estão em SP, e o `estadual-sp` sai com os grupos A (Corinthians, Santo André, Inter de Limeira, Botafogo-SP), B (São Paulo, Ferroviária, Ponte Preta, São Bento), C (Bragantino, Palmeiras, Ituano, Novorizontino) e D (Mirassol, Santos, Guarani, São Caetano). O Mineiro sai por potes. Veja `Docs/brasfoot-formulas.md`.
- **Playoff de acesso com grupos:** a tabela geral, em `esp-div-3`, `esp-div-4` e `ing-div-4` (nota no resumo da importação).
- **Packs e simulação:** `brasfoot-bra` e `brasfoot-full` regenerados passam no `pack validate`; o `brasfoot-bra` e o `brasfoot-bra` com o `p1` jogam 2 temporadas no `uaifoot sim` sem erro (cerca de 17 s em release).

## Brasfoot Mega Patch (análise estática, 17/12/2026)

Pacote `~/Downloads/Brasfoot/Brasfoot-Mega-Patch-2026.6.40-linux-x64/`. **Não foi executado.** A análise usou só `file`, `strings`, `readelf` e a leitura dos arquivos de texto. Os dados que ele traz são de terceiros e ficam só no uso local.

**Conteúdo:** `LEIA-ME.txt`, `abrir.sh` (só `cd` na pasta e `exec ./brasfoot-mega-patch "$@"`), `build-info.json` e o binário `brasfoot-mega-patch` (5,9 MB, SHA-256 `5582a841…0f1`).

**O binário:** ELF x86-64 estático e sem símbolos de depuração. É Go 1.23.12, módulo `brassfoot-homologacao` (devel), `CGO_ENABLED=0`, só com a biblioteca padrão do Go. O `build-info.json` diz "atualizador (hub) 1.4.6, patch 2026.6.40, 2.799 arquivos", `compatibility: not-verified` e `tests: not-run-at-owner-request`: o próprio mantenedor declara que não rodou os testes.

**O que faz:** é um atualizador, e não o patch em si. A cada uso:
1. baixa o `release.json` e o `.zip` do pacote do GitHub, de `https://github.com/yzPeedro/brassfoot-patch/releases/latest/download/` (com `--bundle <zip>`, usa um zip local, sem rede);
2. confere o zip contra o SHA-256 publicado na mesma release e o manifesto (`bundled_release/manifest.json`), com limite de tamanho e de caminhos (recusa `..` e caminhos fora da lista);
3. confere se a pasta é um Brasfoot 22-23 original ou já atualizado (pelos SHA-256 dos originais, inclusive o do executável) e se o jogo está fechado;
4. faz backup dos arquivos que vai trocar e grava por cópia verificada e troca atômica.

Não há referência ao 365Scores no binário. Os dados vêm prontos no zip da release, e a coleta fica do lado do mantenedor.

**O que grava e onde:**
- na pasta do jogo: `teams/` (os `.ban`, `escudos`, `escudosMini`, `camisas`, `camisas2`, `camisas3`), `options.bcf`, `conf_ligas_nacionais` e componentes `patch`/`live` (`--only patch|live`). Aparecem também `java.jar` e `data-axo` entre os nomes conhecidos, ou seja, ele pode trocar código do jogo, e não só dados;
- backups e originais ("Backups", `snapshots`), um diagnóstico e o estado em `$XDG_CONFIG_HOME` ou `~/.config` (muda com `--state-dir`), e o cache de download na pasta temporária (`BrasfootMegaPatchHub/`);
- procura a pasta do jogo no Wine (`WINEPREFIX`, `drive_c/Program Files (x86)/Brasfoot22-23`), no Bottles e no CrossOver, e abre o seletor de pastas por `zenity` ou `kdialog` (os únicos programas externos citados).

**Opções:** `--game <pasta>`, `--restore`, `--remove`, `--inspect`, `--only patch|live`, `--bundle <zip>`, `--state-dir <pasta>` e `--help`.

**É seguro rodar?** O código parece cuidadoso (backup, SHA-256, caminhos limitados, sem shell nem `sudo`). Os riscos:
- ele roda o que estiver na release mais recente do GitHub, e a única garantia é o SHA-256 publicado na mesma release, sem assinatura. Se a conta do mantenedor for comprometida, o hub instala o que estiver lá, inclusive um `java.jar`, que o Brasfoot executa;
- os testes não foram rodados (`build-info.json`).

**Recomendação (a decisão é do usuário):**
1. baixar à mão o zip da release e conferir o conteúdo (só dados em `teams/` e `.bcf`? há `.jar` ou `.exe`?);
2. aplicar com `--bundle <zip> --game <cópia da instalação> --state-dir <pasta descartável>`, numa cópia e nunca na instalação em uso, de preferência num sandbox sem rede (`bwrap` ou `firejail --net=none`);
3. importar a `teams/` resultante com `data-builder brasfoot` e gerar packs à parte (por exemplo, `brasfoot-bra-megapatch`). Como os ids dos atletas sem `tid` vêm da sequência da importação (`j<n>`), um patch do UaiFoot feito sobre a base antiga não vale para a nova: o hash da base já recusa.

## As duas importações no `game/` (frente VI, 17/12/2026)

Pedido de 16/12/2026 (`Docs/pendencias.md`): da UI até um jogo novo jogável, com a base `~/Downloads/Brasfoot/AP` e os packs de `~/Downloads/Brasfoot/uaipacks/` (gerados de novo às 18:39 de 17/12, já com os grupos por potes). Nada foi gravado em `uaipacks/`; os packs instalados nos testes ficam na pasta de dados temporária de cada processo (`/tmp/uaifoot-testes-<pid>`) e as capturas usaram um `XDG_DATA_HOME` próprio na pasta de rascunho.

**Como rodar.** Teste ignorado `jornadas::vi::vi_importacao_real_ate_a_virada` (`game/src/jornadas_vi.rs`), pelos botões: importa, escolhe o pack no Novo jogo, cria a carreira, aceita a 1ª proposta, joga a 1ª partida ao vivo (com preleção no intervalo), monta Elenco, Tática, Tabela, Clubes, Contratações, Finanças e Início, simula até a virada, passa a virada e salva. Cada etapa imprime `[medida] <etapa>: <ms>, pico <MB>`.

```bash
cargo build --release -p data-builder          # o "Importar do Brasfoot" chama o binário
UAIFOOT_VI_ORIGEM=~/Downloads/Brasfoot/AP \
UAIFOOT_VI_ROTA=brasfoot \                     # ou novo (Importar .uaipack do Novo jogo) ou saves
UAIFOOT_VI_PAISES= UAIFOOT_VI_SEM_IMAGENS=1 \  # opcionais: vazio = todos os países; sem escudos
cargo test --release --manifest-path game/Cargo.toml -- --ignored --exact \
  jornadas::vi::vi_importacao_real_ate_a_virada --test-threads=1 --nocapture
```

As rotas `novo` e `saves` pegam o `.uaipack` de `troca/`, como o diálogo nativo dos testes (`escolher_para_importar`). As capturas são do `playtest.rs`, com o passo novo `bf:<caminho>[;<países>[;sem]]` ("Importar do Brasfoot" no Editor); ficam em `Docs/capturas-vi-2026-12-17/`. As que mostram o jogo são das importações sem escudos, para não levar a arte do Brasfoot ao repositório.

**Resultado** (release, desktop Linux, 24 threads; o teste usa a pool inteira do rayon, o jogo usa 18). "Importar" é o pico do jogo na etapa (o `data-builder` é outro processo); "pico do jogo" é o maior das etapas. Todos chegaram à virada e salvaram.

| Caminho | Origem | Importar | Escolher o pack | Até a virada | Pico do jogo |
|---|---|---|---|---|---|
| Importar do Brasfoot | base AP, BRA, com escudos | 1,7 s, 104 MB | 0,15 s | 17 jogos, 8,0 s | 298 MB |
| Importar do Brasfoot | base AP, BRA, sem escudos | 1,5 s, 99 MB | 0,13 s | 17 jogos, 8,2 s | 283 MB |
| Importar do Brasfoot | base AP, todos os países, com escudos | 10,3 s, 662 MB (data-builder: 1,6 GB) | 2,2 s | 28 jogos, 9,1 s | 889 MB |
| Importar do Brasfoot | base AP, todos os países, sem escudos | 8,9 s, 666 MB | 2,1 s | 28 jogos, 10,9 s | 904 MB |
| Importar do Brasfoot | `brasfoot-bra.uaipack` (38 MB) | 0,2 s, 106 MB | 0,14 s | 17 jogos, 8,0 s | 281 MB |
| Importar do Brasfoot | `brasfoot-full.uaipack` (173 MB) | 2,2 s, 661 MB | 2,0 s | 28 jogos, 10,9 s | 787 MB |
| Importar do Brasfoot | `brasfoot-full-assets.uaipack` (371 MB) | 2,4 s, 667 MB | 2,1 s | 28 jogos, 9,1 s | 800 MB |
| Importar .uaipack (Novo jogo) | `brasfoot-bra` | 0,16 s, 90 MB | 0,14 s | 17 jogos, 8,0 s | 278 MB |
| Importar .uaipack (Novo jogo) | `brasfoot-full` | 2,2 s, 645 MB | 2,1 s | 28 jogos, 10,8 s | 983 MB |
| Importar .uaipack (Novo jogo) | `brasfoot-full-assets` | 2,4 s, 651 MB | 2,2 s | 28 jogos, 9,3 s | 930 MB |
| Importar .uaipack (Saves) | `brasfoot-bra` | 0,16 s, 76 MB | 0,15 s | 17 jogos, 8,1 s | 285 MB |
| Importar .uaipack (Saves) | `brasfoot-full` | 2,2 s, 632 MB | 2,1 s | 28 jogos, 10,9 s | 1.103 MB |
| Importar .uaipack (Saves) | `brasfoot-full-assets` | 2,4 s, 637 MB | 2,2 s | 28 jogos, 9,3 s | 1.117 MB |

O pico do fim varia de uma rodada para outra (o alocador não devolve a memória das etapas anteriores). Com uma thread, o caminho do wasm (sem threads), instalar e escolher o `brasfoot-full` ficam em 332 MB, em 4,9 s cada; na web o pack ainda fica inteiro no cache do IndexedDB (+173 a 371 MB). A web não foi medida no navegador nesta frente.

**Defeitos achados e corrigidos:**
- **validar o pack grande passava de 2 GB:** o `check_capacity` do validador (`crates/pack/src/validate/calendar.rs`) agendava as ~60 temporadas com a pool inteira do rayon, e cada `agendar` do pack full segura ~100 MB. Instalar ou escolher o `brasfoot-full` subia a 2,0 GB com 18 threads (2,6 GB com 24), e o processo ficava com isso até o fim (2,7 a 2,9 GB na jornada). Agora são no máximo 4 lotes ao mesmo tempo: ~650 MB, 2,2 s contra 1,9 s (a 1,25 s do "escolher" virou 2,0 s). O teste de 1 e 8 threads do `check_capacity` (`crates/pack/tests/pack.rs`) segue valendo para a ordem do erro;
- **`career::pack_file` (achado da frente FE):** o nome do pack instalado cortava o slug do `pack_id` em 60 caracteres. Com nome longo, o corte comia o hash, e dois packs editados do mesmo pack no mesmo dia caíam no mesmo arquivo. Agora o nome antigo só vale quando o corte guarda ao menos 16 hex do hash (os packs do Brasfoot e os já instalados seguem com o mesmo nome); acima disso, 43 caracteres e um FNV-1a de 64 bits do `pack_id`. O save de um pack de nome longo instalado antes acha o arquivo pelo nome antigo (`pack_instalado`). Testes `pack_file_separa_nomes_longos_e_mantem_os_instalados` e `pack_instalado_acha_o_nome_antigo`;
- **Início dizia "Escalação inválida" com aviso:** no modo livre, o clube assumido do Brasfoot (sem centroavante de ofício) tinha só aviso de posição, e o pré-jogo deixava apitar. Agora "inválida" só com trava, como no apito; só com aviso, "Escalação com avisos". Teste `inicio_separa_aviso_de_trava`;
- **artilheiro do fim de temporada:** o prêmio vai ao clube, com o jogador no vínculo, e a tela mostrava só o clube ("Timon - MA (7)"). Agora "jogador · clube (gols)", como na tela de Prêmios. Conferido no `uj5_fecha_a_temporada_salva_e_continua_pelo_save`.

**O que fica aberto:**
- ~~a web com os packs reais no navegador (só estimada acima);~~ (medida na frente PQ, abaixo)
- o "Importar .uaipack" abre o diálogo nativo (`rfd`), que o roteiro de captura não aperta: essa rota tem teste, mas não captura;
- ~~"7º na Campeonato Maranhense" e "Artilheiro da Campeonato…": o artigo sai sempre no feminino (`trf!("… na {}")`);~~ (frente PQ: `i18n::comp`)
- ~~meta "passar 0 fase(s)" (cumprida no 1º dia) em campeonato de fase única do pack do Brasfoot;~~ (frente PQ: sem meta quando não há fase a passar)
- o `data-builder` da base com todos os países chega a 1,6 GB (processo à parte, só no desktop).

## A web no navegador com os packs reais (frente PQ, 17/12/2026)

Build web de release (`scripts/build-web.sh`, wasm de 43 MB, 11 MB com gzip) servido em `127.0.0.1`, no Chrome 159 headless (WebGL pelo SwiftShader), com perfil próprio na pasta de rascunho (nada em `~/.local/share/uaifoot` nem em `uaipacks/`). O roteiro de playtest pela URL (`#script=`) faz o caminho do jogador: "Importar .uaipack" (o Playwright escolhe o arquivo no seletor do navegador), Novo jogo com o pack importado, cria a carreira, aceita a 1ª proposta, simula até a virada e salva. Script: `scripts/medir-web.mjs` (passos novos `importar`, `pack:<n>`, `comecar` e `virada` no `playtest.rs`).

Pico de cada etapa, em MB. "wasm" é a memória linear do jogo (o que conta para o teto de 2 GB), "aba" é o RSS do processo da aba, "GPU" o do processo da GPU.

| Pack | Etapa | wasm | aba | GPU |
|---|---|---|---|---|
| `brasfoot-bra` (38 MB) | abrir o jogo | 39 | 313 | 243 |
| | importar | 124 | 446 | 255 |
| | escolher o pack | 124 | 412 | 264 |
| | criar a carreira | 129 | 430 | 268 |
| | até a virada (1 temporada, 23 s) | 203 | 703 | 271 |
| | salvar | 203 | 510 | 273 |
| `brasfoot-full` (173 MB) | abrir o jogo | 41 | 335 | 243 |
| | importar | 527 | 937 | 244 |
| | escolher o pack | 527 | 790 | 262 |
| | criar a carreira | 527 | 806 | 269 |
| | até a virada (1 temporada, 25 s) | 559 | 890 | 276 |
| | salvar | 559 | 898 | 277 |

Os dois chegam à virada e salvam; o pico do `brasfoot-full` fica em 559 MB de wasm e 937 MB na aba, abaixo do teto de 2 GB. A memória linear do wasm não encolhe: o pico da importação fica até o fim. Os tempos de importar e escolher não foram medidos (o roteiro espera um tempo fixo, 90 s no `bra` e 240 s no `full`). O `brasfoot-full-assets` (371 MB) não foi medido: o seletor da web tem o teto do pack e o arquivo cabe, mas ficou para a próxima rodada.


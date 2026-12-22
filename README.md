# UaiFoot

Um jogo de gerenciamento de futebol brasileiro, leve e rápido, em que o mundo vive sozinho. Você é o técnico: joga uma carreira em sessões curtas, no calendário nacional, com zebras de verdade. A meta é rodar no navegador e instalado no PC, sem conta, sem servidor e sem internet.

É um projeto de hobby, feito em Rust, gratuito e de código aberto.

> **Estado atual: em desenvolvimento inicial.** Ainda não há interface gráfica nem jogo completo. O que existe é o motor, testado pela linha de comando com um pack fictício.

## Pilares

| Pilar | O que significa |
| --- | --- |
| **Rápido** | Uma temporada em minutos; ação comum a no máximo 2 cliques. |
| **Vivo** | O mundo segue acontecendo, com ou sem você. |
| **Aleatório e justo** | A seed define tudo. A força define a probabilidade, nunca o resultado. Sem roteiro e sem compensação artificial. |
| **Editável** | Clubes, jogadores e regras vêm de packs abertos. |
| **Infinito** | Décadas de carreira, sustentadas por aposentadorias e novos talentos. |

## O que já funciona

- Criação de um mundo a partir de um pack e de uma seed, com avanço dia a dia.
- Save e load (`.uaifoot`), autosave e log de replay para reproduzir erros.
- Jogadores com atributos, posições, familiaridade, características e potencial oculto.
- Árbitros, Leis do Jogo e VAR definidos como dados, com um conjunto de regras por competição ou amistoso.
- Partidas minuto a minuto, com cartões, lesões, substituições e W.O.
- A mesma sessão de referência com o mesmo hash no nativo (1 e várias threads) e em WebAssembly.

Limitações conhecidas desta fase: suspensões e lesões ainda não são cumpridas com o passar dos dias, a escalação é automática, os pesos do motor não estão calibrados e as competições ainda não existem.

## Como experimentar

Requer o Rust `1.100.1` (instalado automaticamente pelo `rust-toolchain.toml` com `rustup`).

```bash
# partida avulsa entre dois clubes do pack ficticio nacional (data/sample)
cargo run -p uaifoot-cli -- match --home palmerias-sp --away flamerengo-rj --seed 2027

# montar o pack, criar um save, simular 30 dias e conferir o replay
cargo run -p uaifoot-cli -- pack build data/sample -o target/sample.uaipack
cargo run -p uaifoot-cli -- new --pack target/sample.uaipack --seed 42 --out target/jogo.uaifoot
cargo run -p uaifoot-cli -- sim --save target/jogo.uaifoot --days 30
cargo run -p uaifoot-cli -- replay target/jogo.uaifoot
```

A linha de comando é só uma ferramenta de desenvolvimento (simulação, calibragem e validação de packs), não a interface do jogo.

## Jogar no celular sem internet

O jogo web se guarda no aparelho na primeira visita. Abra o endereço com internet e espere o aviso "Pronto para jogar sem internet"; daí em diante ele abre sem rede, pelo endereço ou pelo ícone instalado. No iPhone, o ícone da tela de início tem um armazenamento só dele: abra o jogo por ele uma vez com internet.

A carreira é gravada no aparelho assim que o técnico é criado e, depois, pelo autosave. Limpar os dados do site apaga os saves: exporte os importantes na tela Saves.

## Como está sendo feito

### Arquitetura

Workspace Cargo com um grafo de dependências fechado:

| Crate | Papel |
| --- | --- |
| `uaifoot-rules` | Tipos de regras: competições, Leis, jogadores. |
| `uaifoot-core` | Simulação determinística do mundo e das partidas. |
| `uaifoot-pack` | Leitura e validação de packs. |
| `uaifoot-save` | Formato de save e replay. |
| `uaifoot-engine` | Fachada usada pelos hosts. |
| `uaifoot-cli` | Linha de comando (`uaifoot`). |
| `data-builder` | Gerador de packs `.uaipack` (inclui importador da base do Brasfoot). |

A interface é o jogo em Bevy (`game/`, workspace próprio), no desktop e no navegador (wasm no GitHub Pages).

### Determinismo

Mesma seed e mesmos comandos precisam gerar o mesmo hash de save com 1 ou várias threads, no Windows, no Linux e no navegador. Por isso o core não usa ponto flutuante, relógio, `HashMap` nem estado compartilhado, e o `clippy.toml` e testes de arquitetura cobram essas regras.

### Processo

O desenvolvimento segue o método [BMad](https://github.com/bmad-code-org/BMAD-METHOD), com assistência de IA (Claude Code): ideia, PRD, arquitetura e épicos viram specs por story, e cada story passa por implementação, testes e revisão antes do commit. Os documentos ficam no repositório:

- Contrato do produto: [`_bmad-output/specs/spec-UaiFoot/`](_bmad-output/specs/spec-UaiFoot/)
- Arquitetura: [`_bmad-output/planning-artifacts/architecture/`](_bmad-output/planning-artifacts/architecture/)
- Specs das stories: [`_bmad-output/implementation-artifacts/`](_bmad-output/implementation-artifacts/)

Andamento: o épico 1 (mundo reproduzível pela seed) está concluído, e o épico 2 (partidas) tem 4 de 10 stories prontas.

### Verificação

O jeito mais simples é rodar o script, que mostra uma linha por portão e só os erros quando algo falha:

```bash
./scripts/gates.sh              # fmt, clippy e testes do workspace e de game/
./scripts/gates.sh --clean      # limpa target/ e game/target/ antes
./scripts/gates.sh --clean-only # só limpa
```

Antes de compilar, se `target/` e `game/target/` juntos passarem de `UAIFOOT_TARGET_MAX_GB` (padrão 25), o script limpa os dois: o Cargo nunca apaga os artefatos antigos, e as pastas de build chegaram a mais de 60 GB. Ele também desliga a compilação incremental, cujo cache crescia a cada rodada.

Os portões, um a um:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check   # cargo install cargo-deny --version 0.22.2 --locked
```

O CI roda esses portões em Linux e Windows e compara o hash da sessão de referência entre Linux, Windows, Chrome e Firefox.

## Resultado esperado

O **1.0.0** é o jogo completo, construído em marcos, cada um jogável e com critério próprio de pronto:

| Marco | Foco | Pronto quando |
| --- | --- | --- |
| **0.1** | Carreira, calendário nacional, seleções, interface | 10 temporadas sem erro; 2,8 a 3,3 gols por jogo; save idêntico entre threads e plataformas; jogável no navegador e no desktop |
| **0.2** | Mundo vivo | 20 temporadas com ligas estáveis e finanças sem quebradeira |
| **0.3** | Mercado | IA mantém elencos plausíveis; negociação completa |
| **0.4** | Meu clube | Estádio e patrocínio afetam caixa e público |
| **0.5** | Competições continentais | Libertadores, Sul-Americana, Recopa e Mundial de Clubes sem conflito de datas |
| **0.6** | Tela inicial e saves | Fluxo completo de Continuar, Carregar save e Novo jogo (com seleção de pack) no app |
| **0.7** | Editor e Importador Brasfoot (PC) | Editor de packs integrado ao app (criar/editar times, jogadores, escudos/camisas e competições); versão PC lê pasta do Brasfoot para importar base e saves (`sav/`) |
| **1.0.0** | Carreira de décadas e formato estável | Carreira longa estável; formato de save e pack congelados |
| **1.1.0** | Ligas estrangeiras, Campo 2D leve, leilão e peneiras | Seleção de países ativos + continentais globais, Campo 2D leve + Live Table, Modo Overhaul, rivalidades, leilão, peneiras, comparador, recordes, táticas portáveis, multi-idioma e migração `1.0.0 → 1.1.0` |

Ficam de fora: multiplayer, partida em 2D, conquistas, versão mobile, macOS nativo e monetização.

## Dados

O repositório contém apenas packs **fictícios**, usados em desenvolvimento e testes:

- `data/sample/`: o calendário nacional completo (242 clubes, 2027 em diante). Cada clube espelha um real na UF, nas cores e na divisão de 2027, com o nome misturado (Flamerengo, Palmerias, Coríntios Paulista); a lista fica em `crates/data-builder/src/clubes_ficticios.rs`, e jogadores e técnicos são inventados. É gerado, não se edita à mão: `cargo run -p data-builder -- sample`.
- `data/mini/`: um pack pequeno, escrito à mão (8 clubes), base dos testes e da calibragem.

Packs com dados reais ou importados ficam em `data/generated/` (ignorado pelo Git) e nunca são versionados aqui.

### Importando dados do Brasfoot

O `data-builder` lê diretamente a pasta de dados do Brasfoot (`teams/*.ban`, `conf_ligas_nacionais/*.cfg`, `conf_estadual/*.ces` e os PNGs em `teams/escudos`, `teams/escudosMini`, `teams/camisas*` e `selecoes/`) em Rust puro, sem precisar de JVM, e gera um `.uaipack` validado:

- Converte clubes, cores, uniformes, estádios (deduplicados), técnicos, seleções, competições nacionais e elencos (profissionais e juniores), sintetizando de forma determinística os 16 atributos, 12 posições, potencial, características e cotas mínimas de elenco do UaiFoot.
- Inclui opcionalmente os PNGs de escudos e camisas em `assets/escudos/<id>.png`, `assets/escudos-mini/<id>.png` e `assets/camisas/<id>-<1|2|3>.png` (validados pelo `uaifoot-pack`). Quando faltar escudo ou camisa 1/2 na pasta de origem, o `data-builder` gera automaticamente PNGs padrão determinísticos nas cores do clube (pode ser desativado com `--no-fallback-assets`).

```bash
# inspecionar uma pasta de dados do Brasfoot
cargo run --release -p data-builder -- inspect --input /caminho/para/brasfoot

# importar apenas o Brasil (com escudos, mini-escudos e camisas)
cargo run --release -p data-builder -- brasfoot \
  --input /caminho/para/brasfoot \
  --countries BRA \
  --name brasfoot-bra \
  --output data/generated/brasfoot-bra.uaipack

# importar todos os paises (omitindo mini-escudos para caber no teto de 256 MiB)
cargo run --release -p data-builder -- brasfoot \
  --input /caminho/para/brasfoot \
  --name brasfoot-full \
  --output data/generated/brasfoot-full.uaipack \
  --no-mini-escudos
```

Opções úteis de `data-builder brasfoot`: `--countries BRA,ARG,POR` (filtra por sigla), `--date AAAA-MM-DD`, `--no-assets` (apenas dados e cores em hex), `--no-mini-escudos` e `--dump-dir <DIR>` (grava também os arquivos desempacotados para inspeção).

## Licença

`MIT OR Apache-2.0`, conforme o `Cargo.toml`.

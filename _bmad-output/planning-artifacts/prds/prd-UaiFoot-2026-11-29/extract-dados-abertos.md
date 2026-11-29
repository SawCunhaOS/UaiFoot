# Extração para o PRD — Dados abertos

**Fonte:** `Docs/Prancheta — Como extrair os dados abertos.md` (29/11/2026, Samuel Gonçalves Cunha). "Prancheta" era o nome de trabalho anterior do UaiFoot.
**Escopo:** este é um resumo fiel do documento. Nada foi acrescentado. As citações entre aspas reproduzem o texto do autor.

---

## 1. Resumo da abordagem

- "Três fontes abertas cobrem o que o pack precisa; o resto o data-builder gera."
- O autor testou o openfootball e o transfermarkt-datasets clonando os repositórios. **O Wikidata não foi testado**, porque a rede do ambiente bloqueia o endpoint. As consultas "precisam ser rodadas uma vez no navegador antes de virar código".
- **Fluxo:** baixar as três fontes para um cache local → casar clubes e jogadores pelos IDs → completar o que falta → gerar o pack em JSON por clube → validar com o JSON Schema.
- Princípio: "Cada arquivo do pack 2027 tem uma origem definida […] Nada fica sem dono." Cada origem é uma de três: consulta, pesquisa já registrada no documento de dados, ou geração pelo data-builder.

## 2. Fontes de dados e para que servem

| Fonte | O que dá ao pack | Cobertura no Brasil | Licença | Acesso |
| --- | --- | --- | --- | --- |
| **Wikidata** | clubes, cores, estádio, cidade; jogadores com clube atual, número, posição, nacionalidade e nascimento; IDs de outras bases | "boa na Série A, irregular da B para baixo" | CC0 | SPARQL em query.wikidata.org |
| **openfootball/south-america** | calendário e resultados: Série A 2018–2026, Série B 2018–2025, Copa do Brasil 2025 | só partidas, sem jogadores | CC0 | `git clone`, arquivos Football.TXT |
| **transfermarkt-datasets** (dcaribou) | valor de mercado, contrato, pé, altura, e número e capitão nas escalações | só a Série A (código BRA1) | CC0 no repositório; os dados são raspados do Transfermarkt | download em DuckDB ou CSV |

### 2.1 Wikidata
- É "a base de clubes e jogadores". Regra: "**Não use ele para decidir quem está em qual divisão**". A lista de clubes de cada série vem da tabela de 2027 do documento de dados. O Wikidata só completa cada clube.
- Oito consultas planejadas, **nenhuma executada ainda**:
  1. ID de cada clube (feito uma vez e gravado numa tabela fixa)
  2. Dados do clube: cores, estádio, capacidade, cidade, técnico e fundação
  3. Elenco atual de cada clube
  4. Clubes de um estado, para os estaduais e a Copa do Brasil. Clubes fora das Séries A a D só precisam de nome, cidade, cores e estádio. O elenco deles é gerado.
  5. Seleções: as 211 da FIFA, sem elenco
  6. Nomes por país (prenome P735 e sobrenome P734), gravados com a contagem para sorteio com peso
  7. Árbitros brasileiros, só como inspiração
  8. Técnicos brasileiros sem clube (técnicos livres)
- Propriedades usadas:
  - P54 com P580/P582: clube do jogador
  - P1618: número
  - P413: posição
  - P569: nascimento
  - P1532, ou P27 com P298: país
  - P6364 com P465: cor e hex
  - P115 e P159/P131: estádio e cidade
  - P2446 / P7223: IDs do Transfermarkt

### 2.2 openfootball
- Clonado em 29/11/2026. O último commit era de 20/10/2026.
- Arquivos:
  - `2026_br1.txt`: Série A 2026, com 20 clubes e 380 jogos. Tem resultados até o último commit; o resto da tabela está sem placar.
  - `2018–2025_br1.txt`: Série A completa de cada ano
  - `2018–2025_br2.txt`: Série B de cada ano. A de 2026 "ainda não existe".
  - `2025_brcup.txt`: Copa do Brasil 2025, primeiras fases (92 jogos)
- Não tem Série C, Série D, estaduais nem jogadores.
- Serve para três coisas:
  - conferir os 20 clubes da Série A e da B
  - montar o histórico de campeões
  - "calibrar o motor (média de gols, mandante, empates) com jogos reais"

### 2.3 transfermarkt-datasets
- É "a única fonte aberta com valor de mercado, contrato e número de camisa por jogo", mas cobre só a Série A.
- No `config.yml`, o Brasil aparece só como `BRA1`. O `competitions.json` registra 20 clubes e 664 jogadores. Não há Série B nem Copa do Brasil.
- É atualizado toda semana.
- Tabelas que interessam: `players`, `clubs`, `game_lineups` e `player_valuations`. A última é opcional e dá a tendência de valor.

## 3. O que o produto precisa dos dados (capacidades)

Mapa do pack 2027, com a origem de cada arquivo:

| Arquivo | Conteúdo | Origem |
| --- | --- | --- |
| `ids/clubes.ron` (só no data-builder) | ID de cada clube nas três fontes | consulta 1, feita à mão uma vez |
| `clubes/<id>.json` — dados | nome, cidade, UF, fundação, cores, apelido | consultas 2 e 4; cores que faltarem vêm de uma tabela manual |
| `clubes/<id>.json` — elenco | número, posição, nascimento, nacionalidade | consulta 3 + Transfermarkt; vagas vazias recebem jogadores gerados |
| `clubes/<id>.json` — força, siglas, salário | atributos de jogo | gerado |
| `clubes/<id>.json` — juniores | 7 por clube | gerado, com nomes de `nomes/br.txt` |
| `clubes/<id>.json` — técnico | nome real; atributos e reputação | consulta 2 + gerado. A reputação vem da divisão e dos clubes que dirigiu. |
| `estadios.json` | nome, cidade, capacidade, clubes que usam | consultas 2 e 4 + Transfermarkt `clubs`. Capacidade que faltar é estimada pela divisão. |
| `selecoes/<FIFA>.json` | 211 seleções: código, confederação, cores, técnico | consulta 5 + documento de dados. Não há elenco: "a convocação sai dos jogadores do mundo". |
| `rankings/selecoes.ron` | pontuação inicial (Elo) | documento de dados (pesquisa) |
| `rankings/cbf.ron` | ranking de clubes da CBF | documento de dados. Falta a lista completa dos 235 clubes. |
| `rankings/tecnicos.ron` | ranking inicial de técnicos | gerado pela reputação |
| `jogadores-livres.json` | cerca de 300 sem clube | gerado, com força de Série C e D e idades variadas |
| `tecnicos-livres.json` | técnicos sem clube | consulta 8 + gerado, até cerca de 40 |
| `arbitros.json` | quadro de árbitros | gerado; a consulta 7 é só inspiração |
| `nomes/<pais>.txt` | prenomes e sobrenomes com peso | consulta 6, um par de arquivos por país |
| `patrocinadores.json` | empresas e contratos | gerado, com "marcas fictícias, nunca reais" |
| `financas.ron` | premiações, faixas de salário e de orçamento | documento de dados + estimativa. O orçamento é ajustado pelo valor do elenco no Transfermarkt, quando houver. |
| `regras/*.ron` | regras da CBF, FIFA e IFAB 2026/27 | escrito à mão |
| `competicoes/*.ron` | formatos de todas as competições | escrito à mão |
| `calendario-2027.ron` | datas de 2027 | escrito à mão |
| `historico.ron` | campeões anteriores (galeria de troféus) | openfootball (A e B desde 2018) + pesquisa; anos anteriores à mão |

**O que nenhuma fonte tem e o data-builder gera:** força, características (siglas), salário, juniores e o elenco dos clubes com menos de 23 jogadores conhecidos.

### 3.1 Como juntar as fontes
- Cada clube tem uma linha numa tabela de IDs mantida à mão (`ids/clubes.ron`). Ela guarda: id de texto, Wikidata, Transfermarkt, nomes no openfootball, série e UF.
- Os nomes do openfootball são curtos e próprios do projeto ("CA Mineiro", "SE Palmeiras"). Por isso entram na tabela de apelidos.
- **Ordem de casamento de jogadores:**
  1. Mesmo ID do Transfermarkt: o P2446 do Wikidata igual ao `player_id`.
  2. Mesmo nome normalizado (sem acento, minúsculas) e mesma data de nascimento.
  3. Mesmo nome no mesmo clube. Se houver dois, o caso vai para `conflitos.csv` e **não entra no pack**.
- **Precedência por campo:**

  | Campo | 1ª fonte | Se faltar |
  | --- | --- | --- |
  | nome | Wikidata (rótulo pt) | Transfermarkt |
  | nascimento, nacionalidade | Wikidata | Transfermarkt |
  | posição | Transfermarkt `sub_position` | Wikidata P413; senão é gerada |
  | número | Transfermarkt `game_lineups` | Wikidata P1618; senão regra por posição (1, 2, 3, 4, 6, 5, 8, 10, 7, 9, 11) |
  | capitão | Transfermarkt `team_captain` | "o mais velho com mais jogos" |
  | contrato | Transfermarkt | gerado (1 a 4 anos) |
  | valor de mercado | Transfermarkt | estimado pela força |
  | cores do clube | Wikidata P6364 + P465 | tabela manual |
  | estádio e capacidade | Transfermarkt `clubs` | Wikidata P115; capacidade manual |
  | quem joga cada série | documento de dados 2027 | — |

- **Rastreabilidade:** toda entrada que vier de mais de uma fonte guarda a origem no campo `fonte` do JSON. Isso "permite ver no editor do jogo por que um dado está como está".

### 3.2 O que gerar (regras propostas)
- Tudo é gerado com uma **semente fixa por pack (`2027`)**, para que rodar de novo gere o mesmo pack. Os valores são "o ponto de partida proposto; a calibragem final vem depois de simular algumas temporadas".
- **Força (1–100), com valor de mercado (Série A).** Escala logarítmica entre estes pontos:

  | Valor de mercado | Força |
  | --- | --- |
  | € 30 mi ou mais | 86 |
  | € 10 mi | 80 |
  | € 4 mi | 75 |
  | € 1,5 mi | 70 |
  | € 600 mil | 65 |
  | € 250 mil | 60 |
  | menos de € 100 mil | 55 |

- **Força sem valor de mercado.** Parte da faixa da divisão e da ordem do jogador no elenco:
  - Faixas: Série B 60–72, C 55–66, D 50–61.
  - Bônus: +1 a cada 10 jogos pela seleção, até +4.
  - Ajuste por idade: até 20 anos −3; 21–23 −1; 31–33 −1; 34 ou mais −3.
- **Características (duas siglas por posição):**
  - Goleiro: Ref, Col, Sai, Pên
  - Zagueiro: Des, Mar, Cab, Vel. Com 1,88 m ou mais, Cab é garantida.
  - Lateral: Cru, Vel, Mar, Des
  - Volante: Des, Mar, Pas, Res
  - Meia: Pas, Arm, Dri, Res
  - Ponta: Vel, Dri, Cru, Fin
  - Centroavante: Fin, Cab, Vel, Dri. Com 1,85 m ou mais, Cab é garantida.
- **Contrato:** a data do Transfermarkt. Sem ela, de 1 a 4 anos a partir de 2027, mais curto para quem tem 32 anos ou mais.
- **Salário mensal:** proporcional à força, dentro da faixa da divisão definida em `financas.ron`.
- **Elenco mínimo:**
  - Pelo menos 23 profissionais por clube: 3 goleiros, 8 defensores, 7 meias e 5 atacantes.
  - Vaga sem jogador real recebe um jogador gerado: nome de `nomes/br.txt`, força no piso da faixa da divisão e o primeiro número livre da posição.
  - 7 juniores por clube, com 16 a 19 anos e força 44 a 60.
- **Árbitros:** cerca de 60 nomes fictícios, com rigor e tendência a cartão sorteados.

## 4. Licenças e restrições legais

- **Princípio:** "O repositório só publica código e regras; cada pessoa gera o pack na própria máquina. Assim, só dados de domínio público têm chance de aparecer no GitHub."

| Fonte | Licença | Pode ir para o repositório? |
| --- | --- | --- |
| Wikidata | CC0 | "sim, mas não é preciso" |
| openfootball | CC0 | sim |
| transfermarkt-datasets | arquivo CC0 no repositório, mas os dados são raspados do Transfermarkt; "a página não trata dos termos do site" | **não**: só cache local, e "o jogo funciona sem ele" |
| Wikipédia (se usada para completar elencos) | CC BY-SA | não |
| BID da CBF | sem licença aberta | não; serve só para consulta manual ao conferir um caso |

- **Nada do Transfermarkt vai para o repositório.** Vai só para o pack gerado na máquina de quem roda.
- **Escudos e fotos:** "nunca baixar". Escudo e uniforme são gerados a partir das cores.
- **Nomes reais:**
  - Jogadores reais, incluindo estrangeiros vindos do Wikidata ou do Transfermarkt, mantêm o nome real.
  - Jogadores gerados usam nomes fictícios do país ("como já decidido").
  - Técnicos usam o nome real.
  - Árbitros são fictícios.
  - Patrocinadores são marcas fictícias, "nunca reais".
- **Atribuição:** o documento não traz requisito explícito de atribuição. Todas as fontes usadas no repositório são CC0.
- **LGPD / direito de imagem:** o documento **não menciona LGPD**. Sobre imagem, a única regra é não baixar escudos nem fotos.

## 5. Processo de extração e atualização

- Cada fonte é baixada **uma vez** para `.cache/`. As etapas seguintes rodam só sobre o cache, sem rede, "e sempre geram o mesmo pack".
- **Wikidata:**
  - A consulta 1 (IDs) é feita no navegador, uma vez por clube, "e nunca dentro do data-builder", porque busca por rótulo é lenta.
  - As demais são feitas em lotes. Na segunda execução, "não consulta nada".
- **openfootball:** `git clone --depth 1`.
- **Transfermarkt:**
  - É um passo **opcional**, que a pessoa escolhe rodar.
  - Sem ele, a força da Série A cai na regra por divisão e o contrato é gerado.
- **Cadência:**
  - O transfermarkt-datasets é atualizado toda semana.
  - O pack é anual: pack 2027, com semente `2027` e `--ano 2027`.
  - O documento não define cadência de re-extração além disso.
- **Validação:** cada JSON gerado é validado contra o JSON Schema do pack. O comando `relatorio` gera o `conflitos.csv` e a cobertura por clube, que é a "porcentagem de jogadores reais por clube".

## 6. Qualidade dos dados

- **Cobertura desigual:**
  - Série A quase completa.
  - Série B com lacunas.
  - Séries C e D e estaduais menores vão depender de jogadores gerados.
- **Dado velho no Wikidata:** "quem saiu e ninguém registrou continua aparecendo" quando falta a data de fim (P582).
  - Na Série A, confirmar o clube atual no transfermarkt-datasets.
  - Nas outras séries, descartar jogadores nascidos antes de 1986 sem jogo recente e jogadores que aparecem em dois clubes ao mesmo tempo.
- **Seleções:**
  - As femininas também têm código FIFA. Exemplo: a da Irlanda do Norte é Q23905105 e Q6979593 ao mesmo tempo. Precisam ser filtradas.
  - Seleções regionais sem P3441 (como o País Basco) já saem ao exigir o código FIFA.
  - "Confira o total: devem sobrar 211".
- **Árbitros:** a lista "vai sair incompleta e com gente aposentada", e não há fonte aberta do quadro atual da CBF.
- **Posição no Transfermarkt:** `position` traz só 4 valores. A posição fina vem de `sub_position`.
- **Ambiguidade de nomes:** casos ambíguos vão para `conflitos.csv` e ficam fora do pack.
- **Determinismo:** semente fixa e saída sempre na mesma ordem.

## 7. Decisões

- Três fontes abertas: Wikidata, openfootball e transfermarkt-datasets. O resto é gerado.
- A divisão de cada clube vem do documento de dados 2027, não do Wikidata.
- O repositório tem só código, a tabela de IDs e as regras. O pack é gerado localmente.
- O Transfermarkt é opcional, fica só em cache local e nunca vai para o repositório.
- Escudos e fotos nunca são baixados. Escudo e uniforme são gerados das cores.
- Patrocinadores e árbitros são fictícios. Jogadores e técnicos reais mantêm o nome real. Jogadores gerados têm nomes fictícios do país.
- As seleções não têm elenco: a convocação sai dos jogadores do mundo.
- A geração é determinística, com semente fixa por pack.
- O campo `fonte` registra a proveniência de cada dado.
- Clubes ambíguos ou em conflito ficam fora do pack.

## 8. Alternativas rejeitadas

- **Wikidata para definir a divisão de cada clube:** rejeitado.
- **Busca por rótulo dentro do data-builder:** rejeitada por ser lenta. É feita uma vez, no navegador.
- **Arquivo DuckDB e crate `duckdb`:** trocados pela leitura dos CSV compactados, porque o crate "compila o DuckDB inteiro em C++ e deixa o build bem mais lento".
- **Wikidata como fonte do quadro de árbitros:** rejeitado. Serve "só como inspiração de nomes"; o quadro é gerado.
- **Marcas reais de patrocinadores:** rejeitadas.
- **Wikipédia (CC BY-SA) e BID da CBF no repositório:** não podem ir para o repositório.
- **Escudos e fotos reais:** rejeitados.

## 9. Questões em aberto e pendências

- As oito consultas SPARQL **não foram executadas**. É preciso rodar cada uma no navegador e conferir os primeiros resultados.
- O ID da ocupação "técnico de futebol" (Q628099) **não foi conferido**.
- **Próximo passo:** rodar as consultas, começando pelos 20 clubes da Série A 2027, e preencher `ids/clubes.ron` para "medir a cobertura real antes de escrever o código".
- A calibragem final de força, salário e demais regras depende de simular algumas temporadas.
- **Ainda faltam para fechar o pack** (listados no documento de dados):
  - os três últimos rebaixados da Série A (jogo de 2/12)
  - o campeão da Copa do Brasil (final de 6/12)
  - o 12º clube da Copa Sul-Sudeste
  - os estaduais de AP, MT, MS e RN
  - a lista completa do ranking da CBF (235 clubes)
  - os limites do SSF
- A Série B 2026 ainda não existe no openfootball.
- Não está claro se a Wikipédia será usada para completar elencos ("se usada").

---

## Detalhes técnicos

- **Linguagem:** Rust. O `data-builder` é um crate do workspace.
- **Comandos:**
  ```bash
  cargo run -p data-builder -- fetch wikidata        # lotes de 30 clubes, User-Agent próprio
  cargo run -p data-builder -- fetch openfootball    # git clone --depth 1
  cargo run -p data-builder -- fetch transfermarkt   # players, clubs, game_lineups (.csv.gz)
  cargo run -p data-builder -- build --ano 2027 --saida data/brasil-2027
  cargo run -p data-builder -- relatorio             # conflitos.csv e cobertura por clube
  ```
- **Módulos:**
  - `main.rs`: clap
  - `fetch/wikidata.rs`: SPARQL, lotes, Retry-After, cache JSON
  - `fetch/openfootball.rs`: clone + parser Football.TXT
  - `fetch/transfermarkt.rs`: CSV
  - `ids.rs`
  - `merge.rs`: casamento de jogadores e campo `fonte`
  - `generate.rs`
  - `write.rs`: JSON + validação pelo JSON Schema
- **Crates:**
  - `reqwest` (blocking, rustls)
  - `serde`, `serde_json`, `ron`
  - `csv` + `flate2`
  - `deunicode`
  - `rand_chacha` (semente fixa)
  - `jsonschema`
  - `clap`
- **Determinismo:**
  - O `clippy.toml` do workspace proíbe `HashMap`. São usados `BTreeMap` por ID, o que deixa a saída sempre na mesma ordem.
  - A consulta SQL do Transfermarkt vira três leituras de CSV e dois `BTreeMap`.
- **Regras do endpoint do Wikidata:**
  - Prazo fixo de 60 s por consulta.
  - Por cliente (User-Agent + IP): 60 s de processamento por minuto e no máximo 30 consultas com erro por minuto.
  - User-Agent que identifique o projeto: `prancheta-data-builder/0.1 (github.com/<usuário>/prancheta)`.
  - Lotes de até 30 clubes no `VALUES`, com 1 s de espera entre lotes. Respeitar o `Retry-After` quando vier 429.
  - Cache em `.cache/wikidata/<lote>.json`.
  - A consulta de nomes do Brasil pode passar de 60 s. Se passar, o ano mínimo sobe de 1985 para 1995.
- **openfootball (Football.TXT):** o parser "cabe em uma função":
  - linha com `▪` abre uma rodada;
  - linha com dia da semana muda a data;
  - linha com `v` é um jogo, com hora opcional no começo e placar final e de intervalo opcionais no fim.
- **Transfermarkt:**
  - Download único: `.cache/tm/transfermarkt.duckdb`, de `pub-e682421888d945d684bcae8890b0ec20.r2.dev`, ou os `.csv.gz`.
  - Consulta SQL com `ROW_NUMBER()` sobre `game_lineups` para pegar o número e o capitão mais recentes, filtrando `current_club_domestic_competition_id = 'BRA1'`.
  - `sub_position` é mapeada para ZAG, LE, VOL etc.
- **Formatos:** o pack sai em JSON por clube; regras, rankings e calendário em RON.
- **`.gitignore`:** `.cache/`, `data/*-gerado/` e qualquer arquivo baixado.
- **Pipeline:** "3 fontes, 4 etapas". O diagrama está embutido no original e não foi reproduzido.

# Prancheta — Como extrair os dados abertos

Nov 29, 2026 · @Samuel Gonçalves Cunha

## Resumo

Três fontes abertas cobrem o que o pack precisa; o resto o data-builder gera. Testei o openfootball e o transfermarkt-datasets clonando os repositórios; o Wikidata não pôde ser testado daqui (a rede deste ambiente bloqueia o endpoint), então as consultas dele precisam ser rodadas uma vez no navegador antes de virar código.

| Fonte | O que dá ao pack | Cobertura no Brasil | Licença | Como acessar |
| --- | --- | --- | --- | --- |
| [Wikidata](https://www.wikidata.org/wiki/Wikidata:Data_access) | clubes, cores, estádio, cidade; jogadores com clube atual, número, posição, nacionalidade, nascimento; IDs de outras bases | boa na Série A, irregular da B para baixo | CC0 | SPARQL em query.wikidata.org |
| [openfootball/south-america](https://github.com/openfootball/south-america) | calendário e resultados (Série A 2018–2026, Série B 2018–2025, Copa do Brasil 2025) | só partidas, sem jogadores | CC0 | `git clone`, arquivos Football.TXT |
| [transfermarkt-datasets](https://github.com/dcaribou/transfermarkt-datasets) | valor de mercado, contrato, pé, altura, número e capitão nas escalações | só a Série A (código BRA1) | CC0 no repositório; dados raspados do Transfermarkt | download DuckDB ou CSV |

**O que nenhuma fonte tem e o data-builder gera:** força, características (siglas), salário, juniores e o elenco dos clubes com menos de 23 jogadores conhecidos.

**Fluxo:** baixar as três fontes para um cache local → casar clubes e jogadores pelos IDs → completar o que falta → gerar o pack em JSON por clube → validar com o JSON Schema.

## Tudo o que o pack precisa

Cada arquivo do pack 2027 tem uma origem definida: consulta (Wikidata, openfootball ou Transfermarkt), pesquisa já registrada no documento de dados, ou geração pelo data-builder. Nada fica sem dono.

| Arquivo do pack | Conteúdo | Origem | Como |
| --- | --- | --- | --- |
| `ids/clubes.ron` (só no data-builder) | ID de cada clube nas três fontes | consulta 1 | feito à mão, uma vez |
| `clubes/<id>.json` — dados do clube | nome, cidade, UF, fundação, cores, apelido | consultas 2 e 4 | automático; cores faltantes numa tabela manual |
| `clubes/<id>.json` — elenco | jogadores com número, posição, nascimento, nacionalidade | consulta 3 + Transfermarkt | automático; vagas completadas com jogadores gerados |
| `clubes/<id>.json` — força, siglas, salário | atributos de jogo | gerado | regras da seção “O que gerar” |
| `clubes/<id>.json` — juniores | 7 por clube | gerado | nomes de `nomes/br.txt` |
| `clubes/<id>.json` — técnico | nome real; atributos e reputação | consulta 2 + gerado | reputação pela divisão e pelos clubes que dirigiu |
| `estadios.json` | nome, cidade, capacidade, clubes que usam | consultas 2 e 4 + Transfermarkt `clubs` | capacidade faltante: estimada pela divisão |
| `selecoes/<FIFA>.json` | 211 seleções: código, confederação, cores, técnico | consulta 5 + documento de dados | sem elenco: a convocação sai dos jogadores do mundo |
| `rankings/selecoes.ron` | pontuação inicial (Elo) | documento de dados | pesquisa |
| `rankings/cbf.ron` | ranking de clubes da CBF | documento de dados | pesquisa; falta a lista completa dos 235 clubes |
| `rankings/tecnicos.ron` | ranking inicial de técnicos | gerado | pela reputação |
| `jogadores-livres.json` | cerca de 300 sem clube | gerado | força de Série C e D, idades variadas |
| `tecnicos-livres.json` | técnicos sem clube | consulta 8 + gerado | completa até cerca de 40 |
| `arbitros.json` | quadro de árbitros | gerado | consulta 7 só como inspiração |
| `nomes/<pais>.txt` | prenomes e sobrenomes com peso | consulta 6 | um par de arquivos por país |
| `patrocinadores.json` | empresas e contratos | gerado | marcas fictícias, nunca reais |
| `financas.ron` | premiações, faixas de salário e de orçamento | documento de dados + estimativa | orçamento ajustado pelo valor do elenco no Transfermarkt, quando houver |
| `regras/*.ron` | CBF, FIFA, IFAB 2026/27 | documento de dados | escrito à mão |
| `competicoes/*.ron` | formatos de todas as competições | documento de dados | escrito à mão |
| `calendario-2027.ron` | datas de 2027 | documento de dados | escrito à mão |
| `historico.ron` | campeões anteriores (galeria de troféus) | openfootball (A e B desde 2018) + pesquisa | anos anteriores à mão |

**Ainda faltam para fechar o pack** (já listados no documento de dados): os três últimos rebaixados da Série A (jogo de 2/12), o campeão da Copa do Brasil (final de 6/12), o 12º clube da Copa Sul-Sudeste, os estaduais de AP, MT, MS e RN, a lista completa do ranking da CBF e os limites do SSF.

## Wikidata

O Wikidata é a base de clubes e jogadores. Não use ele para decidir quem está em qual divisão: a lista de clubes de cada série vem da tabela de 2027 do documento de dados, e o Wikidata só completa cada clube. As oito consultas abaixo não foram executadas daqui; rode cada uma em [query.wikidata.org](https://query.wikidata.org) e confira os primeiros resultados antes de passá-las ao data-builder.

**Propriedades usadas**

| Propriedade | O que é | Vai para |
| --- | --- | --- |
| P54 + qualificadores P580/P582 | clube do jogador, com início e fim | elenco atual (sem P582 = ainda no clube) |
| P1618 (qualificador em P54) | número da camisa | `num` |
| P413 | posição | `pos` (mapeada para GOL, ZAG, LD…) |
| P569 | data de nascimento | idade |
| P1532, ou P27 + P298 | país no esporte, ou cidadania + código ISO | bandeira |
| P6364 + P465 | cor oficial + código hex da cor | uniforme e escudo |
| P115, P159/P131 | estádio, sede ou cidade | estádio e UF |
| P2446 / P7223 | ID do Transfermarkt do jogador / do clube | junta com o transfermarkt-datasets |

**1. Achar o ID de cada clube (uma vez só, vira tabela fixa)**

```sparql
SELECT ?club ?clubLabel ?tmId WHERE {
  ?club wdt:P31/wdt:P279* wd:Q476028 ;   # clube de futebol
        wdt:P17 wd:Q155 ;                # Brasil
        rdfs:label ?l .
  FILTER(LANG(?l) = "pt" && CONTAINS(LCASE(?l), "mirassol"))
  OPTIONAL { ?club wdt:P7223 ?tmId . }
  SERVICE wikibase:label { bd:serviceParam wikibase:language "pt,en". }
}
```

Troque o nome no `CONTAINS` para cada clube e grave o resultado em `data/ids/clubes.ron`. Busca por rótulo é lenta: faça isso no navegador, uma vez por clube, e nunca dentro do data-builder.

**2. Clube: cores, estádio, capacidade, cidade, técnico e fundação**

```sparql
SELECT ?club ?clubLabel ?apelido ?fundacao ?venue ?venueLabel ?capacidade
       ?cityLabel ?ufLabel ?hex ?tecnico ?tecnicoLabel WHERE {
  VALUES ?club { wd:Q_CLUBE_1 wd:Q_CLUBE_2 }    # até ~30 por consulta
  OPTIONAL { ?club wdt:P1449 ?apelido . FILTER(LANG(?apelido) = "pt") }
  OPTIONAL { ?club wdt:P571 ?fundacao . }
  OPTIONAL { ?club wdt:P115 ?venue .
             OPTIONAL { ?venue wdt:P1083 ?capacidade . } }
  OPTIONAL { ?club wdt:P159|wdt:P131 ?city .
             OPTIONAL { ?city wdt:P131* ?uf . ?uf wdt:P31 wd:Q485258 . } }  # estado do Brasil
  OPTIONAL { ?club wdt:P6364 ?color . ?color wdt:P465 ?hex . }
  OPTIONAL { ?club p:P286 ?t . ?t ps:P286 ?tecnico .
             FILTER NOT EXISTS { ?t pq:P582 ?fimT . } }
  SERVICE wikibase:label { bd:serviceParam wikibase:language "pt,en". }
}
```

O estádio vira uma entrada em `estadios.json` (dois clubes podem dividir o mesmo); o técnico atual vira a ficha de técnico do clube, com atributos gerados. Se vier mais de uma cor, a primeira é a principal e a segunda, a do segundo uniforme.

**3. Elenco atual de cada clube**

```sparql
SELECT ?club ?player ?playerLabel ?num ?posLabel ?birth ?pais ?tm WHERE {
  VALUES ?club { wd:Q_CLUBE_1 wd:Q_CLUBE_2 }
  ?player p:P54 ?st .
  ?st ps:P54 ?club .
  FILTER NOT EXISTS { ?st pq:P582 ?fim . }
  OPTIONAL { ?st pq:P1618 ?num . }
  OPTIONAL { ?player wdt:P413 ?pos . }
  OPTIONAL { ?player wdt:P569 ?birth . }
  OPTIONAL { ?player wdt:P1532|wdt:P27 ?c . ?c wdt:P298 ?pais . }
  OPTIONAL { ?player wdt:P2446 ?tm . }
  SERVICE wikibase:label { bd:serviceParam wikibase:language "pt,en". }
}
```

Cuidado com o “sem data de fim”: quem saiu e ninguém registrou continua aparecendo. Para a Série A, confirme pelo clube atual no transfermarkt-datasets; nas outras séries, descarte jogadores nascidos antes de 1986 sem jogo recente e jogadores que aparecem em dois clubes ao mesmo tempo.

**4. Clubes de um estado (estaduais e Copa do Brasil)**

Os clubes que não estão nas Séries A a D só precisam de nome, cidade, cores e estádio; o elenco deles é gerado. A lista de quem disputa cada estadual vem do documento de dados, e esta consulta só acha os IDs e as cores de uma vez por estado:

```sparql
SELECT ?club ?clubLabel ?cityLabel ?hex ?venueLabel WHERE {
  ?club wdt:P31/wdt:P279* wd:Q476028 ;
        wdt:P17 wd:Q155 ;
        wdt:P131* wd:Q_DO_ESTADO .              # ex.: o item do Amapá
  FILTER NOT EXISTS { ?club wdt:P576 ?extinto . }   # descarta clubes extintos
  OPTIONAL { ?club wdt:P131 ?city . }
  OPTIONAL { ?club wdt:P6364 ?c . ?c wdt:P465 ?hex . }
  OPTIONAL { ?club wdt:P115 ?venue . }
  SERVICE wikibase:label { bd:serviceParam wikibase:language "pt,en". }
}
```

**5. Seleções (211 da FIFA, sem elenco)**

```sparql
SELECT ?team ?teamLabel ?fifa ?hex ?tecnicoLabel WHERE {
  ?team wdt:P31 wd:Q6979593 ;                   # seleção nacional de futebol
        wdt:P3441 ?fifa .                       # código FIFA de 3 letras
  FILTER NOT EXISTS { ?team wdt:P31 wd:Q23905105 . }  # tira as femininas
  OPTIONAL { ?team wdt:P6364 ?c . ?c wdt:P465 ?hex . }
  OPTIONAL { ?team p:P286 ?t . ?t ps:P286 ?tecnico .
             FILTER NOT EXISTS { ?t pq:P582 ?fim . } }
  SERVICE wikibase:label { bd:serviceParam wikibase:language "pt,en". }
}
```

O filtro existe porque as seleções femininas também têm código FIFA: a da Irlanda do Norte, por exemplo, é Q23905105 e Q6979593 ao mesmo tempo, com P3441 = NIR ([registro](https://wikidp.org/Q649464)). Seleções regionais também são Q6979593, mas a do País Basco não tem P3441 ([registro](https://wikidp.org/Q738846)), então exigir o código FIFA já as tira. Confira o total: devem sobrar 211, uma por membro da FIFA, com os mesmos códigos da lista do documento de dados.

**6. Nomes por país (para `nomes/<pais>.txt`)**

Os jogadores gerados precisam de nomes plausíveis de cada país. Rode duas vezes por país, uma com P735 (prenome) e outra com P734 (sobrenome):

```sparql
SELECT ?nome ?nomeLabel (COUNT(?p) AS ?n) WHERE {
  ?p wdt:P106 wd:Q937857 ;          # futebolista
     wdt:P27 wd:Q_DO_PAIS ;         # ex.: Argentina
     wdt:P569 ?nasc ;
     wdt:P735 ?nome .               # P734 para sobrenome
  FILTER(YEAR(?nasc) >= 1985)
  SERVICE wikibase:label { bd:serviceParam wikibase:language "pt,es,en". }
}
GROUP BY ?nome ?nomeLabel
ORDER BY DESC(?n)
LIMIT 300
```

Para o Brasil a consulta pode passar dos 60 segundos; se passar, aumente o ano mínimo para 1995. Grave nome e contagem: o gerador sorteia com peso pela contagem.

**7. Árbitros brasileiros**

```sparql
SELECT ?arb ?arbLabel ?nasc WHERE {
  ?arb wdt:P106 wd:Q859528 ;        # árbitro de futebol
       wdt:P27 wd:Q155 .
  OPTIONAL { ?arb wdt:P569 ?nasc . }
  FILTER(!BOUND(?nasc) || YEAR(?nasc) >= 1975)
  SERVICE wikibase:label { bd:serviceParam wikibase:language "pt,en". }
}
```

No Wikidata, árbitro é a ocupação Q859528 ([exemplo](https://wikidp.org/Q45795)). A lista vai sair incompleta e com gente aposentada, e não há fonte aberta do quadro atual da CBF. Recomendo usar só como inspiração de nomes e gerar o quadro de árbitros: cerca de 60 nomes fictícios, com rigor e tendência a cartão sorteados.

**8. Técnicos brasileiros sem clube (técnicos livres)**

```sparql
SELECT ?tec ?tecLabel ?nasc (MAX(?fim) AS ?ultimoTrabalho) WHERE {
  ?tec wdt:P106 wd:Q628099 ;        # técnico de futebol (confira o ID)
       wdt:P27 wd:Q155 ;
       wdt:P569 ?nasc .
  FILTER(YEAR(?nasc) >= 1955)
  ?clube p:P286 ?s . ?s ps:P286 ?tec ; pq:P582 ?fim .
  FILTER NOT EXISTS { ?outro p:P286 ?s2 . ?s2 ps:P286 ?tec .
                      FILTER NOT EXISTS { ?s2 pq:P582 ?f2 . } }
  SERVICE wikibase:label { bd:serviceParam wikibase:language "pt,en". }
}
GROUP BY ?tec ?tecLabel ?nasc
HAVING (YEAR(MAX(?fim)) >= 2023)
```

Quem treinou algum clube desde 2023 e hoje não tem clube vira técnico livre, com reputação calculada pelos clubes que dirigiu. O ID da ocupação “técnico de futebol” não foi conferido; ache-o pela busca do Wikidata antes de rodar.

**Regras do endpoint**

- Cada consulta tem um prazo fixo de 60 segundos, na interface e no endpoint ([manual do SPARQL](https://en.wikibooks.org/wiki/SPARQL/Printable_version)).
- Por cliente (User-Agent + IP): 60 segundos de processamento por minuto e no máximo 30 consultas com erro por minuto ([WikidataR](https://www.rdocumentation.org/packages/WikidataR/versions/2.3.3/topics/query_wikidata)).
- Envie um User-Agent que identifique o projeto, como pede a [política de acesso](https://www.wikidata.org/wiki/Wikidata:Data_access): `prancheta-data-builder/0.1 (github.com/<usuário>/prancheta)`.
- Mande os clubes em lotes de até 30 no `VALUES`, espere 1 segundo entre lotes e respeite o `Retry-After` quando vier 429.
- Grave cada resposta em `.cache/wikidata/<lote>.json`. A segunda execução não consulta nada.

## openfootball

O repositório [openfootball/south-america](https://github.com/openfootball/south-america) tem os jogos do Brasil em texto puro, em domínio público (CC0). Clonei em 29/11/2026; o último commit era de 20/10/2026.

| Arquivo em `brazil/` | Conteúdo |
| --- | --- |
| `2026_br1.txt` | Série A 2026: 20 clubes, 380 jogos, resultados até o último commit e o resto da tabela sem placar |
| `2018_br1.txt` a `2025_br1.txt` | Série A completa de cada ano |
| `2018_br2.txt` a `2025_br2.txt` | Série B de cada ano (2026 ainda não existe) |
| `2025_brcup.txt` | Copa do Brasil 2025, primeiras fases (92 jogos) |

Não há Série C, Série D, estaduais nem jogadores. Use o openfootball para três coisas: conferir os 20 clubes da Série A e da B, montar o histórico de campeões e calibrar o motor (média de gols, mandante, empates) com jogos reais.

**Como baixar**

```bash
git clone --depth 1 https://github.com/openfootball/south-america.git .cache/openfootball
```

**Formato (Football.TXT)** — trecho real do `2026_br1.txt`:

```text
= Brasileiro Série A 2026

# Date       Wed Jan 28 - Wed Dec 2 2026 (308d)
# Teams      20
# Matches    380

▪ Matchday 1
  Wed Jan 28 2026
    19:00  CA Mineiro              v SE Palmeiras             2-2 (1-1)
           Coritiba FBC            v RB Bragantino            0-1 (0-0)
```

O parser em Rust cabe em uma função: linha com `▪` abre uma rodada; linha com dia da semana muda a data; linha com `v` é um jogo, com hora opcional no começo e placar final e de intervalo opcionais no fim. Os nomes são curtos e próprios do projeto (“CA Mineiro”, “SE Palmeiras”), então cada um entra na tabela de apelidos da seção “Como juntar as fontes”.

## transfermarkt-datasets

O [transfermarkt-datasets](https://github.com/dcaribou/transfermarkt-datasets) é a única fonte aberta com valor de mercado, contrato e número de camisa por jogo, mas cobre só a Série A. No `config.yml` do repositório o Brasil aparece apenas como `BRA1  # Brazil - Serie A`, e o `competitions.json` registra 20 clubes e 664 jogadores; não há Série B nem Copa do Brasil.

**Como baixar** (um arquivo, atualizado toda semana):

```bash
curl -L -o .cache/tm/transfermarkt.duckdb \
  https://pub-e682421888d945d684bcae8890b0ec20.r2.dev/data/transfermarkt-datasets.duckdb
```

**Tabelas que interessam**

| Tabela | Colunas usadas | Vai para |
| --- | --- | --- |
| `players` | `player_id`, `name`, `date_of_birth`, `position`, `sub_position`, `foot`, `height_in_cm`, `country_of_citizenship`, `market_value_in_eur`, `contract_expiration_date`, `international_caps`, `current_club_id`, `current_club_domestic_competition_id` | força, contrato, nacionalidade |
| `clubs` | `club_id`, `name`, `stadium_name`, `stadium_seats`, `coach_name`, `squad_size` | estádio, capacidade, técnico |
| `game_lineups` | `player_id`, `club_id`, `date`, `number`, `team_captain`, `type` | número da camisa e capitão (da escalação mais recente) |
| `player_valuations` | `player_id`, `date`, `market_value_in_eur` | tendência de valor (opcional) |

**Elenco da Série A com o número mais recente**

```sql
WITH ultimo AS (
  SELECT player_id, number, team_captain,
         ROW_NUMBER() OVER (PARTITION BY player_id ORDER BY date DESC) AS rn
  FROM game_lineups
)
SELECT p.player_id, p.name, p.date_of_birth, p.position, p.sub_position,
       p.foot, p.height_in_cm, p.country_of_citizenship,
       p.market_value_in_eur, p.contract_expiration_date,
       c.club_id, c.name AS clube, u.number, u.team_captain
FROM players p
JOIN clubs c ON c.club_id = p.current_club_id
LEFT JOIN ultimo u ON u.player_id = p.player_id AND u.rn = 1
WHERE p.current_club_domestic_competition_id = 'BRA1'
ORDER BY c.name, u.number;
```

No Rust, o data-builder lê o arquivo com o crate `duckdb` e roda essa consulta; nada do Transfermarkt vai para o repositório, só para o pack gerado na máquina de quem roda.

**Mapear a posição:** `position` traz só quatro valores (Attack, Defender, Midfield, Goalkeeper); a posição fina vem de `sub_position` (por exemplo Centre-Back, Left-Back, Defensive Midfield), mapeada para ZAG, LE, VOL e assim por diante.

## Como juntar as fontes

Cada clube ganha uma linha numa tabela de IDs mantida à mão; jogadores se casam sozinhos pelos IDs que o próprio Wikidata guarda. O texto do pack continua usando o ID de texto (`mirassol`), e a tabela abaixo só existe no data-builder.

```ron
// data-builder/ids/clubes.ron — uma entrada por clube do pack 2027
[
  (id: "mirassol", wikidata: "Q_DO_MIRASSOL", transfermarkt: Some(0000),
   openfootball: ["Mirassol FC"], serie: A, uf: "SP"),
  (id: "atletico-mg", wikidata: "Q_DO_ATLETICO", transfermarkt: Some(0000),
   openfootball: ["CA Mineiro", "Atlético Mineiro"], serie: A, uf: "MG"),
]
```

**Ordem de casamento de jogadores**

1. Mesmo ID do Transfermarkt: o `P2446` do Wikidata igual ao `player_id` do transfermarkt-datasets.
2. Sem ID: mesmo nome normalizado (sem acento, minúsculas) e mesma data de nascimento.
3. Sem data: mesmo nome no mesmo clube. Se houver dois, o caso vai para um relatório `conflitos.csv` e não entra no pack.

**De onde vem cada campo do pack**

| Campo do pack | 1ª fonte | Se faltar |
| --- | --- | --- |
| nome | Wikidata (rótulo pt) | Transfermarkt |
| nascimento, nacionalidade | Wikidata | Transfermarkt |
| posição | Transfermarkt `sub_position` | Wikidata P413; senão gerada pela função no elenco |
| número | Transfermarkt `game_lineups` | Wikidata P1618; senão regra por posição (1, 2, 3, 4, 6, 5, 8, 10, 7, 9, 11) |
| capitão | Transfermarkt `team_captain` | o mais velho com mais jogos |
| contrato | Transfermarkt | gerado (1 a 4 anos) |
| valor de mercado | Transfermarkt | estimado pela força |
| cores do clube | Wikidata P6364 + P465 | tabela manual de cores |
| estádio e capacidade | Transfermarkt `clubs` | Wikidata P115; capacidade manual |
| quem joga cada série | documento de dados 2027 | — |

Toda entrada que vier de mais de uma fonte guarda a origem no campo `fonte` do JSON de saída. Isso permite ver no editor do jogo por que um dado está como está.

## O que gerar

Força, características, salário, juniores e os jogadores que faltam são calculados pelo data-builder com uma semente fixa por pack (`2027`), para que rodar de novo gere o mesmo pack. Os valores abaixo são o ponto de partida proposto; a calibragem final vem depois de simular algumas temporadas.

**Força (1–100)**

Com valor de mercado (Série A), a força sai do valor em escala logarítmica, entre estes pontos:

| Valor de mercado | Força |
| --- | --- |
| € 30 mi ou mais | 86 |
| € 10 mi | 80 |
| € 4 mi | 75 |
| € 1,5 mi | 70 |
| € 600 mil | 65 |
| € 250 mil | 60 |
| menos de € 100 mil | 55 |

Sem valor de mercado (Séries B, C e D), a força parte da faixa da divisão e da ordem do jogador no elenco: Série B 60–72, C 55–66, D 50–61. Depois, +1 a cada 10 jogos pela seleção (até +4) e o ajuste por idade: até 20 anos −3, 21–23 −1, 31–33 −1, 34 ou mais −3.

**Características (duas siglas)**

| Posição fina | Sorteio entre | Regra extra |
| --- | --- | --- |
| Goleiro | Ref, Col, Sai, Pên | — |
| Zagueiro | Des, Mar, Cab, Vel | 1,88 m ou mais garante Cab |
| Lateral | Cru, Vel, Mar, Des | — |
| Volante | Des, Mar, Pas, Res | — |
| Meia | Pas, Arm, Dri, Res | — |
| Ponta | Vel, Dri, Cru, Fin | — |
| Centroavante | Fin, Cab, Vel, Dri | 1,85 m ou mais garante Cab |

**Contrato e salário**

- Contrato: a data do Transfermarkt; sem ela, de 1 a 4 anos a partir de 2027, mais curto para quem tem 32 anos ou mais.
- Salário mensal: proporcional à força dentro da faixa da divisão (tabela de faixas no `financas.ron`).

**Completar o elenco**

- Todo clube sai com pelo menos 23 profissionais: 3 goleiros, 8 defensores, 7 meias e 5 atacantes.
- Vaga sem jogador real recebe um jogador gerado com nome de `nomes/br.txt`, força no piso da faixa da divisão e o primeiro número livre da posição.
- Cada clube ganha 7 juniores gerados (16 a 19 anos, força 44 a 60).
- Estrangeiros que vieram do Wikidata ou do Transfermarkt mantêm o nome real; os que forem gerados usam nomes fictícios do país, como já decidido.

## Implementação no data-builder

&#91;embedded content: pipeline do data-builder · 3 fontes, 4 etapas\]

Cada fonte é baixada uma vez para `.cache/`; as etapas seguintes rodam só sobre o cache, sem rede, e sempre geram o mesmo pack.

**Comandos**

```bash
cargo run -p data-builder -- fetch wikidata        # lotes de 30 clubes, User-Agent próprio
cargo run -p data-builder -- fetch openfootball    # git clone --depth 1
cargo run -p data-builder -- fetch transfermarkt   # players, clubs, game_lineups (.csv.gz)
cargo run -p data-builder -- build --ano 2027 --saida data/brasil-2027
cargo run -p data-builder -- relatorio             # conflitos.csv e cobertura por clube
```

**Módulos**

```text
data-builder/src/
  main.rs            # clap: fetch, build, relatorio
  fetch/wikidata.rs  # consultas SPARQL, lotes, Retry-After, cache em JSON
  fetch/openfootball.rs  # clone + parser Football.TXT
  fetch/transfermarkt.rs # download dos CSV e leitura
  ids.rs             # lê ids/clubes.ron, normaliza nomes
  merge.rs           # casamento de jogadores, campo `fonte`
  generate.rs        # força, siglas, salário, elenco mínimo, juniores
  write.rs           # JSON por clube + validação pelo JSON Schema do pack
```

**Crates**

| Crate | Para quê |
| --- | --- |
| `reqwest` (blocking, rustls) | SPARQL e downloads |
| `serde`, `serde_json`, `ron` | ler respostas e a tabela de IDs, gravar o pack |
| `csv` + `flate2` | ler os `.csv.gz` do transfermarkt-datasets |
| `deunicode` | tirar acentos para casar nomes |
| `rand_chacha` | sorteios com semente fixa |
| `jsonschema` | validar cada JSON gerado contra o schema do pack |
| `clap` | linha de comando |

Para o Transfermarkt, ler os CSV compactados é mais leve que o arquivo DuckDB: o crate `duckdb` compila o DuckDB inteiro em C++ e deixa o build bem mais lento. A consulta da seção anterior vira três leituras de CSV e dois `BTreeMap` por ID; o `clippy.toml` do workspace já proíbe `HashMap` e vale também aqui, o que deixa a saída sempre na mesma ordem.

**`.gitignore`**: `.cache/`, `data/*-gerado/` e qualquer arquivo baixado. No repositório só entram o código, a tabela de IDs e os arquivos de regras.

## Cuidados legais e limites

O repositório só publica código e regras; cada pessoa gera o pack na própria máquina. Assim, só dados de domínio público têm chance de aparecer no GitHub.

| Fonte | Licença | Pode ir para o repositório? |
| --- | --- | --- |
| Wikidata | CC0 | sim, mas não é preciso |
| openfootball | CC0 | sim |
| transfermarkt-datasets | arquivo CC0 no repositório, dados raspados do Transfermarkt; a página não trata dos termos do site | não: só cache local, e o jogo funciona sem ele |
| Wikipédia (se usada para completar elencos) | CC BY-SA | não |
| BID da CBF | sem licença aberta | não: só consulta manual para conferir um caso |

- **Escudos e fotos:** nunca baixar. Escudo e uniforme são gerados a partir das cores.
- **Transfermarkt opcional:** sem ele, a força da Série A cai na regra por divisão e o contrato é gerado. O `fetch transfermarkt` deve ser um passo que a pessoa escolhe rodar.
- **Cobertura:** Série A quase completa; Série B com lacunas; Séries C e D e estaduais menores vão depender de jogadores gerados. O `relatorio` mostra a porcentagem de jogadores reais por clube.
- **Dado velho:** o Wikidata tem jogadores sem data de saída registrada. O filtro da seção “Como juntar as fontes” e o relatório de conflitos existem por isso.
- **Próximo passo:** rodar as consultas SPARQL no navegador, começando pelos 20 clubes da Série A 2027, e preencher `ids/clubes.ron`; com isso dá para medir a cobertura real antes de escrever o código.

## Fontes

- [transfermarkt-datasets no GitHub](https://github.com/dcaribou/transfermarkt-datasets) (clonado em 29/11/2026: `config.yml`, `data/competitions.json`, `dbt/models/curated/models.yml`, `LICENSE`)
- [openfootball/south-america](https://github.com/openfootball/south-america) (clonado em 29/11/2026: pasta `brazil/`)
- [Wikidata: Data access](https://www.wikidata.org/wiki/Wikidata:Data_access)
- [SPARQL / Wikidata Query Service (Wikibooks)](https://en.wikibooks.org/wiki/SPARQL/Printable_version)
- [WikidataR: query\_wikidata](https://www.rdocumentation.org/packages/WikidataR/versions/2.3.3/topics/query_wikidata)

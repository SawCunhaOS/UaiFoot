# Dados reais (Épico 9)

O pack de dados reais sai de três fontes combinadas (decisão de 16/12/2026):

| Fonte | Licença | O que dá |
|---|---|---|
| [Wikidata](https://www.wikidata.org), pelo SPARQL de `query.wikidata.org` | CC0 1.0 | clubes (nome, cidade, UF, fundação, estádio e capacidade, cores, técnico) e elencos (nome, nascimento, nacionalidade, posição) |
| [OpenFootball / football.json](https://github.com/openfootball/football.json) | domínio público (CC0) | clubes de cada divisão por temporada e os jogos (a ordem de força dentro da divisão) |
| jogadores gerados pelo `data-builder` | — | completam o elenco até as cotas (3 GOL, 8 DEF, 7 MEI, 5 ATA, 23 profissionais e 7 juniores) |

Ficam de fora, por termos de uso: Transfermarkt, FBref, Sofifa e qualquer fonte que proíba o uso. Escudo real é marca registrada: escudo e camisas são gerados pelas cores do clube (`crates/data-builder/src/fallback_png.rs`), sem baixar logotipo.

A atribuição vai dentro do pack, em `licencas.txt` (o validador do pack aceita esse arquivo; o motor não o lê).

## Como regenerar

```bash
cargo build --release -p data-builder -p uaifoot-cli
# 1. baixa (precisa de rede e do curl no PATH); retoma de onde parou
./target/release/data-builder fetch --cache ~/uaifoot-dados --data 2026-12-17 [--paises BRA]
# 2. monta o pack, offline, só do cache
./target/release/data-builder build --cache ~/uaifoot-dados/2026-12-17 \
    --output ~/uaifoot-dados/reais.uaipack [--paises BRA] [--date 2027-01-01] \
    [--exclusao outra-lista.txt] [--relatorio cobertura.json]
# 3. confere
./target/release/uaifoot pack validate ~/uaifoot-dados/reais.uaipack
./target/release/uaifoot sim --pack ~/uaifoot-dados/reais.uaipack --seasons 1
```

- O `fetch` grava em `<cache>/<data>/`: `wikidata/*.rq` (a consulta) e `*.json` (a resposta), `openfootball/*.json` e o `fetch.json`, com URL ou consulta, tamanho e SHA-256 de cada arquivo. O que já está no cache não é baixado de novo (`--forcar` baixa tudo).
- O `build` confere os SHA-256 antes de ler e recusa o cache alterado. O mesmo cache dá o mesmo pack, byte a byte.
- Uso educado do endpoint SPARQL: User-Agent genérico (`uaifoot-data-builder/1.0`, sem dado pessoal), uma consulta por vez com 3 s de pausa, e o `curl` repete até 5 vezes em 429/5xx respeitando o `Retry-After`.
- Nada baixado entra no repositório. O pack não é embutido no binário: a release usa `UAIFOOT_PACK`.

## Países e divisões

A lista fica em `crates/data-builder/src/fontes.rs` (`PAISES`). Cada divisão tem arquivos do football.json e ligas do Wikidata (P118 do clube):

- **Brasil:** Série A (`2026/br.1`), Série B (`2025/br.2`, e os rebaixados de `2025/br.1`), Série C e Série D (pelo P118 do Wikidata; a Série C também pega os clubes com P118 antigo de A ou B que não estão no football.json). Os clubes que só jogam estaduais (ligas do Brasil no Wikidata) ficam abaixo da Série D e disputam os estaduais. Os estaduais têm duas divisões de até 12 clubes por UF.
- **Conmebol:** Argentina (`2025/ar.1`) e Colômbia (`2025/co.1`), para a Libertadores.
- **Uefa:** Inglaterra, Espanha, Alemanha, Itália e França (primeira e segunda divisão), Portugal e Holanda (primeira), para a Liga dos Campeões.

O clube entra na primeira divisão, de cima para baixo, cujo arquivo o lista. Divisão com football.json não aceita clube só do Wikidata (o P118 do Wikidata é muitas vezes antigo).

### Acesso e rebaixamento da última temporada

O `build` aplica o fim da última temporada terminada na data do pack (`--date`), só com o que está no cache (`reais::acesso_e_rebaixamento`):

- A temporada de uma divisão é a do primeiro arquivo do football.json dela; ela terminou quando o último jogo do arquivo é de até `--date`. Vale a maior temporada terminada do país.
- Em cada par de divisões vizinhas cuja de cima jogou essa temporada, os `descem` últimos da tabela de cima (o N de `fontes::PAISES`) trocam de lugar com os N primeiros da de baixo. Quem caiu abre a divisão de baixo e quem subiu fecha a de cima, então o nível segue a força que o clube tinha.
- Se a divisão de baixo não tem a tabela dessa temporada, sobem os primeiros pela ordem que houver (a tabela da temporada anterior, ou a capacidade do estádio): o movimento sai como `estimado` no relatório.
- Se o cache já tiver a temporada seguinte da liga de cima, nada muda: falta só pôr o arquivo novo nas divisões de `fontes.rs`.
- Cada troca vai para o relatório (`temporada_terminada` e `movimentos`, com clube, de, para e `estimado`) e para o resumo impresso. O mesmo cache e a mesma data dão o mesmo pack, byte a byte.
- O jogo começa no 1/1 seguinte a `--date` (ou na própria data, se ela for 1/1; `reais::inicio_do_jogo`), que é a data do manifesto. Clubes, divisões e idades seguem os de `--date`. Frente SC (17/12/2026): o pack datado de 17/12 começava o jogo com a Copa do Brasil (março a novembro) no passado e a primeira virada parava em "a origem nao terminou na temporada"; o `pack validate` agora recusa a data do manifesto depois do primeiro dia de uma competição de que a virada depende.

No cache de 16/12/2026 com `--date 2026-12-17`: o Brasileiro de 2026 terminou (último jogo em 2/12), caem os 4 últimos da Série A pela tabela do cache e sobem 4 da Série B pela tabela de 2025 (estimados: o cache não tem a Série B de 2026). As ligas europeias estão em 2026-27, em andamento: nada muda. Atenção: o arquivo de 2026 do football.json tem placar em 277 dos 380 jogos, então quem cai é quem estava no fim com esses jogos.

### Reconciliação

O nome do football.json ("SC Recife", "CA Mineiro") é casado com o clube do Wikidata por palavras, sem acento e sem as genéricas (FC, EC, Clube, Futebol, Atlético, US, Calcio...; a sigla com pontos vale a sem): ganha a grafia (rótulo ou apelido) que contém todas as palavras do nome, com mais palavras em comum. O rótulo vale um pouco mais que o apelido, porque o Wikidata tem apelido errado copiado em vários clubes. Empate fica com o clube que joga a liga da divisão, depois com o de divisão mais alta; se continuar empatado, o clube entra só com o nome do football.json (aparece no relatório como "só no football.json").

Frente SD (17/12/2026): o `fetch` baixa o football.json antes dos elencos e procura no Wikidata, pela busca por nome (em inglês e na língua do país, até 50 resultados; o nome também sem a última palavra de até 3 letras, como "Amazonas FC AM"), os nomes que a consulta de clubes não casou: o clube com P118 velho (Fortuna Düsseldorf na 3. Liga, Bari na Série C), sem P118 (Amazonas FC) ou poliesportivo (Boca Juniors, San Lorenzo). Fica o clube de futebol ou poliesportivo do país (P17), sem o time que é parte de outro clube. Os achados vão para `wikidata/clubes-<país>-nomes.json`, entram na reconciliação do `build` e nas consultas de elenco.

### Elencos

Conta o vínculo aberto (P54 sem data de fim) iniciado nos últimos 5 anos antes do ano do pack, sem vínculo a outro clube iniciado depois (seleção não conta). Desde 17/12/2026 (frente SD), o vínculo aberto sem data de início também conta, com três travas contra o vínculo velho (o da base ou o de um clube que o atleta já deixou): o atleta tem até 32 anos no ano do pack (`fontes::IDADE_MAXIMA_SEM_INICIO`), não tem vínculo a outro clube aberto, encerrado ou iniciado nos últimos 5 anos, e não é atleta mulher (o Wikidata liga as do time feminino ao item do clube). No elenco, o vínculo sem data vem depois dos datados. Até 32 atletas reais por clube, os de vínculo mais recente. A posição vem do rótulo em inglês do P413 (goleiro, lateral, zagueiro, volante, meia, ponta, atacante); sem posição conhecida, o atleta vira meio-campista e conta no relatório.

### Exclusão

- `data/reais/exclusao.txt` (versionado, embutido no `data-builder`): um QID ou nome exato por linha, com o motivo em comentário. Vale para clube e atleta. `--exclusao` soma outra lista.
- Menores de 18 anos na data do pack nunca entram (`reais::IDADE_MINIMA`); a vaga fica para um gerado.

## Atributos: a fórmula

Nenhum atributo, nota ou potencial vem de fonte. Tudo sai do nível da liga:

1. **Nível do clube** (`reais::nivel_do_clube`, escala 1..=25 do `.ban`): o topo da divisão menos até 6 pontos, linear na posição dentro dela. Topos: 25 (elite), 18, 13, 9 e 6 (só estadual). A posição é o aproveitamento (pontos por jogo) no football.json; sem jogos, a capacidade do estádio no Wikidata; depois o nome. Os números são calibração do UaiFoot, escolhidos para que o último da elite fique acima do primeiro da divisão de baixo.
2. **Força do país** (`PaisReal::forca`, 0..=10): calibração do UaiFoot pela ordem pública das ligas nos coeficientes das confederações, arredondada (Inglaterra e Espanha 10; Brasil, Alemanha e Itália 9; Argentina e França 8; Portugal e Holanda 7; Colômbia 6).
3. **Força base do atleta** (`convert::compute_base_overall`, a mesma da importação): `30 + nível × 36 / 25 + força do país × 2 − (divisão − 1) × 3`, limitada a 25..=94 (júnior −10).
4. **Atributos** (`convert::synthesize_attributes`): a força base distribuída pelo perfil da posição real (goleiro, lateral, zagueiro, meia, atacante), com uma variação de ±3 por atributo tirada do QID (não é nota de fonte).
5. **Potencial** (`convert::compute_potential`): força base mais o bônus pela idade real (+14 até 19 anos, +9 até 22, +4 até 25).

## Nomes dos gerados

Os jogadores que completam as cotas (nos dados reais, no importador do Brasfoot e no `import-csv --completar-cotas`) recebem um nome verossímil para a nacionalidade, sorteado em `crates/data-builder/src/nomes.rs` a partir de `data/nomes/<sigla>.txt` (sigla do Brasfoot, minúscula):

| Lista | Fonte da frequência | Prenomes | Sobrenomes |
|---|---|---|---|
| `bra` | IBGE, Censo 2010, "Nomes no Brasil"; sobrenomes: IBGE e Wikidata | 125 | 117 (+40 apelidos) |
| `arg` | RENAPER/INDEC | 99 | 104 |
| `col` | Registraduría Nacional, DANE | 100 | 100 |
| `ing` | ONS, Baby names in England and Wales | 104 | 132 |
| `esp` | INE, nombres y apellidos más frecuentes | 100 | 134 |
| `ale` | GfdS (Vornamen) | 100 | 100 |
| `ita` | ISTAT | 90 | 99 |
| `fra` | INSEE, Fichier des prénoms | 96 | 107 |
| `por` | IRN | 88 | 97 |
| `hol` | Meertens Instituut (Voornamenbank, Familienamenbank) | 88 | 89 |
| `africa` | listas públicas de frequência por país, Wikidata | 60 | 60 |

- **Licença:** frequência de nome é fato, sem direito autoral; as listas foram compiladas à mão a partir dessas tabelas públicas (o Wikidata é CC0). Nenhuma lista de jogadores serviu de fonte.
- **Fallback:** países sem lista usam a de um vizinho de língua (`URU`, `PAR`, `CHI`, `BOL` → `arg`; `EQU`, `PER`, `VEN`, `MEX` → `col`; `ESC`, `PGA`, `IRN`, `IRL`, `EUA`, `CAN`, `AUS` → `ing`; `AUT`, `SUI` → `ale`; `BEL`, `MON`, `LUX` → `fra`; lusófonos da África → `por`) ou a da confederação (Conmebol → `arg`, Concacaf → `col`, CAF → `africa`, o resto → `ing`).
- **Sorteio:** prenome + sobrenome; semente = FNV-1a do id do clube e o índice do gerado no clube (SplitMix64). Recusa o nome já usado no clube e o de qualquer jogador real da base (sem caixa); depois de 64 recusas, sai com dois sobrenomes. A mesma base dá os mesmos nomes.
- **Apelidos:** 6% dos brasileiros gerados (`APELIDO_POR_MIL = 60`) saem com apelido de uma palavra ("Juninho", "Dudu"). É calibração própria ("fração pequena"), não medida. O pack não tem campo de nome completo, então o apelido é o nome.
- **Regens e peneira (core):** continuam recombinando o primeiro e o último nome dos jogadores da mesma nação no pack. Com os gerados realistas, os regens também saem realistas; levar as listas para o pack exigiria campo novo no formato, o que não foi feito.

## Relatório de cobertura

O `build` grava `<saida>.cobertura.json` (ou `--relatorio`) e imprime o resumo: por país, clubes por divisão, clubes com elenco real, atletas reais e gerados, nomes só no football.json, campos faltando (estádio, capacidade, cores, fundação, técnico, UF; posição e nacionalidade dos atletas), clubes por competição, excluídos pela lista e menores fora.

## Limites conhecidos

- O Wikidata tem poucos elencos brasileiros atualizados (com data de início do vínculo). Com o vínculo sem data (frente SD, cache de 17/12/2026), o Brasil foi de 104 a 710 atletas reais e de 32 a 95 clubes com elenco real, mas parte deles é vínculo velho que o Wikidata não fechou (Caio Rangel e Douglas Baggio no Flamengo): eles vêm depois dos datados no elenco.
- A busca por nome achou 19 dos 22 clubes que só estavam no football.json; os 3 que sobravam (Belgrano, Central Córdoba e Catanzaro) casam desde a frente SB (17/12/2026): "atlético" e as siglas e palavras de tipo italianas (US, SS, SSC, ASD, Calcio, Unione Sportiva) entram nas genéricas, e letras soltas seguidas viram uma sigla ("U.S." = "US"). De quebra, o "UD Almería" deixou de casar com o AD Almería extinto. No cache de 17/12/2026 nenhum clube fica só no football.json.
- Só o acesso e o rebaixamento da última temporada terminada são aplicados, e só entre divisões com football.json na de cima: a Série B de 2025 não manda ninguém para a Série C (a Série C não tem tabela), e o último da segunda divisão europeia não cai para fora do pack.
- O nome dos gerados segue o da importação do Brasfoot ("Base <clube> <n>").

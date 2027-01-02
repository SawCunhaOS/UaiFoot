# Temporada

summary: desenho da primeira temporada (E02), com laços, calendário, tabela, condição, moral, confiança, demissão, propostas, fim de ano, faixas de equilíbrio e casos difíceis

Decisões do responsável pelo jogo em 01/01/2027. Os números são ponto de partida: moram em `Resources/Data/season-tuning.json` e se ajustam pela ferramenta de equilíbrio. Textos da caixa de entrada: `inbox-events.md`. Código: `technical/season.md`.

## Em uma frase
Quem joga escolhe quem entra em campo e como responder aos problemas da semana, para chegar ao domingo com time, torcida e diretoria do seu lado.

## Laços
| Escala | Duração | O que se faz | O que o jogo responde | O que abre |
|---|---|---|---|---|
| Momento | 10 a 30 s | Responder a um recado, trocar um cansado | Barra sobe ou desce na hora, com uma frase | Outra escalação possível |
| Semana | 4 a 9 min | 2 ou 3 decisões, escalar, jogar | Placar, tabela, notas, quem se machucou | O problema da semana seguinte |
| Temporada | 2 a 4 h | Perseguir a meta da diretoria | Taça, acesso, queda ou demissão | Divisão nova, propostas, reputação |

**A tensão central:** os melhores jogam, cansam, levam cartão e se machucam. Poupar custa entrosamento e moral de quem fica no banco. Não há escalação sempre certa.

## Divisões
Os participantes vêm de `../data/sample/competicoes/`: `serie-a.ron` e `serie-b.ron` têm 20 clubes, `serie-c-2027.ron` tem 24 e `serie-d-2027.ron` tem 96.

| Decisão | Motivo |
|---|---|
| Três divisões jogáveis (A, B, C) com **20 clubes** cada, 60 no total | A e B já são assim. Na C entram os 20 primeiros da lista; os 4 últimos (Maranhense, Gamado, Nacionalino, Goiatubense) vão para a reserva |
| **19 rodadas, turno único** | Todos contra todos uma vez. Com 38 rodadas uma temporada passaria de 4 horas. A Série C de verdade já começa em turno único |
| Sobem 4 e caem 4, direto | Regra que se explica em uma linha. O mata-mata de acesso da Série B volta em E05 |
| Série D não é jogada: é a reserva de 100 clubes | 4 sobem por sorteio entre os 12 mais fortes da reserva |
| Quem treina começa pela Série C nas propostas, mas pode escolher qualquer clube | História de subida por padrão, clube do coração para quem quer |

O gerador de rodadas já recebe o número de turnos (1 ou 2). A opção de 38 rodadas só aparece na tela se o teste aberto (E08) pedir.

## Calendário
- Cada rodada é jogada no mesmo dia pelas três divisões. A primeira é o **primeiro domingo de abril**: em 2027, 04/04.
- 15 domingos seguidos e 4 quartas-feiras, depois do 3º, 7º, 11º e 14º domingos. Em 2027 a rodada 18 cai na quarta 07/07 e a última no domingo 11/07.
- O jogo começa na segunda-feira, 6 dias antes da estreia: uma semana para conhecer o elenco.
- **Avançar dia (+1 dia):** passa um dia. **Avançar até o jogo:** passa dias e para no dia da partida, ou antes se chegar decisão, alerta da diretoria ou o fim da temporada.
- Mandos pelo método do círculo (Berger), como em `../crates/core/src/competitions/league.rs`: cada clube faz 9 ou 10 jogos em casa, e a ordem dos clubes é sorteada a cada ano.

## Começar
1. Escolher o espaço de save (1 a 3).
2. Dar nome a quem treina: 2 a 24 letras. Vazio usa "Téc. Uai".
3. Três cartas de proposta da Série C: um clube forte (força entre 3ª e 7ª), um do meio (8ª a 13ª) e um fraco (14ª a 20ª). Cada carta mostra escudo, cidade, força, meta e uma fala da presidência. "Escolher outro clube" abre a lista das três divisões.
4. Primeira mensagem: o auxiliar Tião apresenta o time e a meta. Em até 3 toques dali, a pessoa está no jogo.

| Força na divisão | Meta da diretoria | Reputação ao chegar |
|---|---|---|
| 1ª a 4ª | Terminar até 4º (na A: brigar pelo título) | C 20, B 40, A 60 |
| 5ª a 10ª | Terminar até 10º | igual |
| 11ª a 20ª | Não cair: até 16º | igual |

## Semana
Chegam **2 decisões por semana**, em dias sorteados entre segunda e sábado, e uma terceira em 30% das semanas. São cerca de 35 por temporada. Nunca em dia de jogo e nunca mais de 3 abertas. O prazo é de 3 dias ou a véspera do jogo, o que vier antes. Prazo vencido aplica a opção marcada como padrão e avisa.

Um acontecimento não se repete na mesma temporada enquanto houver outro que caiba. Se repetir, espera pelo menos 50 dias.

## Escalação e tática
- Elenco de 23 jogadores. Titulares em 11 casas da formação, 12 no banco. Formações e posições vêm das regras em `friendly.json`.
- Escolhe-se formação, postura (as cinco que já existem) e quem joga. Trocar é tocar em um e no outro. "Escalar melhor time" faz o auxiliar montar pela força no lugar, descontado o cansaço.
- A tela mostra por jogador: força no lugar, condição, moral, amarelos e situação. Fora do lugar aparece com aviso e a força já corrigida.
- Com alguém indisponível entre os titulares, o botão do jogo vira "Arrumar escalação", que abre a tela com a troca sugerida. Um toque aceita.
- Estilos, funções e instruções ficam de fora: E03.

## Condição, lesão e cartão
| Regra | Valor inicial | Faixa para ajustar |
|---|---|---|
| Condição no começo da temporada | 95 | 90 a 100 |
| Perda em 90 minutos | 40 menos resistência x 20 / 99 (o motor já faz) | fixa |
| Ganho por dia sem jogo | 4 + resistência / 25; menos 1 a partir de 32 anos | base 3 a 6 |
| Condição ao voltar de lesão | 80 | 70 a 90 |
| Amarelos para suspender | 3, e zera (`laws.amarelos_suspensao`) | 3 |
| Vermelho, direto ou por dois amarelos | 1 jogo fora | 1 ou 2 |
| Partidas com até 4 dias entre elas | contam como sequência e somam risco de lesão (o motor já faz) | 3 a 5 dias |

Uma semana cheia recupera tudo. Domingo, quarta e domingo não: quem joga os três chega ao último com perto de 77. Medido no motor atual: o time inteiro com 75 em vez de 95 perde 0,25 ponto por jogo.

Os dois amarelos que expulsam não contam para os três. Cartões e suspensões zeram na virada do ano; lesões continuam.

## Moral e entrosamento
| Regra | Valor inicial | Faixa |
|---|---|---|
| Vitória, empate, derrota (elenco todo) | +3, 0, -3 | 2 a 5 |
| Derrota por 3 ou mais | -2 a mais | 1 a 4 |
| Titular, e quem ficou sem jogar | +1, -1 | 0 a 2 |
| Fez gol | +2 | 1 a 3 |
| Toda segunda-feira | volta (55 - moral) / 3, arredondado para longe do zero | divisor 2 a 8 |
| Limites da moral | 5 a 95 | |
| Entrosamento inicial | 50 | |
| Repetiu 9 ou mais titulares; 7 ou 8; 5 ou 6; até 4 | +3, +1, -1, -4 | |
| Limites do entrosamento | 20 a 85 | |

Medido: moral 80 contra 30 vale 0,42 ponto por jogo, de longe o maior peso que as decisões movem. Por isso os efeitos de moral na caixa de entrada são pequenos.

## Confiança
Duas barras de 0 a 100. A diretoria começa em 60 e pode demitir. A torcida começa em 50 e empurra a diretoria.

`favoritismo = limitar((força minha - força do outro) x 4 + 5 em casa ou -5 fora, -50, 50)`, em por cento.

| Resultado | Diretoria | Torcida |
|---|---|---|
| Vitória | 6 x (100 - favoritismo) / 100 | 7 x (100 - favoritismo) / 100 |
| Empate | -favoritismo / 25 | -favoritismo / 20 |
| Derrota | -6 x (100 + favoritismo) / 100 | -7 x (100 + favoritismo) / 100 |
| Derrota por 3 ou mais | -2 a mais | -4 a mais |
| Terceiro resultado igual seguido em diante | +1 ou -1 | +1 ou -1 |
| Clássico | dobra | dobra |

Divisão inteira, sempre truncada para zero. A variação da diretoria é multiplicada pelo perfil do clube (`id % 3`): paciente 80%, equilibrada 100%, exigente 125%. Domingo com torcida abaixo de 30: protesto, -2 na diretoria.

**Demissão tem aviso.** Abaixo de 40, alerta. Abaixo de 25, depois de 5 jogos no cargo, ultimato: 4 pontos em 3 jogos. Cumpriu: a diretoria volta a pelo menos 45. Não cumpriu: demissão. O ultimato fica na tela inicial com os jogos que faltam. Se a temporada acabar antes dos 3 jogos, vale a avaliação do fim de ano.

Demitido no meio do ano, a pessoa recebe 3 propostas e assume na hora, na mesma rodada. Sem proposta aceita, a carreira fica parada na tela de propostas; encerrar mostra o resumo.

## Partidas
- A partida de quem joga abre com duas opções: **Ao vivo** (a partida do amistoso) e **Jogo rápido** (relógio corrido, os lances em texto, perto de 40 s, com parada no intervalo para a fala e nas lesões).
- No jogo rápido, "Assumir" passa para o ao vivo no minuto em que está. "Ver resultado" termina na hora.
- As outras 29 partidas da rodada usam o mesmo motor, com os elencos, cansaço e suspensões de verdade, enquanto a tela de fim de jogo aparece.
- Sair no meio da partida volta ao dia do jogo. A semente é a mesma: o que muda é o que a pessoa fizer.

## Tempo de uma temporada
| Parte | Conta | Minutos |
|---|---|---|
| Começar e primeira semana | uma vez | 8 |
| Semana (decisões e escalação) | 19 x 3 min | 57 |
| Jogo rápido | 13 x 1,5 min | 20 |
| Ao vivo | 6 x 8 min (a medir) | 48 |
| Fim de jogo e tabela | 19 x 1 min | 19 |
| Fim da temporada | uma vez | 5 |
| **Total** | | **157, ou 2 h 40** |

## Classificação
Três pontos por vitória. Desempate na ordem oficial dos dados (`serie-a.ron`, `desempates`): pontos, vitórias, saldo, gols feitos, confronto direto (minitabela só entre os empatados: pontos, saldo, gols), menos vermelhos, menos amarelos, sorteio. O sorteio sai da seed e do ano, então não muda ao reabrir.

## Fim da temporada
1. Cena da taça para quem foi campeão, com os jogadores pulando; senão, a campanha em uma frase.
2. Tabela final com quem subiu e quem caiu nas três divisões.
3. Prêmios: campeão, artilheiro, craque (melhor média com 10 jogos ou mais) e técnico do ano (maior diferença entre a força prevista e a posição). Troféus ficam no histórico. **Não há dinheiro em E02:** prêmio é troféu, reputação e confiança.
4. Conversa com a diretoria: cumpriu a meta, segue. Caiu de divisão tendo meta até 10º, ou terminou 12 ou mais posições abaixo da meta: demissão.
5. Continuar: próxima temporada, ou propostas.

| Fato | Reputação (0 a 100) | Diretoria no ano seguinte |
|---|---|---|
| Campeão | +15 | 75 |
| Subiu sem título | +10 | 70 |
| Cumpriu a meta | +5 | 60 |
| Não cumpriu, mas ficou | -5 | 50 |
| Caiu e ficou | -10 | 45 |
| Demissão, em qualquer hora | -12 | não se aplica |

Só vale a linha mais alta da tabela que couber. Propostas: reputação abaixo de 35 traz clubes da C; de 35 a 59, da B e da C; 60 ou mais, da A e da B. No fim do ano chegam de 0 a 2 propostas de clubes de divisão igual ou maior, só para quem cumpriu a meta.

Clube de quem treina caiu da Série C: ele sai do campeonato, e a pessoa recebe 3 propostas de clubes da C. Ninguém fica preso em uma divisão que não se joga.

Na virada: condição 95, moral volta a 55, entrosamento 50, cartões e números da temporada zerados. Elenco igual: evolução e contratações são E04.

## Tela inicial da carreira
Segue `.skills-jogo/evidence/ui16-home.png`, com o que existe em E02:

| Na maquete | Em E02 |
|---|---|
| Menu com 12 itens | Início, Caixa de entrada, Elenco e tática, Campeonato, Configurações. O que não existe não aparece |
| Saldo | Reputação |
| Próximo jogo | Igual, com "Jogar" no lugar de "Ajustar tática" no dia da partida |
| Decisões pendentes | Até 3, com as opções já nos botões |
| Série C | 10 linhas em volta do clube, com quem sobe e quem cai marcados |
| Ontem | Resultados da última rodada, o do clube primeiro |
| Confiança | Igual, e o ultimato quando houver |

**Jogadores que falam:** até 6, um por motivo, nesta ordem de prioridade: tem decisão aberta; suspenso para o próximo jogo; machucado (com a data de volta); pendurado com 2 amarelos; fez gol na última partida; cansado abaixo de 75; moral abaixo de 35; sem jogar há 3 partidas; craque da última partida. Sobrou lugar, entra titular fazendo embaixadinha, sem balão. Tocar leva à decisão ou à tela de elenco com o jogador marcado. A frase tem até 22 letras, e a linha de baixo até 20.

## Faixas de equilíbrio
A ferramenta roda 200 temporadas e reprova fora da faixa. "Hoje" foi medido em 01/01/2027 com o motor atual: 30 temporadas de turno único por divisão, sem cansaço nem moral. Os números de confiança vêm de uma simulação à parte, com 60 temporadas da Série C e ultimato abaixo de 25.

| Medida | Hoje | Faixa aceita |
|---|---|---|
| Gols por partida | 3,3 | 2,6 a 3,5 |
| Vitória do mandante | 45% | 42 a 50% |
| Empates | 22% | 20 a 28% |
| Pontos do campeão, em 57 | 37 a 38 | 36 a 44 |
| Pontos do 4º | 32 | 30 a 35 |
| Pontos do 17º | 20 a 21 | 17 a 22 |
| Campeão entre os 5 mais fortes, com os empatados em força (Série C) | 76 a 85% | 60 a 85% |
| Lesões por clube na temporada | perto de 7 | 4 a 9 |
| Suspensões por clube | não medido | 8 a 18 |
| Demissão no piloto cuidadoso | 4% | 3 a 10% |
| Demissão no piloto descuidado | não medido | 12 a 30% |
| Pontos a mais do cuidadoso | não medido | 5 a 10 com tática; 2 a 6 sem `tactics.json` |
| Demissão dos fortes menos a dos fracos, pontos | não medido | até 3 (forte não cai mais que fraco) |
| Jogador disponível no pior dia, por clube | não medido | 14 ou mais em 99% dos dias |

**Achado que pesa no desenho:** as cinco posturas dão quase os mesmos pontos (1,19 a 1,30 por jogo), e o parâmetro de caos não muda nada que se veja. Em E02 quem decide são condição, moral e entrosamento. Fazer a tática valer é a razão de E03.

### Medição de T008-P3 (02/01/2027)
`dotnet run -c Release --project tools/dotnet/Balance -- --seasons 200 --seed 1 --level N`. **`season-tuning.json` não mudou:** antes e depois são os mesmos valores. Medido antes das mudanças de tática e de motor que entraram depois: rodar de novo quando elas fecharem.

| Medida | Série A | Série B | Série C | Faixa |
|---|---|---|---|---|
| Gols por partida | 3,28 | 3,26 | 3,28 | 2,6 a 3,5 |
| Vitória do mandante | 44,8% | 45,2% | 45,2% | 42 a 50% |
| Empates | 22,7% | 22,4% | 22,3% | 20 a 28% |
| Pontos do campeão, 4º e 17º | 39,2, 32,9, 20,0 | 39,5, 32,7, 19,9 | 39,5, 32,8, 19,7 | 36 a 44, 30 a 35, 17 a 22 |
| Campeão entre os 5 mais fortes | | | 76,5% (100 temporadas) | 60 a 85% |
| Lesões e suspensões por clube | 7,8 e 11,2 | 7,9 e 11,3 | 7,9 e 11,3 | 4 a 9, 8 a 18 |
| Dias com 14+ disponíveis | 100% | 100% | 100% | 99% ou mais |
| Demissão, cuidadoso | 9,0% | **11,5% FORA** | **10,5% FORA** | 3 a 10% |
| Demissão, descuidado | **11,5% FORA** | 17,0% | 12,0% | 12 a 30% |
| Pontos a mais do cuidadoso | **2,5 FORA** | **2,0 FORA** | **2,5 FORA** | 4 a 9 |

- "Entre os 5 mais fortes" conta quem empata em força com o 5º: na Série C, do 4º ao 10º têm força 68.
- Decisões por temporada: média 34, de 31 a 40.
- Moral no fim do ano: cuidadoso 91, descuidado 70, outros clubes 56 (começam em 55). O time de quem joga vai subindo até perto do teto de 95.
- Demissão por força (fortes, médios, fracos), Série C: cuidadoso 16, 13, 3%; descuidado 19, 10, 7%. Nenhum passa de 40%. Quem cai mais é o clube **forte**, pela meta mais alta.

**Tentativas (Série C), todas desfeitas:**

| Mudança | Pontos a mais | Por que não ficou |
|---|---|---|
| `RecoveryBase` 4 para 3 | 2,0 | Mais demissão no cuidadoso (13%) |
| `MoraleDivisor` 8 para 6, ou para 12 | 1,9 e 1,8 | Não ajuda |
| Entrosamento sem nenhuma perda | 2,3 | Não ajuda |
| Toda a moral no extremo da faixa (vitória 2, derrota -5, goleada -4, sem jogar -2, titular 0, gol 1, divisor 12) | 3,2 (B: 3,6) | Conserta a demissão em B e C, mas a moral dos outros clubes cai de 55 para 28 |
| O mesmo, com `MoraleTarget` 35 | 3,8 | Ainda fora, e muda o que é moral normal |

Os 4 pontos não saíram de `season-tuning.json`. Quem decide bem já faz de 2 a 2,5 pontos a mais (perto de 9%). Para abrir mais, o caminho é aumentar os efeitos de moral em `inbox-events.md`, ou aceitar a faixa de 2 a 6.

### Medição depois da tática (02/01/2027)
200 temporadas por piloto, seed 1, com `tactics.json`. O piloto cuidadoso agora lê o relatório: escolhe o jeito e a postura, treina o jeito do próximo jogo, dá folga com moral baixa e, do minuto 70 em diante, segura a vitória ou vai atrás. O descuidado não toca na tática.

| Medida | Série A | Série B | Série C | Faixa |
|---|---|---|---|---|
| Gols por partida | 3,10 | 3,06 | 3,07 | 2,6 a 3,5 |
| Vitória do mandante | 45,3% | 45,7% | 45,5% | 42 a 50% |
| Empates | 20,1% | **20,0% no limite** | 20,2% | 20 a 28% |
| Demissão, cuidadoso | 7,0% | 8,5% | 8,0% | 3 a 10% |
| Demissão, descuidado | 18,5% | 16,5% | 12,5% | 12 a 30% |
| Fortes menos fracos | **5,0 FORA** | 0,0 | -0,7 | até 3 |
| Pontos a mais do cuidadoso | **4,1 FORA** | **3,4 FORA** | **3,3 FORA** | 5 a 10 |
| Moral no fim (cuidadoso, descuidado) | 72, 59 | 72, 60 | 72, 60 | volta para perto de 55 a 60 |

As outras faixas ficaram dentro. Sem `tactics.json` (motor de E02, só para comparar): o cuidadoso faz só 1,3 a 1,5 a mais e é demitido 11 a 13%.

**Mudanças em `season-tuning.json`, uma de cada vez:**

| Número | De | Para | Motivo |
|---|---|---|---|
| `FavourPerStrength` | 10 | 4 | O favoritismo cobrava do forte muito mais do que a força entrega em campo |
| `MoraleDivisor` | 8 | 3 | A moral de quem joga subia até 91 |
| `UltimatumBoard` | 30 | 25 | Com menos moral, a demissão no cuidadoso passou de 10% |
| `SackPositionsBelow` | 8 | 12 | O forte era o que mais caía no fim do ano |

**O que falta:** os 5 pontos do cuidadoso. A moral que volta depressa tirou cerca de 1 ponto dessa diferença, e a tática entre times iguais vale 0,27 por jogo para quem erra sempre, não para quem só deixa o padrão. Na Série A, o forte ainda cai mais que o fraco entre os descuidados (24% contra 13%), quase sempre pela regra "caiu de divisão tendo meta até 10º".

## Casos difíceis
| Caso | Regra |
|---|---|
| Menos de 14 disponíveis, ou nenhum goleiro | O médico libera os machucados mais perto de voltar, com condição 60, até completar 14 e 1 goleiro. Suspenso nunca joga. No clube de quem joga isso acontece ao chegar o dia da partida, a tempo de escalar |
| Ainda assim sem goleiro | Vai para o gol o jogador de linha com a maior força no gol; o motor já aplica a perda |
| Escalação inválida na hora do jogo | O botão pede para arrumar. "Avançar até o jogo" nunca joga sozinho |
| Expulso e machucado na mesma partida | A suspensão conta no jogo seguinte do clube, mesmo com ele machucado |
| Suspensão na última rodada | Zera na virada |
| Decisão sobre jogador que se machucou depois | Continua valendo; efeito de condição em machucado não faz nada |
| Trocar de clube com decisões abertas | As do clube antigo somem sem efeito |
| Empate em tudo na tabela | Sorteio pela seed, e a tela escreve "definido no sorteio" |
| Demissão no dia da última rodada | O fim de temporada aparece antes, depois as propostas |
| Navegador fechado durante a rodada | Volta ao dia do jogo, antes da partida |
| Nome com emoji ou só espaços | Tira espaços das pontas e aceita letras, números, espaço, ponto, hífen e apóstrofo |
| Save mais novo que o jogo | Não abre, não apaga e diz qual versão é preciso |

## Fora de E02
Mercado, dinheiro, copas, estaduais, treino, idade e evolução, técnicos adversários demitidos, VAR na liga, imprensa com entrevistas, 38 rodadas.

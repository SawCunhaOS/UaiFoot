# Tática e vestiário

summary: desenho de E03, com jeitos de jogar, posturas que decidem, foco da semana, personalidades, promessas, telas e 22 acontecimentos

Decisões do responsável pelo jogo em 01/01/2027. Números de partida, em `Resources/Data/tactics.json`. Código: `technical/tactics.md`. Base: `season.md`.

## Em uma frase
Antes do jogo, quem joga lê o adversário e escolhe entre o jeito que o time sabe e o jeito que ganha deste adversário.

## O problema, medido
Simulação fora do projeto em 01/01/2027, cópia do motor atual, 4.000 partidas por casa da tabela, clubes de verdade das três séries, metade em casa. "Diferença" é a força do time menos a do outro. Pontos por jogo:

| Diferença | Retranca | Defensiva | Equilibrada | Ofensiva | Tudo ao ataque |
|---|---|---|---|---|---|
| -6 | 0,91 | 0,97 | **1,03** | 1,02 | 0,93 |
| 0 | 1,24 | 1,33 | **1,40** | 1,39 | 1,32 |
| +6 | 1,55 | 1,65 | 1,73 | **1,74** | 1,65 |

É pior do que "importa pouco": a Equilibrada ganha ou empata sempre. Perdendo por 1 aos 70 minutos, atacar também não ajuda (0,33 nas três últimas).

**Por quê:** a postura troca ataque por defesa na mesma medida, e a chance de gol usa a razão linear entre os dois (`ScaleLinear`). Mexer 10% no setor mexe 5% na chance, igual dos dois lados. O número de lances não muda, e é o número de lances que separa quem quer empate de quem precisa de gol.

## A solução
Três mudanças, todas na conta de **uma chance por minuto** (`ChanceBase`, 26%). O resto do motor fica igual.

### 1. Postura muda quantas chances o jogo tem
Os pesos de setor das posturas deixam de valer. No lugar, dois multiplicadores:

| Postura | Minhas chances | Chances do outro | Peso do jeito | É a melhor quando |
|---|---|---|---|---|
| Retranca | 43% | 43% | 40% | O outro é bem mais forte, o jeito dele ganha do meu, ou estou segurando a vitória |
| Defensiva | 77% | 73,5% | 65% | Times parecidos sem vantagem no jeito, ou o outro é um pouco mais forte |
| Equilibrada | 100% | 100% | 100% | O meu jeito ganha do dele |
| Ofensiva | 123% | 121% | 65% | Sou mais forte |
| Tudo ao ataque | 145% | 156% | 40% | Estou perdendo e o tempo acaba |

### 2. Cinco jeitos de jogar
Cada jeito ganha de dois e perde de dois. A tela mostra; ninguém precisa decorar.

| Jeito | Ganha de | Porque | Perde de |
|---|---|---|---|
| Toque curto | Bola longa, Contra-ataque | Fica com a bola: o outro não tem o que lançar nem do que contra-atacar | Pressão alta, Pelas pontas |
| Pressão alta | Toque curto, Pelas pontas | Rouba a bola antes de ela chegar lá na frente | Contra-ataque, Bola longa |
| Contra-ataque | Pressão alta, Pelas pontas | Corre no espaço que o outro deixou nas costas | Toque curto, Bola longa |
| Bola longa | Pressão alta, Contra-ataque | Passa por cima de quem sobe e empurra para trás quem espera | Toque curto, Pelas pontas |
| Pelas pontas | Toque curto, Bola longa | Abre o campo e cruza antes de o outro se arrumar | Pressão alta, Contra-ataque |

Ganhou o duelo: minhas chances x (1 + 13% x ensaio x peso da minha postura x peso da postura dele), e as dele x (1 - a mesma conta). "Ensaio" é o de quem ganha, de 0 a 1. Mesmo jeito dos dois lados: nada.

### 3. Jeito se ensaia
Cada clube tem um **ensaio** de 10 a 100 para cada jeito. É o que cria a escolha: o jeito certo mal ensaiado vale menos que o jeito da casa.

| Regra | Valor | Faixa |
|---|---|---|
| Começo: o que mais combina com o elenco, o segundo, os outros | 60, 40, 20 | |
| Usou no jogo | +5 | 3 a 8 |
| Dia de treino tático nesse jeito | +2 | 1 a 3 |
| Domingo sem ter usado nem treinado na semana | -2 | 1 a 3 |
| Clubes da máquina | 70 no principal, 45 no segundo, fixo | 60 a 80 |
| Combina com o elenco | minhas chances +4% a -4% | |

**Combina:** média de dois atributos dos 10 de linha menos a média geral deles, comparada com a dos 60 clubes. Toque curto: Passe e Decisão. Pressão alta: Resistência e Desarme. Contra-ataque: Velocidade e Posicionamento. Bola longa: Cabeceio e Força. Pelas pontas: Cruzamento e Drible. A tela diz "leva jeito", "dá conta" ou "sofre". Nos 60 clubes de hoje o jeito que mais combina se divide em 8, 15, 13, 13 e 11: nenhum domina.

### O que muda, medido
Mesma simulação, com os números acima, meu ensaio em 80 e o do outro em 70, 16.000 partidas por casa (erro de 0,01):

| Diferença | Jeito | Retranca | Defensiva | Equilibrada | Ofensiva | Tudo ao ataque |
|---|---|---|---|---|---|---|
| -4 | ganha | 1,18 | 1,23 | **1,25** | 1,20 | 1,05 |
| -4 | igual | 1,15 | **1,16** | 1,12 | 1,10 | 0,98 |
| -4 | perde | **1,12** | 1,09 | 0,99 | 1,02 | 0,93 |
| 0 | ganha | 1,34 | 1,44 | **1,48** | 1,45 | 1,32 |
| 0 | igual | 1,30 | **1,36** | 1,32 | 1,34 | 1,24 |
| 0 | perde | 1,27 | **1,29** | 1,20 | 1,25 | 1,18 |
| +4 | ganha | 1,47 | 1,63 | **1,71** | **1,71** | 1,60 |
| +4 | igual | 1,44 | 1,55 | 1,56 | **1,60** | 1,53 |
| +4 | perde | 1,41 | 1,47 | 1,43 | **1,52** | 1,47 |

Com 8.000 partidas, a partir do placar, de Retranca a Tudo ao ataque: perdendo por 1 aos 70, 0,14, 0,20, 0,24, 0,28 e **0,30**. Ganhando por 1 aos 70, **2,64**, 2,49, 2,38, 2,33 e 2,21.

**Lê-se assim:** na Equilibrada, entre iguais, jeito certo contra jeito errado vale 0,28 ponto por jogo (o marco pede de 0,2 a 0,4), e cada postura é a melhor em alguma situação. Errou o jeito? Mudar a postura salva parte do estrago. Acertou? Ficar na Equilibrada é o que mais aproveita.

### Medido no projeto (02/01/2027, vale sobre as tabelas acima)
`tools/dotnet/Balance -- --matrix --matches 10000 --seed 1`, ensaio 80 contra 70. Saiu tudo `OK`: certo contra errado 0,27 ponto, cada jeito com 51,0% dos pontos, 5 de 5 posturas são a melhor em alguma casa, a que mais vence leva 38% das casas, certo com ensaio 30 ganha só 0,07.

| Casa | Retranca | Defensiva | Equilibrada | Ofensiva | Tudo ao ataque |
|---|---|---|---|---|---|
| -4 ganha | 1,18 | 1,25 | 1,26 | 1,22 | 1,07 |
| -4 igual | 1,14 | 1,17 | 1,11 | 1,12 | 0,99 |
| -4 perde | 1,12 | 1,10 | 0,99 | 1,03 | 0,93 |
| 0 ganha | 1,32 | 1,42 | 1,47 | 1,46 | 1,34 |
| 0 igual | 1,29 | 1,34 | 1,33 | 1,35 | 1,26 |
| 0 perde | 1,26 | 1,27 | 1,20 | 1,26 | 1,19 |
| +4 ganha | 1,44 | 1,56 | 1,62 | 1,63 | 1,54 |
| +4 igual | 1,41 | 1,49 | 1,50 | 1,54 | 1,47 |
| +4 perde | 1,38 | 1,43 | 1,40 | 1,46 | 1,42 |
| perdendo por 1 aos 70 | 0,11 | 0,17 | 0,21 | 0,25 | 0,28 |
| ganhando por 1 aos 70 | 2,65 | 2,52 | 2,42 | 2,36 | 2,24 |

Antes (motor de E02, sem `tactics.json`, 4.000 partidas, times iguais): Retranca 1,26, Defensiva 1,33, Equilibrada 1,41, Ofensiva 1,42, Tudo ao ataque 1,33, sem duelo para mudar nada. Perdendo por 1 aos 70: 0,28 a 0,34. Ganhando por 1 aos 70: 2,43 a 2,47. Hoje, entre iguais, o plano bom (jeito certo, melhor postura) faz 1,47 e o ruim (jeito errado, Tudo ao ataque) 1,19: 0,28 por jogo.

**O que mudou em `tactics.json`, um número por vez:**

| Número | De | Para | Previsão | Resultado |
|---|---|---|---|---|
| `concedeBps` da Defensiva | 7420 | 7350 | A Defensiva passa a ser a melhor com folga em alguma casa | Passou em 2 casas, mas a Equilibrada perdeu as dela: 4 de 5 |
| `duelBps` | 1100 | 1300 | A Equilibrada volta a ser a melhor com jeito certo, sem passar de 0,40 | 5 de 5; certo contra errado 0,23 para 0,27 |

### O que impede uma resposta sempre certa
| Abuso | Freio |
|---|---|
| Um jeito só o ano inteiro | 4 jogos seguidos com ele: "manjado". O adversário usa, entre os dois que sabe, o que ganha do seu |
| Trocar de jeito durante o jogo para sempre ganhar | Uma troca por tempo, mais o intervalo. Vale depois de 5 minutos. O ensaio baixo continua baixo |
| Retranca sempre que estiver na frente | Em casa e mais forte que o outro por 3 ou mais, terminar em Retranca custa 2 da torcida, mesmo vencendo |
| Treinar tático o ano inteiro | 10 dias seguidos do mesmo foco: metade do efeito, até passar 3 dias em outro |

## O outro time
- **Jeito:** principal e segundo são os dois que mais combinam com o elenco. Usa o principal em 75% dos jogos, por sorteio da seed. Manjado manda mais que o sorteio.
- **Postura de saída:** diferença de força mais 3 em casa ou menos 3 fora. Até -7, Retranca; -6 a -3, Defensiva; -2 a +3, Equilibrada; +4 ou mais, Ofensiva. Hoje todos os 345 clubes começam na Equilibrada.
- **Durante o jogo:** a reação ao placar que já existe (`AiPosture`) continua, e agora faz diferença.

## Relatório do adversário
Aparece na tela de tática e no pré-jogo. Uma força, uma fraqueza, e mais nada.

- **Força:** o jeito principal. "Jogam pelas pontas e cruzam cedo."
- **Fraqueza:** os dois jeitos que ganham dele. "Sofrem com pressão alta e com contra-ataque."
- **Setor mais fraco**, em relação à média da divisão: meio, ataque, defesa ou gol.
- **"Às vezes trocam para bola longa"**, quando o segundo jeito existe. Honesto: a pessoa sabe o risco.
- O Tião dá um palpite pronto, com um toque para aceitar, só nas 3 primeiras partidas da carreira e depois de 2 derrotas seguidas. Ajuda quem está perdido sem jogar por ninguém.

Aos 15 minutos, se o outro time entrou com o segundo jeito, o Tião avisa: "Eles mudaram. Estão lançando!"

## Foco da semana
Um foco por vez, trocável em qualquer dia. Vale por dia sem jogo.

| Foco | Por dia | Preço | É o melhor quando |
|---|---|---|---|
| Físico | +1 de condição além da recuperação; com 3 dias ou mais, risco de lesão do próximo jogo x 0,75 | Ensaio parado | Dois jogos na semana |
| Tático | +2 de ensaio no jeito escolhido; +1 de entrosamento a cada 3 dias | -1 de condição | Semana cheia e um adversário para quem é preciso mudar |
| Folga | +1 de moral a cada 2 dias, o dobro para quem está abaixo de 40; +1 de condição | -1 no ensaio do jeito principal a cada 2 dias | Depois de derrotas, ou com o grupo para baixo |

Começa em Tático, no jeito que mais combina. O lucro aparece no fim de jogo em uma linha: "A semana de treino: pressão alta 48 > 58".

**Lesão de verdade:** o fator entra no risco da partida. Nunca se machuca alguém no treino: seria castigo sem escolha.

## Personalidades
Uma por jogador, para sempre, tirada dos dados sem ocupar o save. Cada uma tem **um** efeito que se explica em uma linha.

| Personalidade | Quem | Efeito |
|---|---|---|
| Líder | Os 2 com mais Liderança no elenco de origem | Com moral 70 ou mais, puxa o grupo: a moral volta para 58 em vez de 55. Com 30 ou menos, para 52 |
| Esquentado | Os 3 de menor Temperamento entre os outros | Moral por resultado em dobro, para cima e para baixo |
| Vaidoso | Sorteio pelo id, 1 em 5 dos que sobram | Gol dá +4 em vez de +2; ficar no banco tira 2 em vez de 1 |
| Caseiro | idem | Folga vale o dobro para ele |
| Festeiro | idem | Depois de vitória, +2 de moral e -3 de condição |
| Dedicado | idem | Treino tático não cansa |
| Calado | idem | Toda mudança de moral pela metade, menos promessa quebrada: -16 em vez de -12 |

Cerca de 3 ou 4 de cada por elenco. Ninguém fica "ruim" por ter uma delas.

## Promessas
Nascem de respostas da caixa de entrada. Ficam em uma lista no vestiário, com o que falta. No máximo 3 abertas; com 3, acontecimentos com promessa não entram no sorteio.

| Promessa | Cumpre se | Prazo |
|---|---|---|
| Ser titular | Começar 2 jogos | 4 rodadas |
| Jogar na posição | Começar 2 jogos em posição natural | 4 rodadas |
| Descansar | Não entrar no próximo jogo | 1 rodada |
| Renovar (só em E04) | Assinar | 30 dias |

- **Cumpriu:** moral dele +8, grupo +1, e o Zé rasga o papel (`promessa-cumprida`).
- **Quebrou:** moral dele -12, grupo -2 se ele for Líder, e `cobranca-promessa` chega de 2 a 6 dias depois. Sempre antes da quarta rodada.
- Machucado ou suspenso: o prazo para de contar. Saiu do clube, ou você saiu: a promessa some sem efeito.
- Na tela de escalação, quem tem promessa leva um ícone. Escalar contra a promessa na última rodada do prazo avisa antes, uma vez.

## Por que cada escolha é interessante
| Escolha | O que puxa para cada lado |
|---|---|
| Jeito do próximo jogo | O que ganha deste adversário contra o que o time sabe |
| Jeito a ensaiar | O próximo adversário contra os três seguintes, que aparecem na tela |
| Postura | Segurar o ponto provável contra buscar três |
| Foco | Pernas hoje, jeito amanhã ou cabeça do grupo |
| Prometer | Moral agora contra uma vaga presa por quatro rodadas |

## Casos difíceis
| Caso | Regra |
|---|---|
| Sem jeito escolhido (save de E02) | Usa o que mais combina, ensaio 60, 40, 20 |
| Trocar de clube | Ensaio, foco e promessas recomeçam no clube novo |
| Virada do ano | Ensaio cai um quarto, mínimo 20; promessas abertas somem |
| Expulsão | O jeito continua. O motor já reduz os setores de quem tem menos gente |
| Troca de jeito no último minuto do tempo | Aceita, conta como a troca daquele tempo e vale no começo do seguinte |
| Jogo rápido | Mesma regra, com a troca oferecida no intervalo |
| Amistoso do menu | Usa a regra nova, ensaio 70 nos dois lados, sem foco nem promessa |
| Duas promessas que se contradizem (descansar e ser titular) | A segunda não é oferecida enquanto a primeira está aberta |
| Promessa de posição e a formação não tem a posição | O aviso diz qual formação tem |
| Todos os líderes saíram do clube | Ninguém puxa o grupo; não se cria líder |

## Como medir
`tools/dotnet/Balance` ganha o modo `--matrix`: joga cada casa da tabela acima e reprova fora da faixa. É a condição para aceitar qualquer mudança de número.

| Medida | Faixa |
|---|---|
| Jeito certo contra errado, entre iguais, Equilibrada, ensaio 80 contra 70 | 0,20 a 0,40 ponto |
| Cada jeito contra os outros quatro, na média, ensaio igual | 48 a 52% dos pontos |
| Cada postura é a melhor em pelo menos uma casa, por 0,02 ou mais | 5 de 5 |
| Uma postura é a melhor em quantas casas | no máximo 50% |
| Jeito certo com ensaio 30 contra jeito neutro com 80 | ganho menor que 0,08 |
| Faixas de `season.md` (gols, empates, pontos) | continuam valendo |

Duas mil partidas por casa têm erro de 0,03 ponto: servem para ver tendência. Para aprovar, 10.000.

## Telas
Painel de 1600x900. A moldura da carreira ocupa 0 a 280 na esquerda e 0 a 96 no alto. Conteúdo: **x 288 a 1592, y 104 a 892**. Posições em múltiplos de 4. Molduras e letras de `art.md`.

### Abas de "Elenco e tática"
Faixa em x 288, y 104, 1304x52: `Time` (a tela que já existe), `Jeito de jogar`, `Vestiário`. Aba em `tab-on` e `tab-off`, 240x48, Jersey 15 de 28. O resto da tela começa em y 160. Ao lado do menu, o item segue um só.

### Jeito de jogar (E03-01)
| Peça | x, y | Tamanho | O que mostra |
|---|---|---|---|
| Painel "O seu jeito" | 288, 160 | 428x532 | Cinco botões de 396x84, em x 304, a partir de y 224, de 92 em 92: ícone 48, nome, medidor de ensaio de 10 casas, e "leva jeito", "dá conta" ou "sofre" |
| Painel "Quem ganha de quem" | 724, 160 | 436x532 | Estrela de cinco pontas, centro em 942, 444, raio 168. Cada ponta é um ícone 64x64. Seta cheia para quem ganha. Meu jeito em siena, o deles com a cor do clube na borda |
| Painel do adversário | 1168, 160 | 424x532 | Escudo 96x112 em 1188, 232; nome; Força, Fraqueza e Setor mais fraco, uma linha de 24 cada, com ícone |
| Painel "Postura" | 288, 700 | 868x192 | Cinco botões de 160x72 em y 760; embaixo, duas barras: "Nossas chances" e "Chances deles" |
| Painel "Próximos" | 1168, 700 | 424x192 | Quatro linhas: escudo 36x40, nome e ícone do jeito deles |

Acima da estrela, uma frase grande de 36: "Contra-ataque ganha de Pressão alta". Quando perde: "Cuidado: eles ganham do seu jeito".

**Anima:** ao escolher, a seta do duelo acende em 3 quadros e os dois ícones se empurram 4 px; a barra de chances conta até o valor. Reduzir movimentos: troca direta.

**Vazio:** sem próximo jogo, o painel do adversário diz "A temporada acabou. O quadro pode descansar."

### Vestiário (E03-02)
| Peça | x, y | Tamanho | O que mostra |
|---|---|---|---|
| Cena | 288, 160 | 1304x384 | `lockers` a 4 px por pixel, com corte no meio. Até 8 jogadores sentados ou de pé, 128x128, pés em y 520, de 156 em 156 a partir de x 352. Em cima de quem importa, balão como na tela inicial |
| Painel "Foco" | 288, 552 | 512x340 | Três botões de 480x76: Físico, Tático, Folga, com efeito em uma linha. No Tático, seletor do jeito a ensaiar |
| Painel "Promessas" | 808, 552 | 384x340 | Até 3 cartões de 352x84: rosto 72, promessa e casinhas do que falta. Vazio: "Nenhuma palavra empenhada." |
| Painel "O grupo" | 1200, 552 | 392x340 | Moral média, entrosamento e líderes; lista dos 3 mais animados e 3 mais para baixo |

A cena muda com o foco: no Físico, halteres; no Tático, quadro com setas; na Folga, rádio e sanduíche. Depois de derrota, todos sentados.

### Ficha do jogador (E03-03), janela
960x640, em x 320, y 130. À esquerda, jogador 192x192 respirando sobre a cor do clube, número e personalidade com a linha do efeito. À direita, força por posição (até 4), condição, moral, jogos, gols e média. Embaixo, promessa aberta e a última resposta dele. Abre em qualquer toque longo ou no botão "Ficha"; Esc fecha.

### Faixa do pré-jogo (E03-04)
Em `PreMatch`, faixa em x 32, y 740, 1536x128: meu jeito, seta do duelo, o deles, e o botão "Mudar o jeito". Trocar aqui não sai da tela.

### Janela na partida (E03-05)
No banco da partida ao vivo, aba "Jeito": os cinco ícones com ensaio, 88x88, de 96 em 96, e o aviso "Uma troca por tempo". No intervalo, junto da fala. Faixa do Tião no topo: 720x72, 2 s, sem parar o jogo.

## Arte pedida
| Peça | Tamanho em pixel de arte | Usa |
|---|---|---|
| Ícones dos 5 jeitos | 16x16 e 32x32, brancos | Tudo |
| Ícones das 7 personalidades | 12x12 | Ficha, elenco, vestiário |
| Ícone de promessa, aberta e vencendo | 12x12 | Elenco |
| Ícones de foco, 3 | 16x16 | Início, vestiário |
| Setas do duelo, acesa e apagada | 24x12, 3 quadros | Estrela |
| Quadro tático, halteres, rádio com sanduíche | 64x48, 48x24, 48x24 | Cena |
| Postura em miniatura, 5 | 32x24, campo com pontos | Botões |

Jogadores e armários já existem (`player.png`, clipes `sit`, `breathe`, `clap`, `talk`; `lockers`).

## Acontecimentos
Mesmo formato de `inbox-events.md`, lido pelo mesmo script. Textos **(sugestão)**: falta a leitura de quem não escreveu. Efeitos novos: `Drill±n` (ensaio do jeito atual) e `Promise:starter`, `Promise:place`, `Promise:rest`. Gatilhos novos: `FocusPhysical`, `FocusTactical`, `FocusRest` (o foco de hoje), `SameStyle` (manjado), `StyleWon` e `StyleLost` (jeito certo ou errado no último jogo, há até 3 dias, com vitória ou derrota). Sujeitos novos: as sete personalidades, `Leader`, `Hothead`, `Vain`, `Homebody`, `Partygoer`, `Hardworker` e `Quiet`.

`cobranca-promessa` e `promessa-cumprida` só chegam pela regra das promessas.

### prancheta · A prancheta sumiu
quando: FocusTactical | sujeito: None | peso: 8
TIAO: Sumiu a prancheta com todas as nossas jogadas. Segui o rastro de papel picado e fui parar na horta. O Ventania está de boca cheia, chefe.
- A Cada um decora a sua => 60: Decoraram tudo, com medo de ele comer o resto. Nunca o time se achou tão fácil. [Squad+2, Drill+6] / 40: Cada um decorou a do vizinho. Bateram o mesmo escanteio nos dois cantos. [Squad+2, Drill-4]
- B* Desenha outra, Tião => 100: Ele desenhou caprichado. O lateral ficou parecidíssimo. As setas, nem tanto. [Drill+2]
- C Hoje é só rachão => 100: Foi alegre até de longe. O Ventania assistiu, digerindo a nossa bola parada. [Squad+3, Drill-3]

### cone · O décimo segundo cone
quando: FocusTactical | sujeito: Starter | peso: 8
TIAO: {p} driblou onze cones e parou no décimo segundo. Diz que aquele marca bem, não reclama e chega cedo. Quer o cone no time, com colete.
- A Dá um colete para ele => 100: O cone fez dupla de zaga o treino inteiro. Ninguém passou. Ninguém nem tentou. [Squad+3, Drill-2]
- B* Volta e dribla esse => 100: Driblou dez vezes seguidas, limpo. O cone não guardou mágoa. Ele guardou. [Player-2, Drill+4]

### treino-aberto · Treino com plateia
quando: FocusTactical | sujeito: None | peso: 9
JUCA: A torcida quer ver o treino tático. Juro silêncio! A bateria fica em casa. Só vem a metade que não consegue ficar em casa.
- A Pode abrir o portão => 50: Aplaudiram até passe de dois metros. O lateral gostou e repetiu o passe. [Crowd+5, Squad+2] / 50: Gritavam a jogada antes de ela sair. O goleiro adorou. Os atacantes, não. [Crowd+5, Drill-6]
- B* Este é segredo, Juca => 100: Ficaram na calçada, narrando pelo barulho. Lá fora, o treino acabou em quatro a dois. [Crowd-2, Drill+4]

### nome-jogada · A jogada precisa de nome
quando: FocusTactical | sujeito: Hardworker | peso: 8
TIAO: {p} inventou uma jogada e batizou de Pão de Queijo: junta todo mundo na área e sai um quentinho lá de trás. Ele quer ensaiar hoje.
- A Pode pôr no forno => 60: Cresceu bonito. O quentinho saiu na hora, e a zaga ainda esperava esfriar. [Player+6, Drill+5] / 40: Juntou todo mundo, e não saiu ninguém. Dona Cida diz que faltou polvilho. [Player+4, Drill-2]
- B* Mostra no fim do treino => 100: Ensaiou sozinho, fazendo os onze papéis. Ficou duas vezes impedido dele mesmo. [Player+2, Fit-4]
- C Antes, arroz com feijão => 100: O básico saiu bem temperado. Ele guardou a receita para quando tiver visita. [Player-4, Drill+2]

### manjado · Todo mundo já sabe
quando: SameStyle | sujeito: None | peso: 12
KATIA: Minha tia só acompanha novela e já sabe como o seu time joga. Avisou antes do intervalo. Você vai mudar ou ela vai continuar acertando?
- A Que saibam, e que corram => 100: Virou grito de vestiário. Fazem a mesma coisa de sempre, só que com mais gosto. [Squad+3, Crowd+2, Drill+2]
- B* Ela que aguarde => 100: A Kátia pôs no ar, com trovão. A tia gravou a novela para poder conferir. [Crowd+1]
- C Põe essa tia na linha => 70: Ela acertou a escalação ao vivo e corrigiu o Astolfo. A cidade quer um programa só dela. [Crowd+4, Board-2] / 30: Ela falou doze minutos sobre a vaga do Astolfo. O elenco ouviu de pé e pediu silêncio. [Board-3, Squad+2]

### receita · Querem a receita
quando: StyleWon | sujeito: None | peso: 10
TIAO: O pessoal de lá me parou no corredor para saber como a gente fez aquilo. Falei que foi sem querer. Não acreditaram e estão te esperando, de caneta.
- A Ensino tudo trocado => 50: Levaram três páginas do contrário. Para não se enganar, o elenco repassou a certa. [Squad+3, Drill+2] / 50: Eles ensinaram a deles também, toda trocada. Foi a conversa mais educada do ano. [Squad+2]
- B* Insiste no sem querer => 100: O Tião insistiu, sério. Depois trancou a porta, e repetiram o sem querer oito vezes. [Drill+2]

### padaria · A conversa da padaria
quando: StyleLost | sujeito: None | peso: 11
JUCA: A padaria montou o nosso time com sachê de açúcar e achou o erro em dois minutos! O sachê da ponta estava livre, chefe. Livre!
- A Me guarda uma cadeira => 60: O balcão tinha razão. Você voltou com a ideia pronta e a conta de nove cafés. [Crowd+4, Drill+3] / 40: Discutiram até o padeiro precisar do açúcar. O meio-campo acabou num pingado. [Crowd+3]
- B* Amanhã você me conta => 100: Contou hoje mesmo. Depois mandou o sachê pelo carteiro, para você ver a posição. [Crowd+1]
- C Padeiro cuida do pão => 100: A foto do time saiu da parede da padaria. Astolfo concordou: ele nem aparecia nela. [Crowd-4, Board+1]

### musculacao · Peso novo na academia
quando: FocusPhysical | sujeito: None | peso: 9
PACHECO: Chegou 1 halter de 40 quilos. Em 1 hora, 6 atletas pararam diante dele para opinar. Nenhum encostou. Ele segue com 40 quilos.
- A Cada um com a sua ficha => 100: Cargas certas, 23 fichas assinadas. Pacheco sorriu por 1 segundo. Há testemunhas. [FitAll+2]
- B* Dá uma aula, Pacheco => 100: Foram 50 minutos sobre postura. Ninguém mais se senta torto na frente dele. [FitAll+1, Squad+1]
- C Quem erguer, almoça já => 50: Ergueram em oito, gritando. Almoçaram primeiro, e o garfo também pareceu pesado. [Squad+4, FitAll-4] / 50: Ele não saiu do chão. Almoçaram todos depois, na maior união, falando mal do halter. [Squad+2, FitAll-2]

### corrida-morro · A corrida do morro
quando: FocusPhysical | sujeito: None | peso: 9
TIAO: Marquei corrida até o alto do morro. Só que na metade tem uma barraca de pamonha. Metade do time me garante que a corrida era até ali.
- A Vou atrás, com o apito => 100: Subiram até o fim. Lá de cima dá para ver a barraca inteira. Foi a pior parte. [FitAll+2, Squad-2]
- B* Pede uma para mim => 100: Voltaram cantando. A sua pamonha chegou fria e com uma mordida. O Tião nega. [Squad+4]

### soneca · A soneca do elenco
quando: FocusRest | sujeito: None | peso: 9
CIDA: Na folga, achei sete jogadores dormindo na minha despensa. Cobri todos com toalha de mesa. Um acordou e pediu história. Vem cá e decide.
- A Conta uma, Dona Cida => 100: Era a da galinha teimosa. Seis dormiram de novo. Um quis saber se ela botou o ovo. [Squad+4, FitAll+1]
- B* Apaga a luz e deixa => 100: Acordaram às quatro, novinhos, com o desenho do saco de arroz no rosto. [FitAll+2]
- C Já que acordou, treina => 100: Treinaram de cara amassada e acertaram tudo. Ninguém agradeceu, só bocejou. [Squad-3, Drill+2]

### pescaria · Folga no açude
quando: FocusRest | sujeito: Quiet | peso: 9
TIAO: {p}, que só fala bom-dia, chamou o elenco para pescar na folga. Foram oito palavras seguidas, chefe. O Zé anotou a data.
- A Vamos todos => 70: Não veio peixe nenhum. Voltaram falando baixinho, com assunto para um mês. [Squad+5, Player+6] / 30: Ele tinha dois anos de conversa guardados e soltou tudo. Os peixes saíram no começo. [Squad+2, Player+8]
- B* Vai quem gosta de calma => 100: Foram quatro, e ninguém abriu a boca. Marcaram outra, só com a cabeça. [Player+5, Squad+1]
- C Folga é em casa => 100: O grupo descansou. Ele voltou ao bom-dia de sempre, e hoje veio só o bom. [Player-5, FitAll+1]

### capitao-fala · O discurso do líder
quando: AfterLoss | sujeito: Leader | peso: 11
TIAO: {p} quer falar com o grupo antes de você. Escreveu três folhas. A primeira é só para pedir silêncio, e o vestiário já está mudo.
- A A palavra é sua => 70: Largou as folhas e falou olhando para cada um. Ninguém quis ser o primeiro a sair. [Squad+5, Player+4] / 30: Na terceira folha, leu junto a lista do mercado. O sabão em pó foi muito aplaudido. [Squad+1, Player+2]
- B* Cada um fala metade => 100: Você abriu, ele fechou. Deu menos tempo que o silêncio da primeira folha. [Squad+3, Team+1]
- C Hoje quem fala sou eu => 100: Ele dobrou o discurso em três aviões. Nenhum voou, e o grupo ficou olhando. [Player-5, Squad-1]

### esquentado · A porta do vestiário
quando: AfterLoss | sujeito: Hothead | peso: 11
ZE: {p} discutiu com a porta do vestiário depois do jogo. Ela não respondeu, e foi aí que ele ficou bravo. Está fora do lugar, chefe. Os dois estão.
- A Ele conserta, com calma => 100: Trocou a dobradiça, passou óleo e ficou testando. Astolfo economizou um marceneiro. [Player+4, Board+1]
- B* Uma volta no campo => 70: Voltou sem raiva nenhuma e segurou a porta para todo mundo passar. [Player+3, Fit-3] / 30: Foram seis voltas. Na quarta, puxou conversa com a trave. Ela também não respondeu. [Player-2, Fit-6]
- C Banco, até esfriar => 100: Ele esfriou sentado, e não gostou. O grupo agora fecha a porta com dois dedos. [Player-8, Squad+2]

### espelho · O dono do espelho
quando: AfterWin | sujeito: Vain | peso: 10
ZE: {p} trouxe de casa um espelho de corpo inteiro e pôs em cima do meu banquinho. É para ensaiar a comemoração do próximo gol.
- A Capricha nesse ensaio => 100: Já tem nove comemorações prontas. O grupo pediu que ele ensaie também o gol. [Player+7, Squad-2]
- B* O espelho é de todos => 100: Agora tem fila e senha. O Zé usa para mostrar às chuteiras como ficam de costas. [Squad+2, Player-1]
- C Aqui não, leva embora => 100: Foi para a cozinha. Dona Cida se achou ótima nele, e ninguém se arrisca a discordar. [Player-5, Squad+3]

### saudade · Saudade de casa
quando: Any | sujeito: Homebody | peso: 11
LOURDES: {p} está com saudade de casa e disfarça mal: pôs o retrato do cachorro na mesa do café. As mães acham que ele merece dois dias lá. Por unanimidade.
- A Vai, e abraça o cachorro => 100: Voltou leve e com pelo na camisa. Trouxe doce para todos. Veio lambido de um lado. [Out:2, Player+10, Squad+1]
- B* Traz a família para cá => 70: Veio até o cachorro. Dormiu encostado no Ventania, que só percebeu no dia seguinte. [Player+7, Squad+2] / 30: A mãe dele pôs a mão no tempero da Dona Cida. Estamos em trégua até o jantar. [Player+5, Squad-2]
- C Agora não dá para ir => 100: Ele entendeu. O retrato do cachorro continua na mesa, só que virado para você. [Player-5]

### festa-surpresa · A festa era surpresa
quando: AfterWin | sujeito: Partygoer | peso: 10
CIDA: {p} marcou uma festa surpresa e avisou o elenco todo. Só esqueceu de arrumar um aniversariante. O bolo está pronto. Me dá um nome para pôr nele.
- A Escreve Ventania => 60: O jabuti foi apagar a vela. Chegou nela à uma e meia, e todo mundo esperou. [Squad+6, FitAll-5] / 40: Ele dormiu antes do parabéns. Saíram todos cedo, na ponta do pé, para não acordar. [Squad+5, FitAll-2]
- B* Festa até as dez, hein => 100: Para caber até as dez, começaram às três da tarde. Nunca foram tão pontuais. [Squad+3, FitAll-3]
- C Guarda esse bolo, Cida => 100: Está na geladeira, com o lugar do nome em branco. Ele abre a porta, olha e suspira. [Player-4, Squad-1]

### marcador · Sombra
quando: Any | sujeito: Hardworker | peso: 9
TIAO: {p} treinou marcação a semana toda e não desligou mais. Ontem seguiu o carteiro por dois quarteirões. A nossa carta foi parar na outra rua.
- A Então marca no treino => 70: Ninguém recebeu uma bola limpa. O time teve de aprender a se mexer. Até o Tião. [Player+6, Drill+4] / 30: Grudou tanto no colega que almoçaram juntos. Viraram compadres na sobremesa. [Player+4, Squad+2]
- B* Deixa o carteiro em paz => 100: Foi para casa e dormiu dez horas, de lado, fechando a passagem do corredor. [Player-1, Fit+4]

### titular-cobra · Uma conversa sobre lugar
quando: Any | sujeito: Benched | peso: 12
TIAO: {p} anota num caderno todos os minutos que joga. É um caderno fino, chefe. Ele deixou aberto na sua mesa, com a caneta do lado.
- A Você vai jogar. Palavra => 100: Ele pediu por escrito. O Zé guardou a cópia dentro de uma chuteira de confiança. [Player+10, Promise:starter]
- B* Preenche no treino => 100: Treinou até apagarem a luz. Anotou esses minutos também, com letra menor. [Player-3, Fit-2]
- C O lugar hoje tem dono => 100: Ele fechou o caderno bem devagar. O dono do lugar passou a chegar mais cedo. [Player-8, Squad+1]

### fora-de-lugar · Cada um no seu lugar
quando: Any | sujeito: Starter | peso: 10
TIAO: {p} diz que rende mais na posição de origem. Trouxe a avó de testemunha. Ela garante que ele já engatinhava naquele pedaço do campo.
- A Volta para o seu pedaço => 100: A avó apertou a sua mão e perguntou a data. Depois apertou de novo, mais forte. [Player+8, Promise:place]
- B* O time precisa de você => 60: Aceitou, com direito a reclamar toda quinta. A quinta ficou um dia comprido. [Player-2, Team+1] / 40: Topou na hora. Quem quis conferir foi a avó, que ficou até o fim do treino. [Player+1, Team+2]

### pernas · As pernas pedem licença
quando: Any | sujeito: Tired | peso: 12
PACHECO: {p} percorreu 58 quilômetros em 20 dias. Recomendo 1 jogo fora. Ele me pediu para não contar a ninguém. Contar é o meu trabalho.
- A No próximo ele descansa => 100: Registrado, com a sua assinatura. Ele reclamou 1 vez e dormiu 11 horas. [Player+3, Promise:rest]
- B* Decido no dia do jogo => 100: Anotei "no dia". Ele já me perguntou 4 vezes que dia é esse. [Player-1]
- C Preciso dele em campo => 100: Ele gostou de ouvir. Eu separei gelo, água e 2 cópias do relatório. [Player+2, Fit-4]

### cobranca-promessa · Palavra é palavra
quando: Chain | sujeito: Any | peso: 1
TIAO: {p} veio falar da sua promessa. Trouxe a cópia do Zé, e o prazo já passou. Ele não levantou a voz, chefe. Eu preferia que tivesse levantado.
- A O erro foi meu. Ele joga => 100: Ele apertou a sua mão. O Zé fez outra cópia, agora com a letra bem maior. [Player+6, Squad+1, Promise:starter]
- B* As coisas mudaram => 100: Ele disse que entendeu. Saiu, deixou a porta aberta, e ninguém quis ir fechar. [Player-6, Squad-2]
- C Aqui decido eu => 100: Ficou decidido. No almoço só se ouviu o talher. Astolfo achou que foi firmeza. [Player-12, Squad-3, Board+1]

### promessa-cumprida · O Zé rasgou o papel
quando: Chain | sujeito: Any | peso: 1
ZE: Você cumpriu o que prometeu para {p}. Rasguei o papel, que é a regra. Guardei só um pedacinho. Palavra cumprida eu coleciono, chefe.
- A* Palavra dada, Zé => 100: O pedacinho foi para a parede do roupeiro. O elenco passa e lê, mesmo sem dar para ler. [Player+4, Squad+2]
- B Não precisa espalhar => 100: Ele não espalhou. Só contou para o Tião, que contou para o ônibus, que tem janela. [Player+4, Crowd+1]

## Fora de E03
Treino por jogador, cursos, auxiliar contratado, instruções individuais, funções, marcação homem a homem, bola parada ensaiada, editor de formação. O motor já lê funções e instruções; só voltam se o teste aberto pedir.

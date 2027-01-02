# Copas e estadual

summary: desenho de E05, com estadual de cinco jogos, Copa do Brasil de 64 clubes em jogo único, calendário de 2027, peso de divisão, telas e 20 acontecimentos

Decisões do responsável pelo jogo em 01/01/2027. Números de partida, em `Resources/Data/cups.json`. Referência: `../data/sample/competicoes/copa-do-brasil-2027.ron`, `estadual-*.ron` e `../crates/core/src/competitions/`.

## Em uma frase
O ano começa com um campeonato curto contra vizinhos e, no meio da liga, uma quarta-feira pode derrubar um gigante ou cansar o time para domingo.

## O que mudou em relação ao jogo antigo
| No Rust | Aqui | Motivo |
|---|---|---|
| 27 estaduais, cada um com a sua fórmula e até 11 datas | Uma fórmula só, 8 clubes, 3 a 5 jogos | Cabe em 30 minutos e se explica em uma linha |
| Copa do Brasil com 126 clubes, bye e jogos de ida e volta | 64 clubes, seis fases, jogo único | Cada quarta decide alguma coisa |
| Nordeste, Verde, Sul-Sudeste, Supercopa | Fora | Repetem a mesma emoção |

## Estadual
- **Quem joga:** os 8 clubes mais fortes do estado de quem treina; o seu entra sempre. Todos os 27 estados têm 8 ou mais clubes nos dados.
- **Fórmula:** dois grupos de 4, jogos só de ida (3 rodadas). Os 2 primeiros vão à semifinal: 1º de um grupo em casa contra o 2º do outro. Final em jogo único, na casa de quem fez mais pontos.
- **Empate** na semifinal e na final: direto para os pênaltis.
- **Grupos:** o sorteio separa os 2 mais fortes, e o resto é livre.
- **Meta:** não muda a da diretoria. Título +6 na diretoria, +10 na torcida, +4 de reputação. Cair na primeira fase: -3 na torcida.
- **Nos outros 26 estados** ninguém joga: o campeão sai de um sorteio com peso pela força, para o jornal.
- Cartões do estadual zeram no fim dele. Cansaço, moral e lesão são os da carreira.

## Copa do Brasil
- **Quem joga:** os 60 clubes das três séries e os 4 mais fortes da reserva. Potes: 32 mais fortes contra 32 outros, só na primeira fase. Depois, sorteio livre a cada fase, sem chave pronta.
- **Jogo único.** O sorteio diz quem joga em casa. Empate: prorrogação de 30 minutos e pênaltis, com a tela de pênalti.
- **Suspensão por amarelos** é separada da liga: 2 na copa. Vermelho cumpre na próxima da copa.
- **Prêmio por fase vencida,** com E04: 60, 90, 150, 250, 400 e 900 mil. Sem E04, só confiança.

| Fase | Diretoria ao passar | Torcida ao passar | Ao cair |
|---|---|---|---|
| 1ª e 2ª | +1 | +3 | Torcida -2; diretoria -2 se o outro for de divisão abaixo |
| Oitavas e quartas | +3 | +5 | Torcida -1 |
| Semifinal | +5 | +8 | Nada |
| Título | +12 | +20, e reputação +12 | |

Derrubar clube de divisão acima dobra a torcida e vira capa do jornal.

## Peso de divisão
**Medido em 01/01/2027** com o motor atual e 4.000 confrontos de verdade: um clube da Série C elimina um da Série A em **50%** das vezes em casa e **33%** fora. A força média das divisões é quase igual nos dados (71, 69 e 67), então a zebra não é zebra.

Solução, só nas copas e no estadual: **por degrau de divisão de diferença, 15% a mais nas chances do time de cima e 15% a menos nas do de baixo** (em `ChanceBase`, como a tática). A tela diz: "Eles jogam duas divisões acima". Reserva conta como degrau abaixo da C.

| Peso por degrau | C elimina A, em casa | C elimina A, fora | C elimina B, casa e fora |
|---|---|---|---|
| 0 | 50% | 34% | 53% e 38% |
| 11% | 35% | 23% | 46% e 31% |
| **15%** | **30%** | **18%** | **43% e 29%** |
| 19% | 25% | 15% | 40% e 26% |

Com o mando por sorteio, a média de C contra A fica em 24%, dentro dos 10 a 25% do marco, perto do teto. Passou disso quando os elencos mudarem com o mercado, subir para 19%. Medido com 10.000 confrontos por casa e as posturas de E03.

## Calendário de 2027
| Data | O que é |
|---|---|
| Seg 08/02 | O ano começa: janela, elenco, "Quem mudou" |
| Dom 14/02, 21/02, 28/02 | Estadual, 3 rodadas |
| Dom 07/03 e 14/03 | Semifinal e final |
| Qua 31/03 | Copa, 1ª fase |
| Dom 04/04 a 11/07 | Liga, 19 rodadas, com as quartas 21/04, 19/05, 16/06 e 07/07 |
| Qua 14/04, 28/04, 12/05, 02/06 | Copa: 2ª fase, oitavas, quartas, semifinal |
| Dom 18/07 | Final da Copa, e depois o fim da temporada |

- Regra para qualquer ano: estadual nos 5 domingos que começam 7 semanas antes da 1ª rodada; copa na quarta anterior à rodada 1 e nas quartas depois do 2º, 4º, 6º e 9º domingos; final no domingo depois da última rodada.
- Entre dois jogos do mesmo clube há sempre 3 dias ou mais. Nenhuma quarta tem liga e copa.
- Quem não está na data vê "Folga: a copa segue sem você" e avança direto.
- **Tempo:** no máximo 5 jogos do estadual e 6 da copa. No comum, 4 e 2: perto de 40 minutos a mais. A temporada fica em 3 h 20, e em 4 h 30 para quem chega às finais.
- **Chega no meio do ano** em outro clube: assume o que o clube novo ainda disputa.

## O que torna cada decisão interessante
| Decisão | Um lado | O outro |
|---|---|---|
| Poupar na quarta | Pernas para domingo | Torcida, prêmio, e a chance da vida |
| Entrar fechado contra um gigante | Empate leva aos pênaltis, que são meio a meio | Trinta minutos a mais nas pernas |
| Ordem dos batedores | O melhor primeiro | O melhor por último, se chegar lá |
| Estadual como teste | Ensaiar um jeito novo sem perder ponto | Perder do vizinho dói o ano inteiro |
| Usar os garotos | Crescem com 10 jogos | O adversário não está testando nada |

## Casos difíceis
| Caso | Regra |
|---|---|
| Copa na véspera de decisão aberta | O prazo das decisões conta a copa como dia de jogo |
| Menos de 14 disponíveis | A mesma liberação de emergência da liga |
| Dois clubes do mesmo estado na copa | Podem se cruzar. É clássico se forem rivais |
| Clube da reserva na copa ou no estadual | Joga com o elenco de origem, condição 95 e moral 55: não tem ficha na carreira |
| Demissão no meio da copa | O clube antigo segue sozinho |
| Fim da temporada com a final da copa por jogar | O fechamento espera. Demissão por meta só depois dela |
| Empate total no grupo do estadual | Critérios da liga, depois sorteio |
| Walkover ou W.O. na copa | Passa o outro |
| Save de E04 aberto em E05 no meio do ano | Copa e estadual começam só na temporada seguinte |
| Estado com mais de 8 fortes e o seu é o mais fraco | Entra no lugar do 8º |

## Medidas
| Medida | Faixa |
|---|---|
| C elimina A, mando por sorteio | 10 a 25% |
| B elimina A | 25 a 42% |
| Confrontos que vão aos pênaltis | 3 a 10% |
| Campeão da copa de fora da Série A | 15 a 40% dos anos |
| Dias entre jogos do mesmo clube | mínimo 3 |
| Pontos na liga de quem poupa na quarta contra quem não poupa | poupar vale de 1 a 3 por temporada |
| Duração da temporada | até 5 horas |

## Telas
Conteúdo em x 288 a 1592 e y 104 a 892. "Campeonato" vira "Competições", com abas em x 288, y 104, 1304x52: Série, Copa, Estadual.

### Copa, a chave (E05-01)
| Peça | x, y | Tamanho | Mostra |
|---|---|---|---|
| Cabeçalho | 288, 160 | 1304x72 | Taça 48, fase, próxima data, prêmio |
| Chave | 288, 240 | 1304x652 | Só das oitavas em diante: 4 colunas de 300, cartões de 288x64. Linha do meu caminho em siena. Antes das oitavas, lista da fase em duas colunas, com o meu jogo no alto, 640x120 |
| Passado | dentro do cartão | | Placar, e "(5 x 4 pên.)" |

Eliminado: faixa "Paramos aqui" e a chave continua navegável. **Anima:** quando um jogo acaba, o escudo do vencedor desliza para o próximo cartão em 0,3 s.

### Sorteio (E05-02), cena
Tela inteira, 6 s, pulável. Mesa de 1120x240 em x 240, y 520; globo com bolinhas 192x192 em x 704, y 300; Astolfo à esquerda e a moça do sorteio à direita, 192x192. A bolinha roda, abre, e o escudo do adversário cresce até 288x336. Mostra mando e divisão.

### Estadual (E05-03)
Dois grupos lado a lado, painéis de 644x360 em x 288 e 948, y 160: 4 linhas de 56, os 2 primeiros marcados com ícone e "semi". Embaixo, 1304x364 em y 528: jogos da rodada à esquerda; semifinais e final à direita.

### Noite de copa (E05-04)
Variação do pré-jogo: céu escuro, refletores acesos, faixa com a fase e, se for o caso, "Eles jogam duas divisões acima". A torcida do menor aparece com papel picado.

### Fim de jogo de mata-mata (E05-05)
`FullTime` com uma faixa de 1536x96: "Classificado!" ou "Fim da linha", prêmio contando e a próxima data.

### Taça (E05-06), cena
Reaproveita a festa do título com a taça `trophy-copa-nacional` ou `trophy-estadual`, já feitas. No estadual, a taça é a jarra amassada.

### Vídeo na copa (E05-07)
A cena de revisão que já existe na partida (`DecisionReviewed`) passa a valer nas copas, da semifinal em diante. O motor já faz.

## Arte pedida
| Peça | Tamanho |
|---|---|
| Globo do sorteio, 8 quadros; bolinha abrindo, 6 | 48x48; 16x16 |
| Moça do sorteio, parada e mostrando | 48x48, 4 quadros |
| Mesa do sorteio | 280x60 |
| Céu de noite e refletor aceso | 480x120; 32x64, 2 quadros |
| Papel picado caindo, 8 quadros | 120x80 |
| Linhas da chave: reta, canto, encontro | 8x8 cada |
| Faixas "Classificado" e "Fim da linha" | 192x24 |
| Jarra amassada | 48x64 |
| Ícones: copa, estadual, sorteio, degrau de divisão | 16x16 |

Taças da copa e do estadual, acesas e apagadas, já estão em `extra/gallery`.

## Acontecimentos
Formato de `inbox-events.md`. Textos **(sugestão)**. Gatilhos novos: `CupDraw` (até 2 dias depois do sorteio), `CupWeek`, `GiantWeek` (o próximo jogo da copa é contra divisão acima), `CupWon` e `CupLost` (até 3 dias), `CupFinal`, `CupDerby`, `AwayTrip` (próximo jogo da copa fora, em outro estado), `StateWeek`, `StateFinal`, `AfterExtraTime` (até 2 dias). Cerca de um em cada três acontecimentos do período vem daqui. `Cash` e `Drill` são de E04 e E03.

### sorteio · As bolinhas do sorteio
quando: CupDraw | sujeito: None | peso: 14
PRESI: Fui ao sorteio da copa e pedi um adversário fácil. A moça explicou que é sorteio. Pedi de novo, mais baixo. Ela sorteou mais alto.
- A Venha quem vier => 100: A frase já está na porta do vestiário. O Juca achou pequena e escreveu no muro. [Squad+4, Crowd+2]
- B* E o café de lá, prestou? => 100: Prestou, e tinha biscoito. Ele trouxe dois no bolso do terno. Um é seu. [Board+1]
- C Da próxima, o Ventania => 100: A cidade adorou. Saindo hoje, ele chega a tempo do ano que vem. Astolfo se ofendeu. [Crowd+4, Board-1]

### gigante · Vem aí um gigante
quando: GiantWeek | sujeito: None | peso: 15
JUCA: O adversário da copa tem piscina aquecida e três campos! Nós temos uma goteira. Mas ela nunca faltou a um jogo. O que eu digo ao povo?
- A Que eles vão suar => 100: A rua inteira foi ensaiar. Cantaram alto, e a goteira acompanhou no tempo certo. [Crowd+5, Squad+4]
- B* Respeito, e medo nenhum => 100: O elenco escreveu a frase no quadro. O Tião sublinhou o nenhum. [Squad+3]
- C Que a liga vem primeiro => 100: O grupo poupou as pernas. O Juca sentou no meio-fio e ainda está lá, com a corneta. [Crowd-5, FitAll+2]

### camisa-troca · Quem troca de camisa
quando: GiantWeek | sujeito: Starter | peso: 10
TIAO: {p} já encomendou a camisa do craque deles. Mandou bilhete com o tamanho e um pedido: lavada. O jogo ainda nem foi, chefe.
- A Só se a gente ganhar => 70: Treinou com a pressa de quem tem encomenda. Até o cabide ele já comprou. [Player+6] / 30: Ficou imaginando a cena até de madrugada. De manhã, trocou de camisa com o sono. [Player+4, Fit-2]
- B* Antes, marca o craque => 100: Passou a tarde estudando cada passo do homem. Do bilhete, não falou mais. [Player-1, Drill+3]
- C Oferece a minha => 100: O craque aceitou na hora. O elenco riu até o jantar. Astolfo cobrou o seu agasalho. [Squad+4, Board-1]

### zebra · A cidade não dormiu
quando: CupWon | sujeito: None | peso: 14
PREFEITO: A cidade não dormiu! Decretei ponto facultativo até o meio-dia. Com um discurso seu na praça, vai até as seis. O povo já trouxe cadeira.
- A Falo um minuto => 60: Virou tarde inteira, com o elenco de pé no palanque. Astolfo deu autógrafo a quem não pediu. [Crowd+6, FitAll-4, Board+2] / 40: Você falou um minuto. Ele explicou o seu minuto nos trinta e nove seguintes. [Crowd+5, FitAll-2]
- B* Temos jogo, prefeito => 100: Ele inaugurou a sua ausência, com fita e tudo. O elenco dormiu até as onze. [FitAll+2, Crowd+1]
- C Troco por um gramado => 70: Ele assinou na frente de todos. Entrega em oito anos. O povo aplaudiu até o prazo. [Crowd+3, Board+1] / 30: O gramado chegou em dois dias. Nem a prefeitura sabe explicar o que aconteceu. [FitAll+3, Crowd+3]

### eliminado · Sobrou marmita
quando: CupLost | sujeito: None | peso: 13
CIDA: Fiz marmita para a próxima fase. Não tem próxima fase. Tem cento e quarenta marmitas. Tristeza de barriga vazia eu não aceito. Diz quem come.
- A A torcida, no portão => 100: O Juca foi o primeiro da fila e o último também. Só se falou do torresmo. [Crowd+5, Squad+2]
- B* O elenco, a semana toda => 100: Comeram, dormiram e comeram. Na quinta, já tinha gente sorrindo para a farofa. [FitAll+2]
- C Hoje ninguém merece => 100: Treinaram calados e certinhos. Dona Cida almoçou na sua frente, sem piscar. [Squad-5, Drill+2]

### viagem-longa · Catorze horas de estrada
quando: AwayTrip | sujeito: None | peso: 12
TIAO: A viagem da copa dá catorze horas. O motorista conhece um atalho de dezesseis. Falou com tanto orgulho que eu não tive coragem de fazer a conta.
- A Vamos pelo atalho => 50: Era o caminho da família dele. Almoçaram na casa de três tias, no mesmo dia. [Squad+5, FitAll-5] / 50: O atalho passava por dentro de um rodeio. Chegaram de manhã, e de chapéu. [Squad+6, FitAll-7]
- B* Pela estrada, com parada => 100: Foram cinco paradas, todas por causa do Tião e da garrafa térmica dele. [FitAll-3, Squad+1]
- C Vamos de avião => 100: Era um avião bem pequeno. Chegaram cedo, descansados e sem soltar a poltrona. [Cash-60, FitAll+2, Squad-1]

### hotel-galo · O galo do hotel
quando: AwayTrip | sujeito: None | peso: 10
PACHECO: Há 1 galo no hotel. Cantou às 3h10, às 3h40 e às 4h05. O elenco dormiu 5 horas. O galo, segundo a recepção, está ótimo.
- A Troca de hotel => 100: O novo tem 0 galos. Dormiram 8 horas. Só 1 acordou às 3h10, por costume. [Cash-15, FitAll+2]
- B* Tampão de ouvido => 100: Não ouviram o galo, nem o despertador, nem a preleção. Dormiram de ouvido cansado. [FitAll-1, Drill-1]
- C Ele vai com a gente => 60: Viajou na janela e canta a cada gol do treino. O treino das 3h10 foi o mais animado. [Squad+5, FitAll-3] / 40: O dono cobrou diária dele. O galo ficou no quarto com vista. Nós, no dos fundos. [Squad+3, FitAll-3, Cash-2]

### poupar-copa · Dois jogos, um time só
quando: CupWeek | sujeito: None | peso: 14
TIAO: Quarta tem copa e domingo tem liga. Fiz duas escalações, uma para cada dia, e ficaram ótimas. O problema é que são as mesmas pernas.
- A Força máxima na quarta => 100: O elenco vibrou, e a cidade comprou amendoim. As pernas não foram consultadas. [Squad+4, FitAll-2, Crowd+2]
- B* Metade e metade => 100: Cada metade acha que é a titular. O Tião concordou com as duas, em separado. [Squad+1]
- C Quarta é dos meninos => 100: Os meninos já estão aquecendo. Ainda é segunda. O Juca pediu a lista e leu três vezes. [Squad+1, Crowd-3, FitAll+2]

### penalti-treino · Fila na marca do pênalti
quando: CupWeek | sujeito: None | peso: 12
TIAO: Copa às vezes acaba em pênalti, então fizemos fila para treinar. Até o Zé bateu: com jeito, com carinho e por cima do muro.
- A Cem para cada um => 60: Lá pela de número oitenta, pararam de pensar. Foi quando começaram a acertar. [Drill+2, Squad+2, FitAll-3] / 40: Lá pela de número oitenta, ninguém sabia de quem era a vez. Bateram dois juntos. [Squad+3, FitAll-3]
- B* Cinco bem batidos => 100: Foram cinco, no capricho. O resto do elenco fez o papel da torcida e o da vaia. [Squad+2]
- C O goleiro dá a aula => 100: Ele contou de qual canto não gosta. Agora todos sabem, e ele pediu sigilo. [Squad+1, Team+1]

### estadual-vizinho · A cidade do lado
quando: StateWeek | sujeito: None | peso: 13
JUCA: Estadual é contra a cidade do lado! Meu cunhado torce para eles e vem almoçar no domingo. Minha irmã já trocou os pratos pelos de plástico.
- A Esse almoço é nosso => 100: Penduraram a foto do cunhado no vestiário. Ninguém quer perder para aquele sorriso. [Squad+3, Crowd+4]
- B* É só um jogo, Juca => 100: Ele levou o recado para a torcida. No caminho, virou: não é só um jogo. [Crowd+2]
- C Traz o cunhado aqui => 60: Cornetaram juntos os dois times, em duas vozes. Astolfo cobrou dois ingressos. [Crowd+5, Board+1] / 40: Discutiram pelo lugar na sombra. O Ventania chegou no fim e ficou com ele. [Crowd+2]

### campo-torto · O campo tem subida
quando: StateWeek | sujeito: None | peso: 11
TIAO: Fui ver um campo do estadual. Um lado é mais alto. O zelador discorda: diz que o outro é que é mais baixo. Pus a bola no meio, e ela foi embora.
- A Treinamos na ladeira => 100: Já sabem tocar morro acima. Morro abaixo, a bola sabe sozinha. [Drill+5, FitAll-3]
- B* Ganho no cara ou coroa => 100: Você treinou a moeda a tarde inteira. O elenco narrou e comemorou cada coroa. [Squad+2]
- C Manda nivelar => 50: Foi um homem só, com uma colher de pedreiro. Ele pediu para você não ter pressa. [Cash-5, Board-1] / 50: O prefeito passou, gostou e inaugurou a subida. Já tem até mirante. [Crowd+3]

### taca-amassada · A taça do estadual
quando: StateFinal | sujeito: None | peso: 15
PREFEITO: A taça do estadual chegou amassada. Mandei desamassar, e ela voltou com bico e alça. Não é mais taça, é jarra. Mas que jarra!
- A Vai ser suco da vitória => 100: Dona Cida já separou a laranja. O elenco nunca quis tanto ganhar uma jarra. [Squad+5, Crowd+2]
- B* Jarra também se ergue => 100: Ensaiaram erguer com a jarra da cozinha. Estava cheia, e ninguém parou de rir. [Squad+3]
- C Taça tem que ser taça => 100: Ele abriu concorrência para outra. Até agora, só a jarra se inscreveu. [Board+2, Crowd-1]

### final-terno · O casaco da final
quando: CupFinal | sujeito: None | peso: 16
LOURDES: As mães fizeram um casaco para você usar na final. Somos dezoito, e cada uma costurou um pedaço sem ver o da outra. Você vai adorar.
- A Visto com orgulho => 100: Uma manga chega antes da outra. A torcida já acena de volta para as duas. [Crowd+5, Squad+4]
- B* Vou com o de sempre => 100: Elas desmancharam e fizeram uma manta. Cobre o banco inteiro, com o Tião no meio. [Squad+3]
- C Serve direitinho no Tião => 100: Ele não tira desde quinta. Com aquilo na preleção, o elenco perdeu o medo da final. [Squad+5]

### final-madrugada · Ninguém dorme na véspera
quando: CupFinal | sujeito: Leader | peso: 14
TIAO: São duas da manhã, e {p} está medindo o corredor do vestiário com os pés. Deu 212 passos. Ele acha muito para uma final. Quer baixar.
- A Vou contar junto => 100: Fecharam em 208. Ele foi dormir com um recorde, e o corredor inteiro soube. [Player+8, Squad+2, Fit-3]
- B* Chá e cama, já => 100: Dona Cida levou o chá e a autoridade. Ele dormiu antes do açúcar. [Player+3, Fit+2]
- C Acorda todo mundo => 50: Vinte e três contando baixinho, de meia. No último passo, ninguém quis voltar. [Squad+6, FitAll-4] / 50: Cada um achou um número. Às quatro, mandaram buscar a fita métrica do Zé. [Squad+2, FitAll-4]

### var-copa · O juiz da televisão
quando: CupWeek | sujeito: None | peso: 9
KATIA: A reta final da copa tem árbitro de vídeo. Seu Nonô ligou: quer rever o dia em que a Mimosa, a vaca dele, entrou num campo. Foi legal ou não foi?
- A Foi lance legal => 100: Seu Nonô gravou a resposta e toca para ela no curral. Diz que o leite melhorou. [Crowd+2]
- B* Isso é com o juiz => 100: O juiz pediu a gravação. São quatro horas dela mastigando, e o elenco viu todas. [Crowd+1, Squad+1]
- C Estava adiantada => 100: Deu mesa-redonda de duas horas. A cidade se dividiu, com uma cerca no meio. [Crowd+3]

### reserva-heroi · Um nome no caderno
quando: CupWon | sujeito: Youngster | peso: 12
BIA: Oi, é a Bia. {p} acenou para mim na noite da copa. Ele vai jogar sempre? É que eu já escrevi o nome dele no caderno, e foi de caneta.
- A Pode deixar de caneta => 100: Ela leu a resposta na frente da escola inteira. Ele pediu para ver a página. [Player+9, Promise:starter]
- B* Depende do jogo, Bia => 100: Ela escreveu DEPENDE do lado, a lápis. Ele achou justo e mandou uma borracha. [Player+3]
- C Pergunta para ele => 100: Ela perguntou. Ele ficou vermelho, e o elenco inteiro respondeu por ele. [Player+2, Squad+1]

### premio-copa · O dinheiro da fase
quando: CupWon | sujeito: None | peso: 11
PRESI: Entrou o prêmio da fase! Pensei em dividir: uma parte para o elenco e outra para uma placa com o meu nome. A placa já está encomendada.
- A Tudo para o elenco => 100: O vestiário gritou o nome do Astolfo. Ele disse que gritado não dá para polir. [Squad+5, Cash-20, Board-1]
- B* Guarda no caixa => 100: Ele guardou e adiou a placa. Por enquanto, usa um crachá maior. [Board+2]
- C Placa com todo mundo => 100: Saiu com quatro metros, e tem até o Zé. O nome do Astolfo ficou em cima, com luz. [Cash-10, Squad+4, Crowd+2]

### torcida-caravana · A caravana do Juca
quando: AwayTrip | sujeito: None | peso: 11
JUCA: Vamos em três ônibus! Um para o povo, um para a bateria e um para a farofa. Falta pagar o da farofa, que é o que não pode faltar.
- A O clube paga a farofa => 100: Ela chegou antes de todos e guardou o lugar. Até o bilheteiro de lá pediu um prato. [Cash-10, Crowd+6]
- B* Põe tudo em dois => 100: A farofa viajou dentro do bumbo. O som ficou crocante, e ninguém reclamou. [Crowd+2]
- C Torçam daqui mesmo => 100: O Juca virou a corneta para a estrada e soprou. Astolfo adorou: não gastou nada. [Crowd-5, Board+1]

### prorrogacao-perna · Depois dos 120 minutos
quando: AfterExtraTime | sujeito: None | peso: 16
PACHECO: Foram 120 minutos. Examinei 14 pares de pernas: todas inteiras e todas contra o treino de amanhã. A votação deu 28 a 0.
- A Folga para as 28 => 100: Folga cumprida. 9 dormiram no ônibus, 4 no corredor e 1 no meio do almoço. [FitAll+5, Drill-3]
- B* Só água e conversa => 100: Não temos piscina. O Zé cedeu o tanque dos meiões. Entraram de 2 em 2, cantando. [FitAll+3, Squad+2]
- C Treino curto, de quadro => 100: Foram 25 minutos diante do quadro. Aprenderam a jogada. Nenhum se despediu. [Drill+3, Squad-2]

### classico-copa · O mesmo vizinho de novo
quando: CupDerby | sujeito: None | peso: 15
JUCA: Caímos contra eles na copa também! Fui pintar o pano, e ele não aceitou mais tinta. Descascou, e apareceu a faixa do meu avô. Dizia a mesma coisa!
- A Então estende a do avô => 100: Os mais velhos reconheceram a letra. Os mais novos aprenderam a música na hora. [Crowd+5, Squad+3]
- B* Guarda a voz, Juca => 100: Até o jogo, ele só fala por bilhete. Os bilhetes vêm em letra maiúscula. [Crowd+2]
- C Pinta uma pomba da paz => 50: Saiu igualzinha ao Ventania, de asas. A cidade já pediu a camiseta. [Crowd+4] / 50: Os vizinhos acharam que era deboche. O elenco achou ótimo que acharam. [Crowd-2, Squad+2]

## Fora de E05
Copa do Nordeste e outras regionais, Supercopa, ida e volta, gol fora, fórmula própria de cada estadual, vaga da copa pelo estadual. A Libertadores é E07.

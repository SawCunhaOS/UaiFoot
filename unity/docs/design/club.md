# Meu clube

summary: desenho de E06, com obras que mudam a cena do estádio, patrocinador com exigência, base e peneira, telas e 20 acontecimentos

Decisões do responsável pelo jogo em 01/01/2027. Números de partida, em `Resources/Data/club.json`. Depende do caixa de E04 (`market.md`). Referência: `../crates/rules/src/club_rules.rs`, `../crates/core/src/gestao/estadio.rs`, `patrocinio.rs` e `living_world/peneira.rs`.

## Em uma frase
Uma obra por vez, um patrocinador e uma garotada: quem joga deixa no clube uma marca que se vê na tela e continua lá quando vai embora.

## O que ficou de fora do jogo antigo
| No Rust | Aqui | Motivo |
|---|---|---|
| Quatro setores, preço por setor e por competição, sócios | Um estádio, um preço, bilheteria automática | Preço de ingresso vira planilha |
| Oito tipos de obra, iluminação obrigatória, estádio emprestado | Cinco obras de 3 níveis | Cada uma muda um desenho e um número |
| Quatro cotas de patrocínio, metas por competição, multa | Um patrocinador com uma exigência | Uma decisão boa no lugar de quatro mornas |
| Show, gramado de 0 a 100, clima, altitude | Gramado é uma obra; o resto sai | Não se decide nada com eles |

## Ritmo
**Uma decisão por mês.** A cada 4 rodadas chega a "Conversa do mês" do Astolfo, no máximo 5 por ano, sempre com uma destas, nesta ordem: patrocinador vencendo, obra pronta, base, obra parada por falta de escolha, sobra de caixa. Ela leva à tela do clube. Quem não quer cuidar disso responde "Você decide", e ele escolhe a mais barata.

## Obras
Uma por vez. Paga metade no começo e metade na entrega. Prazo em rodadas; dias sem jogo fora da temporada contam 1 rodada por semana.

| Obra | Nível 1, 2, 3: custo em mil (Série C) | Rodadas | Muda no jogo | Muda na cena |
|---|---|---|---|---|
| Arquibancada | 300, 700, 1.500 | 5, 8, 12 | Bilheteria +12% por nível | Tábuas, cimento, anel coberto |
| Gramado | 120, 260, 500 | 2, 3, 4 | Risco de lesão em casa -10% por nível; Toque curto e Pelas pontas +1% nas chances em casa | Terra, remendo, listras |
| Centro de treino | 200, 450, 900 | 4, 6, 9 | +1 de condição por dia no nível 2; ensaio tático +0,5 por dia por nível | Campinho, galpão, academia |
| Casa da base | 180, 400, 800 | 4, 6, 9 | Peneira com +1 candidato por nível; talento +1 por nível | Varal, beliche, biblioteca |
| Vestiário | 100, 220, 400 | 2, 3, 4 | Moral volta para +1 por nível (56, 57, 58) | A cena do vestiário ganha pintura, ventilador, sofá |

- Custo x 1,2 na B e x 1,6 na A.
- Cada clube começa com níveis pela divisão e pela força: soma 1 a 3 na C, 4 a 7 na B, 7 a 11 na A. Os níveis são do clube e ficam quando você sai. Voltou anos depois? Estão lá, com uma placa: "Obra do tempo de (seu nome)".
- **Os outros clubes** sobem um nível a cada 3 anos, em média. Não simulam obra.
- Durante a obra da arquibancada, bilheteria -15%. Nas outras, nenhum prejuízo.
- Falta dinheiro na entrega: a obra para, com lona, até haver. Não se perde o que foi pago.

## Patrocinador
No começo do ano, ou quando o contrato acaba, chegam **3 propostas**. Contrato de 1 ano.

| Tipo | Paga por rodada, Série C | Exigência | Se falhar |
|---|---|---|---|
| Tranquilo | 15 | Nenhuma | |
| Com meta | 24 | Uma, conferida na data | Paga metade dali em diante |
| Ousado | 36 | Uma difícil, e um pedido estranho pela caixa de entrada | Vai embora na hora, diretoria -4 |

x 1,3 na B e x 2 na A, e +1% por ponto de reputação acima de 20. Exigências possíveis: estar até a posição da meta na rodada 10; 3 vitórias seguidas em algum momento; 20 gols até a rodada 12; usar sempre a Ofensiva em casa; ter alguém da base em 5 jogos; não receber vermelho por 5 rodadas; passar da 1ª fase da copa.

As marcas são inventadas e engraçadas, com logotipo de 2 cores: Guaraná do Bigode, Colchões Soneca, Funerária Boa Viagem, Parafusos Aperta Mais, Rádio Roça, Supermercado Leve Dois, Tratores Devagar, Pão de Queijo da Cida (o favorito do elenco: +2 de moral ao assinar). Nenhuma parecida com marca de verdade, e **nenhuma casa de aposta**.

A marca aparece na camisa da cena do clube, na placa do campo e no jornal.

## Base
- **Peneira:** uma por ano, na semana depois da rodada 6. Vêm de 3 a 6 garotos de 16 a 18 anos. Cada um faz uma cena curta (drible, chute, defesa) e tem um comentário do Tião. Escolhem-se até 2.
- O comentário acerta o talento em 75% dos casos: "nunca vi igual", "promete", "esforçado". Quem joga aposta.
- **Casa da base:** até 6 garotos. Crescem na virada como os outros, com +1 por nível da casa.
- **Subir ao profissional:** qualquer hora, um toque. Salário de 1 mil por rodada, contrato de 3 anos. Aos 19 anos, sobe ou vai embora.
- **Estreia:** na primeira vez em campo, a partida para 2 s: nome, idade, "da casa" e a mãe na arquibancada. Gol na estreia vira capa do jornal.
- Quem veio da base tem um ícone de casa para sempre, e a torcida aceita pior a venda dele (-5).

## Economia
| Entra | Sai |
|---|---|
| Patrocínio; bilheteria maior com a arquibancada; venda de garotos | Obra; salário dos garotos |

Na Série C, um clube do meio sobra perto de zero por ano. Com patrocínio "com meta", sobram cerca de 450 mil: uma obra de nível 1 ou 2 por ano, **ou** um reforço. Arquibancada nível 1 rende perto de 200 mil por ano e se paga em 18 meses. É a única que dá dinheiro, por isso é a mais cara e atrapalha enquanto sobe.

## O que torna cada decisão interessante
| Decisão | Um lado | O outro |
|---|---|---|
| Obra ou reforço | Fica para sempre, demora | Joga domingo |
| Arquibancada ou gramado | Dinheiro para depois | Menos gente no médico agora |
| Patrocínio ousado | Mais que o dobro | Uma exigência que mexe na tática |
| Garoto "esforçado" ou vaga guardada | Talvez o Tião tenha errado | Só cabem 6 |
| Subir aos 17 | Joga, cresce e ganha a torcida | Erra agora |

## Casos difíceis
| Caso | Regra |
|---|---|
| Sair do clube com obra no meio | O clube termina. Você vê se voltar |
| Cair de divisão | Patrocinador fica até o fim do ano; a seguinte vem com o valor da divisão nova |
| Exigência impossível por lesão ou calendário | A exigência de base só é oferecida se houver garoto; a de copa, se a copa ainda vem |
| Casa da base cheia na peneira | A escolha pede quem sai, com despedida curta e sem humilhar |
| Garoto sobe e o elenco tem 30 | Recusa com o motivo |
| Nível máximo em tudo | A conversa do mês passa a oferecer só patrocínio e base. Aparece a placa "Aqui não cabe mais nada" |
| Caixa negativo | Nenhuma obra começa. As que estão no meio param |
| Save de E05 aberto em E06 | Níveis pela divisão e força; patrocinador na próxima conversa |
| Clube pequeno que chega à Série A com nível 1 | Joga no mesmo estádio. Ninguém é proibido de jogar em casa |

## Medidas
| Medida, 20 temporadas x 20 seeds | Faixa |
|---|---|
| Clubes que passam por caixa abaixo de zero em algum ano | 5 a 15% |
| Obras completas por clube de quem joga, por ano | 0,7 a 1,5 |
| Anos para chegar ao nível 3 em tudo, na Série C | 8 ou mais |
| Cada obra é a primeira escolha do piloto cuidadoso em algum caso | 5 de 5 |
| Patrocínio ousado cumprido | 35 a 60% |
| Garotos da base que viram titulares em 5 anos | 1 a 3 por clube |
| Decisões por mês | 1 |

## Telas
Conteúdo em x 288 a 1592 e y 104 a 892. "Meu clube" entra no menu, ícone `club`.

### Meu clube (E06-01)
| Peça | x, y | Tamanho | Mostra |
|---|---|---|---|
| Cena | 288, 104 | 1304x472 | O estádio inteiro, 324x117 em pixel de arte, a 4. Cinco lugares clicáveis: arquibancada ao fundo, gramado no meio, galpão do treino à esquerda, casa da base à direita, porta do vestiário embaixo. Cada um com 3 versões e tapume de obra |
| Painel "Obra" | 288, 584 | 640x308 | Sem obra: cinco linhas de 48 com nível em 3 casas, efeito do próximo e custo. Com obra: barra, rodadas que faltam e o pedreiro trabalhando |
| Painel "Patrocinador" | 936, 584 | 324x308 | Logotipo 128x64, paga por rodada, exigência e quanto falta |
| Painel "Base" | 1268, 584 | 324x308 | Até 6 rostos de 72, idade; o que o Tião acha; "Subir" |

**Anima:** nuvens, bandeira, torcida que chega conforme a confiança, pedreiro na obra, garotos jogando bola, Ventania atravessando a cena em 90 s. Passar o foco em um lugar acende a borda dele.

### Inauguração (E06-02), cena
Tela inteira, 4 s, pulável: antes e depois lado a lado com uma cortina, prefeito e tesoura, fita, aplauso. O número novo conta.

### Três propostas (E06-03), janela
1200x560 em x 200, y 170. Três cartões de 376x440: logotipo, valor em 72, exigência com ícone, camisa com a marca. Mostra a conta do ano inteiro.

### Peneira (E06-04)
Tela inteira no campinho. Cada garoto entra, faz o lance em 2 s e fica na fila: cartões de 248x296 em y 560. Embaixo, comentário do Tião e vagas. Botões "Fica" e "Boa sorte". Quem não fica ganha um aperto de mão e um lanche da Dona Cida.

### Estreia (E06-05), faixa na partida
1600x200 em y 350, 2 s: rosto, nome, idade, "da casa", e a mãe com o cartaz.

### Placa (E06-06)
Na cena, tocar na placa mostra as obras do seu tempo. Vai para a aba Clube da galeria.

## Arte pedida
| Peça | Tamanho em pixel de arte |
|---|---|
| Fundo do estádio, com céu | 324x117 |
| Arquibancada, 3 níveis e obra | 324x48 cada |
| Gramado, 3 níveis e obra | 200x40 cada |
| Centro de treino, 3 níveis e obra | 72x48 cada |
| Casa da base, 3 níveis e obra | 72x48 cada |
| Vestiário, porta com 3 níveis; interior em 3 versões de `lockers` | 40x40; 480x120 |
| Pedreiro, martelando e acenando | 32x32, 6 quadros |
| Garotos da base, 4 tons, correndo e chutando | 24x24, 6 quadros |
| Logotipos das 8 marcas | 32x16 |
| Prefeito com tesoura, fita | 48x48; 96x16, 6 quadros |
| Mãe com cartaz | 48x48, 4 quadros |
| Ícones das 5 obras, casa da base, patrocínio | 16x16 |

## Acontecimentos
Formato de `inbox-events.md`. Textos **(sugestão)**. Efeitos novos: `Works±n` (rodadas a menos ou a mais na obra; positivo adianta) e `Youth±n` (pontos de evolução para um garoto da casa, sorteado, aplicados na virada). Gatilhos novos: `Building`, `BuildDone` (até 7 dias), `SponsorOn`, `NoSponsor`, `YouthTrial` (semana da peneira), `YouthUp` (garoto subiu há até 7 dias), `MonthReview` (semana da conversa). Sujeito novo: `Academy` (veio da base e está no elenco).

### obra-barulho · A britadeira das sete
quando: Building | sujeito: None | peso: 12
TIAO: A britadeira começa às sete, junto com o treino. O apito não se ouve. Estou usando uma bandeira, um espelho e fé.
- A Obra só depois do almoço => 100: Os operários agora assistem ao treino. Um corrigiu a linha de impedimento. [Works-1, Drill+3, Squad+1]
- B* Treinamos com barulho => 100: Domingo a torcida deles parecia uma biblioteca. [Squad+2, Drill-1]
- C Eles começam às cinco => 100: O alojamento inteiro acordou às cinco. O galo também, atrasado. [Works+1, FitAll-4]

### obra-fossil · Acharam um osso na obra
quando: Building | sujeito: None | peso: 10
PRESI: Acharam um osso enorme embaixo da arquibancada. Pode ser um dinossauro. Pode ser o churrasco de 1998.
- A Chama a universidade => 40: É importante. Ganhamos uma plaquinha e três visitas de escola. [Works-1, Crowd+5] / 60: Era o churrasco. Ela pediu a receita. [Works-1, Squad+3]
- B* Cobre e continua => 100: A Mimosa desviou do lugar. Ninguém perguntou nada. [Board+1]

### tijolo-nome · Um tijolo com o seu nome
quando: Building | sujeito: None | peso: 12
JUCA: A torcida quer vender tijolo com nome para ajudar a obra. Eu já reservei o meu. É aquele torto.
- A Vende para todo mundo => 70: Foram trezentos tijolos. A parede ficou uma lista de presença. [Cash+30, Crowd+4] / 30: Cada um quis escolher o lugar do seu. [Cash+30, Crowd+3, Works-1]
- B* Só uma fileira => 100: Uma fileira bonita, com o torto no meio. [Cash+10, Crowd+2]
- C Tijolo sem nome => 100: Ele escreveu o dele de giz. Toda noite. [Crowd-3]

### inauguracao · A tesoura do prefeito
quando: BuildDone | sujeito: None | peso: 16
PREFEITO: Vim inaugurar! Trouxe a tesoura, a fita e o discurso. A fita é curta. O discurso, não.
- A Corta logo, prefeito => 60: Cortou a fita, o microfone e a gravata do Astolfo. [Crowd+4, Board-1] / 40: Cortou em silêncio. Foi o melhor discurso dele. [Crowd+4, Board+2]
- B* Inaugura no intervalo => 100: Falou por cima do segundo tempo inteiro. [Crowd+2]
- C Quem corta é a Bia => 100: Ela cortou torto e agradeceu à professora. [Crowd+6, Board-1]

### patrocinio-estranho · Uma marca de respeito
quando: NoSponsor | sujeito: None | peso: 13
PRESI: A Funerária Boa Viagem quer patrocinar a camisa. O lema é "a gente espera por você". Paga em dia.
- A Dinheiro é dinheiro => 50: Os adversários entram em campo pensativos. [Cash+40, Squad-2, Crowd-2] / 50: A torcida adotou o lema. Com corneta. [Cash+40, Crowd+3]
- B* Agradece e recusa => 100: Mandaram flores. Muitas flores. [Board-1]
- C Só na placa do fundo => 100: Fica atrás do gol deles. Ajuda na concentração. [Cash+15, Squad+1]

### patrocinio-foto · A foto do patrocinador
quando: SponsorOn | sujeito: Vain | peso: 11
PRESI: O patrocinador quer {p} na propaganda. Ele aceitou antes de saber do quê. É de colchão.
- A Libera um dia => 60: Ficou ótimo. Ele dormiu no cenário até segunda. [Cash+20, Player+6, Fit+2] / 40: Foram 140 fotos. Em 139 ele está penteando o cabelo. [Cash+20, Player+5, Fit-4]
- B* Só depois do treino => 100: Saiu de olheira. O colchão vendeu muito. [Cash+10, Player+2]
- C Vai o Tião => 100: Vendeu o triplo. Ele agora cumprimenta deitado. [Cash+20, Player-5, Squad+3]

### patrocinio-cor · Uma cor mais alegre
quando: SponsorOn | sujeito: None | peso: 11
PRESI: O patrocinador sugere trocar a cor da camisa por um roxo com brilho. Ele disse "sugere" três vezes.
- A Só no treino => 100: Brilha tanto que treinamos sem refletor. [Cash+15, Squad+1]
- B* A cor é sagrada => 100: O Juca chorou, pintou e cantou, nessa ordem. [Crowd+4, Board-2]
- C Aceita por um jogo => 100: O roxo foi visto do espaço. A torcida, também, de costas. [Cash+50, Crowd-7]

### menino-base · O menino da peneira
quando: YouthTrial | sujeito: None | peso: 16
TIAO: Na peneira veio um menino que dribla até a fila. Passou na frente de trinta sem ninguém notar.
- A Traz para treinar => 70: Já driblou o Tião, o cone e o horário do ônibus. [Youth+2, Squad+1] / 30: Ele dribla bem. Agora falta devolver a bola. [Youth+1]
- B* Anota o telefone => 100: Ele driblou a caneta. Anotamos na segunda tentativa. [Youth+1]

### base-almoco · Base come o dobro
quando: Any | sujeito: None | peso: 10
CIDA: Os meninos da base comem o dobro do profissional. Ontem um repetiu o prato e a panela.
- A Dobra a compra => 100: Cresceram dois centímetros até sexta. Impressão da Dona Cida. [Cash-10, Youth+2]
- B* Um prato caprichado => 100: Caprichado virou medida oficial. Cabe um tatu dentro. [Youth+1]
- C Cada um traz de casa => 100: Trouxeram. A Dona Cida provou de todos e deu nota baixa. [Cash+5, Youth-1, Crowd-2]

### estreia-base · Hoje tem estreia
quando: YouthUp | sujeito: Academy | peso: 18
LOURDES: {p} vai para o profissional. A mãe comprou ingresso para a rua toda. Ele sabe? Ele não sabe.
- A Lugar na primeira fila => 100: Trinta e oito pessoas acenando ao mesmo tempo. Ele tropeçou sorrindo. [Player+10, Crowd+4, Promise:starter]
- B* Conto depois do jogo => 100: Ele ouviu o próprio nome em trinta e oito vozes. Deduziu. [Player+6]
- C Hoje sem visita => 100: A rua toda ouviu no rádio, bem alto, no portão. [Player-3, Drill+2]

### irmao-menor · O irmão é melhor
quando: Any | sujeito: Academy | peso: 11
TIAO: {p} disse que bom mesmo é o irmão mais novo. O irmão tem sete anos e já pediu para ver o contrato.
- A Traz o irmão domingo => 100: Entrou de mãos dadas e deu instrução ao lateral. [Player+5, Crowd+3]
- B* Hoje o craque é você => 100: Ele treinou com o bilhete do irmão no meião. [Player+4]

### busca-escola · Boletim na mesa
quando: Any | sujeito: Academy | peso: 11
LOURDES: O boletim de {p} chegou. Nota alta em educação física. Nas outras, ele manteve o esquema defensivo.
- A Estuda primeiro => 100: Três notas subiram. A de ciências virou o jogo nos acréscimos. [Out:1, Player+3, Youth+1, Crowd+1]
- B* Aula com Dona Lourdes => 100: Ela ensina tabuada com escalação. Funciona. [Player+2, Youth+1]
- C Ele joga, escola espera => 100: A escola não esperou. A mãe também não. [Player-4, Crowd-4]

### gramado-tartaruga · Quem aparou a lateral
quando: Any | sujeito: None | peso: 9
ZE: Apareceu uma trilha aparada na lateral. Certinha, larga de um palmo. Termina no Ventania, que não quis comentar.
- A Contrata o Ventania => 100: Entrega em nove meses. O corte é o melhor do estado. [Squad+3, FitAll+1]
- B* Cerca e planta de novo => 100: Ele agora apara a cerca. [Cash-3]

### refletor · O refletor pisca
quando: MonthReview | sujeito: None | peso: 11
PACHECO: Um refletor pisca 42 vezes por minuto. Medi com o relógio. Parece festa, e três zagueiros dançaram.
- A Troca hoje => 100: Voltou a enxergar o lateral. Ele estava onde sempre esteve. [Cash-20, Crowd+2]
- B* Troca no fim do mês => 100: Os adversários também dançaram. Empate técnico. [Crowd-1, Squad+1]
- C Vende ingresso de baile => 60: Encheu. O prefeito abriu a pista. [Cash+15, Crowd+3] / 40: A Dona Cida dançou com o Juca. Ninguém comenta. [Cash+10, Squad+3]

### ingresso-chuva · Goteira numerada
quando: MonthReview | sujeito: None | peso: 11
JUCA: A cadeira 14 tem goteira própria. O dono da cadeira diz que já se apegou. Chama ela de Rosângela.
- A Conserta o telhado => 100: Ele guardou a última gota num vidrinho. [Cash-15, Crowd+4]
- B* Um balde com nome => 100: O balde está na foto oficial da torcida. [Crowd+2]
- C Cobra a mais pela vista => 100: Ele pagou, para espanto de todos. A Rosângela caiu mais forte. [Cash+3, Crowd-2]

### sala-trofeu · O armário vazio demais
quando: MonthReview | sujeito: None | peso: 10
PRESI: Visitaram a sala de troféus e perguntaram o que vendíamos. Coloquei o meu troféu de bocha. Ficou mais cheio.
- A Deixa a bocha => 100: Uma criança perguntou se foi no ataque ou na defesa. [Board+3, Crowd+1]
- B* Espaço é para o futuro => 100: Ele pôs uma etiqueta: "em breve". [Squad+2]
- C Põe a chuteira do Zé => 100: O Zé montou guarda ao lado dela por dois dias. [Squad+4, Board-2]

### doacao-bairro · A horta do estádio
quando: MonthReview | sujeito: None | peso: 10
CIDA: Plantei couve atrás do gol do fundo. Cresceu tanto que o bandeirinha pediu para podar. Sobra para o bairro.
- A Distribui no portão => 100: Fila maior que a da bilheteria. E mais educada. [Crowd+5]
- B* Metade para a cozinha => 100: O elenco está verde, no bom sentido. [FitAll+2, Crowd+1]
- C Vende na feira => 100: O Astolfo cuidou da barraca e deu troco errado, para mais. [Cash+6, Board+1]

### obra-atraso · O pedreiro é corneteiro
quando: Building | sujeito: None | peso: 11
TIAO: O pedreiro torce para o rival. Nunca errou um prumo, mas a parede nova tem um sorriso.
- A Deixa o sorriso => 100: Virou ponto de foto. Ele ficou sem graça e caprichou no resto. [Crowd+3, Works+1]
- B* Refaz essa parte => 100: Refez. Agora a parede está séria. [Works-1]
- C Convida para um jogo => 70: Ele veio, gostou e pintou o portão de graça. [Crowd+2, Works+1] / 30: Ele veio de camisa do rival. Com capacete. [Crowd-1, Squad+2]

### obra-vaga · A obra chegou na vaga
quando: Building | sujeito: None | peso: 14
PRESI: O projeto passa por cima da minha vaga. Só vi agora. Assinei sem ler, porque a foto era linda.
- A A obra segue => 100: Ele estaciona na rua, com uma foto da vaga no painel. [Works+1, Board-5]
- B* Desvia um pouquinho => 100: A arquibancada tem uma curva que os arquitetos vêm estudar. [Works-1, Board+4]
- C Faz a vaga no telhado => 60: Ele subiu. O carro, ainda não. [Cash-20, Board+6] / 40: O Ventania chegou primeiro. Ninguém sabe como. [Cash-20, Board+2, Crowd+3]

### nome-estadio · O nome do estádio
quando: BuildDone | sujeito: None | peso: 12
PREFEITO: Com a obra pronta, o estádio merece novo nome. Trouxe uma lista. São nove nomes, e os nove sou eu.
- A Votação da torcida => 70: Ganhou o nome antigo, com noventa e nove por cento. O outro voto era do prefeito. [Crowd+6] / 30: Quase ganhou "Mimosão". Foi por dois votos. [Crowd+5, Squad+2]
- B* O nome não muda => 100: Ele guardou a lista para uma ponte. [Crowd+2]
- C Seu nome no bebedouro => 100: Inaugurou com lágrima. Água gelada e tudo. [Board+2, Crowd+1]

## Fora de E06
Ingresso por setor, sócios, banco, contabilidade, clima, aluguel para show, mudar escudo ou cores, construir outro estádio, patrocínio de aposta.

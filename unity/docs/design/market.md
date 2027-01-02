# Mercado da bola

summary: desenho de E04, com caixa por rodada, contratos, duas janelas, negociação em quatro toques, evolução, telas e 22 acontecimentos

Decisões do responsável pelo jogo em 01/01/2027. Números de partida, em `Resources/Data/market.json`. Código: `technical/market.md`. Referência: `../crates/rules/src/market_rules.rs`, `finance_rules.rs`, `../crates/core/src/mercado/` e `living_world/aging.rs`.

## Em uma frase
Com um caixa só e duas janelas curtas, quem joga decide em quem apostar e de quem se despedir, e vê o resultado no campo e no ano seguinte.

## O que ficou de fora do jogo antigo
| No Rust | Aqui | Motivo |
|---|---|---|
| Espera de 2 dias pelo clube e 2 pelo jogador | Resposta na hora | Esperar não é decisão |
| Multa, cláusula de revenda, parcelas, luvas, empresário apressado | Preço, salário e uma exigência | Cabe em quatro toques |
| Leilão, pré-contrato, teto de inscritos, limite de estrangeiros | Fora | Burocracia |
| Contas por mês, com 15 categorias | Contas por rodada, com 5 linhas | A rodada é o relógio do jogo |
| Empréstimo de banco com juros | Aperto de caixa com venda sugerida | Uma saída só, e clara |
| Atributos evoluem um a um | Um número de evolução por jogador | O jogador vê "+2", e o save não incha |

## Dinheiro
Unidade: **mil reais** (`R$ 240 mil`, `R$ 1,2 mi`). Uma moeda, e a pergunta é sempre a mesma: gasto agora ou fico com folga?

### Salário por rodada
Pela força na posição natural, com reta entre os pontos, na Série C. Série B x 1,2 e Série A x 1,5, na hora de assinar.

| Força | 45 | 50 | 55 | 60 | 65 | 70 | 75 | 80 |
|---|---|---|---|---|---|---|---|---|
| Mil por rodada | 1 | 2 | 3 | 6 | 12 | 30 | 65 | 125 |

Vem da tabela do Rust, dividida por dois. O ano tem 19 rodadas pagas. Copas (E05) não cobram folha.

### Por rodada
| Linha | Série C | Série B | Série A |
|---|---|---|---|
| Televisão, toda rodada | 125 | 150 | 200 |
| Bilheteria, só em casa | 140 + 28 por ponto de força acima de 62 | x 1,2 | x 1,6 |
| Bicho por vitória, pago pela federação | 30 | 36 | 48 |
| Folha | soma dos salários | | |
| Prêmio do fim do ano | 25 x (20 - posição) | x 1,2 | x 1,6 |

Torcida move a bilheteria de 80% (torcida 0) a 120% (torcida 100). Força é a média dos 11 titulares, sem condição.

**Conta com os elencos de hoje**, torcida 50, antes de comprar ou vender:

| | Folha por rodada, do menor ao maior | Sobra do ano, clube do meio |
|---|---|---|
| Série C | 147 a 323 | perto de zero; metade dos clubes fecha no vermelho |
| Série B | 185 a 336 | perto de +400 mil |
| Série A | 242 a 416 | perto de +700 mil |

É de propósito: na Série C, o elenco herdado custa um pouco mais do que o clube ganha. A primeira janela já traz uma pergunta. T018 confirma em 10 temporadas.

- **Caixa inicial:** 6 rodadas de folha, para todo clube.
- **Folha máxima:** a diretoria aceita até 115% da entrada média por rodada. Acima disso a contratação é recusada com o número na tela.

### Aperto de caixa
1. Caixa abaixo de 2 folhas: aviso do Astolfo, e o número fica amarelo.
2. Abaixo de zero: diretoria -3 por rodada e nenhuma contratação paga.
3. Três rodadas seguidas abaixo de zero: o Astolfo traz a melhor proposta de outro clube por um jogador seu, à escolha entre três. Recusar custa 10 da diretoria. Fora da janela a venda fica combinada para a próxima.

Nunca há fim de jogo por dinheiro, e a televisão entra sempre: não existe estado sem saída.

## Valor
`valor = salário da Série C por rodada x 40 x idade x contrato`, arredondado a 10 mil (mínimo 10).

| Idade | até 21 | 22 a 27 | 28 a 30 | 31 e 32 | 33 ou mais |
|---|---|---|---|---|---|
| Fator | 1,4 | 1,2 | 1,0 | 0,6 | 0,3 |

Último ano de contrato: x 0,5. Exemplos: força 65 aos 25 anos, R$ 580 mil; força 70 aos 20, R$ 1,7 mi; força 70 aos 33, R$ 360 mil.

Força e idade aparecem sempre. A promessa de evolução, não: aparece como "pode crescer", "no auge" ou "na descida".

## Janelas
| Janela | Abre | Fecha |
|---|---|---|
| Primeira | No primeiro dia do ano | Na véspera da rodada 4 |
| Segunda | No dia seguinte à rodada 9 | Na véspera da rodada 13 |

Livres podem assinar sempre. Nos 3 últimos dias a tela inicial mostra o relógio. Renovar pode a qualquer dia.

## Contratar, em quatro toques
1. **Escolher** o jogador na busca.
2. **Preço:** uma de três fichas.

| Ficha | Paga | Chance de o clube aceitar |
|---|---|---|
| Pechincha | 75% do pedido | 30%, mais 5 por ponto de força que sobra a eles na posição, até 55% |
| Justo | 100% do pedido | 85% |
| Irrecusável | 125% do pedido | 100% |

O pedido é `valor x 1,15`; x 1,5 se é titular lá; x 0,8 se está há 3 jogos no banco. A chance aparece em número.

3. **Contrato:** uma de três propostas ao jogador: *salário justo por 2 anos*; *salário +25% por 3 anos*; *salário -15% com promessa de titular*, que usa as promessas de E03.
4. **Assinar.** Mostra preço, salário, caixa depois e folha depois.

Recusou? O motivo vem em uma frase, sempre verdadeiro: "É o único goleiro deles", "Não quer descer de divisão", "Quer jogar, e você tem dois melhores na posição". Aquele clube não conversa mais sobre ele por 10 dias. Nada é cobrado por uma recusa.

**O jogador aceita se** a soma passa de 50: 50 de base; divisão (+15 por degrau acima da atual, -25 por degrau abaixo); reputação sua ÷ 5; vaga de titular clara +15, dois melhores na posição -20; salário +25% dá +20; promessa de titular +15; moral dele abaixo de 35 dá +10. Sem sorteio: quem entende a conta nunca é surpreendido. A tela mostra os motivos com sinal de mais e de menos.

### Empréstimo
Mesma tela, ficha "Emprestar": até o fim do ano, taxa de 15% do valor, e o clube dono paga metade do salário. Só quem está fora dos 11 de lá e tem até 23 anos, ou força menor que a média dos titulares deles em 4 ou mais. No fim, volta. Máximo 3 por clube.

### Jogador livre
Sem preço. Só os toques 3 e 4. A lista tem de 30 a 60 nomes, renovada a cada janela com quem ficou sem contrato.

## Vender
- **Colocar à venda:** chegam de 0 a 3 propostas em 1 a 4 dias, entre 80% e 110% do valor. Sem colocar, chega proposta por alguém seu a cada 8 dias, em média, com a janela aberta: entre 95% e 130%.
- **Responder, em um toque:** aceitar, recusar, ou "mais 15%" uma vez só (50% de chance; senão, desistem).
- Recusar proposta de clube de divisão acima: moral dele -6, ou -2 se for Calado. Vender titular: torcida -3; ídolo (mais gols ou mais jogos do elenco) -6.
- **Comprado neste ano:** nenhuma proposta passa do que você pagou, nem com os 15% a mais. Sem isso, a pechincha de 86% do valor viraria dinheiro fácil com uma proposta de 130%.
- **Dispensar:** paga metade do contrato que falta. Só com 19 ou mais no elenco.

## Contratos
Duração em anos, de 1 a 4, e o ano vira com a temporada. No começo, sorteio pela seed: 30% acabam neste ano, 45% no seguinte, 25% no outro.

- Com a rodada 10 jogada, quem está no último ano vira "acaba neste ano" na tela inicial e no mercado.
- **Renovar, em dois toques:** salário de hoje pela tabela, 2 anos; ou +20%, 3 anos. Aceita se moral 40 ou mais, ou se for a segunda. Com moral abaixo de 25, não renova e diz por quê.
- Não renovou: sai livre na virada. Clube que ficaria com menos de 18 renova sozinho os mais fortes por 1 ano: ninguém perde a carreira por esquecer.

## Outros clubes
Nos 60 clubes, um passo por dia de janela, na ordem do id:
1. Falta gente na posição (menos de 2 goleiros, 6 defensores, 6 meias, 4 atacantes) ou elenco abaixo de 20: compra.
2. Senão, 4% de chance de buscar reforço: força entre a média dos titulares menos 2 e mais 2.
3. Só com o caixa acima de 3 folhas depois da compra, e folha até 100% da entrada.
4. Elenco acima de 28: vende ou dispensa o mais fraco que não abre buraco na posição.

Limites para todos: **18 a 30 jogadores, pelo menos 2 goleiros**. Nenhum negócio que quebre isso é oferecido nem aceito. Notícias do mercado saem no jornal, no máximo 3 por edição.

## Evolução
Uma vez por ano, na virada. A evolução é um número que soma em todos os atributos do jogador.

| Idade | Muda |
|---|---|
| até 19 | +1 a +4 |
| 20 e 21 | 0 a +3 |
| 22 e 23 | 0 a +2 |
| 24 a 29 | -1 a +1 |
| 30 e 31 | -2 a 0 |
| 32 ou mais | -4 a -1; goleiro conta 2 anos a menos |

- 10 jogos ou mais: +1. Média 7 ou mais com 10 jogos: +1. Até 23 anos com menos de 4 jogos: -1.
- **Teto:** cada jogador tem um talento de 2 a 12 pontos acima da força de hoje, sorteado uma vez e nunca mostrado em número.
- **Aposentadoria:** aos 34, 15%; 35, 35%; 36, 60%; 37, todos. Goleiro joga 2 anos a mais. Avisa em janeiro: dá para se despedir.
- **Quem entra no lugar:** um garoto de 17 ou 18 anos, mesma posição, com força 8 a 14 abaixo e talento alto. Usa a mesma ficha de dados com nome novo (motivo em `technical/market.md`).

A tela "Quem mudou" mostra antes de qualquer outra coisa do ano novo: sobe, desce, para e chega.

## Economia, no papel
| Tipo | Nome | Quando |
|---|---|---|
| Entra | Televisão, bilheteria, bicho, prêmio, venda | Rodada, casa, vitória, fim do ano, janela |
| Sai | Folha, compra, taxa de empréstimo, dispensa, acontecimentos | Rodada e janela |
| Guarda | Caixa, sem teto | |

| Laço | Sentido | Quer-se? | Freio |
|---|---|---|---|
| Ganhar traz bilheteria e prêmio, que trazem reforço | Aumenta | Sim, devagar | Salário sobe mais depressa que a força, e sobe de novo na divisão de cima |
| Perder esvazia o caixa | Aumenta | Não | Televisão fixa, venda sugerida, garotos novos de graça |
| Comprar barato e revender | Aumenta | Não | Quem você comprou neste ano só recebe proposta até o preço que você pagou. Lucro, só com quem cresceu de um ano para o outro |

## O que torna cada decisão interessante
| Decisão | Um lado | O outro |
|---|---|---|
| Pechincha ou justo | Sobra dinheiro | Porta fechada por 10 dias em janela de 3 semanas |
| Jovem ou pronto | Cresce e vale mais | Erra agora, e a diretoria cobra agora |
| Promessa de titular | Salário menor | Uma vaga presa, e cobrança se quebrar |
| Vender o ídolo | Um ano de caixa | Torcida, e um adversário mais forte |
| Renovar cedo | Ninguém sai de graça | Salário sobe para quem talvez caia |

## Casos difíceis
| Caso | Regra |
|---|---|
| Comprado suspenso ou machucado | Vem como está, com aviso vermelho antes de assinar |
| Comprado por dois clubes no mesmo dia | Vale a ordem dos ids, e quem joga vem primeiro |
| Dono do emprestado é rebaixado ou some da divisão | O empréstimo segue até o fim; depois, se o dono não está mais nas três divisões, vira livre |
| Contratado vem de clube que caiu para a reserva | Continua no seu elenco: o dono agora é você |
| Clube sobe da reserva | Traz o elenco de origem, menos quem já joga em outro clube; se ficar com menos de 18, completa com livres |
| Jogador vendido estava na escalação | O lugar dele fica vazio, e o botão do jogo vira "Arrumar escalação" |
| Você é demitido com propostas abertas | As propostas somem; as do clube novo são outras |
| Mesmo jogador volta no mesmo ano | Pode, sem regra especial |
| Caixa muda entre escolher e assinar | Confere de novo ao assinar, com a mensagem do número que falta |
| Todos os goleiros querem sair | O último não pode ser vendido, emprestado nem dispensado |
| Save de E03 aberto em E04 | Ganha contratos, caixa e talento pela seed, como se fosse carreira nova; nada se perde |
| Jogador se aposenta com recorde | O recorde guarda o nome como era |

## Medidas
| Medida, em 10 temporadas simuladas x 20 seeds | Faixa |
|---|---|
| Clube com menos de 18 ou sem 2 goleiros, em qualquer dia | 0 |
| Piloto que só compra barato e revende: caixa no fim do ano | no máximo 1,3 vez o do começo |
| Clubes com caixa abaixo de zero ao mesmo tempo | 3 a 15% |
| Negócios por janela, nas três divisões | 25 a 80 |
| Força média da Série A depois de 10 anos | até 2 pontos de diferença |
| Idade média dos elencos depois de 10 anos | 25 a 28 |
| Pontos a mais de quem contrata com cuidado | 3 a 8 por ano |
| Toques do nome até assinar | 4 |

## Telas
Conteúdo em x 288 a 1592 e y 104 a 892, como em `tactics.md`. "Mercado" entra no menu, ícone `transfers`, abaixo de "Elenco e tática". O caixa aparece no alto, no lugar da reputação, que vai para a galeria.

### Mercado, aba Buscar (E04-01)
| Peça | x, y | Tamanho | Mostra |
|---|---|---|---|
| Abas | 288, 104 | 1304x52 | Buscar, Meus negócios, Contratos |
| Faixa da janela | 288, 160 | 1304x56 | "Janela aberta: faltam 12 dias", caixa, folha e folha máxima em barra |
| Filtros | 288, 224 | 284x668 | Posição (12 casas em 4x3, 60x52), preço até, idade, "Cabe no caixa", "Livres", "Empréstimo" |
| Lista | 580, 224 | 620x668 | Linhas de 56: rosto 48, nome, clube, posição, força, idade, pedido. 10 por vez, com rolagem. Ordena pelo título |
| Cartão do escolhido | 1208, 224 | 384x668 | Jogador 192x192 na camisa dele, força contra o seu titular ("7 a mais que Ronto"), "pode crescer", contrato, botão "Fazer proposta" |

Vazia: "Ninguém assim no mercado. Tente aumentar o preço." com o botão que limpa os filtros. Fora da janela: só livres, e a data da próxima.

### Mesa de negociação (E04-02), janela
1120x680 em x 240, y 110. Cena da sala da presidência no alto, 1088x256: à esquerda você, à direita o representante, o jogador atrás. Embaixo, três fichas de 344x200 em x 256, 608 e 960, y 440. Cabeçalho com 3 pontos: Preço, Contrato, Assinar. À direita do cabeçalho, caixa e folha depois.

**Anima:** ao propor, a pasta atravessa a mesa em 0,5 s, o rosto muda (feliz, pensando, bravo) e o carimbo bate. Qualquer tecla conclui.

### Chegou proposta (E04-03), janela
800x520 em x 400, y 190. Jogador com a camisa de hoje à esquerda, escudo de quem quer à direita, valor em 72, e "vale X". Três botões: Aceitar, Mais 15%, Recusar. Linha com quem sobra na posição.

### Contratos (E04-04)
Tabela do elenco em 1304x668: nome, idade, força, salário, termina, moral, e botão "Renovar" ou "Pôr à venda". Linha amarela com ícone para quem acaba neste ano. À direita do cabeçalho, folha por rodada. Rodapé com as 5 linhas do dinheiro da última rodada.

### Chegada do reforço (E04-05), cena
Tela inteira, 2 s, pulável: portão do clube, o jogador de mala e o roupeiro com a camisa. Só para compras; empréstimo e livre usam um balão. Foto igual no jornal.

### Último dia (E04-06)
Não é tela: relógio grande na tela inicial, 200x200 em x 1380, y 120, e a caixa com três oportunidades. Some à meia-noite, com som de porta.

### Quem mudou (E04-07), janela do ano novo
1200x720 em x 200, y 90. Quatro colunas de 280: Cresceu, Caiu, Parou, Chegou. Cada linha: rosto, nome, força antes e depois com seta. Os três maiores ganham jogador animado em cima.

### Confirmações
Vender, dispensar e emprestar perguntam uma vez, na janela que já existe (`CareerUi.Confirm`), com o que muda em números.

## Arte pedida
| Peça | Tamanho | Nota |
|---|---|---|
| Representante, 3 rostos x 3 expressões | 48x48 | Óculos escuros, dois telefones |
| Mesa de negociação | 272x64, a 4 px | Base: `office` |
| Pasta atravessando, 6 quadros | 48x32 | |
| Carimbos: fechado, recusado | 48x24 | Palavra dentro |
| Portão com mala | 400x225, a 4 px | Base: `farewell/gate` |
| Mala e chuteiras | 24x24 | |
| Relógio da janela, 4 quadros | 48x48 | |
| Ícones: moeda, contrato, empréstimo, livre, sobe, desce, aposentou | 16x16 | Setas já existem |
| Foto de jornal: reforço, adeus, último dia | 120x80 | `paper/photo-signing` já existe |

## Acontecimentos
Formato de `inbox-events.md`. Textos **(sugestão)**. Efeitos novos: `Cash±n`, em mil reais, e `Promise:renew`. Gatilhos novos: `WindowOpen`, `WindowClosing` (3 últimos dias), `BoughtRecently` e `SoldRecently` (até 10 dias), `CashLow` (menos de 2 folhas), `CashHigh` (mais de 10), `FacingFormer` (o próximo adversário tem alguém que você vendeu). Sujeitos novos: `Newcomer` (chegou há até 30 dias), `OnLoan`, `Expiring` (último ano).

`Cash` nunca leva o caixa abaixo de zero: cobra o que houver.

### telefone · O telefone vermelho
quando: WindowOpen | sujeito: None | peso: 9
PRESI: Instalei um telefone vermelho só para contratações. Já tocou duas vezes. Era engano e era a minha irmã.
- A Atendo eu, presidente => 50: Era um empresário com três atletas e um papagaio. Só o papagaio era bom. [Board+2] / 50: A sua irmã e ele fecharam um almoço. [Board+3, Squad+1]
- B* Deixa tocar => 100: Ele atende com voz de secretária. Todo mundo sabe que é ele. [Board+1]

### dvd · O vídeo dos melhores lances
quando: WindowOpen | sujeito: None | peso: 10
TIAO: Mandaram o vídeo de um atacante. Nove minutos de gols. No fundo passa sempre o mesmo ônibus.
- A Traz para um teste => 40: Jogava mesmo. Foi embora antes do contrato, no mesmo ônibus. [Squad+2, Cash-5] / 60: Era um gol só, filmado por nove lados. [Cash-5, Squad+3]
- B* Devolve com carinho => 100: Respondi que o ônibus tem boa regularidade. [Squad+1]
- C Contrata o motorista => 100: Chegamos ao treino na hora pela primeira vez. [FitAll+2, Cash-10]

### reforco-mala · Chegou com nove malas
quando: BoughtRecently | sujeito: Newcomer | peso: 12
ZE: {p} chegou com nove malas. Uma é só de chuteira. Tive que sentar um pouco.
- A Ajuda ele a desfazer => 100: Passaram a tarde falando de trava e cadarço. Já são amigos. [Player+6, Squad+1]
- B* Um armário para cada um => 100: Coube tudo. O armário agora fecha com dois em cima. [Player+1]
- C Três malas e chega => 100: Ele escolheu chorando. O Zé também. [Player-5, Squad+2]

### apresentacao-apelido · O apelido do reforço
quando: BoughtRecently | sujeito: Newcomer | peso: 10
JUCA: A torcida já deu apelido para {p}: Solução. Vi o pano, está pintado. Só falta ele solucionar.
- A Solução, seja bem-vindo => 50: Ele gostou e treinou como se fosse verdade. [Player+5, Crowd+4] / 50: No primeiro passe errado, a arquibancada pediu o troco. [Player-3, Crowd+3]
- B* Chama pelo nome => 100: O pano foi repintado. Dá para ler os dois, um por cima do outro. [Crowd-1, Player+2]

### novato-canta · Novato canta
quando: BoughtRecently | sujeito: Newcomer | peso: 9
CIDA: Aqui quem chega canta na hora do almoço. {p} escolheu uma de seis minutos. Meu arroz não espera seis minutos.
- A Canta inteira => 60: No refrão, trinta pessoas batendo talher. O arroz queimou feliz. [Player+5, Squad+4, FitAll-1] / 40: Esqueceu a letra e inventou. A parte inventada é a melhor. [Player+3, Squad+3]
- B* Só o refrão => 100: Cantou, agradeceu e repetiu o prato. [Player+2, Squad+1]
- C Almoço é silêncio => 100: Ele cantou por dentro. Dava para ver. [Player-3]

### vendido-adeus · O armário vazio
quando: SoldRecently | sujeito: None | peso: 11
ZE: Esvaziei o armário de quem foi vendido. Ficou um cadarço. Não sei se mando pelo correio ou se guardo.
- A Guarda, Zé => 100: Está na caixa dos cadarços. Tem nome e data. [Squad+2]
- B* Manda com uma carta => 100: Todo mundo assinou. O Ventania assinou com o casco. [Squad+3, Cash-1]
- C É só um cadarço => 100: Ele concordou com a cabeça e discordou com o resto. [Squad-2]

### torcida-venda · O luto da arquibancada
quando: SoldRecently | sujeito: None | peso: 11
JUCA: Venderam o meu ídolo. Já pintei a faixa da saudade. Ele estava no clube há cinco meses.
- A O dinheiro fica no time => 100: Vou cobrar. Anotei no verso da faixa. [Crowd+2]
- B* Ídolo a gente faz outro => 50: Ele já tem três nomes em mente. Um é ele mesmo. [Crowd+1] / 50: A faixa da saudade foi até o portão da diretoria. [Crowd-3, Board-1]
- C Você era contra ele => 100: Ele disse que amor também é isso. [Crowd-1, Squad+1]

### cofre · O porquinho do presidente
quando: CashLow | sujeito: None | peso: 12
PRESI: O caixa está baixo. Trouxe o meu porquinho de casa. Ele é de louça e de estimação, então é só para emprestar coragem.
- A Quebra o porquinho => 50: Tinha moeda de quatro países e um botão. [Cash+15, Board-3] / 50: Ele não deixou. Chorou abraçado ao porquinho. [Board+1]
- B* Economizamos no ônibus => 100: Fomos mais devagar e vimos a paisagem. [Cash+10, FitAll-2]
- C Faz uma rifa, presidente => 70: Rifamos uma bola autografada. Ganhou a Dona Lourdes, que já avisou que não devolve. [Cash+20, Crowd+2] / 30: Ele comprou todos os números. Ganhou. [Cash+25, Board-2]

### dinheiro-sobra · O cheiro de caixa cheio
quando: CashHigh | sujeito: None | peso: 10
PRESI: Sobrou dinheiro. Tenho duas ideias: um reforço ou uma cobertura para a minha vaga. Estou dividido.
- A Reforço, presidente => 100: Ele suspirou olhando para o céu, que é por onde chove na vaga. [Board-2, Squad+2]
- B* Guardamos => 100: Dormiu com o extrato debaixo do travesseiro. [Board+3]
- C Cobre a vaga => 100: Ficou linda. O Ventania se mudou no mesmo dia. [Cash-40, Board+7, Squad-2]

### empresario · O homem de dois telefones
quando: WindowOpen | sujeito: Starter | peso: 11
TIAO: O representante de {p} está aqui. Fala em dois telefones ao mesmo tempo. Acho que um está ligando para o outro.
- A Ofereço um aumento => 100: Desligou um dos telefones, em sinal de respeito. [Cash-30, Player+10]
- B* Contrato é contrato => 60: Foi embora. Deixou um cartão e levou o pão de queijo. [Player-3] / 40: Os telefones brigaram entre si. Ele esqueceu o assunto. [Player+1]
- C Falo com o jogador => 100: {p} queria só trocar de quarto. Resolvido. [Player+6]

### sondagem · Perguntaram pelo nosso
quando: WindowOpen | sujeito: Starter | peso: 11
KATIA: Dizem que {p} está de malas prontas. Ele disse que são compras. O que eu ponho no ar?
- A Daqui ele não sai => 100: A frase tocou de hora em hora, com música. [Player+6, Crowd+3, Board-2]
- B* São compras mesmo => 100: Era um ventilador. Ela descreveu a marca. [Player+1]
- C Todo mundo tem preço => 100: O jornal calculou o dele na primeira página. Errou por pouco. [Player-7, Board+3]

### ultimo-dia · O último dia da janela
quando: WindowClosing | sujeito: None | peso: 14
PRESI: Faltam poucas horas. Estou com a caneta, o carimbo e um sanduíche. Falta só saber quem.
- A Ninguém. Estamos prontos => 100: Ele carimbou o sanduíche. [Squad+4, Board-1]
- B* Espera até meia-noite => 50: Às onze ligaram oferecendo uma trave usada. Aceitamos. [Cash-3, Team+1] / 50: Às onze ele dormiu no telefone vermelho. [Board+1]
- C Liga para todo mundo => 50: Um clube emprestou um massagista por engano. Ótimo massagista. [FitAll+3, Cash-5] / 50: Ligamos para nós mesmos. Estava ocupado. [Board-2]

### fax · O documento não chegou
quando: WindowClosing | sujeito: None | peso: 9
TIAO: O registro tinha que ir por fax. Achamos o fax. O Ventania mora atrás dele há duas temporadas.
- A Ele ajuda a alimentar => 70: O papel entrou, saiu e chegou com uma folha de couve. [Squad+3] / 30: Ele comeu o protocolo. Temos uma cópia e uma história. [Squad+4, Board-2]
- B* Vai levar em mãos => 100: Tião foi e voltou no mesmo dia, com queijo. [Cash-2, Squad+1]

### contrato-fim · A caneta do veterano
quando: Any | sujeito: Expiring | peso: 13
TIAO: O contrato de {p} está acabando. Ele anda com uma caneta no meião, para o caso de você aparecer.
- A Segunda a gente assina => 100: A caneta mudou para a orelha, que é mais perto. [Player+8, Promise:renew]
- B* Fim do ano conversamos => 100: Ele disse que tudo bem. A caneta voltou para o meião. [Player-3]
- C Ainda não sei => 100: Obrigado pela franqueza, disse ele, sem caneta nenhuma. [Player-7, Squad-1]

### troca-figurinha · Proposta com brinde
quando: WindowOpen | sujeito: None | peso: 8
PRESI: Um clube quer trocar o lateral deles por dinheiro, um cortador de grama e dois sacos de adubo. É a melhor oferta do ano.
- A Aceita só o cortador => 100: Nosso gramado nunca esteve tão bom. Mimosa mandou lembranças. [Cash-15, FitAll+2]
- B* Aqui só troca por atleta => 100: Ele ficou olhando a foto do cortador. [Board-1]
- C Pede três sacos => 60: Fecharam em três. O presidente abriu um champanhe de maçã. [Board+3, Cash-5] / 40: Desligaram. O adubo já tinha outro interessado. [Board-2, Squad+2]

### olheiro · O olheiro da Dona Lourdes
quando: Any | sujeito: None | peso: 9
LOURDES: Tenho um sobrinho-neto que joga muito. Não sou eu que digo. É o grupo da família, 63 pessoas.
- A Manda para o teste => 50: Joga mesmo. Volta no ano que vem, que a mãe marcou prova. [Crowd+2, Squad+1] / 50: Ele veio com as 63 pessoas. Faltou arquibancada. [Crowd+4, Cash-5]
- B* Guardo o nome dele => 100: Ela conferiu se você escreveu certo. [Crowd+1]
- C Família não avalia => 100: O grupo da família tem uma nova figurinha. É você. [Crowd-3, Board+1]

### emprestado · O emprestado se acostumou
quando: Any | sujeito: OnLoan | peso: 12
CIDA: {p} está só emprestado, mas já tem prato, caneca e lugar na minha mesa. Eu não devolvo caneca.
- A Vamos tentar comprar => 100: Dona Cida já bordou o guardanapo. [Player+6, Squad+2]
- B* Aproveita enquanto está => 100: Ele repetiu o doce e não tocou no assunto. [Player+2]
- C Empréstimo tem volta => 100: Ela lavou a caneca devagar, olhando para você. [Player-3, Squad-2]

### salario-vestiario · A conta na parede
quando: BoughtRecently | sujeito: Starter | peso: 11
TIAO: Alguém colou na parede quanto ganha o reforço. {p} fez a conta em feijoadas por mês e não gostou.
- A Bônus para todos => 100: A parede ganhou um segundo papel, com corações. [Cash-35, Squad+6]
- B* Cada um com o seu => 100: Tiraram o papel. A conta ficou na memória. [Player-4, Squad-1]
- C Quem colou, descola => 60: Foi o Ventania, segundo todas as testemunhas. [Squad+3] / 40: O silêncio durou o treino inteiro. [Squad-3, Drill+3]

### ex-clube · Ele volta no domingo
quando: FacingFormer | sujeito: None | peso: 14
JUCA: Domingo vem {opp} com aquele que era nosso. Aplaudo ou vaio? Preciso saber para afinar a corneta.
- A Aplaude na entrada => 100: Aplaudiram de pé. Depois sentaram e vaiaram o resto. [Crowd+4]
- B* Aplaude e joga junto => 100: A corneta tocou as duas coisas, uma em cada ponta. [Crowd+2, Squad+1]
- C Hoje ele é adversário => 100: O treino ficou sério. Até o cone marcou em cima. [Squad+3, Crowd-1, Drill+2]

### jovem-proposta · Proposta pelo menino
quando: WindowOpen | sujeito: Youngster | peso: 12
LOURDES: Querem levar {p}. Falei com a mãe dele, e ela falou com a minha mãe. Decidimos ouvir você primeiro.
- A Ele cresce aqui => 100: A mãe mandou um bolo. A mãe da Dona Lourdes, outro. [Player+9, Crowd+2, Promise:starter]
- B* Ele decide com calma => 100: O menino pensou, comeu o bolo e foi treinar. [Player+3]
- C Se pagarem bem, vai => 100: As três mães marcaram reunião. Você não foi convidado. [Player-8, Board+3]

### feira · Feira de chuteiras usadas
quando: CashLow | sujeito: None | peso: 9
ZE: Para ajudar o caixa, separei doze pares para vender. Dei nome para todos. Agora não consigo vender nenhum.
- A Ninguém vende família => 100: Elas voltaram para a prateleira, em ordem alfabética. [Squad+4]
- B* Aluga para a pelada => 100: Foram e voltaram no horário. Uma voltou com gol. [Cash+6, Squad+1]
- C Vende dez, guarda duas => 100: Ele escolheu por sorteio e pediu para não ver. [Cash+12, Squad-3]

### virada-elenco · Ele cresceu nas férias
quando: Preseason | sujeito: Youngster | peso: 12
PACHECO: {p} voltou das férias 4 centímetros mais alto. Medi três vezes. Na terceira ele tirou o boné.
- A Calça nova e treino => 60: Cabeceou a lâmpada do corredor. Duas vezes. [Player+4, Drill+3] / 40: Ainda não achou os próprios pés. É questão de dias. [Player+2, Fit-4]
- B* Vai com calma => 100: Recomendação correta. Anotei a altura na porta. [Player+3, Fit+2]

## Fora de E04
Leilão, cláusulas, parcelas, empresários com nome, apostas de qualquer tipo, mercado com clubes da reserva e de fora do país, contrato e salário de quem treina.

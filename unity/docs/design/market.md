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
Pela força na posição natural, com reta entre os pontos, na Série C. Série B x 1,0 e Série A x 1,2, na hora de assinar.

| Força | 45 | 50 | 55 | 60 | 65 | 70 | 75 | 80 |
|---|---|---|---|---|---|---|---|---|
| Mil por rodada | 1 | 2 | 4 | 7 | 11 | 17 | 28 | 44 |

A tabela foi achatada em 02/01/2027: com a anterior, 59 dos 60 clubes começavam acima da folha máxima (até 3 vezes) e ninguém contratava.

**No começo da carreira** o salário de cada elenco é ajustado na mesma proporção para a folha caber: o clube mais fraco de cada divisão começa com 95% da folha máxima e o mais forte com 70% (`startWagePercent`). Quem ganhava mais continua ganhando mais. Clube que sobe da reserva entra do mesmo jeito. O ano tem 19 rodadas pagas. Copas (E05) não cobram folha.

### Por rodada
| Linha | Série C | Série B | Série A |
|---|---|---|---|
| Televisão, toda rodada | 125 | 150 | 200 |
| Bilheteria, só em casa | 140 + 28 por ponto de força acima de 62 | x 1,2 | x 1,6 |
| Bicho por vitória, pago pela federação | 30 | 36 | 48 |
| Folha | soma dos salários | | |
| Prêmio do fim do ano | 25 x (20 - posição) | x 1,2 | x 1,6 |

Torcida move a bilheteria de 80% (torcida 0) a 120% (torcida 100). Força é a média dos 11 titulares, sem condição.

**Conta com os elencos de hoje**, torcida 50: a folha começa entre 70% e 95% da máxima em todos os 60 clubes, e pelo menos 50 deles podem pagar, no primeiro dia, um jogador do meio da sua divisão (teste automático com 5 seeds). Depois, renovação e contratação usam a tabela cheia, então a folha sobe sozinha e a pergunta do que cortar aparece nos anos seguintes.

- **Caixa inicial:** 6 rodadas de folha, para todo clube.
- **Folha máxima:** a diretoria aceita até 115% da entrada média por rodada. Acima disso a contratação é recusada com o número na tela.

### Aperto de caixa
1. Caixa abaixo de 2 folhas: aviso do Astolfo, e o número fica amarelo.
2. Abaixo de zero: diretoria -3 por rodada e nenhuma contratação paga.
3. Três rodadas seguidas abaixo de zero: o Astolfo traz a melhor proposta de outro clube por um jogador seu, à escolha entre três. Recusar custa 10 da diretoria. Fora da janela a venda fica combinada para a próxima.

Nunca há fim de jogo por dinheiro, e a televisão entra sempre: não existe estado sem saída.

## Valor
`valor = preço por força x 40 x idade x contrato`, arredondado a 10 mil (mínimo 10).

| Idade | até 21 | 22 a 27 | 28 a 30 | 31 e 32 | 33 ou mais |
|---|---|---|---|---|---|
| Fator | 1,4 | 1,2 | 1,0 | 0,6 | 0,3 |

O preço por força (`valueThousand`) é a tabela antiga: 1, 2, 3, 6, 12, 30, 65, 125 nos mesmos pontos.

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
2. Senão, 7% de chance por dia de buscar reforço (era 4%: com 4%, metade das janelas tinha menos de 25 negócios): força entre a média dos titulares menos 2 e mais 2.
3. Só com o caixa acima de 3 folhas depois da compra. Reforço só com a folha até 100% da entrada; para tapar buraco, até o limite da diretoria. Livre tapa buraco sem olhar o caixa.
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
- **Quem entra no lugar:** um garoto de 17 ou 18 anos, mesma posição, com força 9 a 15 abaixo (medido com o mercado ligado: com 6 a 12 a Série A ganhava 2,7 pontos em 10 anos, acima dos 2 aceitos; sem negócios ela perde 3,0) e talento alto. Usa a mesma ficha de dados com nome novo (motivo em `technical/market.md`).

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

### Falas da mesa (E04-02)
Textos **(sugestão)**. O representante fala em dois telefones e trata os dois com cerimônia. É vaidoso, educado e nunca ameaça. A fala é só tempero: **a recusa mostra a fala e, embaixo, o motivo** da tabela seguinte. Por isso nenhuma fala diz uma causa. Fala até 90 letras, motivo até 70, com os nomes já trocados. `{p}` é o jogador, `{price}` o pedido, `{n}` um número.

| Rosto | Momento | Fala |
|---|---|---|
| pensando | Abertura | Boa tarde. Pode falar: um telefone está ouvindo, e o outro está anotando. |
| pensando | Abertura | {p} mandou um abraço. O abraço é grátis. Do resto, a gente conversa. |
| pensando | Abertura | Sentei, aceitei o café e tirei o relógio. Estou à disposição. |
| pensando | Abertura | Vim sem pressa. Vim até sem almoço, se isso ajudar a decidir. |
| pensando | Abertura | Trouxe duas canetas. Uma é para assinar. A outra é para quando eu perder a primeira. |
| pensando | Abertura | Que cadeira boa. Da última vez, a cadeira era uma bola. |
| pensando | Proposta na mesa | Deixa eu olhar esse papel de longe. De perto eu me emociono. |
| pensando | Proposta na mesa | Um minuto. Vou consultar o outro telefone, que é mais sério. |
| pensando | Proposta na mesa | Hum. Não é um não. Também não é um bom-dia. |
| pensando | Proposta na mesa | Estou fazendo a conta nos dedos. Já fui para a outra mão. |
| feliz | Clube aceita a Pechincha | Fechado. Mas não conte para ninguém, que eu tenho uma fama a zelar. |
| feliz | Clube aceita a Pechincha | Aceitaram! Desliguei rápido, antes que pensassem melhor. |
| feliz | Clube aceita o Justo | Preço certo, sem susto. Assim eu chego em casa para o jantar. |
| feliz | Clube aceita o Justo | Eles toparam. Os dois telefones apertaram as mãos. |
| feliz | Clube aceita o Irrecusável | Por esse valor, o clube manda o jogador de banho tomado. |
| feliz | Clube aceita o Irrecusável | Aceitaram antes de você terminar o número. Até eu levei um susto. |
| bravo | Clube recusa | Li a proposta para eles em voz alta. Pediram para eu ler outra coisa. |
| bravo | Clube recusa | Recusaram com educação. Foi uma educação bem curta. |
| bravo | Clube recusa | Não deu. Um telefone desligou, e o outro foi atrás. |
| bravo | Clube recusa | Vou guardar o papel. O verso está limpo e dá uma boa lista de compras. |
| bravo | Clube recusa a Pechincha | Com todo o respeito, isso aí é o preço da chuteira. Da esquerda. |
| bravo | Clube recusa a Pechincha | Achei que faltava uma folha. Virei, e não faltava. |
| feliz | Jogador aceita | {p} disse sim. Disse duas vezes: uma em cada telefone. |
| feliz | Jogador aceita | Ele topou! Já perguntou o que tem de almoço. |
| feliz | Jogador aceita os 25% a mais | Ele não leu até o fim. Leu o número e pediu a caneta. |
| feliz | Jogador aceita a promessa | Titular, então. Anotei a promessa nas duas agendas. Ele, na parede de casa. |
| bravo | Jogador recusa | {p} agradece a conversa. O casaco ele já tinha vestido. |
| bravo | Jogador recusa | É não. Foi um não bonito, com obrigado antes e depois. |
| bravo | Jogador recusa | Insisti nos dois telefones. Ele atendeu os dois e disse não duas vezes. |
| bravo | Jogador recusa | Hoje não sai negócio. Levo um pão de queijo, para não voltar de mão vazia. |
| pensando | Hora de assinar | Assine aqui, aqui e aqui. Aquele ali é o cardápio, pode pular. |
| pensando | Hora de assinar | Leia com calma. Eu li, e na página dois tem até vírgula. |
| feliz | Assinou | Foi um prazer. Vou contar para a minha mãe. Ela está no segundo telefone. |
| feliz | Assinou | Carimbado! Cuide bem dele. E da minha caneta, que ficou com você. |
| bravo | Você saiu da mesa | Tudo bem, eu termino o café. O café não tem culpa. |
| pensando | Você saiu da mesa | Vá pensar. Eu também vou, mas de olho fechado. |
| bravo | Porta ainda fechada | Sobre ele, hoje ninguém atende. Nem eu, que atendo todo mundo. |
| bravo | Porta ainda fechada | Ainda é cedo para voltar a esse assunto. Quer falar do tempo? |
| pensando | Empréstimo | Emprestado, então. Devolva no prazo e com os meiões dobrados. |
| feliz | Empréstimo fechado | Ele vai com uma mala só. Não deixe ele comprar a segunda. |
| pensando | Jogador livre | Este não tem clube. Tem eu, dois telefones e muita vontade de jogar. |
| feliz | Jogador livre assina | Ele estava pronto desde cedo. A chuteira veio calçada. |

**Motivos da recusa**, secos e sempre verdadeiros: só sai a linha da regra que pesou.

| Quem | Regra que pesou | Motivo |
|---|---|---|
| Clube | Último goleiro | É o único goleiro deles. |
| Clube | Ficaria com menos de 18 | Se ele sair, falta gente para treinar. |
| Clube | Titular, e o preço não bastou | É titular lá. Por esse preço, não liberam. |
| Clube | Preço não bastou | O pedido é {price}. Acharam pouco. |
| Jogador | Divisão abaixo | Não quer descer de divisão. |
| Jogador | Dois melhores na posição | Quer jogar, e você tem dois melhores na posição. |
| Jogador | Salário 15% menor | O salário ficou abaixo do que ele vale. |
| Jogador | Reputação | Ainda conhece pouco o seu trabalho. |
| Jogador | Renovação com moral baixa | Não está feliz aqui e não quer renovar agora. |
| Você | Falta caixa | Faltam {price} no caixa. |
| Você | Folha acima do limite | A folha passaria do limite em {price} por rodada. |
| Você | Elenco com 30 | O elenco já tem 30. Alguém precisa sair antes. |
| Você | Três emprestados | Já são 3 emprestados, e o limite é esse. |
| Você | Porta fechada | O clube volta a conversar sobre ele em {n} dias. |
| Você | Janela fechada | A janela está fechada. Só dá para assinar com quem está livre. |

**Motivos do sim**, com sinal de mais: "Vai subir de divisão", "Tem vaga de titular", "O salário é melhor", "Você prometeu a vaga", "Quer sair de onde está", "Gosta do seu trabalho".

**Quando chega proposta por um jogador seu (E04-03):**

| Momento | Fala |
|---|---|
| Aceitou | Negócio fechado. O Zé já foi esvaziar o armário, bem devagar. |
| Recusou | Recusado. Astolfo olhou o valor, olhou você e foi lavar o carro. |
| Mais 15%, e toparam | Toparam pagar mais! Astolfo pediu para você vender o carro dele. |
| Mais 15%, e desistiram | Desistiram. O telefone vermelho ficou mudo e um pouco ofendido. |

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
PRESI: Instalei um telefone vermelho só para contratações. Já tocou duas vezes: um engano e a minha irmã, que também era engano. Está tocando agora.
- A Deixa que eu atendo => 50: Ofereceram um zagueiro, um papagaio e um sítio. Astolfo ainda está pensando no sítio. [Board+2] / 50: Era a irmã dele. Entende de bola mais que todos nós. O elenco pediu o ramal dela. [Board+3, Squad+1]
- B* Atende, presidente => 100: Atendeu com voz de secretária, pediu um momento e passou a ligação para ele mesmo. [Board+1]

### dvd · O vídeo dos melhores lances
quando: WindowOpen | sujeito: None | peso: 10
TIAO: Mandaram o vídeo de um atacante: nove minutos só de gol. Mas reparei uma coisa, chefe. Em todo gol passa o mesmo ônibus, no mesmo lugar.
- A Chama para um teste => 40: Jogava de verdade! Fez amigos, fez três gols e foi embora no tal ônibus. [Squad+2, Cash-5] / 60: Era um gol só, filmado de nove janelas. O elenco pediu para ver de novo, com pipoca. [Cash-5, Squad+3]
- B* Devolve com carinho => 100: O Tião respondeu elogiando o ônibus, que nunca atrasou. O grupo ajudou na carta. [Squad+1]
- C Quero é esse motorista => 100: Ele veio um dia e deu aula para o nosso. A viagem encurtou, e as pernas notaram. [FitAll+2, Cash-10]

### reforco-mala · Chegou com nove malas
quando: BoughtRecently | sujeito: Newcomer | peso: 12
ZE: {p} chegou com nove malas. Uma é só de chuteira, cada par no seu saquinho, com nome. Chefe, acho que eu ganhei um irmão.
- A Ajuda a desfazer, Zé => 100: Passaram a tarde comparando cadarço. O grupo ouviu do corredor e achou bonito. [Player+6, Squad+1]
- B* Um armário, como todos => 100: Coube tudo. Para fechar, foram três empurrando. Para abrir, ninguém se ofereceu. [Player+1]
- C Três malas, e chega => 100: Seis voltaram no caminhão. O corredor respirou. Ele acenou até a última sumir. [Player-5, Squad+2]

### apresentacao-apelido · O apelido do reforço
quando: BoughtRecently | sujeito: Newcomer | peso: 10
JUCA: A torcida já deu apelido para {p}: Solução! Pintei no pano, por cima de tudo. É tanta tinta que ele já fica em pé sozinho. O pano, digo.
- A Solução, seja bem-vindo => 50: Ele treinou como quem tem um nome a zelar. O Juca já está procurando a rima. [Player+5, Crowd+4] / 50: Errou o primeiro passe do treino, e gritaram PROBLEMA. Foi com carinho, mas foi alto. [Player-3, Crowd+3]
- B* Chama pelo nome, Juca => 100: Ele pintou o nome por cima. Quando bate sol, ainda dá para ler Solução. [Crowd-1, Player+2]

### novato-canta · Novato canta
quando: BoughtRecently | sujeito: Newcomer | peso: 9
CIDA: Quem chega canta no almoço, é lei. {p} escolheu uma de seis minutos, com parte falada. Meu arroz não espera parte falada. Decide.
- A Canta inteira => 60: Na parte falada, ninguém piscou. No refrão, bateram até panela. O arroz esfriou feliz. [Player+5, Squad+4, FitAll-1] / 40: Esqueceu a letra e inventou outra, sobre o arroz. Dona Cida pediu bis. [Player+3, Squad+3]
- B* Só o refrão => 100: Cantou, agradeceu e repetiu o prato. O refrão não sai da cabeça do Tião. [Player+2, Squad+1]
- C Deixa o moço comer => 100: Comeu quieto. Soube-se depois que ele tinha ensaiado a semana inteira. [Player-3]

### vendido-adeus · O armário vazio
quando: SoldRecently | sujeito: None | peso: 11
ZE: Esvaziei o armário de quem foi vendido. Ficou um pé de cadarço. O outro foi na mala, sem querer. Chefe, eles nunca tinham se separado.
- A Guarda. Um dia ele volta => 100: Está numa caixinha, com nome e data. Quem passa dá uma olhada. Alguns, duas. [Squad+2]
- B* Manda, com uma carta => 100: O elenco inteiro assinou. O Ventania pisou na tinta e assinou também, em quatro vias. [Squad+3, Cash-1]
- C É só um cadarço, Zé => 100: Ele disse que sim. No treino, todo mundo conferiu o próprio cadarço, calado. [Squad-2]

### torcida-venda · O luto da arquibancada
quando: SoldRecently | sujeito: None | peso: 11
JUCA: Venderam o meu ídolo! Pintei SAUDADE no pano, por cima da última alegria. E o que eu digo para quem comprou a camisa com o nome dele?
- A O dinheiro fica no time => 100: Ele anotou a frase no verso do pano, para cobrar. O verso ainda estava limpo. [Crowd+2]
- B* Ídolo a gente faz outro => 50: Ele já tem três candidatos. Um deles toca corneta e mora na casa dele. [Crowd+1] / 50: Estenderam SAUDADE no portão da diretoria. Astolfo teve de entrar pela horta. [Crowd-3, Board-1]
- C Mas você vaiava ele => 100: Ele explicou que era vaia de ciúme. O vestiário adotou a expressão. [Crowd-1, Squad+1]

### cofre · O porquinho do presidente
quando: CashLow | sujeito: None | peso: 12
PRESI: O caixa está baixo, então trouxe o meu porquinho. É de louça e se chama Tesouro. Trouxe também um martelo, mas torci para esquecer no carro.
- A Pode bater, presidente => 50: Tinha moeda de quatro países e um bilhete: "por favor, não". A letra era do Astolfo. [Cash+15, Board-3] / 50: Ele bateu tão de leve que foi carinho. Os dois voltaram para casa no mesmo banco. [Board+1]
- B* Economiza na estrada => 100: Foram pela estrada velha, que não cobra. O asfalto acabou bem antes da viagem. [Cash+10, FitAll-2]
- C Faz um leilão => 70: Leiloou o terno azul. Dona Lourdes arrematou, e o terno já é meia dúzia de almofadas. [Cash+20, Crowd+2] / 30: Leiloou um dia na vaga dele. Não aguentou ver e deu o maior lance. [Cash+25, Board-2]

### dinheiro-sobra · O cheiro de caixa cheio
quando: CashHigh | sujeito: None | peso: 10
PRESI: Sobrou dinheiro! Ou pensamos no time, ou ponho cobertura na minha vaga. Ela dormiu no sereno. O carro estava fora, mas a vaga sentiu.
- A O time vem primeiro => 100: O elenco gostou de ouvir. Astolfo cobriu a vaga com um lençol e um suspiro. [Board-2, Squad+2]
- B* Guarda tudo, presidente => 100: Guardou, contente. Depois foi até a garagem e explicou a decisão para a vaga. [Board+3]
- C Cobre a vaga, vai => 100: Ficou com telha, calha e lustre. O elenco treinou na chuva, olhando para o lustre. [Cash-40, Board+7, Squad-2]

### empresario · Conversa em duas linhas
quando: WindowOpen | sujeito: Starter | peso: 11
TIAO: O representante de {p} está na sala e fala em dois telefones ao mesmo tempo. Cheguei perto para ouvir: um pergunta, e o outro responde.
- A Ofereço um agrado => 100: Um dos telefones foi desligado, em sinal de respeito. {p} recebeu a notícia pelo outro. [Cash-30, Player+10]
- B* Contrato é contrato => 60: Saiu ofendido nas duas linhas. {p} ouviu a versão da mais brava. [Player-3] / 40: Um telefone convenceu o outro de que você tem razão. Desligaram em paz. [Player+1]
- C Falo direto com ele => 100: {p} só queria trocar de quarto: o colega narra jogo dormindo. Resolvido. [Player+6]

### sondagem · De mala na mão
quando: WindowOpen | sujeito: Starter | peso: 11
KATIA: Viram {p} com uma mala na rua! Ele diz que só foi comprar a mala. Mas quem compra mala vai viajar, não vai? Pode confirmar, estamos no ar.
- A Daqui ele não sai => 100: Tocou de hora em hora, com violino. Astolfo desligou: já estava fazendo a conta. [Player+6, Crowd+3, Board-2]
- B* Mala também se compra => 100: A Kátia entrevistou o vendedor. Era mala mesmo, com rodinha e nota fiscal. [Player+1]
- C Todo mundo tem preço => 100: Astolfo ligou para dar parabéns pela frase. {p} ouviu no carro, com a mala no colo. [Player-7, Board+3]

### ultimo-dia · A janela vai fechar
quando: WindowClosing | sujeito: None | peso: 14
PRESI: A janela está fechando! Estou com a caneta, o carimbo e um sanduíche. Só falta o jogador. Faço plantão aqui ou vou para casa?
- A Vai para casa. Tem time => 100: O elenco soube e treinou de peito cheio. Astolfo foi, mas antes carimbou o sanduíche. [Squad+4, Board-1]
- B* Plantão até meia-noite => 50: Às onze ofereceram uma trave usada. Compramos. O ataque já se entende com ela. [Cash-3, Team+1] / 50: Às onze ele dormiu abraçado ao telefone vermelho. Não ligaram. Nem por engano. [Board+1]
- C Liga para todo mundo => 50: Um clube mandou o massagista por engano. As pernas pediram para ninguém avisar. [FitAll+3, Cash-5] / 50: Ele ligou para a lista inteira. O último número era o nosso, e deu ocupado. [Board-2]

### fax · O documento não chegou
quando: WindowClosing | sujeito: None | peso: 9
TIAO: O registro tem de ir por fax, e a janela está fechando. Abri o armário do fax: lá estavam o aparelho e o Ventania, que a gente procura desde sábado.
- A Liga o fax, com cuidado => 70: Foi! Do outro lado, confirmaram tudo e perguntaram o que era a folha de couve. [Squad+3] / 30: O Ventania almoçou o protocolo. Valeu a cópia. Astolfo quer o original, e não há pressa. [Squad+4, Board-2]
- B* Leva em mãos, Tião => 100: Voltou no mesmo dia, com o recibo e um queijo. O recibo também dá para passar no pão. [Cash-2, Squad+1]

### contrato-fim · A caneta no meião
quando: Any | sujeito: Expiring | peso: 13
TIAO: O contrato de {p} acaba neste ano. Ele treina com uma caneta no meião, para o caso de você aparecer. O Zé já perdeu dois pares para a tinta.
- A Vamos renovar. Palavra => 100: A caneta subiu para trás da orelha, que fica mais perto da sua mesa. [Player+8, Promise:renew]
- B* No fim do ano a gente vê => 100: Ele disse tudo bem e tampou a caneta. O clique deu para ouvir do corredor. [Player-3]
- C Ainda não sei => 100: Ele agradeceu a franqueza e deu a caneta para o Zé. O Zé não teve coragem de usar. [Player-7, Squad-1]

### troca-figurinha · Proposta com brinde
quando: WindowOpen | sujeito: None | peso: 8
PRESI: Um clube quer o nosso lateral e oferece um cortador de grama e dois sacos de adubo. Não ria. Eu vi a foto do cortador, e ele é lindo.
- A Compro só o cortador => 100: O lateral ficou, e o cortador veio. O gramado está tão macio que dá dó de pisar. [Cash-15, FitAll+2]
- B* Lateral não se troca => 100: Astolfo suspirou. Seu Nonô ofereceu a vaca dele, a Mimosa, que corta e aduba. [Board-1]
- C Compra só o adubo => 60: Levou dois sacos e ganhou o terceiro. Astolfo conta essa compra como título. [Board+3, Cash-5] / 40: O adubo já tinha outro clube interessado. O lateral soube de tudo e está se achando. [Board-2, Squad+2]

### olheiro · O olheiro da Dona Lourdes
quando: Any | sujeito: None | peso: 9
LOURDES: Meu afilhado joga muito. Não sou eu que digo: é o grupo da família, 63 pessoas, sem nenhum voto contra. Ele chega amanhã cedo.
- A Que venha para o teste => 50: Joga mesmo! Pegou autógrafo de todos e volta quando acabar a escola. [Crowd+2, Squad+1] / 50: Vieram os 63. Aplaudiram até o aquecimento e tomaram o café de uma semana. [Crowd+4, Cash-5]
- B* Eu guardo o nome dele => 100: Ela esperou você escrever e conferiu o acento, o telefone e a caneta. [Crowd+1]
- C Família não avalia => 100: A família se reuniu e avaliou você. Foram 63 votos, sem nenhum a favor. [Crowd-3, Board+1]

### emprestado · O emprestado se acostumou
quando: Any | sujeito: OnLoan | peso: 12
CIDA: {p} veio só emprestado, mas já tem prato, caneca e lugar na minha mesa. Menino eu até devolvo. Caneca, não. Resolve isso.
- A Vou tentar que ele fique => 100: Dona Cida já bordou o nome no guardanapo. Para ela, tentar quer dizer que sim. [Player+6, Squad+2]
- B* Aproveita enquanto está => 100: Ele repetiu o doce. Ninguém falou em data, e a caneca ficou no lugar. [Player+2]
- C Emprestado se devolve => 100: Ela lavou a caneca bem devagar, olhando para você. O elenco parou de mastigar. [Player-3, Squad-2]

### salario-vestiario · A conta na parede
quando: BoughtRecently | sujeito: Starter | peso: 11
TIAO: Colaram na parede quanto ganha o reforço. {p} fez a conta em feijoadas e disse que dá até 2041. Agora quer saber até que ano vão as dele.
- A Um agrado para o grupo => 100: Saiu um extra para todos. A conta da parede foi refeita, agora com torresmo. [Cash-35, Squad+6]
- B* Cada um com o seu => 100: Tiraram o papel, e a conta ficou na cabeça. {p} almoçou salada, em protesto. [Player-4, Squad-1]
- C Quem colou, descola => 60: Foi o Ventania, juraram os 23. Estava mesmo com cola no casco, coitado. [Squad+3] / 40: Ninguém se acusou. Treinaram em silêncio, e nunca se errou tão pouco passe. [Squad-3, Drill+3]

### ex-clube · Ele volta, do outro lado
quando: FacingFormer | sujeito: None | peso: 14
JUCA: O próximo é {opp}, com aquele que era nosso! A gente aplaude ou vaia? Preciso saber logo, que a corneta demora a mudar de opinião.
- A Aplaude, que ele merece => 100: A torcida ensaiou o aplauso a tarde toda. Saiu tão bonito que o vizinho agradeceu. [Crowd+4]
- B* Aplaude só na entrada => 100: Combinado: aplauso até a bola rolar. O Juca arrumou um relógio só para isso. [Crowd+2, Squad+1]
- C Agora é adversário => 100: O treino ficou sério. O Zé virou para a parede o par que ele deixou aqui. [Squad+3, Crowd-1, Drill+2]

### jovem-proposta · Proposta pelo menino
quando: WindowOpen | sujeito: Youngster | peso: 12
LOURDES: Querem levar {p}. As mães se reuniram e decidiram que quem decide é você. Aproveitamos e decidimos também o que vamos achar.
- A Ele fica, e vai jogar => 100: A mãe dele mandou um bolo. As outras mandaram perguntar em que minuto ele entra. [Player+9, Crowd+2, Promise:starter]
- B* Ele pensa com calma => 100: Pensou a tarde inteira e foi treinar. As mães acharam maduro, e isso é difícil. [Player+3]
- C Se pagarem bem, vai => 100: As mães marcaram outra reunião. Desta vez, não mandaram avisar você. [Player-8, Board+3]

### feira · Feira de chuteiras usadas
quando: CashLow | sujeito: None | peso: 9
ZE: Para ajudar o caixa, separei doze pares velhos para vender. Só que fui engraxar, puxei conversa, e agora sei o nome dos doze.
- A Família não se vende => 100: Voltaram para a prateleira, em ordem alfabética. O elenco fez fila para dar as boas-vindas. [Squad+4]
- B* Aluga para a pelada => 100: Voltaram todas na hora combinada. Uma fez dois gols e não fala de outra coisa. [Cash+6, Squad+1]
- C Vende dez, guarda dois => 100: Ele vendeu de costas, para não ver. Os dois pares que ficaram dormem encostados. [Cash+12, Squad-3]

### virada-elenco · Ele cresceu nas férias
quando: Preseason | sujeito: Youngster | peso: 12
PACHECO: {p} voltou das férias 4 centímetros mais alto. Medi 3 vezes. A bola continua do mesmo tamanho, e os dois precisam ser apresentados de novo.
- A Já treina com o grupo => 60: Em 2 dias, acertou a passada nova. O Zé levou 3 para acertar o calção. [Player+4, Drill+3] / 40: Chegou antes da bola 9 vezes e teve de voltar para buscar. Cansou em dobro. [Player+2, Fit-4]
- B* Uma semana de ajuste => 100: Decisão correta. Marquei a altura na porta. Agora há 22 querendo ser medidos. [Player+3, Fit+2]

## Fora de E04
Leilão, cláusulas, parcelas, empresários com nome, apostas de qualquer tipo, mercado com clubes da reserva e de fora do país, contrato e salário de quem treina.

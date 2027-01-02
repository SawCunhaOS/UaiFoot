# Todas as telas do jogo

summary: inventário de telas, janelas, cenas e momentos de E01 a E09, com estado, animação, arte, o que abre o quê e o que foi cortado

Levantado em 01/01/2027, no código em `Assets/UaiFoot/Game`, nos marcos, em `decisions.md` e nas 253 imagens de `../Docs/prototipo-telas`. Não inclui o passeio automático de desenvolvimento.

**Como ler**

| Campo | Valores |
|---|---|
| Estado | Conferido no código em 02/01/2027, 1h40, no commit `e91f322`. **Pronta**: está no repositório e ligada ao jogo; falta o aceite da tarefa (nenhuma foi fechada). **Em código**: escrita, mas desligada ou pela metade. **Falta**: nada da tela. Não abri o jogo para conferir |
| Arte | **Existe**; **em feitura**; **falta**, com o que falta |
| Tipo | T tela, J janela sobre a tela, C cena que só se assiste, M momento dentro de outra tela |

"Padrão" em animação: cortina da bola entre telas e painéis que sobem, como em `art.md`.

## Resumo
| Etapa | Total | Pronta | Em código | Falta |
|---|---|---|---|---|
| E01 | 19 | 19 | 0 | 0 |
| E02 | 27 | 27 | 0 | 0 |
| E03 | 7 | 7 | 0 | 0 |
| E04 | 9 | 0 | 7 | 2 |
| E05 | 8 | 0 | 0 | 8 |
| E06 | 6 | 0 | 0 | 6 |
| E07 | 7 | 0 | 0 | 7 |
| E08 | 9 | 3 | 5 | 1 |
| E09 | 4 | 1 | 0 | 3 |
| **Jogo** | **96** | **57** | **12** | **27** |

## Mapa

```mermaid
flowchart TD
    Sting[E01-01 Studio sting] --> Opening[E01-02 Opening film] --> Title[E01-03 Title]
    Title --> Settings[E01-04 Settings]
    Title --> ClubSelect[E01-06 Friendly: clubs]
    Title --> Slots[E02-01 Save slots]
    Title --> Credits[E09-01 Credits]
    ClubSelect --> PreMatch[E01-07 Pre-match] --> Live[E01-08 Live match] --> FullTime[E01-18 Full time]
    FullTime --> ClubSelect
    Slots --> Name[E02-02 Name and face] --> First[E02-03 Three offers] --> Arrive[E02-04 Presentation]
    Arrive --> Paper[E02-05 Newspaper] --> Home((E02-06 Career home))
    Slots -->|continue| Home
    Home --> Inbox[E02-08 Inbox]
    Home --> Squad[E02-09 Squad] --> Approach[E03-01 Approach] --> Locker[E03-02 Locker room]
    Home --> League[E02-10 League] --> Cup[E05-01 Cup] --> State[E05-03 State cup]
    Home --> Market[E04-01 Market] --> Desk[E04-02 Negotiation]
    Market --> Contracts[E04-04 Contracts]
    Home --> Club[E06-01 My club]
    Home --> Gallery[E02-19 Gallery]
    Home -->|live| PreMatch
    Home -->|quick| Quick[E02-11 Quick match]
    Quick -->|take over| Live
    Quick --> FullTime
    FullTime -->|career| Round[E02-12 Round results] --> Paper
    Live --> Penalty[E02-22 Penalty] --> Live
    Live --> Order[E02-23 Kickers] --> Shootout[E02-24 Shootout] --> FullTime
    Round -->|sacked| Farewell[E02-14 Farewell] --> Offers[E02-15 Job offers] --> Arrive
    Round -->|last round| SeasonEnd[E02-16 Season end]
    SeasonEnd --> Recap[E07-01 Recap] --> Changes[E04-07 Who changed] --> Home
    SeasonEnd --> Offers
    SeasonEnd --> Farewell
    Home --> Condor[E07-04 Condor Cup]
    Gallery --> Retire[E07-07 End of career] --> Title
```

### O que abre o quê

| De | Abre | Volta com Esc para |
|---|---|---|
| Título | Continuar, Carreira, Amistoso, Configurações, Rever abertura, Créditos, Sair | Fica |
| Menu da carreira | Início, Caixa, Elenco e tática, Mercado (E04), Competições, Meu clube (E06), Galeria, Configurações, Salvar, Sair | Início |
| Tela inicial | Balão do jogador, decisão, ajustar escalação, jogar, adversário, foco, proposta | Título, depois de salvar |
| Qualquer lista de jogador | Ficha (E03-03) | A lista, na mesma linha |
| Caixa de entrada | Proposta, conversa do mês, peneira, quando o recado é disso | Caixa |
| Partida | Banco, jeito, pausa, Configurações, abandonar | Partida pausada |
| Cena que só se assiste | O próximo passo | Qualquer tecla conclui |

O menu da carreira termina com 9 itens e cabe em 1600x900 (60 cada). Nada novo entra nele depois de E06.

## E01 Amistoso

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E01-01 | Vinheta do estúdio | C | Assiste ou pula | Filme de 4,5 s | Existe | Pronta |
| E01-02 | Vídeo de abertura | C | Assiste ou pula | Filme de 42 s, com trilha | Existe | Pronta |
| E01-03 | Título | T | Continua, começa, joga amistoso, configura, sai | Jogadores, brilho no logo, nuvens | Existe | Pronta |
| E01-04 | Configurações | T | Tela, Som, Jogo, Acessibilidade, Controles | Padrão | Existe | Pronta |
| E01-05 | Manter esta resolução? | J | Confirma em 15 s ou volta | Contagem | Existe | Pronta |
| E01-06 | Escolha dos clubes | T | Escolhe dois clubes, busca pelo nome, sorteia | Camisa muda no jogador | Existe | Pronta |
| E01-07 | Pré-jogo e túnel | T | Vê os times, liga mata-mata, começa | Times saem do túnel e correm ao lugar | Existe | Pronta |
| E01-08 | Partida ao vivo | T | Assiste, muda velocidade, postura e jogadores | 22 jogadores, bola, torcida | Existe | Pronta |
| E01-09 | Gol | M | Comemora | Faixa, pulos, confete, letras | Existe | Pronta |
| E01-10 | Cartão | M | Vê quem levou | Cartão gira | Existe | Pronta |
| E01-11 | Lesão e atendimento | M | Troca quem caiu | Jogador no chão, faixa | Existe (maca: `props/stretcher`) | Pronta |
| E01-12 | Revisão do vídeo | M | Espera a decisão | Faixa de decisão revista | Existe | Pronta na tela; só acontece nas copas, E05-07 |
| E01-13 | Banco de reservas | J | Tira um, põe outro | Padrão | Existe | Pronta |
| E01-14 | Intervalo e fala | M | Escolhe 1 de 3 falas | Números contam | Existe | Pronta |
| E01-15 | Prorrogação | M | Segue, com uma troca a mais | Faixa | Existe | Pronta |
| E01-16 | Pausa | J | Continua, configura ou abandona | Tudo para | Existe | Pronta |
| E01-17 | Abandonar a partida? | J | Confirma | Nenhuma | Existe | Pronta |
| E01-18 | Fim de jogo | T | Vê placar, lances, notas e craque; joga de novo | Vencedor pula, perdedor senta, estrela gira | Existe | Pronta |
| E01-19 | W.O. | M | Lê por que acabou | Faixa na narração | Existe | Pronta |

## E02 Primeira temporada

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E02-01 | Espaços de save | T | Continua, começa, apaga, abre a galeria de uma carreira | Padrão | Existe | Pronta |
| E02-02 | Nome e rosto | T | Escreve o nome e escolhe 1 de 8 rostos | Rosto pisca e fala | Existe | Pronta |
| E02-03 | Três propostas | T | Escolhe o clube, ou abre a lista completa com busca | Presidência aparece | Existe | Pronta |
| E02-04 | Apresentação | C | Recebe a camisa e escolhe 1 de 3 falas | Flashes, camisa sobe | Existe | Pronta |
| E02-05 | Jornal O Coador | C | Lê a capa da rodada ou do acontecimento | Entra girando; o jornaleiro anuncia | Existe | Pronta |
| E02-06 | Tela inicial da carreira | T | Vê o próximo jogo, ouve o elenco, decide, avança | 6 jogadores, balões, mascotes | Existe | Pronta |
| E02-07 | Dias passando | M | Espera até o jogo ou até um recado | Calendário, sol e lua | Existe | Pronta |
| E02-08 | Caixa de entrada | T | Lê, escolhe a resposta, vê o que mudou | Retrato fala, setas sobem | Existe | Pronta |
| E02-09 | Elenco | T | Escala, muda formação e postura | Troca de lugar | Existe | Pronta |
| E02-10 | Campeonato | T | Tabela, rodadas e artilharia das três séries | Padrão | Existe | Pronta |
| E02-11 | Jogo rápido | T | Acompanha os lances em texto, fala no intervalo, assume ou pula | Relógio, lances entram | Existe | Pronta |
| E02-12 | Resultados da rodada | M | Vê os outros placares, tabela e confiança | Plaquinhas giram, barras contam | Existe | Pronta |
| E02-13 | Ultimato | M | Lê quantos pontos faltam em quantos jogos | Presidência na cena | Existe | Pronta |
| E02-14 | Demissão | C | Conversa, arruma a caixa, lê o resumo e a carta da Bia | Luz apaga, portão, chuva | Existe | Pronta |
| E02-15 | Propostas de emprego | T | Escolhe o clube novo, ou fica sem | Telefone toca | Existe | Pronta |
| E02-16 | Fim da temporada | T | Passa por campanha, quem subiu e caiu, prêmios e conversa | Um passo por vez | Existe | Pronta |
| E02-17 | Festa do título | C | Assiste ou pula | Taça, fogos, jogadores erguendo | Existe | Pronta |
| E02-18 | Acesso e queda | M | Vê a placa da divisão nova | Placa sobe ou desce | Existe | Pronta |
| E02-19 | Galeria, canto do técnico | T | Taças, números e medalhas | Brilho na taça | Existe | Pronta |
| E02-20 | Galeria, canto do clube | T | Campanhas e recordes da passagem | Padrão | Existe | Pronta |
| E02-21 | Galeria, recortes | T | Relê capas guardadas | Capa abre girando | Existe | Pronta |
| E02-22 | Pênalti no jogo | C | Assiste por trás do batedor, ou pula | Corrida, chute, goleiro, rede | Existe | Pronta |
| E02-23 | Ordem dos batedores | J | Põe cinco ou mais em ordem | Lugar troca | Existe | Pronta |
| E02-24 | Disputa de pênaltis | C | Acompanha cobrança a cobrança | Bolinhas do placar | Existe | Pronta |
| E02-25 | Salvo, ou não foi possível salvar | M | Nada, ou tenta de novo | Aviso de 1 a 3 s | Existe | Pronta |
| E02-26 | Save estragado, mais novo ou cópia | J | Lê o que houve, usa a cópia ou apaga | Nenhuma | Existe | Pronta |
| E02-27 | Apagar, sair sem confirmar | J | Confirma ou volta | Nenhuma | Existe | Pronta |

## E03 Vestiário e tática
Posições em `tactics.md`, "Telas".

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E03-01 | Jeito de jogar | T | Lê o adversário, escolhe jeito e postura | Seta do duelo acende, barras contam | Existe | Pronta |
| E03-02 | Vestiário | T | Escolhe o foco, vê promessas e o grupo | Até 8 jogadores, objetos do foco | Existe | Pronta |
| E03-03 | Ficha do jogador | J | Vê personalidade, posições, números e promessa | Jogador respira | Existe | Pronta |
| E03-04 | Plano no pré-jogo | M | Confere o duelo e muda o jeito | Ícones se empurram | Existe | Pronta |
| E03-05 | Mudar o jeito na partida | J | Uma troca por tempo | Faixa do Tião | Existe | Pronta |
| E03-06 | Eles mudaram! | M | Lê o aviso e decide se responde | Faixa de 2 s | Existe | Pronta |
| E03-07 | O que a semana deu | M | Vê ensaio e duelo no fim de jogo | Número conta | Existe | Pronta |

## E04 Mercado da bola
Posições em `market.md`, "Telas".

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E04-01 | Mercado, busca | T | Filtra, compara com o titular, chama para conversa | Jogador veste a camisa | Existe | Em código (tela escrita e desligada; espera o motor, T017 e T018) |
| E04-02 | Mesa de negociação | J | Preço, contrato, assinar | Pasta atravessa, rosto muda, carimbo | Existe | Em código (tela escrita e desligada; espera o motor, T017 e T018) |
| E04-03 | Chegou proposta | J | Aceita, pede mais, recusa | Valor conta | Existe | Em código (tela escrita e desligada; espera o motor, T017 e T018) |
| E04-04 | Contratos e dinheiro | T | Renova, põe à venda, dispensa | Padrão | Existe | Em código (tela escrita e desligada; espera o motor, T017 e T018) |
| E04-05 | Chegada do reforço | C | Assiste 2 s | Mala, roupeiro com a camisa | Existe | Em código (tela escrita e desligada; espera o motor, T017 e T018) |
| E04-06 | Último dia da janela | M | Vê quanto falta | Relógio | Existe | Em código (tela escrita e desligada; espera o motor, T017 e T018) |
| E04-07 | Quem mudou | J | Vê quem cresceu, caiu, parou e chegou | Setas, três em destaque | Existe | Em código (tela escrita e desligada; espera o motor, T017 e T018) |
| E04-08 | Aperto de caixa | M | Escolhe quem vender, ou recusa | Astolfo com o porquinho | Existe (porquinho: `props/piggy`) | Falta a tela; o motor está em T017 e T018 |
| E04-09 | Despedida de quem para | M | Lê o último recado do veterano | Jogador acena | Existe (`clap`) | Falta |

## E05 Copas e estadual
Posições em `cups.md`, "Telas".

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E05-01 | Copa, a chave | T | Vê o caminho e os outros jogos | Escudo desliza para a próxima fase | Existe | Falta (plano T024) |
| E05-02 | Sorteio | C | Descobre o adversário | Globo gira, bolinha abre | Existe | Falta (plano T024) |
| E05-03 | Estadual | T | Quartas, semifinal e final, na mesma chave da copa | Padrão | Existe | Falta (plano T024) |
| E05-04 | Noite de copa | M | Entra em campo à noite | Refletores, papel picado | Existe | Falta (plano T024) |
| E05-05 | Classificado, ou fim da linha | M | Vê a fase, o prêmio e a data | Faixa | Existe | Falta (plano T024) |
| E05-06 | Taça da copa e do estadual | C | Assiste ou pula | A da festa do título | Existe | Falta (plano T024) |
| E05-07 | Vídeo nas copas | M | Espera a decisão | Juiz no monitor | Existe | Falta (plano T024) |
| E05-08 | Dia de copa sem você | M | Nada: o dia passa sozinho, e os placares ficam em Competições | Nenhuma | Não pede | Falta (motor em T022; não tem tela) |

## E06 Meu clube
Posições em `club.md`, "Telas".

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E06-01 | Meu clube | T | Escolhe obra, vê patrocínio e base | Estádio vivo, pedreiro, garotos | Existe | Falta (plano T027) |
| E06-02 | Inauguração | C | Assiste ou pula | Antes e depois, fita cortada | Existe | Falta (plano T027) |
| E06-03 | Três patrocinadores | J | Escolhe um | Marca na camisa | Existe | Falta (plano T027) |
| E06-04 | Peneira | T | Assiste aos garotos e fica com até 2 | Lance de cada um | Existe | Falta (plano T027) |
| E06-05 | Estreia de quem é da casa | M | Assiste 2 s | Mãe com cartaz | Existe | Falta (plano T027) |
| E06-06 | Placa das obras | J | Lê o que deixou no clube | Nenhuma | Existe | Falta (plano T027) |

## E07 Carreira longa
Posições em `career.md`, "Telas".

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E07-01 | Retrospectiva do ano | C | Passa por até 6 quadros com fatos de verdade: maior vitória, pior dia, artilheiro, decisão mais cara, quem apareceu, frase da Bia | Álbum que vira a página | Existe | Falta (plano T030-P2) |
| E07-02 | Recordes | T | Aba da galeria: do clube, da carreira e das três séries | Recorde novo pisca | Existe; falta a figura de vazio (T031) | Falta (plano T030-P3) |
| E07-03 | Jogadores marcantes | T | Aba da galeria: até 11 que marcaram a carreira, com a história em uma linha | Jogador veste a camisa da época | Existe; falta a figura de vazio (T031) | Falta (plano T030-P3) |
| E07-04 | Taça do Condor | T | Quatro grupos e chave, na mesma tela da copa; viagem de ônibus ou avião antes do jogo fora | A da copa; viagem de 4 s | Existe; falta só a foto do título no jornal (T031) | Falta (plano T030-P1) |
| E07-05 | Alguém do passado | M | Reencontra um ex-jogador ou rival no pré-jogo | Balão com a lembrança | Existe | Falta (plano T030-P3) |
| E07-06 | Ex-jogador vira técnico | M | Lê a notícia, e o enfrenta | Capa do jornal | Existe | Falta (planos T029-P2 e T030-P3) |
| E07-07 | Encerrar a carreira | C | Decide parar, vê a história em 1 minuto e guarda no espaço | Livro fecha, todos acenam | Existe | Falta (plano T030-P2) |

## E08 Teste aberto no navegador

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E08-01 | Carregando | T | Espera, lendo uma frase do Tião | Bola rola conforme o que já baixou | Existe | Pronta |
| E08-02 | Toque para começar | M | Primeiro clique, que libera o som do navegador | Botão pulsa | Existe | Pronta: o primeiro toque na página libera o som |
| E08-03 | Dicas da primeira vez | M | Uma frase do Tião na primeira visita a cada tela; "Não mostrar mais" | Balão | Existe | Pronta |
| E08-04 | Contar um problema | J | Escreve o que houve; versão e save vão junto | Nenhuma | Existe | Em código |
| E08-05 | Levar ou trazer o save | J | Exporta ou importa um arquivo | Nenhuma | Existe | Em código |
| E08-06 | Algo deu errado | J | Volta ao último dia salvo, com o relato à mão | Nenhuma | Existe | Em código |
| E08-07 | Espaço cheio, aba privada, tela pequena | J | Entende por que não salva ou não cabe | Nenhuma | Existe | Em código |
| E08-08 | Nova versão disponível | M | Atualiza agora ou depois | Nenhuma | Existe | Em código: janela pronta, ninguém avisa ainda (plano T032) |
| E08-09 | Jogar sem internet | M | Nas Configurações do navegador: vê se já está guardado, e instala. No iPhone, a página ensina | Porcentagem sobe | Não pede | Falta (plano T032) |

## E09 Lançamento

| Id | Nome | Tipo | O que se faz | Anima | Arte | Estado |
|---|---|---|---|---|---|---|
| E09-01 | Créditos e licenças | T | Lê quem fez, as fontes OFL e as bibliotecas | Elenco passa andando atrás | Existe | Pronta |
| E09-02 | O que há de novo | J | Lê as 3 mudanças da versão, uma vez | Nenhuma | Existe | Falta |
| E09-03 | Sair do jogo? | J | Confirma, só no PC, se houver algo por salvar | Nenhuma | Existe | Falta |
| E09-04 | Só no teclado | M | Foco, atalhos à vista com a tecla `?` | Anel de foco | Existe | Falta |

## Estados vazios
Cada um tem frase própria e, quando dá, o botão que resolve.

| Onde | Texto | Estado |
|---|---|---|
| Caixa sem recados | Nenhum recado por aqui. Aproveite o sossego. | Pronta |
| Sem decisões na tela inicial | Ninguém esperando resposta. | Pronta |
| Antes da primeira rodada | A bola ainda não rolou. | Pronta |
| Artilharia zerada | Ninguém marcou ainda. | Pronta |
| Busca de clube sem resultado | Nenhum clube com esse nome. | Pronta |
| Sem propostas de emprego | O telefone não tocou. | Pronta |
| Estante sem taça, sem recortes | De `newspaper.md` | Pronta |
| Sem promessas; fim da temporada na tela de tática | De `tactics.md` | Pronta |
| Mercado sem resultado, janela fechada | De `market.md` | Em código |
| Copa antes do sorteio | "As bolinhas ainda estão no saco." | Falta |
| Base vazia; sem patrocinador | "Só o Ventania, por enquanto."; "Camisa limpa, caixa também." | Falta |

## Momentos fáceis de esquecer

| Momento | Onde se resolve |
|---|---|
| Baixar e ler os dados segura a primeira abertura | E08-01. No PC leva menos de 0,3 s e não pede tela |
| Trocar de aba no navegador no meio da partida | A partida pausa sozinha; E01-16 |
| Fechar no meio da apresentação ou da demissão | `PresentationDue` e `FarewellDue` já ficam no save |
| Última rodada com demissão por meta | Fim da temporada primeiro, demissão depois, propostas por último |
| Clube sai da Série C por baixo | Conversa própria no fim da temporada, depois propostas |
| Ganhar o título e receber proposta no mesmo dia | Festa, prêmios, conversa, proposta, jornal: nessa ordem |
| Primeira vitória, centésimo jogo | Medalha e capa; sem tela própria |
| Temporada sem nada marcante | Retrospectiva com menos quadros, nunca inventados |
| Sem som, daltonismo, movimento reduzido | Tudo que toca também se lê; estado tem ícone e palavra |

## Cortes
| Do jogo antigo ou pedido comum | Por que saiu | Onde foi parar |
|---|---|---|
| Calendário em tela própria | Dezenove rodadas cabem numa aba | Campeonato, aba Rodadas |
| Clubes, ficha do clube e lista de técnicos | Leitura sem decisão | Relatório do adversário (E03-01) |
| Ficha do técnico, cursos, patrimônio | Outro jogo dentro do jogo | Galeria |
| Feed do mundo | Ninguém lê 40 notícias | Jornal |
| Rankings, seleção, Copa do Mundo, Mundial | Fora até o lançamento, por decisão | Nenhum lugar |
| Editor de packs | idem | Nenhum lugar |
| Finanças em tela própria, patrocínios, estádio | Planilha | Contratos (E04-04) e Meu clube (E06-01) |
| Comparar dois jogadores | O cartão do mercado já compara com o titular | E04-01 |
| Busca global, atalhos em tela própria | Nove itens de menu | Controles, em Configurações |
| Tema claro, telas desenhadas para celular | A tela é de 1600x900 para cima | No navegador do celular o jogo abre deitado, com toque, e a página pede para virar o aparelho |
| Anunciar amistosos, torneio de pré-temporada | O estadual faz esse papel | E05-03 |
| Funções individuais na partida | A troca de jeito é a decisão | E03-05 |
| Entrevista coletiva depois de cada jogo | Repetitiva na quinta vez | Apresentação e recados da Kátia |
| Replay do gol | Caro, e o gol já tem festa | E01-09 |
| Conquistas do sistema da loja | Medalhas já fazem isso no jogo | Galeria; ligar à loja em E09 se for grátis |

## Ordem para ganhar tempo
1. T017 e T018 (motor do mercado): ligam de uma vez as 7 telas de E04 já escritas. Falta desenhar o porquinho e fazer a tela do aperto de caixa.
2. T022-P1, e em seguida T022-P2, T022-P3 e T023-P1 ao mesmo tempo.
3. T024 com a arte pronta: nenhuma peça de E05 ou E06 falta.
4. Save de formato 5 guardado, e E06 (T025 a T027).
5. Antes de publicar o teste: erro inesperado, relato, exportar e importar o save (E08-04 a E08-06).

# Decisões travadas

Só as que ainda valem, por assunto, uma linha cada. As substituídas vão para o summary.md da versão em que mudaram.

## Jogo
| Data | Decisão | Motivo |
|---|---|---|
| 2027-01-01 | Refazer o UaiFoot na Unity, com telas novas | Pedido do Saw |
| 2027-01-01 | Alvos iniciais: PC (Windows e Linux) e navegador | Escolha do Saw |
| 2027-01-01 | O jogo em Rust continua publicado até a versão Unity alcançá-lo (sugestão) | Ninguém perde o jogo durante a reescrita |

## História

## Arte e som
| Data | Decisão | Motivo |
|---|---|---|
| 2027-01-01 | Partida em 2D com sprites animados | Pedido do Saw |
| 2027-01-01 | Estilo "16 bits", cores nº 243 do Sanzo Wada, Jersey e IBM Plex Sans; recusados "letreiro de várzea" e "álbum de figurinhas" | Escolha do Saw entre três protótipos |
| 2027-01-01 | Animação da tela inicial até a final, e vídeos de abertura | Pedido do Saw |
| 2027-01-01 | Pixel art, com uniforme trocado por cor-chave | Serve aos 242 clubes com uma folha só |

## Técnica
| Data | Decisão | Motivo |
|---|---|---|
| 2027-01-01 | Motor reescrito inteiro em C#, sem plugin do Rust | Escolha do Saw |
| 2027-01-01 | O motor pode mudar para os jogadores jogarem de verdade na partida ao vivo; melhorias ficam à vontade | Pedido do Saw |
| 2027-01-01 | Projeto na pasta `unity/` do repositório UaiFoot | Escolha do Saw |
| 2027-01-01 | Unity 6.7 LTS (6000.7.1f1) | Escolha do Saw |

## Ordem de início e Configurações (01/01/2027)

- **Decidido pelo Saw:** a abertura vem antes de a tela inicial aparecer. Ordem: vinheta, vídeo de abertura, tela inicial, Configurações e demais telas.
- (sugestão) Os dois vídeos tocam sempre, podem ser pulados e há como desligar em Configurações. Configurações segue o padrão do Tribunal Zureta: modo de tela, resolução com confirmação de 15 segundos e VSync.
- **Decidido pelo Saw (01/01/2027):** vinheta e vídeo de abertura aprovados no primeiro corte ("Ficou perfeito"). A versão final trouxe três retoques: chute na parede animado, olhar sem o braço na frente e logo maior no fim.

## Mandato e rumo (01/01/2027)

- **Decidido pelo Saw:** é um jogo novo, com mudança completa. Não precisa abrir os saves da versão em Rust, e qualquer alteração necessária está liberada.
- **Decidido pelo Saw:** daqui em diante o Claude decide como responsável pelo jogo.
- Decisão do responsável: a paridade com o Rust deixa de ser meta. O Rust vira referência de regras e números; o que não for divertido muda ou sai.
- Decisão do responsável: a ordem passa a ser por experiência jogável. Depois do amistoso vem uma temporada curta e completa, do primeiro dia ao campeão, e cada etapa seguinte aprofunda essa temporada.
- Continuam com o Saw: juntar o PR na main, publicar versão, gastar dinheiro e usar IA generativa em arte ou som.

## Temporada e estrada (01/01/2027)

Decisões do responsável pelo jogo. Detalhe em `design/season.md` e nos marcos.

| Data | Decisão | Motivo |
|---|---|---|
| 2027-01-01 | Nove marcos, E01 a E09; o teste aberto no navegador vem logo depois da primeira temporada | Ouvir quem joga antes de aprofundar |
| 2027-01-01 | Cortados ou para depois do lançamento: editor de packs, importador do Brasfoot, seleções, Mundial, ligas de outros países, cursos e patrimônio do técnico, leilão e lista de paridade com o Rust | Não deixam a temporada mais divertida |
| 2027-01-01 | Séries A, B e C com 20 clubes, 19 rodadas em turno único, 4 sobem e 4 caem; a Série D é reserva | Uma temporada em cerca de 2 h 40 |
| 2027-01-01 | Jogo rápido e ao vivo são a mesma partida, e dá para assumir no meio | Ritmo escolhido por quem joga |
| 2027-01-01 | Demissão só depois de um ultimato de 4 pontos em 3 jogos, ou na avaliação do fim do ano | Perder sem aviso é injusto |
| 2027-01-01 | Sem dinheiro em E02: prêmio é troféu, reputação e confiança | Dinheiro sem mercado é número solto |
| 2027-01-01 | Uma carreira por espaço de save, 3 espaços, salva sozinho | Ninguém perde progresso |
- **Decidido pelo Saw (01/01/2027):** o teste aberto fica logo antes do lançamento (E08) e não trava as etapas anteriores.
- Textos da caixa de entrada (48 decisões, 11 avisos e elenco) aprovados pelo responsável do jogo.

## Telas pedidas pelo Saw em 01/01/2027

- **Decidido pelo Saw:** jornal, apresentação do técnico, demissão do técnico, galeria de troféus do técnico e do clube, e pênalti em tela própria, animado. Entram na primeira temporada, sem esperar etapa seguinte.
- **Decidido pelo Saw:** levantar todas as telas do jogo e adiantar o que não depende do GitHub.
- Jornal: uma capa depois de cada rodada do clube de quem treina, na apresentação, na demissão, no título, no acesso e na queda. Entra girando, qualquer tecla passa, e as capas importantes ficam guardadas em Recortes, na galeria.
- Apresentação: ao assumir um clube. Sala de imprensa, a presidência entrega a camisa, flashes, e quem joga escolhe 1 de 3 falas, com efeito pequeno em diretoria, torcida e elenco. O jornal do dia seguinte cita a fala.
- Demissão: conversa na sala do Astolfo, vestiário vazio, saída com a caixa, resumo da passagem e uma carta da Bia. Depois, as propostas. Tom triste e carinhoso, nunca humilhante.
- Galeria: uma sala com três cantos. Técnico (taças por ano e clube, números da carreira, medalhas), Clube (taças da sua passagem, campanhas, recordes) e Recortes (capas do jornal). O passado de antes da carreira não é inventado.
- Pênalti: câmera atrás do batedor, em pênalti durante o jogo e na disputa. Antes da disputa, quem joga escolhe a ordem dos batedores. O resultado continua vindo do motor; a cena só o mostra.
- Contrato da arte nova: pasta `Resources/UI16/extra/` e `extra16.json`, mesmo formato de `season16.json`.
- Equilíbrio aceito pelo responsável (02/01/2027): técnico cuidadoso ganha de 3 a 8 pontos por temporada sobre o desatento, medido 4,5, 3,7 e 3,3 nas Séries A, B e C. Contratar bem na Série B rende pouco (1,7 ponto por ano, meta 3 a 8): rever depois que houver gente jogando.
- Como a arte é feita: pixel art por código (Python e Pillow, em `art/`), sem IA e sem ArtCraft. O Saw foi avisado em 02/01/2027, depois do fato; a pergunta que o projeto manda fazer não foi feita antes.
- **Decidido pelo Saw (02/01/2027):** a arte continua como está, feita por código.
- **Decidido pelo Saw (02/01/2027, 07:39):** fechada a etapa 8, a versão da Unity é publicada para o teste aberto e a versão em Rust sai do site. O endereço é um só, fixo, sem número de versão no fim (nada de `/v1.1.0/`): o endereço mostra sempre a versão atual. Consequência técnica: a pasta do save do navegador depende do endereço, então ele não muda mais.
- Decidido pelo responsável (Claude), 02/01/2027: a copa nacional do jogo se chama "Copa Nacional" e o torneio continental, "Taça do Condor", para não usar marcas de verdade. Arte com E07 pronta; E05 e E06 em código.

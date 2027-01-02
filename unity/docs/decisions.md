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
| 2027-01-01 | O Rust serve de gabarito: mesma seed, mesmo resultado (sugestão) | Prova a reescrita sem recalibrar o jogo |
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


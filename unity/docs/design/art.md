# Direção de arte: 16 bits de verdade

summary: estilo aprovado, paleta, letras, grade de pixels, regra das duas camadas, animação de tela e peças da interface

Aprovado pelo Saw em 01/01/2027. Imagens: `art/16bits-*.webp`. Protótipos abertos: `art/prototypes/` (fora de `docs/`).

## Em uma frase
Os menus vivem no mesmo mundo dos sprites da partida, e o próprio elenco chama o técnico para decidir.

## Grade
1 pixel de arte = 4 px no painel de 1920x1080. A escala do painel anda de 0,25 em 0,25, então o pixel é sempre inteiro: 3 px em 1280x720, 4 em 1080p, 6 em 1440p, 9 em 4K. O painel nunca fica menor que 1600x900. Cantos em degrau, sem arredondar; chanfro de dois tons; faixas pontilhadas. Filtro Point, sem suavizar.

## Cores: combinação nº 243 de *A Dictionary of Color Combinations*, de Sanzo Wada
| Nome | Hex | Papel |
|---|---|---|
| Ivory Buff | `#ebd999` | Painéis e listas; lidera |
| Slate | `#1b3644` | Menu, topo, títulos de painel |
| Olive Green | `#58771e` | Fundo |
| Raw Sienna | `#b85e00` | Ação principal e escolha |
| zebra, chanfro, campo | `#f7eec8`, `#c3aa55`, `#fbf4d8` | Degraus do marfim |
| tinta, apoio, fundo escuro | `#08222f`, `#324b59`, `#0c1f29` | Texto |
| oliva faixa, oliva ação 2ª, oliva luz | `#506c1b`, `#3a5011`, `#77993a` | Fundo e botão secundário |
| siena texto, sombra, luz | `#7f4100`, `#7a3e00`, `#d57f24` | Texto laranja e chanfro |
| perigo, aviso, sucesso, informação | `#8e0f24`, `#ffd21f`, `#075a49`, `#1a5189` | Estados, sempre com ícone ou palavra |

**Duas camadas:** a paleta é do jogo e não muda. A cor do clube só pinta escudo, camisa, faixa do nome, a linha do próprio time e casa ou fora. Nunca um controle.

## Letras (OFL 1.1)
| px em 1080p | Fonte | Uso |
|---|---|---|
| 20 | IBM Plex Sans 400/600 | Menor texto |
| 24 | IBM Plex Sans 700 | Nomes, decisões |
| 28 | Jersey 15 | Botões |
| 36 | Jersey 15 | Títulos de painel |
| 48 | Jersey 10 | Números grandes |
| 72 | Jersey 10 | Título de tela, placar, relógio |
| 144 | Jersey 10 | Gol |

## Animação de tela
Da abertura ao fim de jogo. Passos de pixel (12 quadros por segundo para sprite e enfeite; posição da interface em passos de 4 px), curta e interrompível: qualquer toque conclui a animação.

| Momento | O que acontece | Duração |
|---|---|---|
| Troca de tela | A bola atravessa e leva a cortina pontilhada | 0,35 s |
| Painel entra | Sobe 5 passos, um depois do outro | 0,25 s, 0,04 s entre painéis |
| Botão | Afunda 1 pixel de arte ao apertar; brilho corre no principal a cada 6 s | 0,08 s |
| Número muda | Conta até o valor e pisca uma vez | 0,4 s |
| Elenco em cena | Respira, olha, faz embaixadinha, conversa | contínuo |
| Balão | Abre em 3 quadros, texto inteiro de uma vez | 0,2 s |
| Gol | Faixa entra, jogadores pulam, confete, letras caem uma a uma | 2,5 s, pulável |
| Cartão | Cartão vira e para | 0,8 s |
| Placar | A plaquinha gira | 0,3 s |
| Fim de jogo | Vencedor festeja, perdedor senta; estrela gira no craque | 2 s |

Opção "Reduzir movimentos": troca por corte seco e deixa só a respiração parada. Nenhuma animação bloqueia o jogo nem repete som.

## Peças da interface
Fonte em `art/ui/`, saída em `Assets/UaiFoot/Resources/UI16/`. PNG em pixel de arte 1:1 (o USS usa `-unity-slice-scale: 4px`). `ui16.json` lista tudo: `{"pieces":[{"name":"panel","w":12,"h":12,"slice":[4,4,4,4]}],"strips":[{"name":"confetti","cell":[4,4],"count":6,"fps":12}]}`; `slice` é esquerda, topo, direita, base.

- **Molduras:** `panel`, `panel-title`, `panel-dark`, `panel-club` (branca, para tingir), `plate`, `field`, `field-focus`, `row-selected`, `badge`, `tooltip`, `bubble`, `bubble-tail`.
- **Botões:** `btn-primary`, `btn-secondary`, `btn-light`, `btn-dark`, cada um com `-hover`, `-pressed`, `-disabled`; `focus-ring`; `tab-on`, `tab-off`; `check-on`, `check-off`; `arrow-down`, `scroll-track`, `scroll-thumb`.
- **Medidores e placar:** `cell-on`, `cell-off`, `cell-good`, `cell-warn`, `score-tile`, tira `score-flip` (4 quadros).
- **Escudo:** `crest-field`, `crest-border`, `crest-shine` (brancos, para tingir), 24x28.
- **Ícones:** `icons/NOME.png`, 16x16, brancos, para tingir: home, inbox, calendar, squad, tactics, training, transfers, money, club, trophy, clubs, career, settings, save, exit, search, warning, injury, check, cross, star, eye, play, pause, fast, skip, camera, swap, back, sound, info, clock, whistle, dice.
- **Cenário:** `sky` (480x120), `cloud-1`, `cloud-2`, `lights` (refletor), `dither-h`, `dither-v`, `grass-band`, `tunnel` (480x270, túnel do estádio com o campo ao fundo), `lockers` (480x120, vestiário), `office` (480x120), `sign`, `medbag`, `logo` (UaiFoot, cerca de 200x56) e tira `logo-shine`.
- **Tiras:** `confetti`, `spark`, `star-spin`, `curtain` (pontilhado, 8 quadros de 16x16), `ball-roll` (16x16, 8 quadros), `card-yellow`, `card-red` (16x24, 6 quadros), `dust`.
- **Jogador:** `Resources/Sprites/player.png` ganha os clipes `breathe` (down, 4), `talk` (down, 4), `walk` (side, 6), `juggle` (down, 8), `sit` (down, 2), `jump` (down, 6), `clap` (down, 4), no fim da folha, sem mexer nas linhas que já existem.

## Conjuntos de arte
Tudo é desenhado à mão por código (`art/ui/`, Python e Pillow), sem IA generativa; `art/ui/build.py` refaz tudo e cada pasta com nome próprio tem seu `check.py`.

| Fonte | Saída em `UI16/` | Lista | Conteúdo |
|---|---|---|---|
| `art/ui/` | raiz | `ui16.json` | Peças da interface |
| `art/ui/season/` | `season/` | `season16.json` | Retratos, técnicos, mascotes, taças, cenas da primeira temporada |
| `art/ui/extra/` | `extra/` | `extra16.json` | Pênalti, jornal, apresentação, demissão, galeria |
| `art/ui/stage2/` | `stage2/` | `stage2.json` | Treino, mercado, copas, estádio e base, carreira longa, avisos do teste aberto |
| `art/ui/appicon.py` | `icon/` | nenhuma | Ícone do jogo, 16 a 1024 px |
| `art/ui/webicon.py` | `tools/web-page/` (fora de `UI16/`) | nenhuma | Ícones da página instalada no celular: 192, 512, 512 recortável e 180 da Apple |

Peça com `"keyed": true` usa cores-chave (camisa, detalhe, calção, meia, pele, cabelo) que o jogo troca na hora. Meninos da peneira, mães, lendas e ex-jogadores técnicos vêm em 4 tipos de pele e cabelo.

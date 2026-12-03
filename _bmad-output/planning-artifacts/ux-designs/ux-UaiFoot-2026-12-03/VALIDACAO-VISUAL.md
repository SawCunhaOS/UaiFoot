# Validação visual do protótipo, 2026-12-03

Alvo: `Docs/prototipo-final-uaifoot.html`, Chrome com toque emulado em 360×800 e desktop em 1366×768, 16 telas do menu. Medição automática mais inspeção das capturas. Não vale como validação do app em `app/ui`.

## Antes e depois (soma das ocorrências nas 16 telas)

| Medida | 360 antes | 360 depois | 1366 antes | 1366 depois |
|---|---|---|---|---|
| Texto abaixo de 11 px | 142 | 95 | 260 | 108 |
| Texto cortado | 11 | 0 | 2 | 0 |
| Texto vazando da caixa | 20 | 1 | 0 | 0 |
| Alvos abaixo de 44 px | 200 | 0 | — | — |

O texto pequeno que sobra são letras de escudos e valores do gráfico de caixa, desenhados em SVG. O vazamento restante é de 1 px no ano do histórico de carreira.

## Corrigido

- Cabeçalho de página, título de card, badges e checkboxes com ritmo definido.
- Cartões de tabela: rótulos na mesma fonte, posição sem "#", badge sem sobreposição.
- Calendário: dia livre sem "livre"; competições abreviadas ou em ponto.
- Carreira: "Tática" e "Gestão" acentuados; valor do atributo uma vez só.
- Referências a stories, épicos e "Demo" retiradas da tela.

## Pendências tratadas (segunda rodada, 2026-12-03)

| Pendência | Situação |
|---|---|
| Início repetia "Salvar Rápido" e "Caixa" | os dois botões saíram do cabeçalho |
| Emojis em textos, avisos e narração | removidos em tempo de execução; ficam bandeiras e o ícone que é o único conteúdo de um controle |
| Abas do editor só por rolagem no celular | agora quebram em várias linhas |
| Tema claro conferido só no Início | axe em todas as telas, mais ficha, busca, pré-jogo, ao vivo, assistente e editor: sem violações WCAG 2 A/AA |
| Leitor de tela | corrigidos campos sem nome e áreas roláveis sem foco; **sem teste com leitor de tela real** |

Combinações do axe: 360 px escuro e claro (Atlético-MG), 1366 px claro (Flamengo e Palmeiras) e escuro (Cruzeiro). Capturas do tema claro inspecionadas: Início, Caixa, Calendário, Elenco, Tática, Carreira e Configurações em 360 px.

## Ainda pendente

- Aparelho real (Android e iPhone), TalkBack e VoiceOver.
- WebKit/Safari: o navegador de teste foi baixado, mas falta a biblioteca de sistema `libmanette-0.2-0`, que exige `sudo`.
- Nada disso foi aplicado ao app em `app/ui`; é o escopo da story 8.0.

## Terceira rodada: todos os estados (2026-12-03)

Varredura de 73 estados (telas, abas, assistente, editor, fichas, diálogos, pré-jogo, ao vivo, trocas, intervalo, pênaltis, fim de jogo) em 360×800, 390×844, 844×390, 768×1024 e 1366×768. Mede texto cortado, fora do quadro, fora da tela, sobreposto, abaixo de 11 px, com reticências, seletor truncado, fichas de campo sobrepostas e axe (WCAG 2 A e AA). Complementada por inspeção de capturas, principalmente em 360 px; nem toda captura foi olhada.

Resultado final da varredura: nenhuma ocorrência. Texto desenhado em SVG e canvas (escudos, gráfico de caixa, campo 2D), a faixa de notícias do rodapé e os avisos temporários não são medidos.

| Corrigido | Onde |
|---|---|
| Fichas com nomes cortados e textos uns sobre os outros | substituições e intervalo (também no desktop) |
| Fichas sobrepostas | seleção da rodada no celular, agora em grade |
| Texto saindo da célula | cartões de clubes e estaduais, classificação ao vivo, estatísticas |
| Coluna "Clubes" sem rótulo | estaduais no celular |
| Seletores truncados | pack no assistente, cobradores na tática, rivalidades no editor |
| Diálogos sem folha inferior (classe errada no CSS) | todos, no celular |
| Menu de ícones sem nome acessível | tablet e paisagem |
| Aba ativa fora da vista | abas roláveis no celular |
| "Tatica" e "Gestao" sem acento; bandeira da Inglaterra removida junto com os emojis | assistente |
| Valor de atributo repetido | ficha do jogador |
| Campo de data sem estilo; placeholder cortado | amistoso e busca |

Observação, não corrigida: no grupo das continentais em 360 px a coluna "J" cai sozinha numa linha quando o nome do clube é longo. É legível, mas desalinhado.

## Quarta rodada: desktop e web desktop (2026-12-03)

A mesma varredura rodou nas três versões:

| Versão | Motor e tamanho | Estados | Ocorrências |
|---|---|---|---|
| Web no celular | Chrome, 360×800 (e 390×844, 844×390, 768×1024) | 73 | 0 |
| Web desktop | Chrome, 1366×768 | 72 | 0 |
| Desktop | WebKitGTK no Linux, 1366×768, DPI 96 | 72 | 0 |

O 73º estado é o menu "Mais", que só existe no celular. A versão desktop é o protótipo renderizado no motor do app, em display virtual: não é o binário Tauri, e o WebView2 do Windows não foi testado.

Corrigido nesta rodada, achado nas capturas e não pela medição: no WebKitGTK os seletores apareciam brancos e os campos numéricos com setas brancas. Agora usam as cores do tema.

![Todas as telas nas três versões](evidencias/telas-3-versoes.jpg)

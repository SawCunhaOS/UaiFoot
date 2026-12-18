# Revisão do protótipo de UI/UX (16/12/2026)

Avaliação somente leitura do protótipo novo em `Docs/prototipo-telas/`, feita com a skill `game-ui-ux`, para a seção 5 de `Docs/pendencias.md`. O objetivo é decidir se ele serve de padrão visual e de interação para o `game/` (Bevy). Nenhum código e nenhuma imagem foram alterados.

**Como foi feita.**

- As 40 telas (`00-titulo` a `39-ao-vivo-avisos`, 1440×900; `03-inicio` com 1130 de altura) foram vistas uma a uma.
- Elas foram comparadas com as capturas do jogo atual em `Docs/prototipo-telas/atual/` (Início, Caixa, Elenco, Tática, pré-jogo, ao vivo, intervalo, Configurações).
- Os critérios vieram da seção 5 de `pendencias.md` (itens 1 a 6 e decisões de 5.2) e do relatório anterior, `Docs/revisao-ui-ux-2026-12-16.md` (os códigos R, E, S, F, H citados abaixo são de lá).
- As cores e os tamanhos foram conferidos no gerador (`gerador/ui.py`, `gerador/comps.py`): paleta `BG #0f1512`, `SURF #17201b`, `SURF2 #1e2a23`, `SURF3 #25342b`, `TEXT #e8efea`, `MUTED #9fb0a5`, `ACC #4ade80`, `AMBER #f5b841`, `RED #f87171`, `BLUE #93c5fd`, `HOME #2563eb`, `AWAY #eab308`, gramado `#2a6338`.
- O contraste foi calculado com a fórmula WCAG. O alvo é o da skill e do NFR-5: 4,5:1 para texto e 3:1 para texto grande e elementos-chave.

---

## O que está bom e deve ficar

- **A casca é a mesma em todas as telas.**
  - Barra lateral de 210 px, fixa, com grupos (Principal, Time, Mundo, Gestão, Sistema), atalho em cada item, item ativo com barra de 3 px `ACC` e fundo (corrige E3 e H5) e "Salvar F5" preso no rodapé.
  - Barra de cima com Voltar, clube e data, próximo jogo, saldo, "+1 dia" e o botão principal.
  - O botão principal muda conforme o momento: "Avançar", "Apito inicial", "Continuar", "Começar 2028".
- **Hierarquia e profundidade.**
  - Cartões com borda e cantos iguais, títulos de 22 a 24 px numa fonte só (sai o mono grande, H6).
  - O próximo jogo é um cartão herói com borda `ACC` (H2).
  - Modais com sombra e fundo escurecido.
  - Linhas alternadas nas tabelas (H4), e o clube do usuário sempre destacado.
- **Início.** Traz "Decisões pendentes" com a ação na linha, "Competições em disputa" com posição ou fase e um clique para a ficha (pedido de 16/12), Metas da temporada e Confiança com seta e texto (não só cor).
- **Caixa (04).** Mestre-detalhe com um cartão por item e prazo à direita. O detalhe tem os valores em colunas (valor, duração, bônus, multa), a comparação com as outras ofertas e as contrapropostas como botões. Recusar fica separado, à esquerda (corrige F1 e H3).
- **Elenco e ficha (06, 07).** A ficha abre ao lado da lista (mestre-detalhe do arranjo largo). "Renovar · R$ 14,7 mil/mês" mostra o valor (corrige F8).
- **Avanço (24).** Data grande, barra "faltam N dias para o jogo", dias mais novos no topo com etiqueta, resumo e as saídas "Parar Esc" e "Ir para o jogo Enter". Atende R1, R4 e a decisão 3 de 5.2.
- **Tática (08).**
  - Camisas com número e nome, e etiquetas C/F/P/E de funções no campo.
  - Legenda embaixo do campo.
  - Lista de reservas ligada ao jogador escolhido ("clique para trocar com Dassu").
  - Escolha da camisa e "Escalar melhores".
  - Atende boa parte do pedido "Tática e campo mais legíveis".
- **Pré-jogo (25).** Escolha da camisa (pedido de 16/12), força por setor (defesa, meio, ataque), chance pelo motor com rótulo, e a forma com letra (V/E/D).
- **Ao vivo.**
  - Tela cheia, sem a barra lateral, para focar na partida.
  - Gaveta "Editar time" com abas Substituições, Tática e Funções, e uma prévia "O que muda" (64 → 68) antes de aplicar.
  - Lesão com as opções de quem entra na própria janela.
  - Expulsão com a opção "sugerido" já marcada.
  - Avisos que não param o jogo, cada um com a sua ação (Substituir, Trocar, Ver).
- **Sinais que não dependem só de cor.**
  - Letras C/F nos jogos do calendário, V/E/D na forma, ▲▼ com número nos técnicos.
  - Sinais + e − nos valores das Finanças.
  - A zona da tabela com legenda ("Semifinal: os 4 primeiros").
- **Configurações.** Ritmo do avanço, "Parar o avanço em", e o som da interface separado do som da partida (A3 do relatório anterior).
- **Saves.** A pasta aparece na tela, com Importar, Exportar e "Abrir pasta" (pedido de navegação de pastas).

---

## 1. Achados, por impacto

Legenda: **A** atrapalha toda sessão, esconde informação ou fere a acessibilidade; **M** atrito frequente ou inconsistência que vai se espalhar; **B** acabamento. Os defeitos de layout do gerador (texto vazando, cartões desalinhados) entram porque viram regra no Bevy: o texto corta com "…" e as linhas de números ficam alinhadas no topo e com a mesma altura.

| # | Imp | Tela | Problema | Correção |
|---|---|---|---|---|
| P1 | A | Todas as que transbordam: 03-inicio (1130 px), 06-elenco (12 de 23 linhas), 09-partidas (7 de 14), 14-clubes (10 de 20), 13-contratações (8 de 1.204), 17-ficha-competição (4 de 16 grupos), 32-editor (4 de 830) | **Nenhuma tela mostra rolagem.** Não há barra, degradê nem "mais N". Isso repete S1 justamente no padrão que vai ser copiado, e o pedido "rolagem visível" é explícito. | Desenhar o componente uma vez: barra de 6 px à direita da área (polegar `BORDER`, `MUTED` no hover) e degradê de 24 px de `BG` na borda que ainda tem conteúdo. O cabeçalho da tabela fica fixo (S3). Nas listas longas (Contratações, Editor), um rodapé "mostrando 50 de 1.204 · carregar mais". |
| P2 | A | Todas | **Não há estados de interação.** Não aparecem o foco de teclado, o hover, o pressionado nem o desabilitado (só existe "caixa insuficiente" como chip). Também não há nenhum toast de resultado. A seção 5 pede toast em toda ação, retorno visível e atalho com foco, e a skill pede um estilo de foco diferente do hover. | Uma prancha de estados para botão (pri, sec, ghost, danger), chip, segmentado, linha de tabela e item de menu: repouso, hover (fundo +1 nível e cursor de mão), pressionado (fundo −1 nível e 1 px para baixo), foco (anel de 2 px `ACC` com 2 px de afastamento, visível só com o teclado) e desabilitado (40% de opacidade e o motivo na dica). Também um toast de sucesso e um de erro, empilhados no canto inferior direito, acima de qualquer modal (F6). |
| P3 | A | 26 e 33-39 (ao vivo), 37 (minicampo), 08 (Tática) | **As cores dos goleiros embaralham os times.** O goleiro do Grêmio Bagadal é **amarelo**, a cor do União Zanto, e o goleiro do União é **azul-claro** (`#93c5fd`), parecido com o azul do Bagadal. No campo ao vivo, o "1" amarelo à esquerda parece um jogador adversário dentro da sua área. Isso contraria "os dois times sempre distinguíveis". | O goleiro usa uma cor neutra que não se confunda com nenhum dos dois times (ex.: cinza-claro `#d1d5db` com borda da cor do time, ou preto com borda branca), e o disco do goleiro ganha um contorno duplo. Validar o par camisa do goleiro × camisa de linha dos dois times com a mesma regra da camisa reserva. |
| P4 | A | Casca (todas) | **O protótipo só tem o arranjo normal.** O plano da seção 3 do relatório anterior prevê um trilho de ícones de 76 px no compacto e uma barra inferior no celular, mas a barra lateral do protótipo **não tem ícones** (o jogo atual tem). Sem ícones, não há como desenhar o trilho nem a barra inferior. | Desenhar o conjunto de ícones de navegação (lista 5.3 do relatório anterior) e as versões 1000×620 e 360×640 das telas-chave: Início, Caixa, Elenco, Tática, pré-jogo, ao vivo e avanço. A seção 3 abaixo diz o que muda em cada uma. |
| P5 | A | Casca; 32-editor-packs | **Não há como sair.** "Salvar e sair" sumiu da barra lateral (só ficou "Salvar F5") e nenhuma tela leva de volta ao título. O Editor de packs não tem Voltar nem Fechar. O relatório anterior (E4) pedia "Salvar e sair" à vista. | Rodapé da barra lateral com "Salvar F5" e "Sair ao título Esc", este com confirmação se houver mudança sem salvar. No Editor, "‹ Título" no topo à esquerda, com aviso de "Alterações não salvas". |
| P6 | A | 33-39 (alertas do ao vivo) | **Não fica claro o que pausa o jogo e o que só avisa.** A Lesão (34) mostra o selo "Jogo pausado". A Expulsão (36) não mostra nada. O Pênalti (35) diz "sem escolha em 5 s" e não tem barra. O Gol (33) tem barra de 3 s e a opção "pausar em gols". Os Avisos (39) não pausam, mas se empilham **por cima do Lance a lance** e escondem a narração. | Três classes, cada uma com a sua marca. (1) **Pausa até decidir**: lesão que tira de campo, expulsão do seu time e intervalo; selo "Jogo pausado", sem relógio, e "Decidir depois" sempre. (2) **Pausa curta**: gol e pênalti a favor; a mesma barra de contagem nos dois, com "Esperar" para virar pausa. (3) **Aviso**: amarelo, pendurado, cansaço, lesão leve e jogo de outro campo; vai para uma faixa sob o placar ou para o topo do Lance a lance, some sozinho em 6 s e nunca cobre o campo nem a narração. Pôr "Pausar a partida em" (gol, pênalti, expulsão, lesão) nas Configurações, ao lado de "Parar o avanço em". |
| P7 | A | Barra lateral; chips; todas | **O contraste e o tamanho ficam abaixo do NFR-5.** As letras de atalho da barra lateral (`MUTED` com 50% de alfa, 10 px) dão **2,85:1**. Os rótulos de grupo (PRINCIPAL, TIME…: 70% de alfa, 10 px) dão **4,30:1**. O chip vermelho ("Físico", "PD", "Lesão · 2 sem") sobre `SURF2` dá **4,31:1**. Há texto de 9 a 10 px em chips, atalhos, número da camisa e etiqueta de posição. | Tirar o alfa do texto: atalhos e grupos em `MUTED` puro (7,3:1). Chip vermelho com o texto clareado (`#fca5a5`) ou com fundo 10%. Piso de **11 px** para chip e atalho e de **12 px** para texto de leitura, com escala 1,0 em 1366×800. O número no disco passa a 11 px em negrito. |
| P8 | A | 37 (Substituições ao vivo) | **Substituir custa 4 cliques:** Substituir (T) → quem sai → quem entra → "Confirmar trocas". A meta é 2, e o jogo atual faz em 3. | A troca escolhida já entra na fila de "Trocas pendentes" (que tem Desfazer e o ×), e fechar a gaveta com Esc mantém a fila. Sem o "Confirmar trocas". Clicar num disco do campo ou em "Trocar" num aviso abre a gaveta com quem sai já escolhido. Fica: aviso "Trocar" → quem entra = **2**. |
| P9 | M | 04, 06, 09, 13, 16, 17, 37, 38 | **Há quatro estilos de aba.** Segmentado cheio (Caixa "Pendentes 5", Elenco), sublinhado (Partidas, Contratações, gaveta), pílulas soltas (ficha da competição: Grupos, 16 avos…) e segmentado com rótulo (Competições "Minhas:"). | Dois componentes só: **abas sublinhadas** para trocar de vista dentro da tela e **segmentado** para filtro ou opção exclusiva. As fases da ficha da competição viram abas sublinhadas. |
| P10 | M | Barra de cima; 12-meu-clube; 31-ficha-clube | **"Caixa" quer dizer duas coisas.** "Caixa R$ 727 mil" (dinheiro) aparece ao lado de "Caixa de entrada" (mensagens). Também há "caixa insuficiente" nas Obras e "CAIXA R$ 1,9 mi" na ficha do clube. | Usar "Saldo R$ 727 mil", "saldo insuficiente" e "SALDO" para o dinheiro. "Caixa" fica só para a Caixa de entrada. |
| P11 | M | 03, 04, barra lateral | **As contagens se contradizem.** O selo da barra mostra 3, as abas da Caixa mostram "Pendentes 5 · Urgentes 0 · Todas 6", e o Início mostra "Decisões pendentes 3", que inclui "Velres pendurado", que não está na Caixa. A aba Pendentes lista "Orçamento aprovado · Lido". É o mesmo tipo de defeito de F1. | Uma fonte só para a contagem (itens da Caixa sem resposta). O selo, a aba e o Início mostram o mesmo número. "Decisões pendentes" separa "Caixa (5)" de "Avisos do time". Item lido sai de Pendentes. |
| P12 | M | 03-inicio | **Falta o cartão fixo do "+1 dia"**, decidido na decisão 3 de 5.2 ("o resumo do +1 dia fica num cartão fixo no Início, sem toast"). | Uma faixa fina no topo do Início, "Ontem, 01/01: 1 proposta · 1 rumor · treino tático", que some no próximo avanço e leva à lista do Feed. |
| P13 | M | 11, 08, 37, 06, 23, 08, 13/14/25 | **Cor como único sinal.** (a) Finanças: receitas e despesas só por verde e vermelho, que somem para daltônicos, e o gráfico não tem eixo nem valores. (b) Barras de condição sem número na Tática e na gaveta de Substituições: vermelho, âmbar e verde sem %. (c) "Parar o avanço em" (Jogo, Proposta e Lesão ligados, Notícia desligado) e o Estilo da Tática mostram a seleção só pela cor. (d) A borda verde no número de força não tem regra: em Contratações só o 71, em Clubes todos, no pré-jogo os do adversário. | (a) Barras azul/laranja ou com hachura, eixo com 3 marcas em R$ mil e o valor no hover. (b) "58%" ao lado da barra, ou só a barra com um ícone ⚠ abaixo de 70%. (c) Chip ligado com ✓ e chip desligado com borda tracejada. (d) Regra única: borda verde = melhor que o seu titular na posição, ou nenhuma cor. |
| P14 | M | 26 (ao vivo) | **O ao vivo ficou pior que o atual em atalhos e acesso direto.** Perdeu: as letras Q W E R Y na Postura (o Intervalo ainda cita "Q W E R Y"), 1/2/3 na velocidade, "Pausar Espaço" (virou só ❚❚), as formações em botões (virou "4-3-3 ▾", 2 cliques), o "VOCÊ" junto do seu time, os cartões amarelos nos discos e Escanteios nas estatísticas. | Repor as etiquetas de atalho nos segmentados de Postura e velocidade, o rótulo "Pausar · Espaço", a marca "Você" ao lado do escudo e o cartão no disco. A formação pode ficar no menu se tiver atalho (F) e se as 3 mais usadas ficarem à vista. |
| P15 | M | 08, 23, casca | **Sumiram funções do jogo atual.** Nas Configurações: "Nível de caos". Na Tática: Exportar e Importar tática, Sugestão de rodízio, Ordem dos pênaltis, e as formações 4-5-1, 4-1-4-1 e 3-4-3 (talvez no "+3" e no "⋯", sem indicação). Na casca: a faixa "AO VIVO" do mundo no rodapé. | Mostrar no protótipo onde fica cada uma: o "⋯" da Tática aberto com Exportar, Importar e Rodízio; "Pênaltis" nas Funções-chave (lista ordenada); "Nível de caos" em Jogo nas Configurações. A faixa do mundo é decisão em aberto (D4). |
| P16 | M | 06/07 (Elenco), 27 (Intervalo) | **Atalhos em conflito.** "Comparar M" no Elenco e na ficha usa o mesmo M de "Meu clube" na barra lateral. No Intervalo, A/B/C (preleção) são os mesmos de Tática, Clubes e Calendário. | Comparar passa para outra tecla (ex.: Shift+C ou X). Os atalhos dos modais só valem com o foco preso no modal (F11), e isso vira regra escrita no `?`. |
| P17 | M | 02-propostas | **Propostas de emprego com a casca de um clube que ainda não é seu.** A barra mostra Grêmio Bagadal, "Caixa R$ 727 mil" e "Próximo: Casa vs União Zanto". O cartão do meio tem borda verde sem explicação. Os cartões têm ~140 px vazios entre a força e os botões. | Casca "Sem clube" (só o nome do técnico e a data, sem saldo e sem próximo jogo). Se o destaque for de recomendação, trocar por um selo "melhor para a sua reputação". Pôr no espaço vazio o salário × a média da divisão e o estádio. |
| P18 | M | 25, 28, 29 (barra de cima) | **A barra de cima desatualiza e oferece ação inválida.** No pós-jogo e no fim da temporada ela ainda diz "Sex, 02/01/2027 · Próximo: Casa vs União Zanto · 11/01". O "+1 dia" fica ativo no pré-jogo, no pós-jogo e no fim da temporada. | A barra sai das views do dia atual. "+1 dia" fica desabilitado, com dica do motivo, quando o botão principal está em "Apito inicial", "Continuar" ou "Começar 2028". |
| P19 | M | 26, 28 (estatísticas) | As colunas das estatísticas **não dizem de que time são** (só azul e amarelo). No pós-jogo, os números vazam do cartão: "48%" à esquerda, "52%" e "11" na borda direita. | Cabeçalho com o escudo pequeno de cada time sobre cada coluna e números dentro do padding (tabulares e alinhados). |
| P20 | M | Fluxos | **Faltam telas que o padrão precisa para ser implementado:** a proposta de contratação (o que acontece depois de "Propor"), as confirmações (Renovar, Excluir save, Pedir demissão, Empréstimo, Recusar patrocínio), Comparar jogadores, a busca Ctrl+K, a lista de atalhos do "?", os passos 2 a 4 do Novo jogo, Fases e chaves, os estados vazio e de carregamento e o tema claro. | Desenhar ao menos: a proposta, uma confirmação em linha (modelo para todas), a busca Ctrl+K, o "?" e um estado vazio. O resto segue esses modelos. |
| P21 | M | 25-pre-jogo | **Não há reservas no pré-jogo**: não dá para ver o banco antes do apito, e o terço de baixo da tela fica vazio. As camisas do adversário parecem clicáveis, mas quem escolhe é a IA. O topo diz "63 × 74" e os cartões dizem "força média 61" e "72". | Reservas abaixo dos titulares, recolhidas em "Banco (7)". As camisas do adversário ficam só para leitura (sem borda de botão). Usar o mesmo número de força nos dois lugares, ou nomear a diferença ("titulares" × "elenco"). |
| P22 | M | 26 (campo ao vivo) | As duas manchas translúcidas (azul na defesa do Bagadal, amarela no ataque do União) **não têm legenda**. Os discos só têm número, e o nome aparece só no portador da bola ("9 · Canto"). | Legenda curta sob o campo ("área de pressão") ou tirar as manchas (minimalismo). Nome do jogador no hover e no foco do disco. |
| P23 | M | 21-carreira | "3 pontos a distribuir" **não tem controle para distribuir**: nenhum "+" nos atributos. É uma ação anunciada sem caminho. | Um "+" ao lado de cada atributo enquanto houver pontos, com confirmação ao final ("Aplicar 3 pontos"). |
| P24 | M | 03 → 04 | Responder à proposta de patrocínio custa **2 cliques** a partir do Início (Responder → Aceitar). O plano do relatório anterior previa 1. | Em "Decisões pendentes", quando houver uma "melhor" proposta, mostrar "Aceitar a melhor" na linha (com confirmação em linha) e "Ver todas" para a Caixa. |
| P25 | M | Tabelas (06, 09, 13, 14, 16, 18) | **As colunas não mostram se dá para ordenar.** O jogo atual dizia "Clique no título de uma coluna para ordenar", e no protótipo isso sumiu sem substituto. | Seta ▲▼ na coluna ordenada e cursor de mão no título. |
| P26 | B | 03-inicio | "Responder até 16/01 · melhor: R$ 40 mil/m" é cortado pelo botão Responder. Há contornos soltos em volta de "Copa do Brasil" e da linha "Finanças" das Notícias, que parecem foco sem motivo. | Cortar com "…" antes do botão. Tirar os contornos, ou usá-los como o exemplo do estado de foco de P2. |
| P27 | B | 05-calendário | Os nomes dos chips de jogo vazam da célula ("Grêmio Vafilia", "União Malures", "Grêmio Momin"). As células são altas e quase vazias. A "Data FIFA" está na legenda, mas não aparece no mês. | Sigla do clube (3 letras) no chip e o nome inteiro na dica. Mostrar placar ou hora na célula. Marcar a data FIFA na própria célula. |
| P28 | B | 29, 30, 31 | Os cartões de número ficam desalinhados: "Série D" mais alto que "Estadual" e "Copa do Brasil" no fim da temporada, "Jogos" acima dos vizinhos na demissão. "COPA DO BRASIL" é cortado. "R$ 1,9 mi" encosta na borda na ficha do clube. | Linha de números com `align_items: stretch` e altura igual, e rótulo com "…". |
| P29 | B | 37 | A gaveta cobre o placar ("Uniã"). No minicampo, os rótulos Tivel, Zimres e Timassu se sobrepõem, e a marca de pendurado cobre o número. | Abrir a gaveta abaixo da faixa do placar (o placar fica sempre visível). No minicampo, nome só no disco escolhido e no hover. |
| P30 | B | 18, 28, 07 | O separador decimal muda: "8.2", "7.9", "1.7" nos Técnicos e "8.4", "7.0" nas notas do pós-jogo, contra "8,2", "1,7" e "nota 7,4" em outras telas. | Vírgula em tudo (pt-BR), por um formatador único. |
| P31 | B | 23-config | "Versão do jogo 0.1.0" contra "UaiFoot 1.0" no título e na barra. "Formato do save 1.1.0 (55)" está obsoleto: o formato é 57 e a versão "1.1.0" artificial saiu (`ebc3a8c`). O cartão "Sobre" é mais estreito que o "Som". | Ler a versão e o formato do binário. Os cartões da coluna com a mesma largura. |
| P32 | B | 24, 08, 09, 34 | Textos e dados de exemplo: "faltam 1 dia" (deve ser "falta 1 dia"). "Coritiba" é um nome real no meio dos fictícios. A Tática mostra "Próximo: Fora vs União Malures", e as outras telas "Casa vs União Zanto". Partidas tem resultados em 04, 07 e 09/01 com hoje em 02/01. Velres está "Lesão · 2 sem" no Elenco e titular na Tática. | Corrigir o texto e a regra de plural. Usar só nomes fictícios. Dados de exemplo coerentes, para que os testes de tela comparem certo. |
| P33 | B | 08-tática | A Postura aparece abreviada ("Retr.", "Def.", "Equil.", "Ofen.") e no ao vivo aparece por extenso. | Por extenso, ou os ícones da Postura com o nome na dica. |
| P34 | B | 20-seleção, 32-editor | A cor preta (bandeira da "Germania", cor 3 do Grêmio Bagadal no Editor) some no fundo escuro. | Borda de 1 px `BORDER` em toda amostra de cor e bandeira. |
| P35 | B | 18-técnicos | A lista salta do 8º para o 214º (você) sem separador. | Uma linha "⋯" entre o 8º e a sua posição, e o seu entorno (212-216). |
| P36 | B | 07, 17, 19, 31 | Há duas formas de voltar: "‹ Voltar" na barra e "Fechar Esc" ou "Minhas competições Esc" na tela. As fichas de técnico e de clube não têm título de contexto. | Uma forma só (a barra), e um rastro curto nas fichas ("Técnicos › Finto Zabrimne"). |
| P37 | B | 09-partidas | A coluna "PLACAR" mostra o horário ("16h") nos jogos futuros. Os escudos são círculos cinza genéricos, diferentes do resto. "Adversário ›" se repete em todas as linhas. | Coluna "PLACAR/HORA", escudos do clube, e a linha toda clicável para a ficha do adversário. |
| P38 | B | 04, 07, 10, 02 | Sobra espaço vazio no detalhe da Caixa, no pé da ficha do jogador, nos dias da semana de Treinos e nos cartões das Propostas. | No arranjo normal, encurtar o cartão até o conteúdo e prender as ações embaixo. No compacto, isso vira vantagem. Sem conteúdo novo só para encher. |

**Contagem:** 8 de impacto A, 17 de M e 13 de B (38 no total).

---

## 2. Fluxos e cliques no protótipo (a partir do Início)

| Tarefa | Caminho no protótipo | Cliques | Jogo atual | Meta |
|---|---|---|---|---|
| Avançar até o próximo compromisso | Avançar (Espaço) → o modal para em "Ir para o jogo" | 1 (+1 para confirmar, decisão 3) | 1 | 1-2 |
| Avançar 1 dia | +1 dia (D) | 1, mas falta o cartão do resumo (P12) | 1 (+1 perdido) | 1 |
| Jogar a partida | Avançar → "Ir para o jogo" → "Apito inicial" | 3 | 2 | 3 aceito pela decisão 3 |
| Escalar (troca manual) | "Ajustar tática" (A) → titular → reserva | 3 | 3 | 3; "Escalar melhores" = 2 |
| Substituir ao vivo | Substituir (T) → sai → entra → Confirmar trocas | **4** | 3 | 2 (P8) |
| Substituir por lesão | o modal já abre → "Entrar" | 1 | n/d | 1 ✓ |
| Responder à Caixa | Responder → Aceitar | 2 | 2 | 1 (P24) |
| Contratar | Contratações (J) → Propor → (tela não desenhada) | 2 + ? | 2 + filtro | 2 (P20) |
| Renovar | Elenco (E) → linha → "Renovar · R$ X" → (confirmação não desenhada) | 3 | 2 (sem valor) | 3, seguro ✓ |
| Ver a tabela | "Tabela ›" no Início | 1 | 1 | 1 ✓ |

---

## 3. Adaptação: o que muda em 1000×620 e 360×640

O protótipo só tem 1440×900. A regra do relatório anterior continua: **a escala cuida da legibilidade e o arranjo cuida do espaço** (escala de 0,917 a 1,10).

**1000×620 (compacto, ~1090×676 lógicos):**

- **Casca.**
  - A barra lateral vira um trilho de 76 px só com ícones (P4), com o nome na dica e o atalho no foco.
  - Na barra de cima, o chip "Próximo: …" vai para a dica do escudo e o saldo sai (fica nas Finanças). Ficam Voltar, clube e data, +1 dia, o botão principal e "?".
- **Início.** Uma coluna: Decisões pendentes primeiro, depois o próximo jogo, Competições, a tabela (5 linhas) e as Notícias (3 linhas, com "Ver todas"). O bloco Diretoria/Torcida/Metas vira uma linha de 3 números.
- **Caixa e Elenco.**
  - A Caixa mantém o mestre-detalhe com a lista de 300 px.
  - O Elenco esconde Salário e Contrato e mostra a Situação como ícone. A ficha abre **por cima** da lista, como gaveta de 480 px, e não ao lado.
- **Tática.** O campo à esquerda (≈ 440 px) e, à direita, abas Titulares, Reservas e Funções em vez das três caixas empilhadas. Formação e Camisa vão para a linha do título.
- **Pré-jogo.** Os dois times em abas ("Grêmio Bagadal | União Zanto") e o comparativo de força acima.
- **Ao vivo.**
  - Placar numa faixa de 56 px.
  - Campo com a largura toda e Postura embaixo.
  - "Lance a lance", "Jogos agora" e "Classificação" em abas abaixo do campo (corrige E5).
  - A gaveta "Editar time" passa a ter 100% da altura e 520 px.
- **Modais** com `max_width` de 600 e margem de 16.

**360×640 (celular, ~392×698 lógicos):**

- **Casca.**
  - Barra inferior com 5 itens com ícone: Início, Caixa (com selo), Elenco, Tática e Mais. "Mais" abre a lista completa com os atalhos.
  - O botão principal (Avançar, Apito inicial, Continuar) fica fixo acima da barra inferior, com a largura toda e altura de 48.
  - A barra de cima mostra só o escudo, a data e o "?".
- **Tabelas viram linhas-cartão** de 2 linhas, sem quebra no meio (E7). Exemplo: "GOL Timassu Rubadal · 59" e embaixo "21 anos · cond. 100% · moral 56%". A ação fica num "⋯" à direita.
- **Calendário** vira uma agenda em lista (dia → jogo ou evento), sem a grade do mês.
- **Caixa e Elenco** usam navegação empilhada: lista → detalhe em tela cheia com Voltar, e as ações presas embaixo.
- **Tática.** Campo vertical com a largura toda (já é vertical). Ao tocar num disco, abre uma folha de baixo com as reservas da posição.
- **Ao vivo.**
  - Placar e tempo numa linha.
  - Campo **na vertical** (girar o de 1440), com os discos de 28 px no mínimo.
  - Postura em faixa rolável na horizontal.
  - Abas Lances, Estatísticas e Tabela.
  - Os modais de alerta viram folhas de baixo, e os avisos viram uma faixa sob o placar (E6).
- **Alvos de toque** de 44 px no mínimo. Os cicladores "‹ ›" das Funções-chave (8 px de alvo) viram uma lista de escolha.

**Verificação (método da skill):** varredura `r:1900x1000`, `r:1000x620`, `r:360x640` e `r:2560x1080` em cada tela, procurando corte e sobreposição. Também percorrer todos os menus e modais só com o teclado: foco ao abrir, foco preso no modal, foco devolvido ao fechar, nada sem foco depois de usar o mouse.

---

## 4. Decisões em aberto para o usuário

1. **Fonte.** O protótipo usa Inter, e o jogo, Noto Sans (com Mono e Symbols 2). Adotar a Inter (OFL, números tabulares) ou redesenhar o protótipo na Noto Sans? Isso muda larguras e alinhamento de tabela.
2. **Gol.** Fica o modal de 3 s sobre o campo (33), ou vira uma faixa sobre o placar que não cobre o campo? O gol do adversário também para?
3. **Substituição.** Fica a fila com "Confirmar trocas" (37), ou cada troca entra direto na fila, com Desfazer (P8)?
4. **Faixa "AO VIVO" do mundo** no rodapé (jogo atual): manter pelo "mundo vivo" ou cortar pelo minimalismo? O cartão do "+1 dia" (P12) cobre parte disso.
5. **Funções que sumiram** (Nível de caos, Exportar/Importar tática, rodízio, ordem dos pênaltis, formações extras): ficam no "⋯" ou à vista?
6. **Ícones na barra lateral** do arranjo normal: sempre, ou só no trilho compacto e no celular?
7. **Avisos do ao vivo:** numa faixa sob o placar ou no topo do Lance a lance (P6)? Somem sozinhos em quantos segundos?
8. **"Pausar a partida em"** nas Configurações (gol, pênalti, expulsão, lesão), espelhando "Parar o avanço em": entra?

---

## 5. Veredito

**Regra de implementação (16/12/2026): seguir o protótipo fielmente.** O `game/` reproduz as telas de `Docs/prototipo-telas/` com fidelidade: arranjo, componentes, cores, tamanhos, textos e estados. Vale para os três tamanhos (1440×900, 1000×620 e 360×640). Desvios só com aprovação do usuário, registrados nesta seção. Se faltar o desenho de uma tela, estado ou variação, ele é criado antes de implementar, pelo MCP de design (`figcraft`, ou `vectorcraft` para ícones), seguindo o mesmo padrão. O desenho novo entra no gerador (`gerador/screens.py`) e em `Docs/prototipo-telas/`.

**Aprovado para implementar, com ressalvas.** O protótipo resolve a maior parte do relatório anterior: casca fixa, hierarquia, Caixa em cartões, Renovar com valor, ritmo do avanço, Início com competições e pendências, campo da Tática legível e escolha da camisa. Como padrão visual (paleta, cartões, tipografia, tabelas, a casca e o ao vivo em tela cheia), ele pode ser seguido.

Antes de cada fase de implementação, as ressalvas de impacto **A** precisam estar resolvidas no próprio protótipo, porque viram regra de componente:

- **P1:** rolagem visível.
- **P2:** estados de foco, hover, pressionado, desabilitado e toast.
- **P3:** cor dos goleiros.
- **P4:** ícones e telas de 1000×620 e 360×640.
- **P5:** sair ao título.
- **P6:** as três classes de alerta do ao vivo.
- **P7:** tokens de contraste e tamanho mínimo.
- **P8:** substituir em 2 cliques.

As de impacto M entram junto da tela correspondente. As de B, no acabamento. As oito decisões da seção 4 precisam de resposta antes da fase 3 (escala e densidade) do plano em `pendencias.md`.

---

## 6. Correções aplicadas no protótipo (16/12/2026)

Todos os 38 achados foram corrigidos no gerador (`Docs/prototipo-telas/gerador/`), e as telas foram exportadas de novo. Também foram feitas telas novas: 33b (gol do adversário), 40 a 46, 50 a 56 (1000×620) e 60 a 66 (360×640).

Decisões do usuário usadas nas correções:

- D2: modal de 3 s para os dois gols.
- D3: a troca vai direto para a fila.
- D4: a faixa do mundo sai.
- D7: os avisos ficam numa faixa sob o placar.

Valores adotados por padrão para as outras decisões:

- D5: as funções que sumiram vão para o "⋯" da Tática e para as Configurações.
- D6: ícones na barra lateral sempre.
- D8: "Pausar a partida em" entra nas Configurações.

D1 (fonte) segue aberta.

| # | Correção no protótipo |
|---|---|
| P1 | Componente de rolagem: barra, degradê e "mostrando N de M". Está no Elenco, Partidas, Clubes, Contratações (com "Carregar mais 50"), Editor e ficha da competição; o Início marca a dobra e tem barra |
| P2 | Prancha `40-estados`: repouso, hover, pressionado, foco e desabilitado com dica, para botões, linha de tabela, item de menu, chips, carregamento e esqueleto. Toasts de sucesso e de erro, com exemplo na Caixa |
| P3 | Goleiros em `#d1d5db`, com contorno duplo da cor do time, no ao vivo, na Tática e nos minicampos |
| P4 | Ícones na barra lateral; trilho de 60 px (50 a 56) e barra inferior no celular (60 a 66) |
| P5 | "Sair ao título · Ctrl+Q" no rodapé da barra lateral; "‹ Título" e "2 alterações não salvas" no Editor |
| P6 | Três classes de alerta: "Jogo pausado" na lesão e na expulsão; "Pausa curta" com a mesma barra e "Esperar" no gol e no pênalti; avisos na faixa sob o placar, com a fila no Tab. Também "Pausar a partida em" nas Configurações |
| P7 | Sem texto com alfa; piso de 11 px no renderizador; vermelho de texto `#fca5a5`; número do disco em 11 px negrito |
| P8 | A substituição abre com quem sai já escolhido, e quem entra vai direto para a fila (com Desfazer). Não há "Confirmar"; Esc mantém a fila |
| P9 | Abas sublinhadas nas Competições e nas fases da ficha; segmentado só para filtros |
| P10 | "Saldo" na barra, nas Finanças, nas Obras e na ficha do clube |
| P11 | `INBOX_PENDING = 5` no selo, na aba e no Início; "Orçamento aprovado" saiu de Pendentes; o Início separa Caixa e Avisos do time |
| P12 | Faixa "Ontem · 01/01" no topo do Início |
| P13 | Finanças em azul e laranja, com eixo, legenda e dica de valor; condição em %; chips liga/desliga com ✓ e tracejado; força com ▲ só quando é melhor que o titular |
| P14 | Postura com `Q W E R Y`; velocidade "Pausar · Espaço", `1 2 3`; três formações à vista mais "Outras ⋯ F"; "Você"; cartão amarelo no disco; escanteios |
| P15 | Menu "⋯" da Tática aberto, com Exportar, Importar, Rodízio e outras formações; ordem dos pênaltis nas Funções-chave; Nível de caos |
| P16 | Comparar passa a `X`; preleção com `1 2 3`; regra dos atalhos de modal no `?` |
| P17 | Casca "sem clube"; selo "melhor para a sua reputação"; salário em relação à média e estádio |
| P18 | Data e próximo jogo de cada momento; "+1 dia" desabilitado no pré-jogo, no pós-jogo e no fim da temporada |
| P19 | Escudos sobre as colunas de estatística; números dentro do cartão |
| P20 | Telas 41 (proposta de contratação), 42 (Ctrl+K), 43 (`?`) e 44 (estado vazio); confirmação em linha em Saves (excluir) |
| P21 | "Banco (7)" no pré-jogo; camisa do adversário só para leitura; "força dos titulares 63 × 72" nos dois lugares |
| P22 | Manchas tiradas do campo ao vivo |
| P23 | "+" em cada atributo, "Aplicar" e "Desfazer" na Carreira |
| P24 | "Aceitar a melhor" na linha do Início |
| P25 | Seta ▼ na coluna ordenada |
| P26 a P38 | Corrigidos: sigla e hora no calendário, Data FIFA na célula, cartões de número da mesma altura, gaveta abaixo do placar, nomes só no escolhido, vírgula decimal, versão 1.0.0 e formato 57, "falta 1 dia", nome fictício, dados de 2026 nas Partidas, Postura por extenso, bordas nas amostras de cor, separador e entorno nos Técnicos, rastro nas fichas, "Placar/hora", escudos e linha clicável, menos espaço vazio |

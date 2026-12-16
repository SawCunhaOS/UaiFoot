# Auditoria do `game/` frente ao protótipo de UI/UX (16/12/2026)

Esta auditoria compara o código atual com os ajustes de UI/UX aprovados em 16/12/2026. Ela só lê o código e não altera nada.

**Referência:**

- `Docs/pendencias.md`, seção 5.0: a regra de seguir o protótipo, as 4 decisões de 16/12 e as regras que viram componente.
- `Docs/revisao-prototipo-ui-ux-2026-12-16.md`: os achados P1 a P38 e a tabela de correspondência.
- `Docs/prototipo-telas/`: os PNGs e o gerador `gerador/comps.py` e `gerador/screens.py`. Os tamanhos e as cores foram lidos no gerador.

**Base:** worktree rebaseada em `feat/ui-bevy`, que contém `dbab3af`.

**Como foi feita.** Cada ajuste foi seguido de ponta a ponta, em quatro camadas:

| Camada | Onde fica |
|---|---|
| **Tela** | `game/src` |
| **Motor/view** | `crates/engine/src/views` e `dto.rs` |
| **Regra/dado** | `crates/core` |
| **Save** | o que o `World` grava, com `FORMAT_VERSION` 57 (`crates/save/src/format.rs:22`) |

Cada camada recebe um status: atende, parcial, não atende ou n.a. O status "n.a." vale quando a camada não participa do ajuste. O jogo **não foi executado** para capturar telas. Tudo aqui vem da leitura do código, com `arquivo:linha` como evidência.

## Totais

São 65 ajustes, e a fonte (Inter × Noto Sans) segue como decisão em aberto.

| Camada | Atende | Parcial | Não atende | n.a. |
|---|---|---|---|---|
| Tela (`game/`) | 2 | 40 | 23 | 0 |
| Motor/view (`engine`) | 12 | 19 | 7 | 27 |
| Regra/dado (`core`) | 19 | 11 | 4 | 31 |
| Save | 12 | 4 | 2 | 47 |

## Os 10 itens de maior impacto que faltam

1. **Substituição em fila com Desfazer** (decisão 2, P8; A2). Hoje a troca é imediata em todas as camadas: o core aplica na hora (`crates/core/src/match_sim/live.rs:372-377`), o motor não tem comando de desfazer (`crates/engine/src/dto.rs:339-375`) e o jogo deixa o painel aberto (`game/src/main.rs:1753-1766`).
2. **Alertas do ao vivo em três classes**, com a faixa de avisos de 6 s e a fila no Tab (decisão 3, P6; A3, B1 a B3).
   - Hoje uma faixa de 2,5 s cobre o topo do campo (`game/src/screens.rs:5324-5340` e `:5661-5680`).
   - O Tab troca para "Todas as partidas" (`screens.rs:6040-6050`).
   - Não há "Decidir depois", embora o motor já tenha `SairSemReposicao` (`dto.rs:362-364`).
   - O pênalti a favor não pausa.
3. **Rolagem visível** (P1; D2). As áreas usam `Overflow::scroll_y()` sem barra, sem degradê e sem "mostrando N de M" (`screens.rs:433` e mais 12 lugares).
4. **Cinco estados em todo componente** (P2; D3).
   - Só existe o hover (`game/src/ui.rs:456-461`).
   - O foco é um contorno âmbar de 3 px (`main.rs:2204`), e o protótipo pede um anel `ACC` de 2 px.
   - Faltam o pressionado, o desabilitado com o motivo e o cursor de mão.
5. **Goleiro neutro `#d1d5db` com contorno duplo** (P3; B5). O goleiro dos dois times sai âmbar (`screens.rs:5538-5539`), que é justamente o defeito que o P3 aponta.
6. **Contraste: nenhum texto com alfa e vermelho de texto `#fca5a5`** (P7; D1).
   - Os atalhos da barra lateral usam alfa 0,6 (`screens.rs:640`) e os grupos, alfa 0,75 (`:661`).
   - A dica de tecla dos botões usa alfa 0,8 (`ui.rs:274`).
   - O `DANGER` é `#F87171` (`ui.rs:35`).
7. **Início do protótipo** (P11, P12, P24, pedido de 16/12; E1 a E3).
   - Faltam o cartão "Ontem", "Competições em disputa" e "Decisões pendentes" com "Aceitar a melhor".
   - O `HomeView` só traz uma tabela (`crates/engine/src/views/home.rs:126-134`).
8. **Avanço de dias** (5.2 decisão 3; E8).
   - Hoje roda quantos dias couberem em 12 ms por quadro (`main.rs:2209-2246`).
   - O modal fecha sozinho em 1,2 s (`main.rs:542-544`).
   - Falta ritmo por dia, "falta N dias", "Ir para o jogo" e confirmação para fechar.
9. **Pré-jogo** (pedido de 16/12, P21; E9, E10).
   - A escolha da camisa já existe no motor (`dto.rs:372`, `:686-704`), mas o jogo não a mostra, e o campo usa as cores do clube (`screens.rs:5476-5482`).
   - Faltam a força por setor, a chance pelo motor e o banco, que não existem no `PreMatchDto` (`dto.rs:726-752`).
10. **Casca** (decisão 4, P5, P36; A4, C2, C9).
    - A faixa "AO VIVO" do rodapé continua (`screens.rs:439`, `:1051-1075`).
    - Fica "Salvar e sair · Esc" no lugar de "Sair ao título · Ctrl+Q" (`screens.rs:925`).
    - As fichas têm um segundo Voltar (`screens/browse.rs:425`, `:634`) e não têm rastro.

---

## A. Decisões de 16/12/2026

| # | Ajuste | Fonte | Tela | Motor | Core | Save | Evidência | O que falta |
|---|---|---|---|---|---|---|---|---|
| A1 | Modal de gol de 3 s para os dois times, com a cor do time | 5.0 dec. 1, P6 | parcial | parcial | atende | n.a. | `screens.rs:5261`, `:5319-5323`, `:5609-5660` | Hoje é um "GOL!" de 3 s **sobre o campo**, com "Pular", e não um modal de 600 px (tela 33/33b). Falta o placar com escudos, o autor e a assistência, os chips "Nº gol na temporada" e "nota", a barra "Pausa curta", e os botões Esperar (Esc), Substituir (T) ou Ajustar tática (A) e Continuar (Espaço). O evento traz o autor e o `other_id`, mas não os gols na temporada nem a nota |
| A2 | Troca direto para a fila, com Desfazer e sem "Confirmar" | 5.0 dec. 2, P8 | não atende | não atende | não atende | n.a. | `main.rs:1753-1766`; `lineup.rs:306-474`; `core/match_sim/live.rs:372-377`; `dto.rs:339-375` | Faltam a fila de "Trocas pendentes" (entram na próxima bola parada), o Desfazer e o ×, o Esc que mantém a fila, e a abertura com quem sai já escolhido. O core troca na hora, e as janelas já existem (`laws.rs:55`) |
| A3 | Avisos numa faixa sob o placar, um por vez, que somem em 6 s; fila no Tab | 5.0 dec. 3, P6 | não atende | parcial | atende | n.a. | `screens.rs:5324-5340`, `:5661-5680`, `:6040-6050` | A faixa atual dura 2,5 s e cobre o campo. Faltam a faixa sob o placar com a ação (Trocar · T), o contador "+N na fila", o × e a fila no Tab. O motor dá os eventos, mas não classifica os avisos (cansaço, pendurado, lesão leve, outro campo) |
| A4 | Retirar a faixa "AO VIVO" do rodapé | 5.0 dec. 4 | não atende | n.a. | n.a. | n.a. | `screens.rs:439`, `:1051-1075` | Remover `ticker` da `shell` |

## B. Ao vivo

| # | Ajuste | Fonte | Tela | Motor | Core | Save | Evidência | O que falta |
|---|---|---|---|---|---|---|---|---|
| B1 | Lesão que tira de campo: pausa até decidir, selo "Jogo pausado", "Decidir depois" | P6, tela 34 | parcial | atende | atende | n.a. | `main.rs:1716-1719`, `:2276`; `lineup.rs:372-385`; `dto.rs:362-364` | Faltam o modal de 620 px com 3 sugestões e "Entrar", o selo, "Trocas: X de 5 · janelas", e "Decidir depois (fica com 10)". O jogo nunca envia `SairSemReposicao` |
| B2 | Expulsão: pausa, 3 opções de reorganização (1 2 3) com "sugerido" | P6, tela 36 | parcial | não atende | não atende | n.a. | `screens.rs:5324-5331` | Hoje só abre o painel de trocas. Falta uma regra no core ou no motor que proponha as reorganizações, como "Recompor a defesa: sai X, entra Y" |
| B3 | Pênalti a favor: pausa curta, escolha do batedor (1 2 3) e "Esperar" | P6, tela 35 | não atende | parcial | parcial | n.a. | `screens.rs:6129-6148`; `dto.rs:367-370`; `core/tactics.rs:935` | `Batedor` só vale na disputa. Faltam a escolha no lance e o histórico do batedor (4 de 5) e do goleiro (defendeu 3 de 11) |
| B4 | "Pausar a partida em" (gol, pênalti, expulsão, lesão) nas Configurações | 5.0 regras, tela 23 | não atende | n.a. | n.a. | n.a. | `career.rs:263-300` (`Prefs`) | Falta o campo em `Prefs` (`prefs.txt`, sem mexer no save) e a regra de pausa no `play_live` |
| B5 | Goleiro `#d1d5db` com contorno duplo da cor do time | P3 | não atende | n.a. | n.a. | n.a. | `screens.rs:5538-5539` | Hoje o goleiro é `WARN` âmbar nos dois times. O mesmo vale para o minicampo (`lineup.rs:100`) e a Tática |
| B6 | Postura `Q W E R Y`, "Pausar · Espaço", velocidade `1 2 3`, Substituir `T`, Pular `S` | P14 | atende | atende | atende | n.a. | `screens.rs:5990-6010`, `:6070-6085`, `:6110-6120` | — |
| B7 | Três formações à vista mais "Outras ⋯ F" | P14 | parcial | atende | atende | n.a. | `screens.rs:6099` (`take(5)`) | Mostrar só as 3 mais usadas e pôr o "Outras ⋯" na tecla F |
| B8 | Gaveta "Editar time" sob o placar, com abas Substituições, Tática e Funções e a prévia "O que muda" | P29, telas 37 e 38 | não atende | parcial | parcial | n.a. | `lineup.rs:349-359` (modal de 980 px centrado) | Faltam a gaveta de 640 px abaixo do placar, as abas sublinhadas e a prévia da força (64 → 68) e do desgaste. O motor tem a força do time, mas não a projeção da mudança |
| B9 | "Você" no placar, cartão no disco, escanteios, escudos sobre as colunas de estatística | P14, P19 | parcial | atende | atende | n.a. | `screens.rs:5957` ("VOCÊ" a 10 px), `:5566`, `:5708` | Faltam o chip "Você" a 11 px ou mais e os escudos sobre as colunas |
| B10 | Preleção com `1 2 3` | P16 | não atende | n.a. | n.a. | n.a. | `screens.rs:6390-6398` (A/B/C) | Hoje usa A, B e C, que colidem com Tática, Clubes e Calendário |

## C. Casca e navegação

| # | Ajuste | Fonte | Tela | Motor | Core | Save | Evidência | O que falta |
|---|---|---|---|---|---|---|---|---|
| C1 | Ícones em todos os itens da barra lateral | P4, regras | parcial | n.a. | n.a. | n.a. | `screens.rs:567-640` (glifos Unicode da Symbols 2) | Usar o conjunto `ICONS` do protótipo (`gerador/comps.py:9-30`), exportado como SVG ou PNG para `game/assets/icons`, que ainda não existe |
| C2 | "Sair ao título · Ctrl+Q" ao lado de "Salvar F5" | P5, regras | parcial | n.a. | n.a. | n.a. | `screens.rs:916-940` | Hoje é "Salvar e sair · Esc", sem Ctrl+Q e sem confirmação quando há mudança sem salvar |
| C3 | Trilho de 60 px com "Mais" no compacto | P4, telas 50 a 56 | parcial | n.a. | n.a. | n.a. | `screens.rs:562-565`, `:677` (76 px) | Faltam a largura de 60 px e o item "Mais" |
| C4 | Celular: barra inferior com 5 itens (Início, Caixa, Elenco, Tática, Mais) e botão principal fixo de 48 px acima dela | P4, telas 60 a 66 | parcial | n.a. | n.a. | n.a. | `screens.rs:489-560` | Hoje a barra tem Tabelas no lugar de Tática e "Menu" no lugar de "Mais". O botão principal fica na barra de cima (`:1000-1045`) |
| C5 | Barra lateral de 210 px com o item ativo destacado por barra de 3 px `ACC` | revisão "bom", P7 | parcial | n.a. | n.a. | n.a. | `screens.rs:577-590`, `:677` (220 px) | O item ativo usa `SUBTLE` com borda, sem a barra `ACC` à esquerda nem o fundo `ACC` 13%. Os grupos batem com o `NAV` |
| C6 | Barra de cima com a data e o próximo jogo de cada momento, e "Saldo R$ …" | P18, P10 | parcial | parcial | n.a. | n.a. | `screens.rs:942-1049` | Falta o chip de saldo. "Próximo:" sai sempre de `home().next_match`, sem o "Hoje: … · 16h" do dia de jogo |
| C7 | "+1 dia" desabilitado, com a dica do motivo, no pré-jogo, no pós-jogo e no fim da temporada | P18 | parcial | n.a. | n.a. | n.a. | `screens.rs:1000-1045` | Hoje o botão some. O componente nem tem estado desabilitado (ver D3) |
| C8 | Casca "sem clube": nome do técnico, data, sem saldo e sem próximo jogo | P17 | parcial | n.a. | n.a. | n.a. | `screens.rs:971-975` | Mostra "Sem clube", mas não "Samuel · sem clube" |
| C9 | Fichas com rastro (Clubes › União Zanto), sem um segundo Voltar | P36 | não atende | n.a. | n.a. | n.a. | `browse.rs:420-425`, `:632-634` | Faltam o rastro e a retirada de "Todos os clubes Esc" e "Ranking de técnicos Esc" |
| C10 | "Saldo" para dinheiro, "Caixa" só para a Caixa de entrada | P10 | parcial | n.a. | n.a. | n.a. | `screens/gestao.rs:508` ("Saldo em caixa") | Trocar por "Saldo" e conferir Obras e ficha do clube |
| C11 | Contagem de pendentes com uma fonte só (selo, aba e Início) | P11 | parcial | atende | n.a. | n.a. | `screens.rs:668-672` (Pending); `:945`, `:2635` (`blocking()`) | O selo usa os itens Pending, e a barra de cima e o Início usam os bloqueantes. Falta unificar |
| C12 | Comparar com `X`; com um modal aberto, só os atalhos dele | P16, regras | parcial | n.a. | n.a. | n.a. | `screens.rs:3610` (M); `main.rs:2088-2117` | M colide com Meu clube. A lista de exceções deixa `StepDay` e `ToggleAdvance` passarem com o modal aberto. O quadro de troca do ao vivo não conta como modal |
| C13 | Lista de atalhos do `?` (tela 43) | P20 | parcial | n.a. | n.a. | n.a. | `screens.rs:2486-2553` | Faltam Ctrl+Q, X, o Tab da fila de avisos, F, a seção "Ao vivo" e a regra dos modais |
| C14 | Busca Ctrl+K com grupos (Jogadores, Clubes, Telas e ações) | P20, tela 42 | parcial | parcial | atende | n.a. | `browse.rs:521-615`; `main.rs:2083` | Faltam o grupo "Telas e ações" e a seleção com ↑ ↓. A busca do motor não indexa telas nem ações |

## D. Regras de componente

| # | Ajuste | Fonte | Tela | Motor | Core | Save | Evidência | O que falta |
|---|---|---|---|---|---|---|---|---|
| D1 | Nenhum texto com alfa, piso de 11 px, vermelho de texto `#fca5a5` | P7 | parcial | n.a. | n.a. | n.a. | `ui.rs:177` (piso 12 ✓); `ui.rs:274`, `screens.rs:640`, `:661`, `:5748` (alfa); `ui.rs:35` | Tirar o alfa do texto. Criar um token `DANGER_TEXT` `#fca5a5` para texto e chips |
| D2 | Rolagem visível: barra de 6 px, degradê de 24 px, "mostrando N de M", cabeçalho fixo | P1 | não atende | n.a. | n.a. | n.a. | `screens.rs:433`, `:464`, `:3590`, `:5874`; `browse.rs:135` | Fazer um componente único de rolagem. Contratações só diz "N atleta(s) nos filtros" e corta em 60 (`mercado.rs:775-792`), sem "Carregar mais 50" |
| D3 | Cinco estados: repouso, hover, pressionado, foco e desabilitado com motivo | P2, tela 40 | parcial | n.a. | n.a. | n.a. | `ui.rs:200-277`, `:456-461`; `main.rs:2124-2205` | Faltam o pressionado (fundo −1 nível e 1 px para baixo), o desabilitado (40% e dica), o anel de foco de 2 px `ACC` com 2 px de afastamento e o cursor de mão |
| D4 | Toast de resultado: canto inferior direito, ícone ✓/!, Desfazer ou Tentar de novo, acima dos modais | P2 | parcial | n.a. | n.a. | n.a. | `screens.rs:122-151`; `main.rs:738`, `:752` | Faltam o ícone, a ação Desfazer ou Tentar de novo e o subtítulo. A posição e o `GlobalZIndex(10)` já atendem |
| D5 | Dois componentes de aba: sublinhada para vista, segmentado para filtro | P9 | não atende | n.a. | n.a. | n.a. | `screens.rs:3100` (Caixa), `:6025-6057` (ao vivo); `mercado.rs:1180` | Não existe aba sublinhada: tudo é chip |
| D6 | Seta ▼ na coluna ordenada; borda verde na força só quando é melhor que o titular | P25, P13d | parcial | parcial | n.a. | n.a. | `screens.rs:397` (seta ✓); `screens.rs:216-231` (`badge` pinta por faixa) | Falta a regra "melhor que o titular na posição", com ▲. O motor não expõe a comparação |
| D7 | Vírgula decimal em todos os números | P30 | parcial | n.a. | n.a. | n.a. | `screens.rs:6748` | Falta um formatador único usado em todas as telas |
| D8 | Sombra e elevação nos modais | revisão "bom", 5.2 fase 4 | não atende | n.a. | n.a. | n.a. | nenhum `BoxShadow` em `game/src` | — |
| D9 | Chips liga/desliga com ✓, e o desligado tracejado | P13c | não atende | n.a. | n.a. | n.a. | `screens.rs:4104-4117` | — |

## E. Telas

| # | Ajuste | Fonte | Tela | Motor | Core | Save | Evidência | O que falta |
|---|---|---|---|---|---|---|---|---|
| E1 | Início: faixa "Ontem · 01/01" que leva ao Feed | P12, 5.2 dec. 3 | não atende | parcial | atende | atende | `engine/views/home.rs:517` (`day_digest_view`); `screens.rs:1208` (usado só no avanço); `core/world.rs:143` | O `HomeView` não traz o dia anterior. O jogo pode montar a faixa com `day_digest_view(ontem)` |
| E2 | Início: "Competições em disputa" com posição ou fase e o próximo jogo | pedido 16/12 | não atende | parcial | atende | atende | `home.rs:126-134`; `engine/views/clubs.rs:47` | Falta no `HomeView` uma lista das competições do clube com a posição ou fase e o próximo jogo de cada uma |
| E3 | Início: "Decisões pendentes" com a ação na linha, "Aceitar a melhor" e "Avisos do time" (pendurado) | P11, P24 | não atende | parcial | atende | atende | `screens.rs:2635-2665` (só a faixa "Ir para a Caixa") | O motor não diz qual é a "melhor" proposta nem agrega os avisos do time |
| E4 | Início: Metas da temporada, várias, com estado (no caminho, em risco) | tela 03 | parcial | parcial | parcial | parcial | `screens.rs:2707-2720`; `core/career/season_eval.rs:12-13` (`ClubGoal { posicao }`) | O core só tem uma meta, de colocação. Faltam metas por competição (fase) e a meta da folha, com o estado de cada uma |
| E5 | Início: Confiança com seta e tendência ("▲ Boa · +2 na semana") | revisão "bom" | parcial | não atende | não atende | não atende | `screens.rs:2693-2706`; `core/career/confidence.rs` (sem histórico) | Falta guardar o valor de 7 dias atrás (ou um histórico curto) para mostrar a tendência |
| E6 | Início: próximo jogo como cartão herói, com a força e a posição dos dois e "Escalação ✓ válida" | H2 | parcial | atende | atende | n.a. | `screens.rs:2803-2865` | Faltam a posição na tabela, o estado da escalação e "Ver adversário" |
| E7 | Caixa: mestre-detalhe com cartões, termos (valor, duração, bônus, multa), comparação e contrapropostas como botões | tela 04 | parcial | parcial | atende | atende | `screens.rs:3084-3225`; `engine/views/inbox.rs:85-127` | Hoje é uma lista com pílulas. O DTO não traz o bônus nem a comparação entre as ofertas |
| E8 | Avanço: um dia por vez com ritmo, "falta N dias", "Ir para o jogo Enter" e fechar só ao confirmar | 5.2 dec. 3, tela 24 | parcial | atende | atende | n.a. | `main.rs:542-544`, `:2209-2246`; `screens.rs:1245-1335` | Faltam o ritmo por tipo de dia e a preferência "Ritmo do avanço" (em `Prefs`). Hoje o modal fecha sozinho |
| E9 | Pré-jogo: escolher a camisa 1, 2 ou 3; a do adversário só para leitura | pedido 16/12, P21 | não atende | atende | atende | atende | `dto.rs:372`, `:686-704`, `:898-899`; `screens.rs:5476-5482` | O jogo ignora o `kit` e pinta com `club_colors` no pré-jogo, no ao vivo e na Tática |
| E10 | Pré-jogo: força por setor, chance pelo motor, "Banco (7)" recolhido, a mesma força nos dois lugares | tela 25, P21 | parcial | não atende | parcial | n.a. | `screens.rs:5150-5200`; `dto.rs:700-752` | O `PreMatchDto` não tem setores, chance nem banco. A força média existe |
| E11 | Pós-jogo: estatísticas com escudos e o cartão "Efeitos" (torcida, diretoria, bilheteria, lesões) | tela 28 | parcial | não atende | parcial | parcial | `screens.rs:6444-6720`; `core/gestao/financas.rs:838` | O core calcula os deltas e lança a bilheteria, mas o motor não expõe os efeitos da partida |
| E12 | Fim de temporada: metas, destaques do clube (artilheiro, craque, revelação) e "Antes da próxima temporada" | tela 29 | parcial | parcial | parcial | atende | `screens.rs:6721-6780` | Hoje mostra a avaliação, os campeões e o craque. Faltam os destaques do clube e o bloco "Antes da próxima temporada" (contratos, aposentadorias, base, orçamento) |
| E13 | Demissão: modal sobre o Início com Jogos, Multa e Reputação | tela 30 | parcial | parcial | atende | atende | `screens.rs:6783-6798` | Hoje é uma tela cheia, sem os números |
| E14 | Carreira: distribuir pontos de atributo ("+", Aplicar, Desfazer) | P23, funções novas | não atende | não atende | não atende | não atende | `screens.rs:4947-4973`; `core/apply.rs:1729`; `core/career/experiencia.rs` | Os atributos sobem sozinhos (experiência) ou pelo curso. Não há saldo de pontos livres nem comando de distribuir |
| E15 | Proposta de contratação: valor, parcelas, salário, contrato, chance de aceitar e impacto na folha | P20, tela 41 | não atende | parcial | parcial | atende | `screens/mercado.rs:282-291` (`parcelas: 1`); `core/mercado/pedidos.rs:23-32` | O `Propor` tem valor e parcelas. Os termos do jogador ficam num passo separado (`OferecerContrato`). Falta a estimativa de chance no motor |
| E16 | Listas longas com "mostrando N de M · Carregar mais 50" | P1 | parcial | atende | atende | n.a. | `mercado.rs:775-792` | — |
| E17 | Sala de troféus do clube: estantes por competição, anos, linha do tempo e "fundado em" | tela 45 | não atende | parcial | parcial | parcial | `core/competitions/history.rs:21-58`; `engine/views/records.rs:18`, `:61`; `browse.rs:458` | O arquivo guarda o campeão e a classificação **desde o início do save**. Faltam o histórico anterior (do pack), o ano de fundação e uma view por competição e por ano |
| E18 | Sala de troféus do técnico: títulos por clube e prêmios individuais | tela 46 | não atende | parcial | parcial | parcial | `core/career/historico.rs:12-25` (usuário: `titulos` e `vinculos`); `core/entities/coach.rs:141-147` (IA: só a contagem); `core/career/premios.rs:21-32` | Para o técnico da IA faltam o clube e as competições de cada título. Os prêmios (técnico do ano) existem |
| E19 | Ficha do clube: rastro, Saldo, rival, uniformes, histórico por ano, Observar e Propor na linha | tela 31 | parcial | parcial | parcial | atende | `browse.rs:378-520`; `engine/views/clubs.rs:43-52`; `core/entities/club.rs:49` (`rivais`) | A view não expõe o rival, o histórico por ano nem o saldo |
| E20 | Técnicos: separador "⋯" e o seu entorno (212 a 216) | P35 | não atende | atende | atende | atende | `screens.rs:6860-6945` | — |
| E21 | Calendário: sigla e hora no chip, Data FIFA na célula | P27 | parcial | n.a. | n.a. | n.a. | `screens.rs:3495` (nome cortado em 15 letras) | — |
| E22 | Configurações | tela 23 | parcial | parcial | n.a. | n.a. | `screens.rs:7171-7380`; `career.rs:263-270` | Faltam o ritmo do avanço, "Pausar a partida em", a velocidade padrão, o som da interface separado, o tema "Sistema" e as threads em "Sobre". Nível de caos ✓, "Parar o avanço em" ✓ (por prioridade de evento, não como chips) |
| E23 | Saves: a pasta à vista, "Abrir pasta", confirmação em linha | tela 22, P20 | parcial | n.a. | n.a. | n.a. | `browse.rs:12-128`, `:144-190` (modal) | — |
| E24 | Editor: "‹ Título" e "N alterações não salvas" | P5 | parcial | n.a. | n.a. | n.a. | `screens/editor.rs:38-44` | Falta o contador de alterações |
| E25 | Propostas de emprego: selo "melhor para a sua reputação", salário em relação à média e estádio | P17 | parcial | não atende | parcial | n.a. | `screens.rs:2361-2480` | O motor não tem a média salarial da divisão nem a recomendação |
| E26 | Tática: "⋯" com Exportar, Importar e Rodízio; ordem dos pênaltis; camisa; condição em % | P15, P13b | parcial | atende | atende | atende | `screens.rs:4152-4176` (botões soltos), `:4445` (pênaltis ✓) | Faltam o menu "⋯" e a camisa |
| E27 | Estado vazio padrão: ícone, título, texto e chamada para a ação | tela 44 | não atende | n.a. | n.a. | n.a. | `screens.rs:3138-3140`; `mercado.rs:847`, `:1045` | — |
| E28 | Feed com filtros | revisão | atende | atende | atende | atende | `screens.rs:1384-1484`; `engine/views/feed.rs`; `core/world.rs:143-145` | — |
| — | Fonte Inter × Noto Sans | 5.0 "em aberto" | n.a. | — | — | — | `ui.rs:109-118` | Decisão do usuário |

---

## Dados que o protótipo mostra e o jogo não calcula ou não persiste

| Dado | Tela | Hoje | Onde deveria morar | Campo novo no save? |
|---|---|---|---|---|
| Pontos de atributo livres do técnico e o comando de distribuí-los | 21 | Não existe; os atributos evoluem sozinhos (`experiencia.rs`) | `core`, na ficha do técnico do usuário, mais `UserCommand` e a view da carreira | **Sim** |
| Histórico curto da confiança (diretoria e torcida, 7 dias) | 03 | Só o valor atual | `core/career/confidence.rs` (snapshot semanal) e `ConfidenceSummary` | **Sim** |
| Metas da temporada por competição e meta da folha, com estado | 03, 29 | `ClubGoal { posicao }` único (`season_eval.rs:12`) | `core/career/season_eval.rs` e `HomeView` | **Sim** |
| Clube e competições de cada título do técnico da IA | 46 | `DesempenhoTemporada` só com `titulos: u16` (`coach.rs:145`) | `core/entities/coach.rs` | **Sim** |
| Ano de fundação e títulos anteriores ao início do save | 31, 45 | Não existem; o histórico começa no save (`history.rs:21`) | Schema do pack (`crates/pack`) e `Club` no core | **Sim** (e schema do pack) |
| Fila de trocas ao vivo, para entrar na próxima bola parada | 37 | Troca imediata (`live.rs:372`) | `core/match_sim/live.rs` (fila por lado) e `LiveCommandDto` (Desfazer) | Só se a partida ao vivo for gravada no meio; verificar na implementação |
| Classificação dos avisos do ao vivo (cansaço, pendurado, lesão leve, outro campo) | 39 | Eventos brutos | `engine/views/match_live.rs` | Não |
| Força por setor, chance V/E/D e banco no pré-jogo | 25 | Só a força média | `engine` (`PreMatchDto`), com a força já calculada no core | Não |
| Efeitos da partida (delta de torcida e diretoria, bilheteria, lesões) | 28 | Calculados e não expostos | `engine/views/match_live.rs` ou uma view de pós-jogo | Não (o delta sai da diferença e a bilheteria do livro-caixa) |
| Competições em disputa com posição ou fase e próximo jogo | 03 | Só `main_standings` | `engine/views/home.rs` | Não |
| Sugestões de reorganização na expulsão | 36 | Não existem | `core` (auxiliar) e `engine` | Não |
| Batedor do pênalti no lance, com histórico do batedor e do goleiro | 35 | `Batedor` só na disputa | `core/match_sim` e `LiveCommandDto` | Não (as contagens vêm dos eventos guardados) |
| Estimativa de chance de aceite da proposta | 41 | Não existe | `engine/views/mercado.rs`, sobre as regras do core | Não |
| Média salarial da divisão e recomendação "melhor para a reputação" | 02 | Não existem | `engine/views/career.rs` | Não |
| Preferências: ritmo do avanço, "Pausar a partida em", velocidade padrão, som da interface, tema Sistema | 23 | Ausentes de `Prefs` (`career.rs:263`) | `game/src/career.rs` (`prefs.txt`, do aparelho) | Não (fica fora do save) |

**Na junção:** os cinco campos marcados com **Sim** mudam o formato do save. Pela regra do `CLAUDE.md`, a junção sobe o `FORMAT_VERSION` (57 → 58) uma vez só e regenera os saves dourados (`UAIFOOT_GERAR_DOURADO=1`).

## Telas e estados sem desenho no protótipo

Pela regra da 5.0, estes desenhos são criados antes pelo MCP de design. Esta auditoria não os desenhou.

- Compacto (1000×620) e celular (360×640) de todas as telas fora de Início, Caixa, Elenco, Tática, pré-jogo, ao vivo e avanço. Entram aí Calendário como agenda, Finanças, Contratações, Configurações, Saves, fichas, pós-jogo, intervalo e os alertas 33 a 39 no compacto.
- Novo jogo, passos 2 a 4 (só existe o 01).
- Comparar jogadores (`X`).
- Fases e chaves (mata-mata) da ficha da competição.
- Tema claro.
- Confirmações de Renovar, Pedir demissão, Empréstimo e Recusar patrocínio. Só há o modelo do "Excluir save".
- Disputa de pênaltis ao vivo e revisão do VAR (`decisaoRevisada`).
- Aba "Funções" da gaveta "Editar time" (só existem Substituições e Tática).
- Menu "Mais" aberto, no trilho e no celular.
- Troca de atalhos nas Configurações. A tela 43 cita, mas a 23 não tem controle.
- Erro de autosave e carregamento do save (a prancha 40 só tem os genéricos).

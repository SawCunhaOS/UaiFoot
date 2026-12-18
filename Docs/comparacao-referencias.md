# UaiFoot comparado com Brasfoot, ArenaFoot e brassfoot-patch

Atualizado em 15/12/2026.

**Objetivo.** Ver o que as referências oferecem e o UaiFoot ainda não tem, e o que entra no PRD ou nas pendências. Este documento não propõe copiar nomes, arte, telas, textos nem fórmulas das referências. O PRD (§7) já define o Brasfoot como "apenas inspiração de gênero".

**Fontes do lado do UaiFoot:**
- `Docs/pendencias.md`;
- `_bmad-output/planning-artifacts/prds/` (PRD 1.0.0 e PRD v1.1.0);
- `_bmad-output/planning-artifacts/epics.md`;
- o código em `crates/` e `game/`, consultado com `graphify query` e leitura direta.

**Legenda da coluna UaiFoot:**
- **Feito**: existe no motor e, quando indicado, na UI Bevy;
- **Parcial**: existe no motor, mas falta UI ou parte da regra;
- **Planejado**: está no PRD ou num épico, com a referência (FR ou épico);
- **Ausente**: não está no PRD nem nos épicos.

**Legenda das colunas de referência:**
- **Sim [Sx]**: confirmado pela fonte indicada;
- **Não confirmado**: nenhuma fonte encontrada.

## Fontes das referências

| Id | Fonte | Natureza |
|---|---|---|
| S1 | [brasfoot.com](https://www.brasfoot.com/) | Site oficial. Diz que a última versão oficial é a 22-23, que o registro é gratuito e que "não existe uma versão chamada Brasfoot 2026". Cita editor de times, competições de clubes e seleções, ranking de seleções, opções de rebaixamento e torneios amistosos. |
| S2 | [Wikipédia: Brasfoot](https://pt.wikipedia.org/wiki/Brasfoot) | Primeira versão em 2003. Roda em Windows e Android. Tem editor aberto de times. O PC é freeware desde 2025. |
| S3 | [Tribuna de Minas (abr/2026)](https://tribunademinas.com.br/colunas/maistendencias/?p=49965) | Não há atualizações oficiais desde 2023. A comunidade mantém versões não oficiais. A versão móvel tem limitações. |
| S4 | [TecMundo (nov/2025)](https://www.tecmundo.com.br/voxel/502903-brasfoot-libera-registro-gratis-veja-como-baixar-e-jogar-atualmente.htm) | Registro gratuito no PC. Usado só pelo trecho do resultado de busca, porque a página redireciona para um domínio que bloqueia leitura automática. |
| S5 | [yzPeedro/brassfoot-patch: README](https://github.com/yzPeedro/brassfoot-patch) | Atualizador não oficial do Brasfoot 22-23. |
| S6 | [brassfoot-patch: `docs/re/`](https://github.com/yzPeedro/brassfoot-patch/tree/main/docs/re) | Engenharia reversa do executável 22-23, com formatos de arquivo, motor, economia e telas. Ressalva do próprio autor: tudo foi "lido no código", nada foi testado em jogo, e os pontos deduzidos aparecem marcados como "(inferido)". |
| S7 | [brassfoot-patch: `docs/architecture.md`](https://github.com/yzPeedro/brassfoot-patch/blob/main/docs/architecture.md) e [`docs/data-pipeline.md`](https://github.com/yzPeedro/brassfoot-patch/blob/main/docs/data-pipeline.md) | Receitas delta, manifesto de hashes, proveniência por campo. |
| S8 | [brasilbrasfoot.info](https://www.brasilbrasfoot.info/2026/12/jogos-parecidos-com-brasfoot-10.html) | Site de fãs, sem vínculo oficial. Usado só como confirmação secundária. |

> `Docs/brasfoot.md` é um resumo interno sem fontes citadas. Ele não foi usado como prova de nenhuma funcionalidade.

### ArenaFoot: não confirmado

Nenhuma busca encontrou um jogo chamado "ArenaFoot" ou "Arena Foot". Foram feitas buscas gerais, em lojas (Play Store, Steam, itch.io) e em listas de alternativas ao Brasfoot. Os resultados com esse nome são outra coisa:
- [arenafoot.com.br](https://arenafoot.com.br/) é uma plataforma para acompanhar campeonatos reais, não um jogo de gestão;
- [arenafoot.fr](https://www.arenafoot.fr/) é uma quadra de futebol society na França;
- os demais são perfis em redes sociais.

Por isso a coluna ArenaFoot aparece como **não confirmado** em todas as linhas. Se o nome certo for outro, basta trocar a coluna. Os candidatos mais próximos encontrados foram Browserfoot, L-FUT e LigaFoot, mas este documento não os compara.

---

## 1. Tabela de funcionalidades por área

### 1.1 Carreira do técnico

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Ficha do técnico com atributos, licença e passado | **Parcial**: motor feito (FR-2). Na UI, idade, licença e estilo estão fixos (`game/src/career.rs`). | Não confirmado. A ficha do 22-23 tem nome e nacionalidade [S6/06 §5.1]. | Não confirmado | Diferencial do UaiFoot. |
| Propostas de clubes conforme a reputação | **Feito** (FR-3, épico 4) | Sim: convites de times e seleções [S6/06 §5.8]; reputação do técnico de 1 a 5 [S6/05] | Não confirmado | |
| Candidatar-se a vagas abertas | **Ausente** | Sim: tela de vagas com times e seleções sem técnico, onde o técnico se candidata [S6/06 §5.8] | Não confirmado | Lacuna L5. |
| Confiança da diretoria e da torcida, alerta, ultimato e demissão | **Feito** (FR-4) | Sim: duas confianças de 0 a 100; demissão com a da diretoria abaixo de 10 [S6/05] | Não confirmado | O UaiFoot tem etapas intermediárias e perfil de diretoria. |
| Ranking de técnicos | **Feito** (FR-5) | Sim: por pontos ou por reputação [S6/06 §5.6] | Não confirmado | |
| Cursos de licença, prêmios e histórico por décadas | **Planejado** (FR-34, épico 14) | Parcial: galeria de troféus do técnico [S6/06 §5.6] | Não confirmado | |
| Vários técnicos humanos no mesmo save (revezamento local) | **Ausente**. O PRD descarta "multiplayer" sem distinguir o modo local. | Sim: só na versão registrada [S6/06 §5.1] | Não confirmado | Lacuna L1. |
| Mensagens da diretoria e caixa de entrada | **Feito**: Caixa com prazos e feed (FR-8, FR-19) | Sim: central de mensagens [S6/06 §5.8] | Não confirmado | A Caixa com prazos e interruptores é diferencial. |

### 1.2 Elenco e atributos

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Atributos por jogador | **Feito**: atributos de 1 a 20, traços, familiaridade por posição (FR-15) | Sim: força de 1 a 100, 2 de 14 características, 7 habilidades opcionais (modo "habilidade individual") [S6/01 §7.2, S6/02] | Não confirmado | |
| Potencial oculto | **Feito** no motor | Sim: o campo `hash` do `.ban` (0 a 10) funciona como potencial (inferido) [S6/02 §12] | Não confirmado | Relevante para o importador (§4). |
| Evolução, aposentadoria e regens | **Feito**: 10.1 e 10.2, passo anual (`crates/core/src/living_world/aging.rs`) | Sim: evolução semanal, aposentadoria e reposição [S6/02 §3.12–3.14] | Não confirmado | O UaiFoot evolui por temporada; o passo periódico está marcado como `ponytail:`. |
| Aposentar um jogador manualmente e escolher o sucessor | **Ausente** | Sim [S6/06 §5.3] | Não confirmado | Lacuna menor. |
| Moral, estado e lesões | **Parcial**: moral e lesões de partida feitas; lesão por condição pendente (10.3) | Sim [S6/02 §3.10] | Não confirmado | |
| Estrela e "top mundial" | **Ausente** como status. A reputação cumpre papel parecido. | Sim [S6/02 §3.15] | Não confirmado | Não é necessário. |
| Numeração de camisa | **Feito** | Sim [S6/06 §5.3] | Não confirmado | |
| Prêmios individuais (seleção da rodada e do ano, melhor jogador) | **Parcial**: seleção da rodada e craque no motor (FR-14); prêmios anuais planejados (FR-34) | Sim: Bola de Ouro, Time do Ano e Time da Rodada [S6/06 §5.6] | Não confirmado | |
| Multar jogador (disciplina) | **Ausente** | Sim: "Multar", 10% do salário [S6/06 §5.8] | Não confirmado | Lacuna menor. |
| Morte de jogador idoso | **Fora de escopo** (PRD v1.1, §4) | Não confirmado: a engenharia reversa não registra esse sistema | Não confirmado | `Docs/brasfoot.md` cita o sistema sem fonte. |

### 1.3 Tática

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Formação em grade com arrastar e soltar | **Feito** (FR-16) | Sim: grade de 25 casas mais o banco [S6/06 §5.4] | Não confirmado | |
| Estilo, postura e marcação com efeito no motor | **Feito**: a tática entra no motor (épico 2) | Parcial: estilo e foco de ataque **não têm efeito** no motor; só a marcação mexe no meio-campo e nos cartões [S6/03 §4] | Não confirmado | Diferencial forte do UaiFoot. |
| Funções e instruções individuais | **Parcial**: motor tem `TacticChangeDto::Funcao`; falta a UI (pendências §1) | Parcial: só "falso 9" na pausa [S6/06 §5.7] | Não confirmado | |
| Capitão e cobradores, ordem dos pênaltis | **Parcial**: só o 1º batedor | Sim: ordem completa na disputa de pênaltis [S6/06 §5.7] | Não confirmado | Já está nas pendências (P2). |
| Exportar e importar tática | **Planejado** (FR-47) | Não confirmado | Não confirmado | |

### 1.4 Partida ao vivo

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Motor minuto a minuto | **Feito** (FR-11), calibrado | Sim [S6/03] | Não confirmado | |
| Leis da IFAB, VAR, árbitro que erra, prorrogação | **Feito** (FR-12) | Não: "não há prorrogação nem gol fora na prática" [S6/README] | Não confirmado | Diferencial. |
| Clima, gramado e torcida no motor | **Planejado** (story 12.3) | Não: o gramado existe como dado, mas clima, gramado e torcida não entram no motor [S6/README, S6/03 §3.7] | Não confirmado | |
| Narração, velocidades, pausa, placares da rodada | **Feito** (FR-13) | Sim: 6 velocidades, com outra velocidade para jogos sem humanos [S6/01 §6] | Não confirmado | |
| Substituições, tática e preleção no intervalo | **Feito** (7.8) | Parcial: substituições e tática na pausa; preleção não confirmada [S6/06 §5.7] | Não confirmado | |
| Pênalti interativo (escolher o batedor) | **Ausente** como interação | Sim [S6/06 §5.7] | Não confirmado | Opcional. |
| Campo 2D | **Parcial** (`game/src/pitch.rs`, FR-49) | Não no original; o brassfoot-patch acrescenta um campo animado [S5] | Não confirmado | A comunidade pediu o recurso a ponto de remendar o executável. Isso confirma a prioridade da FR-49. |
| Notas por jogador com o cálculo explicado | **Parcial**: notas no motor; cálculo na tela pendente (P1) | Sim: notas e melhores médias; sem explicação do cálculo [S6/03 §8] | Não confirmado | A explicação é diferencial. |
| Sons (gol, intervalo, expulsão) | **Ausente** | Sim: 7 sons, que podem ser desligados [S6/01 §8] | Não confirmado | Lacuna L7. |

### 1.5 Competições

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Ligas nacionais com acesso, rebaixamento e playoffs | **Feito**: Séries A–D (FR-9) | Sim: até 4 divisões por país, formato editável [S6/04 §5] | Não confirmado | |
| Estaduais e regionais | **Feito**: 27 estaduais e 3 regionais | Sim: estaduais, Rio-SP, Sul-Minas, Nordeste e Verde [S6/06 §5.1] | Não confirmado | |
| Copa nacional e supercopa | **Feito** | Sim [S6/04 §8] | Não confirmado | |
| Ranking nacional de clubes (CBF) | **Feito** (FR-10) | Parcial: ranking de clubes por reputação ou pontos [S6/06 §5.6] | Não confirmado | |
| Libertadores, Sul-Americana, Recopa, Mundial | **Planejado** (épico 13) | Sim [S6/04 §9] | Não confirmado | Prioridade alta (pendências §2). |
| Continentais de outras confederações | **Planejado** (FR-41) | Sim: Liga dos Campeões, Liga Europa, Conference, CAF, AFC, Concacaf, OFC [S6/04 §9] | Não confirmado | |
| Seleções: eliminatórias, torneios continentais, Copa do Mundo | **Feito** (épico 5) | Sim: inclusive Liga das Nações e Finalíssima [S6/04 §1] | Não confirmado | Liga das Nações e Finalíssima podem vir só como dados do pack. |
| Ligar e desligar competições por save | **Ausente**: os formatos vêm do pack; a escolha de países é FR-37 | Sim: estaduais, regionais, internacionais e seleções na configuração inicial [S6/01 §6, S6/06 §5.1] | Não confirmado | Lacuna L3. |
| Editar o formato no novo jogo (times por divisão, mata-mata) | **Planejado** só pelo editor (FR-35) | Sim [S6/06 §5.1] | Não confirmado | |
| Torneio amistoso criado pelo usuário | **Parcial**: amistosos e torneios de pré-temporada planejados (FR-25) | Sim: nome, sede, participantes e fórmula [S6/06 §5.1] | Não confirmado | |
| Tabela ao vivo | **Feito** (FR-42) | Não confirmado | Não confirmado | |
| Histórico de campeões, artilheiros de todos os tempos, líderes de assistências | **Parcial**: artilharia feita; recordes planejados (FR-46); assistências ausentes | Sim [S6/06 §5.6] | Não confirmado | |
| Histórico de confrontos com o próximo adversário | **Ausente** | Sim [S6/06 §5.5] | Não confirmado | Lacuna L6. |
| Ranking de seleções | **Ausente** | Sim [S1, S6/06 §5.6] | Não confirmado | |

### 1.6 Mercado e contratos

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Compra, venda, empréstimo, janelas | **Planejado** (FR-27, épico 11) | Sim: 3 vias de compra, empréstimo de 366 dias, 2 janelas da IA [S6/05] | Não confirmado | |
| Contratos com duração e renovação | **Planejado** (FR-27) | Sim: de 6 meses a 3 anos; aviso de fim; renovação automática opcional [S6/01 §6, S6/06 §5.3] | Não confirmado | A renovação automática como opção não está no PRD. |
| Negociação com clube, jogador e empresário | **Planejado** (FR-28) | Parcial: proposta de valor e salário pedido [S6/06 §5.3] | Não confirmado | O UaiFoot vai mais fundo. |
| Busca de jogadores com filtros (posição, preço, idade, características) | **Planejado** (FR-18, épico 11) | Sim [S6/06 §5.5] | Não confirmado | |
| Leilão | **Planejado** (FR-39, v1.1.0) | Sim: vender por leilão ou preço fixo [S6/06 §5.3] | Não confirmado | |
| IA de mercado e rumores | **Planejado** (FR-29) | Sim, sem rumores [S6/05] | Não confirmado | |
| Satisfação e promessas | **Planejado** (FR-30) | Não confirmado | Não confirmado | |

### 1.7 Finanças e estádio

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Caixa, receitas e despesas | **Planejado** (FR-26, 10.7–10.9) | Sim, mas só os clubes humanos têm livro-caixa: "para a IA o dinheiro praticamente não importa" [S6/05] | Não confirmado | Finanças da IA são diferencial. |
| Empréstimo bancário (pegar e pagar) | **Ausente**: o PRD só prevê juros | Sim: "Pegar 500 mil", "Pagar 500 mil" [S6/06 §5.5] | Não confirmado | Lacuna L4. |
| Setores, preços e público | **Planejado** (FR-31, 12.1) | Sim: 4 setores com preço sugerido [S6/05] | Não confirmado | |
| Obras de ampliação | **Planejado** (12.2) | Sim [S6/05] | Não confirmado | |
| Patrocínio e sócio-torcedor | **Planejado** (FR-32) | Sim: valor fixo por divisão [S6/05] | Não confirmado | |
| Galeria de troféus | **Planejado** (FR-34) | Sim [S6/06 §5.6] | Não confirmado | |

### 1.8 Base e treinos

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Base sub-21: promover e dispensar | **Planejado** (FR-25, 10.5) | Sim [S6/06 §5.5, S6/07] | Não confirmado | |
| Peneiras e jovens estrangeiros | **Planejado** (FR-40) | Parcial: geração anual de juniores [S6/05] | Não confirmado | |
| Foco de treino semanal | **Planejado** (FR-25, 10.4) | Sim: habilidades principais ou secundárias [S6/06 §5.5] | Não confirmado | |
| Deixar o auxiliar decidir o treino | **Ausente** | Sim [S6/06 §5.5] | Não confirmado | Lacuna menor; encaixa na delegação ao auxiliar que já existe (FR-6). |

### 1.9 Seleções

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Convite por reputação, clube e seleção ao mesmo tempo | **Feito** (FR-6) | Sim: convites de seleções [S6/06 §5.8] | Não confirmado | O auxiliar que assume o clube é diferencial. |
| Convocação em data FIFA | **Feito** (FR-7) | Sim: mínimo de 2 goleiros e 15 de linha, convocação automática [S6/06 §5.9] | Não confirmado | |
| Amistosos de seleção | **Feito** | Sim [S6/06 §5.9] | Não confirmado | |

### 1.10 Dados, editor e patches

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Formato de dados aberto | **Feito**: `.uaipack` (RON e PNG) | Sim, binário: Java serialization (`.ban`, `.cfg`, `.ces`) [S6/01 §7] | Não confirmado | |
| Competições como dados | **Feito**: `CompetitionDef` | Parcial: ligas e estaduais configuráveis; copas e ano exigem patch no executável [S5] | Não confirmado | Diferencial. |
| Editor integrado | **Planejado** (FR-35, épicos 15 e 17) | Sim: editor de times com limites de 30 profissionais e 15 juniores [S2, S6/06 §5.12] | Não confirmado | |
| Patches e atualizações da comunidade | **Planejado** (17.2) | Sim, não oficial: brassfoot-patch [S5]; pacotes de fãs [S3] | Não confirmado | |
| Pack real com proveniência e lista de exclusão | **Planejado** (FR-21–23, épico 9) | Não oficial: o patch registra proveniência por campo [S7] | Não confirmado | |
| Importar a base do Brasfoot | **Parcial**: `data-builder brasfoot` lê `.ban`, `.cfg`, `.ces` e PNGs (`crates/data-builder/src/brasfoot.rs`) | n/a | Não confirmado | Ver §4. |
| Importar saves do Brasfoot | **Planejado** (17.4), com premissa errada | n/a | Não confirmado | Ver §4. |

### 1.11 Saves

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Vários slots com nome | **Planejado** (FR-20, épico 16) | Sim: nome de 1 a 15 caracteres [S6/01 §5.2] | Não confirmado | P1 nas pendências. |
| Autosave | **Feito**, com aviso de falha | Sim: 4 modos (desligado, a cada 3 jogos, a cada jogo, início do ano) [S6/01 §5.3] | Não confirmado | Considerar a escolha da frequência (já prevista em FR-36). |
| Cópia de segurança do save | **Parcial**: escrita atômica; backup só na migração | Sim: `.sbck`, usado se o `.s22` falhar [S6/01 §5.4] | Não confirmado | Barato de adotar. |
| Compatibilidade entre versões | **Planejado**: migração com backup (FR-20, 15.6) | Não: Kryo sem versão; qualquer campo alterado quebra o save [S6/01 §5.2] | Não confirmado | Diferencial. |
| Determinismo, replay e relatório de erro | **Feito** (NFR-2, NFR-8) | Não confirmado | Não confirmado | Diferencial. |

### 1.12 UI, UX e plataformas

| Funcionalidade | UaiFoot | Brasfoot | ArenaFoot | Observações |
|---|---|---|---|---|
| Desktop | **Feito**: Bevy em Windows e Linux | Sim: só Windows [S1]; Linux e macOS só via Wine [S5] | Não confirmado | |
| Navegador e celular | **Planejado** (FR-17; decisão AD-29 em aberto) | Celular: app Android com limitações [S2, S3]; sem navegador | Não confirmado | |
| Atalhos de teclado | **Feito**: `?`, Espaço, números | Sim: F2 a F11, Ctrl+F [S6/06 §7] | Não confirmado | |
| Temas, acessibilidade, responsividade | **Parcial** (FR-50, NFR-5) | Parcial: 5 temas de cor e cores por posição [S6/01 §6] | Não confirmado | |
| Idiomas | **Planejado** (FR-48) | Sim: textos em XML externo [S6/01 §4] | Não confirmado | |
| Gratuito e sem anúncios | **Sim**: open source | Sim no PC desde 2025 [S1, S2]; Android com versão paga [S3] | Não confirmado | |

---

## 2. Lacunas: o que o Brasfoot tem e o PRD do UaiFoot não cobre

Nenhuma lacuna vem do ArenaFoot, porque nada sobre ele foi confirmado. Ordem por impacto no jogo.

| # | Lacuna | Evidência | Impacto |
|---|---|---|---|
| L1 | **Vários técnicos humanos no mesmo save**, jogando em revezamento local | S6/06 §5.1, §5.10 | Alto para jogar com amigos; o PRD só descarta "multiplayer", sem decidir sobre o modo local |
| L2 | **Importação de saves do Brasfoot com formato errado no épico 17.4** (ver §4) | S6/01 §5 | Alto: a story não é implementável como está escrita |
| L3 | **Ligar e desligar grupos de competições por save**: estaduais, regionais, continentais, seleções | S6/01 §6, S6/06 §5.1 | Médio: sessões mais curtas e mundos menores; barato com `CompetitionDef` |
| L4 | **Empréstimo bancário** como decisão do usuário | S6/06 §5.5 | Médio: é a saída clássica de crise, e o FR-26 só prevê juros |
| L5 | **Candidatar-se a vagas abertas** de clube ou seleção | S6/06 §5.8 | Médio: dá ao técnico desempregado uma ação além de esperar |
| L6 | **Histórico de confrontos** com o adversário no pré-jogo | S6/06 §5.5 | Baixo custo, valor alto na experiência do dia de jogo |
| L7 | **Áudio** (sons de gol, intervalo, apito final, cartão), com opção de desligar | S6/01 §8 | Médio na sensação; o PRD não fala de áudio |
| L8 | **Líderes de assistências e ranking de seleções** | S6/06 §5.6, S1 | Baixo; o motor já registra assistências |
| L9 | **Delegar o treino ao auxiliar** e **renovação automática de contratos** | S6/06 §5.5, S6/01 §6 | Baixo; reduz microgestão (pilar "Rápido") |
| L10 | **Disciplina** (multar jogador), **aposentadoria manual com sucessor** e **torneio amistoso criado pelo usuário** | S6/06 §5.1, §5.3, §5.8 | Baixo; enriquece o jogo, mas não é essencial |

Itens que pareciam lacuna mas já estão planejados: leilão (FR-39), peneiras (FR-40), continentais de outras confederações (FR-41), campo 2D (FR-49), Bola de Ouro e prêmios (FR-34), busca com filtros (FR-18 e épico 11).

---

## 3. Diferenciais do UaiFoot

1. **A tática vale.** No Brasfoot 22-23, o estilo e o foco de ataque são lidos e descartados pelo motor [S6/03 §4]. No UaiFoot, formação, postura e funções entram na simulação, com calibragem de 10 mil partidas.
2. **Regras do futebol atual.** Leis da IFAB, VAR, árbitro que erra, prorrogação e pênaltis. O Brasfoot não tem prorrogação na prática [S6/README].
3. **Determinismo.** A mesma seed e os mesmos comandos dão o mesmo save, com replay e relatório de erro reproduzível.
4. **Mundo vivo de verdade.** A IA terá caixa e orçamento (FR-26). No Brasfoot só os clubes humanos têm livro-caixa [S6/05].
5. **Carreira do técnico mais funda.** Ficha com atributos e licença, perfil de diretoria, alerta e ultimato, Caixa de entrada com prazos, e clube e seleção ao mesmo tempo com o auxiliar no clube.
6. **Competições como dados.** Ano, copas e formatos mudam no pack, sem remendar executável. O brassfoot-patch precisa remendar o executável para isso [S5].
7. **Saves que sobrevivem a atualizações.** Migração com backup (FR-20). No Brasfoot, qualquer campo novo quebra o save [S6/01 §5.2].
8. **Plataformas.** Linux nativo (e web planejado). O Brasfoot é só Windows; no Android tem limitações.
9. **Transparência e dados.** Código aberto, pack com fonte por dado e lista de exclusão (FR-21 a FR-23).
10. **Explicação.** A nota de cada jogador mostra o cálculo; a interface é acessível e se adapta à janela (FR-50, NFR-5).

---

## 4. O que o brassfoot-patch indica para o importador (épico 17) e para os patches

### 4.1 Formato dos arquivos: o que confere com o importador atual

O que a engenharia reversa do patch [S6/01 §7] confirma no código atual (`crates/data-builder/src/brasfoot.rs`, `java_ser.rs`, `convert.rs`):
- `teams/*.ban`, `conf_ligas_nacionais/*.cfg` e `conf_estadual/*.ces` são Java serialization padrão (`AC ED 00 05`), lidos em Rust puro;
- os índices de posição (0 a 4), de lado e das 14 características batem com `BfPlayer`.

### 4.2 Correções e lacunas do importador de base (story 17.3)

| # | Achado no S6 | Estado no UaiFoot | Ação |
|---|---|---|---|
| I1 | O `.cfg` tem 23 campos: fórmula, grupos, mata-mata, ida e volta, playoff de rebaixamento, desempate, melhores terceiros etc. [S6/01 §7.4] | `BfLeagueConfig` lê 7 campos (`pais`, `divisao`, `nome`, `nomeDivisao`, `nTimes`, `nRebaixados`, `doisTurnos`) | Mapear os demais para `CompetitionDef`. O que não for suportado entra no relatório como "formato simplificado". |
| I2 | O `.ces` traz fórmula, rebaixados, desempate e finais por divisão [S6/01 §7.5] | `load_states` guarda só `id → UF` | Mesmo tratamento do I1 para os estaduais. |
| I3 | Leitura que falha | `.cfg` e `.ces` com erro são pulados em silêncio (`continue`); só os `.ban` vão para `skipped_ban_files` | Pôr todos no resumo da importação, como pede a AC da 17.3. |
| I4 | `vid` = 185 é a única versão aceita; `valid` exige 1 goleiro e 11 de linha [S6/01 §7.1, §7.3] | Não validado | Recusar ou avisar com `vid ≠ 185`; recalcular a validade. |
| I5 | O `.ban` **não guarda força**. O jogo a calcula na criação da carreira: nível ajustado, divisão ou reputação, titular +8, estrela +9, júnior −23 e escala pelo nível do país [S6/02 §3.5] | `compute_base_overall` usa só o nível de forma linear | Manter fórmula própria (o PRD proíbe copiar), mas usar os mesmos **insumos**: divisão e força do país, além do nível. Hoje um clube forte de país fraco sai superestimado. |
| I6 | `hash` (0 a 10) é o potencial (inferido). Arquivos gerados por ferramentas podem ter 0, que significa "desconhecido" [S6/02 §12] | `hash % 5` vira ruído e `hash % 4` entra no potencial | Usar `hash` como faixa de potencial explícita e tratar 0 como desconhecido. |
| I7 | `tid` diferente de zero em cerca de 88% dos profissionais; é provavelmente um id estável do jogador [S6/01 §7.2] | Não lido | Usar `tid` para ids estáveis e para reconciliar jogadores entre patches. |
| I8 | Seleções não têm arquivo de elenco; `selecoes/` guarda só imagens [S6/01 §7.6] | O importador já indexa só as imagens das seleções | Documentar na 17.3 que as convocáveis saem do pack (FR-7). |
| I9 | A instalação original traz 703 times, 14.672 profissionais, 224 países no enum e só `BRA.cfg` e `ESP.cfg` [S6/01 §7] | O PRD v1.1.0 (§1) promete "até 224 países e 8.396 clubes" | Os 8.396 clubes devem vir de bases da comunidade e não estão confirmados. Corrigir o texto: 224 países existem como seleções; ligas completas só onde houver `.cfg`. |
| I10 | Escudo mini tem como reserva o escudo reduzido; camisas 1 e 2 têm reserva genérica pela cor dominante [S6/01 §8] | `fallback_png.rs` gera reservas | Já coberto. Troféus (`trofeus/`) e sons (`sons/`) não devem ser importados: são arte do jogo. |

### 4.3 Importador de saves (story 17.4): premissa errada

A story 17.4 diz que lê `sav/*.info` e `sav/*.sb19` e que interpreta o estado `best.f` com "leitor Java Serialization". Segundo o S6/01 §5:
- no 22-23, o save é **`sav/<nome>.s22` em Kryo 4.0.2**, sem registro de classes, com campos ordenados por nome e referências ativas;
- o `.sbck` é a cópia de segurança;
- só o `.info` é Java serialization, e ele traz apenas nome do time, técnico, ano e próximo jogo;
- o `.sb19` é legado, e o jogo nem o lê mais.

Os nomes de classe e campo gravados no Kryo são os **ofuscados de um executável específico** (`best.f`, `best.F` etc.). Outra versão, ou o próprio executável remendado pelo patch, pode trocá-los. O patch só garante a compatibilidade porque não altera campos [S7].

**Recomendação:**
- reescrever a 17.4: ler o `.info` para pré-visualizar e ler o `.s22` com um leitor Kryo mínimo, só quando o SHA-256 do executável for conhecido;
- caso contrário, tirar a 17.4 do marco 0.7 e deixá-la como experimental pós-1.0.0;
- o importador de base (17.3) já cobre o caso principal, que é aproveitar os times do usuário.

### 4.4 O que adotar no sistema de patches (story 17.2)

O brassfoot-patch resolveu bem o problema de distribuir atualizações [S7]:
- **Receita ligada ao hash da origem.** Cada patch declara os SHA-256 de origem aceitos e o hash do resultado; o cliente recusa uma base desconhecida. No UaiFoot: o patch declara `pack_id` e o hash do `.uaipack` base, e a saída é determinística, com novo `pack_id` (a 17.2 já prevê o novo id; faltam a verificação da base e o hash do resultado).
- **Cadeia de receitas.** Sobre uma base antiga, aplicar uma sequência de patches (o S7 aceita de 2 a 8). Útil para quem pula versões.
- **Proveniência por campo e "nada é inventado".** Clube sem fonte completa mantém o elenco anterior; uma resposta parcial da fonte não conta como saída de atleta. Isso reforça a FR-22 e deveria valer também para patches da comunidade.
- **Relatório de cobertura por patch** (`report.json`): contagens, excluídos, valores padrão e limitações.
- **Patch nunca toca no save.** Já é regra no UaiFoot (FR-21: pack novo vale só para saves novos). Vale repetir na 17.2.

Não adotar: patch binário de executável (desnecessário com competições em dados) e fontes como a API do 365Scores usada pelo patch [S7]. O PRD restringe as fontes (FR-21 e FR-22), e o projeto deve continuar assim.

### 4.5 Limite de uso da engenharia reversa

A documentação S6 vem da descompilação do executável. Para o UaiFoot, ela serve como **referência de formato**, para o importador ler arquivos do próprio usuário, e como **referência de comportamento**, para saber o que o jogo faz. Fórmulas e constantes do Brasfoot não devem ser copiadas para o motor, coerente com o PRD §7.

---

## 5. Recomendações priorizadas

**P1: corrigir o planejamento antes de implementar**

1. **Reescrever a story 17.4** (save do Brasfoot): Kryo `.s22`, `.info` só para pré-visualização, limite pelo hash do executável, ou adiar para depois do 1.0.0 (§4.3).
2. **Completar os critérios da 17.3** com os itens I1 a I7: formatos completos de `.cfg` e `.ces`, relatório de todos os arquivos com erro, `vid`, `valid`, `tid` e `hash` como potencial, força calculada também pela divisão e pelo país.
3. **Corrigir o PRD v1.1.0 §1** sobre "224 países e 8.396 clubes" (I9).
4. **Fortalecer a story 17.2** com hash da base, cadeia de patches e relatório de proveniência (§4.4).
5. **Decidir sobre vários técnicos humanos (L1):** incluir como requisito futuro ou registrar como não objetivo explícito em PRD §9.

**P2: acrescentar ao PRD (FRs curtos)**

6. **Competições opcionais por save (L3):** no Novo jogo, ligar ou desligar estaduais, regionais, continentais e seleções. Pode entrar junto da FR-37 (países ativos).
7. **Empréstimo bancário (L4):** pedir e quitar, com juros e teto pela receita. Estende a FR-26 (épico 10, story 10.8).
8. **Candidatar-se a vagas (L5):** lista de cargos abertos, com aceite conforme reputação. Estende a FR-3.
9. **Histórico de confrontos no pré-jogo (L6) e líderes de assistências (L8):** estende a FR-13 e a story 8.3; o motor já registra assistências.
10. **Cópia de segurança do save (`.bak` do último save bom):** entra na tela de Saves (épico 16, P1 nas pendências).

**P3: acabamento e ideias para depois do 1.0.0**

11. **Áudio mínimo (L7)** com volume e opção de desligar; entra na FR-36 como configuração global.
12. **Delegar o treino ao auxiliar e renovar contratos automaticamente (L9):** opções na FR-25 e na FR-27.
13. **Ranking de seleções (L8), disciplina com multa, aposentadoria manual com sucessor e torneio amistoso personalizado (L10):** guardar como ideias pós-1.0.0.
14. **Liga das Nações e Finalíssima:** só como `CompetitionDef` no pack, sem código novo.

**Em `Docs/pendencias.md`, nada muda de ordem.** Esta comparação reforça duas prioridades que já estão lá:
- a tela de **Saves** (P1);
- o **épico 13** (continentais), que é o maior buraco visível para quem vem do Brasfoot.

## 6. Decisões de 15/12/2026

- Entraram no PRD v1.1.0: FR-51 a FR-56 (L3 a L9) e FR-57 a FR-63 (patrimônio do técnico, pênalti interativo, ranking de seleções, torneio amistoso do usuário, multa, aposentadoria com sucessor e status de estrela).
- Story 17.4: reescrita e movida para experimental, depois do 1.0.0.
- L1 (vários técnicos humanos no mesmo save): não incluído; segue em aberto em `Docs/pendencias.md` §4.

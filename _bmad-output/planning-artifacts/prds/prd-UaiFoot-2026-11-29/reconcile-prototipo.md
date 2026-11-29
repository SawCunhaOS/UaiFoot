# Reconciliação — Protótipo navegável "Prancheta" × PRD

Fonte: `extract-prototipo.md` (protótipo `Docs/Prancheta — Protótipo da interface…html`). Comparado com `prd.md`, `addendum.md` e `.memlog.md`.

**Já tratado de forma deliberada (não é lacuna):** nome UaiFoot × "Prancheta" (§0); dados reais × nomes fictícios do protótipo (memlog + FR-21); telas ausentes no protótipo (novo jogo, propostas, salvar/carregar, config., fim de temporada, demissão) listadas em FR-18; Treinos, Contratações e Meu clube adiados para 0.2–0.4 (FR-18); tom "boleiro" com mineiridade leve (§7, memlog); desktop-first (NFR-6); tema claro além do escuro do protótipo (NFR-5); alternativa ao arrastar e soltar (FR-16).

## 1. Contradições entre o protótipo e o PRD

| # | O que o protótipo mostra | O que o PRD diz | Correção sugerida |
|---|---|---|---|
| C1 | Escudos e camisas **desenhados em CSS** a partir de cores/padrão do clube (lisa, listras, faixa, diagonal, meio) e iniciais; nenhuma imagem de marca. | §7 manda "seguir o protótipo: camisas/escudos desenhados", mas FR-21/FR-22 distribuem **escudos reais** (imagens). Não diz qual a UI exibe nem se o pack traz cores/padrão do uniforme. | Decidir em §7/FR-21: escudo real como imagem com fallback para o escudo gerado (usado também pela lista de exclusão do FR-23). Adicionar ao FR-22 o campo "cores e padrão do uniforme" por clube. |
| C2 | Juniores exibem **Potencial** (médio / alto / muito alto). | FR-15: "potencial oculto". | Ajustar FR-15: potencial exato oculto, exibido como faixa qualitativa (talvez com precisão ligada ao atributo Desenvolvimento do técnico). |
| C3 | Atributos do técnico em **escala 0–20** (ex.: Tática 15, Motivação 16 — soma 78). | FR-2: distribui **30 pontos** em 6 atributos, sem escala nem base. | Definir no FR-2 a escala (0–20) e o valor base de cada atributo antes dos 30 pontos. |
| C4 | Início do 0.1 mostra "Caixa R$ 18,4 mi · folha R$ 6,2 mi/mês"; Elenco mostra Salário, Contrato, Satisfação; Caixa de entrada traz propostas por jogador e pedido de aumento. | Finanças só no 0.2 (FR-26); contratos, propostas e satisfação só no 0.3 (FR-27–FR-30). | Dizer no FR-18 quais colunas/cards e tipos de item da Caixa existem no 0.1 (ex.: Caixa com metas, convites de seleção e convocações; colunas de finanças/contrato escondidas até o marco delas). |

## 2. Comportamentos e telas da partida e da tática sem FR

| # | Item do protótipo | Situação no PRD | Correção sugerida |
|---|---|---|---|
| P1 | Painel de **estatísticas da partida** (posse, finalizações, no alvo, escanteios, faltas, cartões). | Não aparece no FR-13 nem em outro FR. | Acrescentar ao FR-13. |
| P2 | **Adversário · provável escalação** (formação, força média, últimos jogos, XI) no pré-jogo. | Ausente. | Acrescentar ao FR-13 ou ao FR-16 (pré-jogo). |
| P3 | Filtro da narração "Completa / Só lances importantes". | Ausente (FR-13 só cita velocidade/pausa). | Acrescentar ao FR-13; ajuda o pilar "Rápido". |
| P4 | Jogador lesionado segue **"no sacrifício" (−40%)**. | FR-13 só fala em pausa na lesão; FR-12 não cobre. | Acrescentar ao FR-13 como opção na pausa de lesão. |
| P5 | Tática: **Marcação** (Leve/Pesada/Muito pesada) e **Concentrar ataques** (meio/equilibrado/laterais). | FR-16 cita só formação, postura, estilo, funções. | Citar os dois controles no FR-16 (ou dizer que "estilo" os engloba). |
| P6 | **Entrosamento**: formação nova sem treino tático perde entrosamento; treino tático aumenta. | Conceito não existe no PRD (nem FR-15 nem FR-25). | Definir entrosamento no glossário e no FR-25 (ou cortá-lo de vez). |
| P7 | **Seleção da rodada** (nota ≥ 8) e Craque do jogo valendo o dobro do **bicho** (prêmio por jogo). | FR-14 cita craque do jogo, mas não a seleção da rodada; "bicho" não aparece em FR-26. | Acrescentar a seleção da rodada ao FR-14; o bicho entra em FR-26 como despesa. |

## 3. Recursos visíveis sem FR ou sem marco

| # | Recurso | Situação | Correção sugerida |
|---|---|---|---|
| R1 | **Artilharia** por competição; zona da tabela colorida (Libertadores, acesso, rebaixamento etc.). | Implícito no FR-9, mas não está escrito em nenhum lugar. | Acrescentar ao FR-9 (marco 0.1): tabela com zonas e artilharia. |
| R2 | **Seleção do campeonato e prêmios** (Craque, Artilheiro, Goleiro menos vazado, Revelação, Técnico) na tela Competições. | Só no FR-34 (marco 1.0.0), mas a tela Competições está no 0.1. | Confirmar se é 1.0.0; se for, dizer no FR-18 que a aba fica oculta até lá. |
| R3 | **Troca de numeração de camisa**. | Nenhum FR. | Acrescentar ao FR-16 ou ao FR-15 (barato), ou registrar como não-objetivo. |
| R4 | **Aposentar jogador** por ação do técnico (32+), com promoção automática de júnior. | FR-24 só cobre aposentadoria natural. | Acrescentar ao FR-24/FR-25 ou cortar. |
| R5 | Lista de **Observados** (shortlist) e botão "Observar" nas fichas de jogador e clube. | FR-27/FR-28 não citam. | Acrescentar ao FR-28. |
| R6 | **Limite de estrangeiros por jogo (8)**. | Nenhum FR (talvez esteja no doc de regras). | Acrescentar ao FR-12 ou ao FR-27 como regra vinda do pack. |
| R7 | Elenco: **Vender agora** para um comprador, colocar à venda, disponibilizar para empréstimo. | FR-27 é genérico. | Citar no FR-27 as ações vindas do próprio elenco. |
| R8 | Amistosos com adversários estrangeiros e de Séries C/D, estimativa de público/renda e bloqueio por proximidade de datas. | FR-25 diz só "marcar amistosos". | Detalhar as regras no FR-25 (ou remeter ao doc de regras). |
| R9 | Painel Seleção: "**Observam você**" (outras seleções e a reputação que exigem). | FR-6 mostra só a seleção-alvo. | Acrescentar ao FR-6. |
| R10 | Treinos: plano por dia, intensidade da semana e painel **"Efeito previsto"** (condição, risco de lesão, ganhos). | FR-25 é genérico ("foco de treino"). | Acrescentar ao FR-25 o plano diário e a prévia do efeito. |
| R11 | Galeria de troféus do clube ("Com você no comando: …"). | FR-34 só fala em histórico do técnico. | Acrescentar ao FR-34 (histórico do clube) ou ao FR-31. |
| R12 | Média de estrelas da temporada influencia valor de mercado, convocação e evolução de jovens. | FR-14 só liga a nota à moral. | Remeter no FR-14 aos efeitos do doc de regras (FR-7, FR-24, FR-27). |

## 4. Intenções qualitativas e de acessibilidade

- **Tokens visuais:** o PRD (§7) cita a paleta de forma vaga. O protótipo traz cores definidas (#0F1512 / #17201B fundo, #4ADE80 acento, #F5B841 alerta, #F87171 rebaixamento, #93C5FD info). Sugestão: deixar os tokens para o `bmad-ux` (DESIGN.md) e dizer isso no §7.
- **Atalhos:** o protótipo usa 1–0 para as seções, Ctrl K, Esc e `?`. O FR-18 acrescenta "Espaço", que não está no protótipo. Isso é aceitável, mas convém definir a ação do Espaço (Avançar? Pausar a partida?).
- **Confirmações:** o protótipo tem diálogo genérico e toast/banner. O FR-18 cobre a confirmação, mas não fala do **toast/banner de avisos** nem da **dica de contexto no botão Avançar** ("Avanço pausado: N decisões…"). Acrescentar ao FR-8/FR-18.
- **Tooltips:** as características dos jogadores aparecem em tooltip. Para cumprir NFR-5 (teclado), o tooltip precisa abrir também com foco. Acrescentar ao NFR-5.
- **Cálculo da nota "transparente":** o FR-14 já cobre. Vale manter, porque é uma intenção forte do protótipo (regras visíveis na própria UI, inclusive as regras de substituição). Sugestão: transformar em princípio no §7: "as regras ficam visíveis na UI onde afetam a decisão".

## 5. Prioridade

1. C1 (escudos reais × desenhados, e cores do uniforme no pack): afeta o data-builder e a UI do 0.1.
2. C4 (o que aparece no 0.1 se finanças e mercado só chegam no 0.2/0.3): define o escopo real das telas do 0.1.
3. P1, P2, P5 e P6 (estatísticas, adversário provável, marcação/ataques, entrosamento): estão no núcleo do loop de jogo do 0.1.
4. C2 e C3 (potencial visível, escala dos atributos do técnico): ajustes simples de redação.
5. R1–R12: atribuir cada um a um FR/marco ou listar como não-objetivo.

# Reconciliação: "Sucessor do Brasfoot — Regras e Funcionalidades" × PRD

Fonte: `Docs/Sucessor do Brasfoot — Regras e Funcionalidades.md` (original lido por completo, 699 linhas).
Comparado com: `prd.md`, `addendum.md`, respeitando `.memlog.md`.
Critério: detalhe de regra (fórmulas, tabelas de regulamento, pontos de nota, pesos de confiança) é delegado ao doc de referência e **não** é apontado. Só aparecem capacidades/funcionalidades ou intenções qualitativas que o PRD deixa cair sem dizer.

## 1. Lacunas reais (por impacto)

### G1. Recursos "paridade Brasfoot" sumiram sem virar FR nem não-objetivo
A seção "Recursos do Brasfoot adicionados ao sucessor" e "Finanças" listam funcionalidades que não aparecem em nenhum FR nem em §9:
- **Juniores de outros clubes** (contratar jovens da base alheia com compensação de formação).
- **Numeração de camisa** (técnico define; jogador pede número e fica insatisfeito).
- **Torneios amistosos** de pré-temporada/verão (renda e ritmo de jogo).
- **Ex-jogadores viram técnicos da IA** (renova o mundo de técnicos — sustenta o pilar "Infinito").
- **Premiações de jogadores**: prêmio de artilharia ao clube, seleção da rodada (nota ≥ 8), craque/seleção do campeonato. FR-34 cobre só Bola de Ouro e prêmios de técnico; FR-14 omite "seleção da rodada" e "dobro do bicho".
- **Estrutura evolutiva de CT e categoria de base** (obras que levam meses) — FR-31 cobre só estádio.
- **Orçamento de transferências e teto salarial definidos pela diretoria** a cada temporada — ausente de FR-26/FR-27.
- **Aluguel do estádio** fora de datas de jogo — ausente de FR-31.

**Correção sugerida:** encaixar cada item no FR do marco correspondente (juniores/numeração → FR-27/FR-30 no 0.3; amistosos/CT/base → FR-25/FR-31; ex-jogadores técnicos → FR-24; premiações → FR-14/FR-34; orçamento da diretoria → FR-26) ou listá-los explicitamente em §9 se forem cortados.

### G2. Carreira do técnico: contrato e troca de clube incompletos
O PRD (FR-3, FR-4, FR-6) cobre propostas iniciais e demissão, mas deixa cair:
- **Técnico empregado recebendo propostas** durante e no fim da temporada; sair no meio reduz "reputação de fidelidade" e pode exigir multa; clube atual negocia a multa.
- **Pedir demissão** (pagando multa, salvo cláusula de saída) e **renovação** proposta pela diretoria / pedido de aumento.
- **Autonomia negociável** (comissão técnica, poder sobre contratações) e **negociar orçamento** na proposta.
- **Cláusula de exclusividade** (clubes que recusam técnico de seleção ou pagam menos).
- **Demissão independente** clube × seleção e **reação da diretoria/torcida ao convocar do próprio clube**; seleção prefere técnicos do próprio país; troca de seleção ao longo da carreira.
- **Perfil da diretoria** (paciente/exigente/política) e **protesto da torcida** (< 30) como mecanismos.
- **"Dança das cadeiras"** dos técnicos da IA no feed (implícito na Visão, sem FR).
- Texto de **apresentação** na ficha (FR-2 não cita).

**Correção sugerida:** ampliar FR-3 (propostas também com o técnico empregado, multa/fidelidade, exclusividade), FR-4 (perfil da diretoria, pressão da torcida, renovação, pedido de demissão) e FR-6 (contratos independentes, reação à convocação do próprio clube), todos no 0.1.

### G3. Princípios de UX da fonte omitidos em FR-18/FR-19
- **Qualquer nome clicável abre a ficha** (jogador, clube, técnico, competição) + **botão voltar e histórico de navegação** — PRD só tem "ficha de jogador em gaveta".
- **Tutorial opcional** e **dicas de atributo ao passar o mouse**.
- **Estados**: progresso em todo carregamento longo; listas vazias explicam o porquê.
- **Tabelas e listas**: colunas escolhíveis, filtros salvos, lista de observados, **comparar 2–3 jogadores lado a lado**.
- **Ticker do feed no rodapé** durante o avanço.
- Telas **Mercado** (busca, observados, negociações em andamento) e **Central de contratos** (vencimentos, multas, bônus) — FR-18 cita só "Contratações" em marcos seguintes; **Finanças** e **Clube (diretoria, patrocínio)** não aparecem como telas.
- Metas de patrocínio no painel inicial (ex.: "G5 rende R$ 4 mi").

**Correção sugerida:** acrescentar a FR-18 um bloco de princípios de navegação/estados (0.1) e listar as telas de 0.3/0.4 (Mercado, Central de contratos, Clube/Finanças/Patrocínio).

### G4. Tática: funções por jogador e instruções individuais caíram
A fonte coloca no MVP: função por jogador além da posição (zagueiro construtor, volante marcador, meia armador, centroavante pivô) e instruções individuais (subir ao ataque, ficar na defesa, marcar adversário específico); só "com/sem bola" é pós-MVP. FR-16 traz apenas funções-chave (capitão, cobradores). Também falta o **encaixe formação × formação** como capacidade (regra em si pode ficar delegada).

**Correção sugerida:** incluir em FR-16 "função tática por jogador e instruções individuais"; ou movê-las explicitamente para depois do 1.0.0 junto com com/sem bola.

### G5. Tamanho mínimo de janela divergente
Fonte: janela mínima **1366×768**. PRD NFR-6: `[ASSUMPTION]` **1280 px**. A suposição contradiz a fonte sem justificativa.

**Correção sugerida:** adotar 1366×768 em NFR-6 e remover a suposição, ou registrar a mudança no `.memlog.md` se 1280 px for deliberado (ex.: navegador).

### Menores (registrar, baixa prioridade)
- "Jogo da vida" (bônus de moral do pequeno contra grande) e fatores que aumentam zebra: FR-11 só cita "fatores do dia" — aceitável como delegado, mas vale citar "jogo da vida" por ser intenção de design.
- Árbitro com nota e escala por competição; técnico pode levar cartão e cumprir suspensão (auxiliar assume) — não mencionado em FR-12.
- Escudo/uniformes gerados a partir das cores do clube: com pack real, ainda é necessário como fallback para clubes da lista de exclusão (FR-23) e regens/estrangeiros gerados.
- Satisfação: líderes espalham/seguram insatisfação; elenco contra o técnico (< 30) afeta diretoria — FR-30 resume bem, mas sem o vínculo com FR-4.
- Tarefa de dados: listas de nomes por nacionalidade (necessárias já no 0.1 por FR-7) não estão nas pendências do addendum.

## 2. Conflitos intencionais (decisões do `.memlog.md`) — confirmar atualização do doc-fonte

| Fonte diz | PRD/memlog decide |
| --- | --- |
| MVP só em CLI; interface Tauri + React é a fase 4 | UI jogável (web + desktop) já no 0.1 |
| Só Windows e Linux (Tauri) | Navegador + Windows/Linux + CLI; macOS via navegador |
| Packs reais fora do Git; repositório só com pack fictício; data-builder é a fase 7 | Pack real distribuído desde o 0.1; data-builder no processo de release; lista de exclusão |
| Escudo gerado pelo pack a partir das cores | Escudos reais distribuídos |
| Fases 1–7 (Mundo vivo, Mercado, UI, Internacionais, Carreira/editor, data-builder) | Marcos 0.1–0.5 + 1.0.0 (ordem e conteúdo diferentes; seleções no 0.1) |
| Demissão pondera finanças desde o início | 0.1 só desempenho; finanças no 0.2 |
| "Sucessor do Brasfoot", "como no Brasfoot", tabela comparativa | Brasfoot só inspiração de gênero; "sucessor" não usado |
| Codinome Prancheta; "nome definitivo" como tarefa aberta | Nome UaiFoot (tarefa fechada) |
| Ano-base dos regulamentos 2026 + mudanças de 2027 | Pack/seed 2027 (consistente, mas o doc ainda fala em formatos 2026 nas tarefas de dados) |

Recomendação: atualizar o cabeçalho e as seções "Visão geral", "Mundo, dados e aleatoriedade" (bullet do data-builder), "Escopo: MVP e fases seguintes" e "Comparação com o Brasfoot" do doc-fonte, ou adicionar nele uma nota "substituído pelo PRD em escopo, plataformas e dados".

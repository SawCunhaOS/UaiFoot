# Extração — Protótipo navegável "Prancheta" (UI)

Fonte: `Docs/Prancheta — Protótipo da interface – Prancheta — app (protótipo navegável).html` (~446 KB).
Método: o arquivo é um bundle; o HTML real fica num `<script type="__bundler/template">` (JSON-string) com marcação de template (`{{...}}`, `sc-if`) + um script de app (~117 KB) que gera dados de exemplo com seed fixo (mulberry32). Fontes base64 (Inter, Space Grotesk) e CSS foram ignorados. Textos estáticos foram lidos da marcação; listas/regras/dados vieram de constantes JS (`NAV`, `INBOX`, `SQUAD`, `STAR_RULES`, `SUB_RULES`, `TALK`, `FORMS`, `COMPS`, etc.).
Observação: tudo abaixo é o que o protótipo mostra; muitos números são dados fictícios gerados. Onde há interpretação, está marcado como **(inferência)**.

## 1. Contexto do save mostrado

- Título da página: "Prancheta — protótipo"; marca no topo da sidebar: "Prancheta". **O nome "UaiFoot" não aparece no arquivo.**
- Clube do usuário: **Serrano FC (MG)**, Série A, temporada **2027**, Estádio da Serra (33.600 lugares). Camisa verde (#15803D) listrada com branco.
- Tempo atual: Qua, 4 ago 2027 → jogo no Sáb, 7 ago, 16h, vs **Real Litoral (SP)**, Série A 18ª rodada.
- Técnico = "Você", 38 anos, MG, ex-volante (Série B), Licença CBF A, estilo "posse".
- **Não existe tela de novo jogo / escolha de clube / salvar-carregar** no protótipo — ele começa num save em andamento (incerteza: pode ter ficado de fora do escopo do protótipo).

## 2. Navegação

Layout de app desktop: **sidebar à esquerda** com grupos, **barra superior** com clube/temporada, data atual, "Próximo compromisso", **busca global (Ctrl K)**, botão de ajuda "?" (atalhos) e botão **"Avançar"** (com dica de contexto). Banner/toast de avisos.

Sidebar (`NAV`, grupos em `NAV_HEAD`), atalhos de teclado 1–0 para os 10 primeiros:

| Grupo | Itens |
|---|---|
| Principal | Início · Caixa de entrada (badge de pendências) · Calendário |
| Time | Elenco · Treinos · Tática · Partidas |
| Mundo | Competições · Clubes · Técnicos · Contratações |
| Gestão | Meu clube · Seleção · Carreira |

Atalhos listados: Ctrl K (busca global), números (seções do menu em ordem), Esc (fechar janela/ficha/busca/aviso), "?" (mostrar/esconder a lista).
Busca global retorna clubes, jogadores e técnicos (tipo + nome + subtítulo) e abre a ficha correspondente.
Fichas modais/overlays: **ficha de jogador** (de qualquer clube), troca de número de camisa, menu "Ações" do jogador, diálogo de confirmação genérico.

## 3. Telas

### Início (dashboard)
- **Próximo jogo**: "Serrano FC x Real Litoral · Sáb, 7 ago · 16h · Estádio da Serra · Série A, 18ª rodada"; botões "Ajustar tática" e "Rodada ao vivo".
- **Confiança**: Diretoria 48 · alerta; Torcida 71 · boa; meta "4 pontos nos próximos 3 jogos".
- **Sua posição**: posição/linha na tabela; "Caixa R$ 18,4 mi · folha R$ 6,2 mi/mês".
- **Feed do mundo** com tags: MERCADO, RUMOR, TÉCNICO (demissão), COPA, SÉRIE D (acessos), LESÃO.
- **Série A · topo** (mini-tabela 6 clubes) + "Ver todas as competições".

### Caixa de entrada
Mensagens com tag, título, prazo, corpo, botões de ação e resultado após decidir; contagem de pendentes. Exemplos:
- PROPOSTA (urgente, 2 dias): Atlético Planalto oferece R$ 14 mi por Davi Moura — Aceitar / Contraproposta R$ 18 mi / Recusar.
- ELENCO (urgente, 5 dias): Lucas Peixoto pede aumento (R$ 260 mil → 380 mil; satisfação 41) — Aceitar / Prometer titularidade em 5 jogos / Recusar.
- DIRETORIA: alerta de meta — Ciente.
- **Decisões urgentes bloqueiam o "Avançar"** ("Avanço pausado: há N decisão(ões) que interrompem o tempo").

### Calendário
Grade mensal (Dom–Sáb), filtros "Meu clube / Todas as competições", legenda: Série A, Copa do Brasil, Amistoso, Outras competições, Data FIFA e prazos. Clicar num dia mostra jogos; **marcar amistoso** (adversário entre clubes das Séries C/D e estrangeiros, Em casa/Fora, estimativa de público/renda ou cota) com bloqueios (data passada/hoje; mínimo 2 dias de outro jogo); cancelar amistoso. Lista "Próximos compromissos" (ex.: Copa do Brasil oitavas volta, quartas "se classificar", Data FIFA "Série A parada até 14/9 · convocações", fechamento da janela, prazo da meta da diretoria, rodada de meio de semana).

### Elenco
- Abas **Profissionais / Juniores**; filtro posição (Todos, GOL, DEF, MEI, ATA); ordenar por Número, Força, Idade, Condição, Satisfação; resumo do elenco.
- Colunas: Nº (clicável p/ trocar numeração), Pos, Jogador (+ C de capitão, traços), Caract. (2 melhores habilidades, tooltip), Idade, Força, Média ★, Condição (%, barra), Moral, Situação, Contrato (alerta de vencimento), Salário.
- Botão "Ações" por jogador: Renovar contrato (até dez/2029, +15%), Disponibilizar/Tirar de empréstimo, Colocar/Tirar à venda, Vender agora por X (comprador), Aposentar (32+; um júnior da mesma posição sobe).
- Juniores: Pos, Jogador, Caract., Idade, Força, **Potencial** (médio/alto/muito alto), botão "Promover"; juniores podem jogar amistosos; novos chegam na próxima temporada.

### Treinos
"Semana de 2 a 8 de agosto · jogo no sábado". Intensidade da semana (Leve/Normal/Forte); plano por dia com opções **Físico, Tático, Técnico, Bolas paradas, Recuperação, Folga** (dia de jogo fixo). Painel "Efeito previsto para sábado": condição média do time %, risco de lesão %, ganhos (Resistência, Entrosamento, Técnica, Bolas paradas, Moral) e avisos (físico na véspera; sem tático = formação nova perde entrosamento; intensidade forte + time desgastado = risco de lesão). **Treino individual** (ex.: jovem com ganho rápido pela idade; recuperação física de jogador dúvida).

### Tática
Campo com drag-and-drop (alternativa sem mouse: clicar origem/destino); suspensos/lesionados não podem ser escalados; jogador fora de posição = "improvisado −25%" (há posições secundárias por jogador). Painéis: **Formação e estilo** (4-3-3, 4-4-2, 3-5-2; Força do time), **Postura** (Retranca, Defensiva, Equilibrada, Ofensiva, Tudo ao ataque), **Marcação** (Leve, Pesada, Muito pesada — com trade-offs descritos), **Concentrar ataques** (Pelo meio, Equilibrado, Pelas laterais — ~70%), **Capitão e cobradores** (ordem de pênalti ↑↓, C, FAL, ESC), **Jogador selecionado** (ficha resumida com atributos), **Banco e reservas**.

### Partidas (jogo ao vivo)
- Placar com escudos, minuto, fase (Aguardando o apito / 1º tempo / Intervalo / 2º tempo), barra de progresso; botões Iniciar/Pausar, **velocidade 1×/2×/4×**, "Substituições e tática", "Pular para o resultado", "Reiniciar", "← Sair".
- **Narração** em texto (filtro "Completa / Só lances importantes"), com badges por evento: gol, chute, desarme, escanteio, falta, cartão, impedimento, pênalti, **VAR (gol anulado)**, lesão, substituição, apito.
- **Estatísticas**: Posse de bola, Finalizações, No alvo, Escanteios, Faltas, Cartões.
- **Notas da partida (estrelas)** por jogador com detalhamento clicável de como a nota foi calculada; Craque do jogo (dobro do bicho + moral). Regras de estrelas exibidas na UI (base 5,5 ajustada pela força; gol +1,5; assistência +1,0; defesa +0,5; gol sofrido −0,5/−0,25; erros; vitória ±0,5; cansaço; 0,5–10 em meias estrelas; s/n se <15 min sem participar; nota ≥8 → seleção da rodada; ≤4 → moral cai; média da temporada define craque/seleção do campeonato, valor de mercado, convocações, evolução de jovens).
- **Outros jogos da rodada** (placares paralelos).
- Modo campo (substituições): arrastar reserva sobre titular; banco com condição % e força; **regras de substituição** exibidas (5 trocas, 3 paradas, intervalo não conta, +1/+1 na prorrogação, quem sai não volta, regra IFAB 2026/27 de saída em 10 s, lesionado sem trocas = time com 10); jogador lesionado pode seguir "no sacrifício" (−40%).
- **Intervalo**: resumo, mudar formação/postura, **preleção no vestiário** (Elogiar, Cobrar mais intensidade, Pedir calma — com efeitos e reação de jogador insatisfeito).
- **Adversário · provável escalação** (formação, força média, últimos jogos, XI com força).

### Competições
Abas: Série A, Série B, Série C, Série D, Copa do Brasil, Copa do Nordeste, Copa Sul-Sudeste, Copa Verde, Supercopa, Estaduais. Info da competição (ex.: Copa do Brasil "128 clubes · Série A entra na 5ª fase · empate vai aos pênaltis · final única em 5 de dezembro").
- Tabela: #, Clube, P, J, V, E, D, GP, SG, **Zona** (Série A: Libertadores 1–4, Pré-Libertadores 5, Sul-Americana até 13, Rebaixamento 17+; Série B: Acesso 1–2, Playoff 3–6, Rebaixamento; Série C: Quadrangular 1–8, Rebaixamento 23+; Série D: 16 grupos de 6 + mata-mata).
- Artilharia, Última rodada, **Seleção do campeonato** (2027 parcial / 2026 final, campo com camisas e média ★) + **Prêmios** (Craque, Artilheiro, Goleiro menos vazado, Revelação até 21, Técnico do campeonato); grupos, mata-mata, fases, cards de resumo (campeão/vice/placar).
- **Estaduais**: tabela por UF (27 UFs) — Campeão, Vice, Final, Clubes.

### Clubes
Abas por divisão (Série A–D, Todas), busca, contagem. Colunas: Clube, Divisão, UF, Técnico, Estádio, Força média, Reputação. Ficha do clube: fatos (técnico, estádio/capacidade, posição...), elenco (Nº, Pos, Jogador, Idade, Força, Valor, Contrato, botão Observar), Últimos jogos. Total gerado: 20 (A) + 20 (B) + 24 (C) + 96 (D) = 160 clubes nacionais + estrangeiros só como adversários.

### Técnicos
"Técnicos · ranking nacional": #, Técnico, Clube, Idade, Estilo (posse, contra-ataque, pressão alta, equilibrado, defensivo), Nota, Pontos. Ficha: idade, estilo, ranking, nota, títulos, reputação, **Carreira** (histórico de clubes).

### Contratações
"Janela aberta até 11 set · orçamento R$ 9 mi · estrangeiros por jogo: 8 · empréstimos". Abas **Busca / Observados (n) / Propostas (n)**; filtros: Compra/Empréstimo, posição, idade (até 21/25/29), força (60+…75+), valor (até R$ 2/5/10 mi), divisão (Todas, A–D, **Livres** = sem clube). Colunas: Pos, Jogador, Idade, Força, Clube, Valor, Contrato, Situação, Observar, **Propor** ("Resposta em até 3 dias").

### Meu clube
- **Estádio da Serra · ingressos**: setores Arquibancada (24.000), Cadeiras (9.000), Camarotes (600) com preço ajustável (−/+), ocupação, público projetado, renda por jogo; **Ampliar estádio** (R$ 6 mi, 90 dias, +2.000 lugares).
- **Patrocinadores · metas e bônus**: Atlas Seguros · master (R$ 1,2 mi/mês; +R$ 4 mi se G5), Norte Têxtil · material esportivo (R$ 9 mi/ano + 8% vendas; +R$ 2 mi se quartas da Copa do Brasil), Serra Energia · naming rights (R$ 6 mi/ano; +R$ 1 mi se média de público > 25 mil), com progresso atual.
- **Galeria de troféus**: Campeonato Brasileiro (1987, 1999), **Campeonato Mineiro** (último em 2019); "Com você no comando: nenhum título ainda."

### Seleção
"Seleção-alvo: Brasil — Sua reputação 61 de 85 exigidos. Cargo ocupado até a Copa América 2028. Observam você: Paraguai (exige 55), Bolívia (exige 48)." → treinador pode almejar seleções nacionais por reputação.

### Carreira
Ficha do técnico; **Atributos do técnico** (escala 0–20): Tática 15, Leitura de jogo 13, Motivação 16, Gestão de elenco 11, Desenvolvimento 14, Negociação 9. Contrato e avaliação: nota da temporada 7,2 (esperado 6,5), salário R$ 420 mil/mês até dez/2028, multa rescisória R$ 5 mi (nos dois sentidos), posição no ranking de técnicos.

### Ficha de jogador (overlay)
Camisa+número, bandeira/nacionalidade, nome, posição, idade, características, força, clube/divisão; fatos: média de estrelas (jogos), valor de mercado, contrato, salário (ou estimado), satisfação; atributos; botões Observar / Fazer proposta / Oferecer contrato (livre). Para jogador próprio: "Renovação e negociação salarial ficam na Caixa de entrada."

## 4. Fluxos implícitos

1. **Loop diário/semanal**: Início → resolver Caixa de entrada (urgentes bloqueiam) → ajustar Treinos/Tática → **Avançar** dia a dia (Qua→Qui→Sex→Sáb) → no dia de jogo o Avançar leva a Partidas.
2. **Dia de jogo**: pré-jogo (escalação, adversário provável, cobradores) → Iniciar → narração/estatísticas, velocidade, pausas para substituições (até 3 paradas) → Intervalo (preleção, postura, trocas) → 2º tempo → notas/estrelas, craque, outros jogos.
3. **Mercado**: buscar/filtrar → Observar → Propor (compra/empréstimo; resposta em 3 dias) → resposta chega na Caixa; vender/emprestar do próprio elenco via Ações ou propostas recebidas.
4. **Gestão de elenco**: renovar contrato, pedido de aumento, satisfação/moral, aposentadoria → promoção de júnior.
5. **Carreira do técnico**: metas da diretoria (confiança), ranking nacional, reputação → convites de seleções; contrato com multa.
6. **Novo jogo → escolher clube**: **não aparece no protótipo** (lacuna).

## 5. Campos de dados exibidos

- **Jogador**: nº camisa, posição (GOL, LD, ZAG, LE, VOL, MC, MEI, PD, PE, CA; secundárias ALA, MD, ME), nome, nacionalidade, idade, **Força** (overall), características (2 de: Colocação, Saída do gol, Reflexo, Defesa de pênalti, Desarme, Marcação, Cabeceio, Velocidade, Cruzamento, Passe, Armação, Drible, Resistência, Finalização), traços (cabeceador, líder, veloz, marcador, armador, cobrador de falta, driblador, finalizador, regen da base, promessa, quer jogar mais), média ★ e jogos, condição %, moral (Ótima/Boa/Normal/Baixa), satisfação, situação (suspenso, lesionado N dias, dúvida, pendurado, à venda, para empréstimo), contrato (mês/ano), salário, valor de mercado, potencial (juniores).
- **Clube**: nome, UF, divisão, técnico, estádio/capacidade, força média, reputação, uniforme (cores/padrão: lisa, listras, faixa, diagonal, meio) e escudo gerado com iniciais.
- **Finanças**: caixa, folha mensal, orçamento de transferências, preços/ocupação/renda por setor, patrocínios fixos + bônus, custo de obra, bicho (prêmio por jogo), multa rescisória, cota de amistoso.
- **Tabelas**: P, J, V, E, D, GP, SG, zona; artilharia; seleção da rodada/campeonato; estaduais por UF.
- **Técnico**: idade, estilo, nota, pontos de ranking, títulos, reputação, 6 atributos.

## 6. Identidade visual e tom

- **Tema escuro esverdeado** (cores mais frequentes): fundos #0F1512 / #17201B / #1E2A23, bordas #2A3830 / #22302A, texto #E8EFEA, secundário #9FB0A5, **acento verde-gramado #4ADE80**, âmbar #F5B841 (alertas), vermelho #F87171 (rebaixamento/erros), azul #93C5FD (Sul-Americana/info).
- Tipografia: **Inter** (texto) + **Space Grotesk** (números, títulos, números de camisa).
- Pílulas/abas como componente básico de filtro; barras de progresso; camisas e escudos desenhados em CSS (sem imagens de marcas reais); bandeiras em CSS.
- Linguagem: pt-BR coloquial de futebol brasileiro ("bicho", "pendurado", "preleção", "retranca", "craque do jogo", "regen da base", "no sacrifício").
- **Sabor regional mineiro**: sutil — clube do usuário é de MG ("Serrano", "Estádio da Serra", "Serra Energia"), técnico é de MG, troféu de Campeonato Mineiro, rival Ferroviário do Vale (MG). Não há expressões mineiras ("uai", "trem") no texto (incerteza: pode ser intencional para o protótipo).
- Nomes fictícios para clubes/jogadores/patrocinadores (sem licenças); estrutura real do futebol brasileiro (Séries A–D, Copa do Brasil, copas regionais, estaduais, CBF, Libertadores/Sul-Americana, Data FIFA, IFAB).

## 7. Form factor

- Canvas de preview **1440×1000**, sem `@media` queries; grids `auto-fit/minmax` e `min-width:1040px` em algum contêiner → **desktop-first** (inferência: não foi pensado para mobile).
- Forte apoio a **teclado** (atalhos numéricos, Ctrl K, Esc, ?) e alternativas a drag-and-drop ("Sem mouse: clique...") → preocupação explícita com acessibilidade.

## 8. Recursos visíveis além do núcleo

- Sistema de **notas por estrelas transparente** (detalhamento do cálculo por jogador).
- **VAR** na narração (gol anulado); regra IFAB 2026/27; lesionado jogando no sacrifício.
- Preleção no intervalo com reação individual de jogador.
- **Troca de numeração de camisa** (troca entre jogadores).
- Agendamento de **amistosos** (inclusive internacionais) com estimativa de renda.
- **Ampliação de estádio** e precificação por setor; patrocinadores com metas.
- **Seleções nacionais** como carreira do técnico; **ranking nacional de técnicos** e fichas de outros técnicos.
- Seleção do campeonato, prêmios individuais, galeria de troféus.
- Juniores/base com promoção e aposentadoria acoplada.
- Feed de notícias do mundo (rumores, demissões).
- Limite de estrangeiros por jogo (8).
- Simulação completa das 4 divisões, copas regionais e 27 estaduais.

## 9. Incertezas / lacunas

- Sem telas de: novo jogo, escolha de clube, criação de técnico, salvar/carregar, opções/configurações, fim de temporada/transição, demissão.
- Valores e dados são gerados (seed fixo); comportamento de simulação é roteirizado (eventos fixos em minutos 27, 33, 38, 45, 52... no jogo exibido) — não indica motor real.
- Só 3 formações e 4 dias navegáveis (Qua–Sáb) — escopo de protótipo.

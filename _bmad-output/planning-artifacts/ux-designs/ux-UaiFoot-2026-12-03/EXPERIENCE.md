---
name: UaiFoot
status: final
updated: 2026-12-03
sources:
  - Docs/prototipo-final-uaifoot.html
  - _bmad-output/planning-artifacts/epics.md  # FR-18, NFR-5..7, UX-DR1..52
  - Docs/Sucessor do Brasfoot — Regras e Funcionalidades.md
---

# EXPERIENCE.md: comportamento e regras da interface

Aparência está em [DESIGN.md](DESIGN.md). O celular entra no marco 0.1 pela story 8.0 (decisão de 2026-12-03). Mockup: [mockups/inicio.html](mockups/inicio.html); este documento vence o mockup.

## Foundation

Um único front (React) sobre o mesmo `GameClient`, com três alvos: web no desktop, app desktop (Tauri 2) e **web no celular**. Jogo offline, em pt-BR, com linguagem de boleiro sem regionalismo.

> **Escopo:** o celular está em FR-50, NFR-6, AD-28 e UX-DR53–60 (atualizados em 2026-12-03).

## Regras de paridade

1. Toda tela e toda ação existem nos três alvos. O que muda é o arranjo, nunca a capacidade.
2. O app funciona recém-instalado, sem variável de ambiente nem pasta preparada à mão. O pack de exemplo vem junto.
3. Diferenças permitidas: threads e pasta de saves (só desktop); aviso de armazenamento em risco e de nova versão (só web); relatório de bug por download (web) ou pasta (desktop).
4. Nada depende de teclado, hover ou arrastar. Cada um tem equivalente por toque e por clique.
5. Uma story de tela só fecha depois de verificada em: Chrome 1366×768, binário desktop e Chrome em 360×800.

## Uso rápido

- A ação principal da tela aparece sem rolar e não muda de lugar.
- Decisão pendente leva à Caixa em um toque.
- Animação nunca atrasa a interação: no máximo 200 ms.
- Texto de ajuda fica curto; detalhe sob demanda.
- Trocar de clube troca o tema na hora, sem configuração.
- O cabeçalho de uma tela não repete atalhos que já estão no menu.

## Information Architecture

| Grupo | Telas | Entrega |
|---|---|---|
| Entrada | Tela inicial, Novo jogo (4 passos), Propostas, Carregar, Sobre | 0.1 |
| Principal | Início, Caixa de entrada, Calendário | 0.1 |
| Time | Elenco, ficha do jogador (gaveta), Tática, Partidas (pré-jogo, ao vivo, pós-jogo) | 0.1 |
| Mundo | Competições, Clubes, Técnicos, busca global | 0.1 |
| Gestão | Seleção, Carreira, Configurações, Saves, Fim de temporada, Demissão | 0.1 |
| Futuro | Treinos e Base (0.2), Contratações (0.3), Meu clube (0.4), Editor (1.0) | oculto até lá |

Seção sem tela pronta não aparece no menu.

### Navegação no celular

- Barra inferior: Início · Caixa (com badge) · Elenco · Calendário · Mais.
- "Mais" abre uma folha com as demais seções, em grupos.
- Topo compacto de uma linha: clube, data, busca e menu.
- **Avançar** fica fixo acima da barra inferior, em largura total, com o menu "dia a dia / até o próximo jogo".
- Tela de partida: tela cheia, sem barra inferior, com saída visível.
- O botão voltar do aparelho fecha folha, diálogo ou gaveta antes de trocar de tela.

## Voice and Tone

| Use | Evite |
|---|---|
| "Avanço pausado: há 1 decisão urgente" | "Ação bloqueada" |
| "Recusada ao assinar com outro clube" | "Prazo vencido" antes do prazo |
| Um texto específico por tipo de evento | "Aconteceu algo no mundo da bola." |
| "Em breve" quando algo ainda não existe | termos internos como "motor da carreira" |

## Component Patterns

Aparência de cada um em [DESIGN.md](DESIGN.md#components).

| Componente | Comportamento |
|---|---|
| Botão | um primário por tela, visível sem rolar; desabilitado mostra o motivo |
| Card | o card inteiro não é clicável quando contém botões |
| Barra lateral | só mostra seções prontas; badge de pendências na Caixa |
| Barra inferior | Início, Caixa, Elenco, Calendário, Mais; tocar no item ativo volta ao topo |
| Barra superior | próximo compromisso abre o pré-jogo ou o calendário |
| Avançar | menu "dia a dia / até o próximo jogo"; bloqueado leva à Caixa; no dia do jogo vira "Jogar" |
| Card da Caixa | ações diretas; resolvido mostra o resultado e o motivo correto |
| Abas | padrão ARIA tabs; lembram a escolha na sessão |
| Diálogo | obrigatório em ação irreversível, com valores e consequência; devolve o foco |
| Gaveta | abre de qualquer nome de jogador; fecha com Esc, voltar ou gesto de fechar |
| Aviso | não cobre o Avançar; erro não some sozinho |
| Grupo de campos | opções avançadas começam recolhidas |
| Checkbox e rádio | o rótulo inteiro é área de toque |
| Controle de atributo | − e + respeitam 1–20 e os 30 pontos; dica do atributo por toque ou foco |
| Card de proposta | Aceitar abre Diálogo; no celular empilha |
| Tabela de dados | ordenação e filtros; no celular, filtros em folha e toque abre a Gaveta |
| Medidor | valor anunciado a leitor de tela |
| Campo tático | toque na origem e depois no destino; arrastar é opcional |
| Calendário | no celular, próximos compromissos vêm primeiro |
| Esqueleto de carregamento | só se a espera passar de 200 ms |
| Todo nome (jogador, clube, técnico, competição) | link com deep link e voltar |

## Regras de jogo que a interface deve mostrar

As regras completas estão em `Docs/Sucessor do Brasfoot — Regras e Funcionalidades.md`; aqui está só o que a tela precisa deixar claro.

| Regra | O que a tela mostra |
|---|---|
| Ficha do técnico: 30 pontos, atributos de 1 a 20 | pontos restantes, limites e reputação prevista |
| A mesma seed gera o mesmo mundo | seed visível, copiável e sorteável |
| Chegam de 3 a 5 propostas, com prazo | comparação lado a lado, prazo e estado "aguardar próxima leva" |
| Decisão urgente pausa o avanço | motivo, contagem e link para a Caixa |
| Prazo vencido é resolvido pelo auxiliar | o que foi decidido, e só quando o prazo realmente venceu |
| Confiança da diretoria e da torcida | número, rótulo e meta |
| Suspenso e lesionado não jogam; improviso reduz rendimento | bloqueio na escalação e penalidade escrita |
| Substituições têm limite de trocas e paradas | contadores visíveis durante a partida |
| Nota do jogador de 0,5 a 10 ("s/n" sem jogo) | estrelas, número e cálculo expansível |
| Opções fixas do save não mudam | seção somente leitura, separada das ajustáveis |

## State Patterns

| Tela | Carregando | Vazio | Erro / bloqueio |
|---|---|---|---|
| Tela inicial | esqueleto | sem save: só "Novo jogo" e "Carregar" | save incompatível: explica a versão |
| Novo jogo | progresso na criação | — | pack ausente: diz como resolver, sem perder dados |
| Propostas | esqueleto | "Aguardando a próxima leva" + avançar | falha ao responder: tentar de novo |
| Início | esqueleto | sem jogo marcado: próximo marco | avanço pausado: motivo e link |
| Caixa | esqueleto | "Nenhuma decisão pendente" | prazo vencido: só quando venceu |
| Calendário, Elenco | esqueleto | filtro sem resultado: limpar filtro | relatório de erro |
| Partida | progresso | sem jogo hoje: próximo | lesão sem troca: segue com 10 |
| Saves, Configurações | esqueleto | sem slots: criar o primeiro | armazenamento em risco (web): exportar |

## Interaction Primitives

- Teclado: Espaço avança, Esc fecha ou volta, Ctrl+K busca, 1–0 navegam, `?` lista os atalhos.
- Toque: alvos de pelo menos 44×44 px no celular; no desktop, 36 px, e 44 px nos controles principais.
- Toda ação comum a no máximo 2 cliques ou toques do Início.

## Accessibility Floor

Todo campo tem nome acessível, toda área rolável recebe foco por teclado e a verificação automática (axe, WCAG 2 A e AA) passa sem violações nos dois temas.

Contraste AA nos dois temas; foco visível; traps e retorno de foco em overlays; nada só por cor; escala de fonte sem quebrar o layout; zoom do navegador liberado; respeito a `safe-area-inset` e a movimento reduzido.

## Responsive & Platform

A verificação cobre todo estado alcançável, não só as telas do menu: abas, assistente, editor, fichas, diálogos, pré-jogo, ao vivo, trocas, intervalo, pênaltis e fim de jogo.

| Alvo | Verificação mínima |
|---|---|
| Web desktop | 1366×768 e HiDPI |
| Desktop Tauri | janela 1366×768 (mínima atual); WebKitGTK e WebView2 |
| Celular | 360×800, 390×844, 844×390 (paisagem), 768×1024 |

Critério automatizado: nenhum elemento interativo fora da área visível nem cortado (medir os retângulos, não só `scrollWidth`), e screenshot comparado por tela.

## Key Flows

Rafa é o protagonista das jornadas do PRD §2.3.

**UJ-1. Começa do zero (celular).** 1. Abre o site e toca Novo jogo. 2. Seed e ficha. 3. Opções recolhidas. 4. Compara os cards de proposta. 5. Confirma no diálogo. **Clímax:** Início com clube e próximo jogo sem rolar. **Falha:** recusa todas → "Aguardando a próxima leva".

**UJ-2. Joga uma semana.** 1. Resolve a Caixa. 2. Ajusta o campo tático. 3. Avançar até o jogo. 4. Rodada ao vivo e preleção. 5. Pós-jogo. **Clímax:** nota com o cálculo aberto. **Falha:** lesão sem trocas → segue com 10.

**UJ-3. Sobrevive à diretoria.** 1. Sequência ruim. 2. Alerta no Início. 3. Ultimato na Caixa. 4. Demissão. 5. Novas propostas. **Clímax:** tela de demissão com multa e próximo passo.

**UJ-4. Vai para a seleção.** 1. Convite na Caixa. 2. Aceita. 3. Convoca na data FIFA. 4. Auxiliar assume o clube. **Clímax:** os dois cargos visíveis no Início. **Falha:** conflito de datas → escolher a partida.

**UJ-5. Simula e troca de aparelho.** 1. Avança até o próximo jogo e pula. 2. Exporta no celular. 3. Importa no desktop. **Clímax:** mesmo mundo e mesma data. **Falha:** arquivo incompatível → explica a versão.

## Inspiration & Anti-patterns

| Segue | Evita |
|---|---|
| hierarquia, fluxo e retorno visual do protótipo | a faixa "cobertura dos épicos" e rótulos de protótipo |
| densidade de um jogo de gestão | tabela espremida no celular; tela vazia no menu |

## Questões em aberto

1. [ASSUMPTION] Barra inferior com Início, Caixa, Elenco, Calendário e Mais.
2. [ASSUMPTION] Instalação como PWA fica fora da story 8.0.
3. A janela mínima do desktop continua 1366×768; revisar se não couber em telas desse tamanho com painel do sistema.

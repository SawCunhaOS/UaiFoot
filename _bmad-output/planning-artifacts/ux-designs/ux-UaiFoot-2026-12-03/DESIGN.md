---
name: UaiFoot
description: Gestão de futebol offline, densa e legível, igual no navegador, no desktop e no celular.
status: final
updated: 2026-12-03
sources:
  - Docs/prototipo-final-uaifoot.html
  - _bmad-output/planning-artifacts/epics.md  # UX-DR1..52
  - app/ui/src/theme/tokens.ts
colors:
  bg-base: '#0F1512'
  bg-surface: '#17201B'
  bg-elevated: '#1E2A23'
  bg-subtle: '#25342B'
  border-default: '#2A3830'
  border-subtle: '#22302A'
  text-primary: '#E8EFEA'
  text-secondary: '#9FB0A5'
  text-on-accent: '#06210F'
  accent: '#4ADE80'
  warning: '#F5B841'
  danger: '#F87171'
  info: '#93C5FD'
  light-bg-base: '#F2F6F3'
  light-bg-surface: '#FFFFFF'
  light-bg-elevated: '#EAF0EC'
  light-bg-subtle: '#DDE7E0'
  light-border-default: '#C5D4CA'
  light-border-subtle: '#D7E2DB'
  light-text-on-accent: '#FFFFFF'
  light-text-primary: '#102016'
  light-text-secondary: '#405448'
  light-accent: '#11652F'
  light-warning: '#874007'
  light-danger: '#9B1717'
  light-info: '#1A44BA'
typography:
  body: { fontFamily: "Inter, system-ui, sans-serif", fontSize: '14px', lineHeight: '1.45' }
  display: { fontFamily: "'Space Grotesk', Inter, sans-serif", fontWeight: '700' }
  title: { fontFamily: "'Space Grotesk', Inter, sans-serif", fontSize: '1.75rem' }
  small: { fontSize: '0.785rem' }
rounded: { sm: '7px', md: '10px', lg: '14px', full: '9999px' }
spacing: { xs: '0.25rem', sm: '0.5rem', md: '0.75rem', lg: '1rem', xl: '1.5rem', xxl: '2rem' }
motion: { fast: '120ms', base: '200ms', easing: 'cubic-bezier(0.2, 0, 0, 1)' }
components:
  button-primary: { background: '{colors.accent}', color: '{colors.text-on-accent}', minHeight: '44px', rounded: '{rounded.sm}' }
  button-default: { background: '{colors.bg-elevated}', minHeight: '36px', rounded: '{rounded.sm}' }
  card: { background: '{colors.bg-surface}', border: '{colors.border-default}', rounded: '{rounded.md}', padding: '{spacing.lg}' }
---

# DESIGN.md: aparência

Comportamento está em [EXPERIENCE.md](EXPERIENCE.md). O estado atual do app está em [AUDITORIA.md](AUDITORIA.md).
O protótipo `Docs/prototipo-final-uaifoot.html` é a referência visual. Em conflito entre este documento e o protótipo, vale este documento.
As faixas de celular valem a partir da story 8.0.

## Brand & Style

Painel de técnico minimalista, nos tons do clube: o conteúdo vem primeiro, com uma única ação principal em destaque. Sem sombras, brilhos, gradientes decorativos nem emojis no texto (bandeiras são a exceção; ícones são SVG). Nada de formulário com aparência crua do navegador.

## Colors

**Tons do clube.** Os tokens abaixo são o tema padrão (sem clube). Com um clube assumido, o tema deriva das cores dele:
- O matiz vem da primeira cor do clube que tenha saturação; o acento fica suavizado (saturação entre 38% e 58%).
- Fundos, superfícies, bordas e texto recebem o mesmo matiz com saturação baixa.
- A luminosidade do acento é ajustada com folga sobre a superfície mais desfavorável (5,2:1 no escuro, 5,6:1 no claro), para que badges e destaques sobre fundo tingido continuem acima de 4,5:1.
- Etiquetas de posição e de força têm cor própria por tema; nunca texto claro sobre fundo claro.
- Clube preto e branco usa cinza azulado; as cores reais aparecem na faixa de 3 px do topo, nos escudos e nas camisas.
- `{colors.warning}`, `{colors.danger}`, `{colors.info}` e o gramado não mudam com o clube.

- `{colors.accent}` marca a ação principal, o item ativo e o foco. Há no máximo um botão primário por card.
- `{colors.warning}` indica avanço pausado, prazo e alerta. `{colors.danger}` indica erro, urgência e rebaixamento. `{colors.info}` indica informação neutra.
- O tema claro usa os mesmos papéis com os valores `light-*`. Os dois temas precisam passar contraste AA.
- Contraste mínimo: 4,5:1 em texto; 3:1 em texto grande (≥ 18,66 px em negrito ou 24 px), bordas de campo e foco.
- Nenhum estado depende só de cor: sempre há texto ou ícone junto.

## Typography

Inter no texto; Space Grotesk em títulos, números e camisas; ambas servidas localmente. Escala do usuário: 0,92 / 1 / 1,15 / 1,25.
Nenhum texto abaixo de 11 px (letras dentro de escudos e gráficos desenhados não contam). Campos de formulário no celular usam pelo menos 16 px, para o iOS não dar zoom ao focar.

| Uso | Desktop | Celular | Entrelinha |
|---|---|---|---|
| Título da página | 1.4rem | 19 px | 1,25, quebra equilibrada |
| Título de card | 12 px, caixa alta | igual | 1,35 |
| Corpo | 14 px | 14 px | 1,45 |
| Rótulo de cartão de tabela | — | 11 px, Inter 600 | 1,3 |

## Layout & Spacing

Usar apenas a escala `{spacing.*}`.

| Espaço | Valor |
|---|---|
| Cabeçalho da página até o conteúdo | `{spacing.lg}` |
| Título de card até o corpo | `{spacing.md}` |
| Entre cards | 14 px (desktop), `{spacing.md}` (celular) |
| Botões ou badges vizinhos | pelo menos 4 px |
| Checkbox até o rótulo | `{spacing.sm}`, linha de 44 px no celular |

No celular, o cabeçalho da página empilha: título, subtítulo e depois as ações.

| Faixa | Largura | Navegação | Conteúdo |
|---|---|---|---|
| Celular | 360–599 | barra inferior | 1 coluna, margem `{spacing.md}` |
| Tablet e paisagem | 600–1023, ou altura < 500 | trilho de ícones de 64 px | 1 a 2 colunas |
| Desktop | ≥ 1024 (alvo: 1366×768) | sidebar de 232 px | grade conforme a tela |

- Uma página nunca vira grade de colunas automáticas. `uaifoot-grid` serve para cards irmãos, nunca para título e seções.
- Valores monetários, datas e durações não quebram linha.
- `overflow-x: clip` não pode esconder conteúdo: se algo não cabe, o layout muda.

## Elevation & Depth

Camadas por tom: base, surface, elevated. Sombra só em cards, diálogos, gaveta e no botão primário.

## Shapes

`{rounded.sm}` em botões e campos, `{rounded.md}` em cards, `{rounded.full}` em badges e pílulas.

## Components

Os nomes são os mesmos em `EXPERIENCE.md`.

| Componente | Especificação visual |
|---|---|
| Botão | primário `{components.button-primary}`; demais `{components.button-default}`; pressionado escurece em `{motion.fast}` |
| Card | `{components.card}`; título curto em caixa alta pequena `{colors.text-secondary}`, como no protótipo |
| Barra lateral | 232 px; ícones SVG de 18 px com traço; item ativo com fundo e borda `{colors.accent}` |
| Barra inferior | 5 itens com ícone e rótulo, 56 px + área segura, fundo `{colors.bg-surface}` |
| Barra superior | desktop em uma linha; celular com escudo, clube, data, busca e menu |
| Avançar | botão primário; no celular, largura total acima da barra inferior; bloqueado em `{colors.warning}` com contagem |
| Card da Caixa | faixa lateral por urgência, tag, título, prazo, corpo e ações |
| Abas | pílulas `{rounded.full}`; no celular rolam na horizontal sem cortar texto, com a aba ativa sempre visível; no editor quebram em várias linhas |
| Diálogo | `{rounded.lg}`, `{colors.bg-elevated}`; no celular, folha inferior |
| Gaveta | 420 px à direita; no celular, tela inteira |
| Aviso | toast no canto no desktop; acima do Avançar no celular |
| Grupo de campos | sem a borda padrão do `fieldset`; título em `{typography.display}`, borda `{colors.border-default}` |
| Checkbox e rádio | à esquerda do rótulo; `accent-color: {colors.accent}` |
| Controle de atributo | rótulo em texto e − valor +, uma linha por atributo; 2 colunas no desktop |
| Card de proposta | escudo, clube, meta em destaque; pares rótulo/valor alinhados à direita, sem quebra |
| Tabela de dados | desktop: tabela densa, cabeçalho fixo; celular: cartões em 4 colunas, rótulo sobre o valor; nome ocupa a linha sem rótulo; posição (#) sem rótulo; badge quebra linha dentro da coluna |
| Medidor | barra com número e rótulo ("60 · Estável"); o valor aparece uma única vez |
| Campo tático | gramado em grade, camisas desenhadas; vagas com alvo ≥ 44 px; fichas nunca se sobrepõem |
| Mapa de trocas | ficha em coluna: posição e força, nome inteiro, barra de energia, percentual; no celular sem número da camisa |
| Seleção da rodada | desktop: no campo; celular: grade de fichas |
| Placar paralelo | continua tabela no celular; texto quebra linha |
| Calendário | célula livre sem texto; jogo com sigla do clube e C/F; competição abreviada ("Liberta", "Copa BR"), no celular um ponto na cor dela, com lista abaixo |
| Esqueleto de carregamento | blocos `{colors.bg-elevated}` no formato do conteúdo |

## Modernização

| Hoje | Passa a ser |
|---|---|
| Emojis como ícones | um conjunto de SVG inline, sem dependência nova |
| Cards grandes empilhados no Início | hierarquia do protótipo: próximo jogo em destaque, três cards compactos, tabela e feed |
| Tela inicial vazia | "Continuar carreira" com clube e data quando houver save |
| Formulários crus | Grupo de campos e Controle de atributo |
| Troca de tela seca | transição de `{motion.base}` `{motion.easing}`, desligada com movimento reduzido |
| "Carregando" em texto | Esqueleto de carregamento |

Referência visual: [mockups/inicio.html](mockups/inicio.html) (Início em desktop e celular). Este documento vence o mockup.

## Do's and Don'ts

| Faça | Não faça |
|---|---|
| Escrever rótulos com acentuação correta ("Tática", "Gestão") | Mostrar chave interna como rótulo |
| Quebrar texto entre palavras | Partir palavra ou cortar com reticências sem alternativa |
| Falar a língua do jogador | Mostrar número de épico, story ou "(Demo)" na tela |
| Seguir o protótipo em hierarquia e fluxo | Mostrar tela vazia com texto interno ("pronta para o motor") |
| Mostrar só o que o marco atual tem | Repetir "Nenhuma" ou "LIVRE" em toda linha ou célula |
| Conferir em Chrome e no WebKitGTK | Confiar na aparência nativa de controles |

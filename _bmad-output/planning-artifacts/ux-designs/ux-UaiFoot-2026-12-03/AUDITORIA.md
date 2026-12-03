# Auditoria de usabilidade, 2026-12-03

Base: build do commit `faf8c63` (`app/ui/dist` e binário desktop release). Mudanças em andamento da story 7.2 não foram testadas.

## Como foi testado

| Alvo | Método |
|---|---|
| Web desktop | Chrome, 1366×768, vite dev server |
| Desktop | binário release no Linux (WebKitGTK 2.52) em display virtual Broadway, com perfil isolado e correção de DPI só do ambiente de teste |
| Celular | Chrome com toque emulado: 360×800, 390×844, 844×390, 768×1024. **Não é aparelho real**; Safari/iOS não foi testado |

Não testados: Windows, tema claro, Saves, Sobre, fim de temporada, demissão e partidas (ainda não existem).

## Bloqueadores

| ID | Onde | Problema | Causa / correção |
|---|---|---|---|
| B1 | Desktop | Novo jogo trava na ficha do técnico: "Não achei o pack escolhido ou ele está corrompido" | `commands.rs` (`read_pack`) lê `UAIFOOT_PACKS_DIR` ou `./packs`; o pack não vai junto do app e `run-app.sh` não define a variável. O E2E define, por isso passa. Embutir o pack como recurso do Tauri |
| B2 | Celular | Sidebar fixa de 232 px deixa o conteúdo com 128 px (de 360) e 158 px (de 390); topo ocupa boa parte da altura; em paisagem sobram 255 px de altura | Sem layout para telas estreitas. `overflow-x: clip` corta o conteúdo, e o teste de rolagem horizontal passa mesmo assim |
| B3 | Celular | No Elenco em 360 px, 58 de 97 elementos interativos ficam fora da área visível; em Configurações, 7 de 26 | Tabela e formulários sem versão estreita |

![Celular](evidencias/grid-celular.png)
![Paisagem e tablet](evidencias/grid-paisagem.png)
![Desktop sem pack](evidencias/desktop-pack-nao-encontrado.png)

## Graves (web e desktop)

| ID | Problema | Causa / correção |
|---|---|---|
| G1 | Configurações vira 4 colunas, duas quase vazias | `ConfiguracoesScreen.tsx` usa `uaifoot-grid` na página inteira |
| G2 | Propostas quebra valores no meio (pior no desktop; no celular também quebra) | `.uaifoot-dl` com `overflow-wrap: anywhere` |
| G3 | Caixa diz "Prazo vencido" para propostas recusadas ao aceitar outra, antes do prazo | texto errado para o caso |
| G4 | Seções sem tela (Tática, Partidas, Competições, Clubes, Carreira) aparecem no menu | stories 7.3–7.9 e 8.x pendentes; ocultar até lá |
| G5 | No dia do jogo não há como jogar | depende das stories 7.5–7.7 |

![Propostas no desktop](evidencias/desktop-propostas.png)
![Configurações no desktop](evidencias/desktop-configuracoes.png)

## Médios

- Feed repete o texto padrão "Aconteceu algo no mundo da bola.".
- Competições repetidas nas opções ("Copa do Brasil", "Copa do Mundo"); causa não investigada.
- `fieldset`, checkboxes e atributos com aparência crua; cor nativa difere entre Chrome e desktop.
- Elenco: Nº "—", "Nenhuma" repetido, badge de condição ruidoso.
- Calendário: nomes truncados, "LIVRE" em quase toda célula, texto de 9,1 px.
- Ctrl+K sem efeito (story 8.8).
- Celular: muitos alvos com menos de 44 px de altura (Elenco: 73 de 97 em 360 px).
- Início e tela inicial menos densos que no protótipo.

![Protótipo](evidencias/prototipo-inicio.png)
![App](evidencias/web-inicio.png)

## Paridade web × desktop

Nas telas percorridas (tela inicial, novo jogo, propostas, Início, Caixa, Calendário, Elenco, Configurações), o desktop tem o mesmo layout e os mesmos defeitos da web. Diferenças: B1, cor nativa dos controles e quebra um pouco pior nas propostas.

## Ordem sugerida

1. B1 (pequeno, e hoje o desktop não começa um jogo).
2. G1, G2, G3 (pequenos).
3. `bmad-correct-course` para incluir o celular no PRD e na arquitetura.
4. Story do shell responsivo (B2), depois tabelas e formulários (B3), **antes do Epic 8**.
5. Testes: E2E desktop sem `UAIFOOT_PACKS_DIR`, viewport de celular e comparação por screenshot.

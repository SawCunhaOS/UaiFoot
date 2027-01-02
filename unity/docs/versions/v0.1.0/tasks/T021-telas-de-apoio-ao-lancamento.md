---
id: T021
status: doing
milestone: E09
skills: game-ui-ux
depends: none
created: 2027-01-02
---
# T021 Telas de apoio ao lançamento

## Resultado
Quem joga passa a poder: ver o jogo carregando, receber as dicas da primeira hora, ler os créditos e as licenças e entender o que houve quando algo falha.

## Pronto quando
- [ ] Dada a primeira abertura, quando os dados carregam, então o Ventania atravessa a tela com a dica do dia
- [ ] Dada uma tela com dica, quando entro nela pela primeira vez, então o Tião fala uma vez; desligadas nas Configurações, ele não fala
- [ ] Dado o título, quando abro os créditos, então leio quem fez, o aviso de que tudo é inventado, as fontes com licença e as ferramentas
- [ ] Dado um save estragado, falta de espaço ou filme ausente, quando acontece, então uma tela explica e oferece saída
- [ ] Dados os ícones em `Resources/UI16/icon/`, quando o projeto é preparado, então a build sai com o ícone

## Contexto
`docs/design/screens.md` (E09, "Estados vazios", "Momentos fáceis de esquecer") e `plans/T021.md`.

## Passos
1. Telas e regras em arquivos novos.
2. Ganchos em `App`, `HomeView`, `SettingsView`, `Settings`, `IntroView` e `CareerStartView`, com quem cuida deles.

## Fora desta tarefa
"O que há de novo" (E09-02), "Sair do jogo?" (E09-03), atalhos com `?` (E09-04), a aba de recordes (E07-02).

## Evidência
02/01/2027: compila; 83 testes de PlayLogic passam. Sem editor da Unity aqui: nada foi visto rodando.

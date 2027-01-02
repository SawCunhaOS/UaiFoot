---
id: T007
status: backlog
milestone: E02
skills: code-tests-unity, unity-csharp-scripting
depends: T001
created: 2027-01-01
---
# T007 Motor da temporada

## Resultado
Quem joga passa a poder: jogar uma temporada inteira pelas regras de verdade: rodadas, tabela, cansaço, suspensão, confiança, demissão, acesso e queda.

## Pronto quando
- [ ] Dados 20 clubes, quando a tabela de jogos é criada, então há 19 rodadas de 10 jogos, cada par se enfrenta uma vez e cada clube joga 9 ou 10 vezes em casa
- [ ] Dada a mesma seed e as mesmas escolhas, quando duas temporadas são jogadas, então todos os placares, tabelas e estados são iguais, mesmo simulando os outros jogos em ordem invertida
- [ ] Dada a diretoria abaixo de 30 depois de 5 jogos no cargo, quando passam 3 jogos com menos de 4 pontos, então há demissão; com 4 ou mais, a diretoria volta a pelo menos 45
- [ ] Dado o fim da rodada 19, quando a temporada fecha, então sobem e caem 4 por divisão, as três seguem com 20 clubes e a temporada seguinte começa

## Contexto
Documentos e decisões que valem aqui: `docs/design/season.md`, `docs/technical/season.md`, `docs/technical/architecture.md` (Regras do motor) e `plans/T007.md`.

## Passos
1. Seguir o plano. P1 primeiro: os outros planos de E02 dependem dos contratos dele.

## Fora desta tarefa
Acontecimentos e save (T008), telas (T009 e T010).

## Evidência

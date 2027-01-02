---
id: T012
status: review
milestone: E02
skills: create-ui, game-feel, code-tests-unity
depends: T010
created: 2027-01-01
---
# T012 Pênalti em tela própria

## Resultado
Quem joga passa a poder: ver cada pênalti por trás do batedor, e escolher quem bate na disputa.

## Pronto quando
- [ ] Dado um pênalti na partida ao vivo, quando ele é marcado, então a câmera vai para trás do batedor, com corrida, chute e goleiro animados, e volta para o campo
- [ ] Dado o resultado do motor (gol, defesa ou para fora), quando a cena acaba, então o que se viu é igual ao resultado, em 100% dos casos do teste automático
- [ ] Dada uma disputa, quando ela vai começar, então quem joga escolhe a ordem dos batedores, e o motor cobra nessa ordem; sem escolha, vale a ordem automática
- [ ] Dada uma disputa em curso, quando cada cobrança termina, então o placar de bolinhas dos dois lados está certo, inclusive nas alternadas
- [ ] Dado um time com jogador expulso, quando a ordem é escolhida, então só aparece quem está em campo
- [ ] Dada a cena, quando se aperta uma tecla, então ela pula para o resultado; com "Reduzir movimentos", mostra chute e resultado sem câmera
- [ ] Dados os gabaritos do motor, quando os testes rodam, então continuam iguais sem ordem escolhida

## Contexto
Documentos e decisões que valem aqui: `docs/decisions.md` (Telas pedidas pelo Saw em 01/01/2027), `docs/design/art.md`, `docs/design/screens.md` (E02-22, E02-23 e E02-24), `docs/technical/architecture.md`. Arte em `Resources/UI16/extra/penalty/`.

## Passos
1. Construída sem plano separado e já no repositório. Este arquivo guarda o que precisa ser verdade para aceitar.
2. Conferir ao vivo no amistoso de mata-mata, que é onde a disputa existe antes de E05.

## Fora desta tarefa
Mirar o chute com o mouse, treino de pênalti, copa (E05).

## Evidência

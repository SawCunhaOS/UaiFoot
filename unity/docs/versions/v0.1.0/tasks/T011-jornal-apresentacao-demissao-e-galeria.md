---
id: T011
status: review
milestone: E02
skills: create-ui, game-feel
depends: T009, T010
created: 2027-01-01
---
# T011 Jornal, apresentação, demissão e galeria

## Resultado
Quem joga passa a poder: viver os momentos da carreira: ser apresentado, ler o jornal depois da rodada, se despedir com carinho e guardar taças e recortes.

## Pronto quando
- [ ] Dada uma rodada do clube de quem treina, quando a tela de fim de jogo termina, então entra uma capa do jornal girando, com o resultado, e qualquer tecla passa
- [ ] Dada uma apresentação, demissão, título, acesso ou queda, quando acontece, então há uma capa própria, e ela fica em Recortes, na galeria
- [ ] Dado um clube novo, quando quem treina assume, então a presidência entrega a camisa com flashes, e escolher 1 de 3 falas muda um pouco a diretoria, a torcida ou o elenco; o jornal do dia seguinte cita a fala
- [ ] Dada uma demissão, quando ela acontece, então a sequência é sala do Astolfo, vestiário vazio, saída com a caixa, resumo da passagem e carta da Bia, e só depois as propostas
- [ ] Dada a galeria, quando é aberta, então há três cantos: Técnico (taças por ano e clube, números, medalhas), Clube (taças da passagem, campanhas, recordes) e Recortes; antes da primeira taça, ela explica o vazio e não inventa passado
- [ ] Dada qualquer cena desta tarefa, quando se aperta uma tecla ou "Reduzir movimentos" está ligado, então ela conclui ou troca sem animação, e nada trava
- [ ] Dado um jogo fechado antes de ver a apresentação ou a despedida, quando é aberto de novo, então a cena ainda aparece, uma vez só

## Contexto
Documentos e decisões que valem aqui: `docs/decisions.md` (Telas pedidas pelo Saw em 01/01/2027), `docs/design/newspaper.md`, `docs/design/art.md`, `docs/design/screens.md` (E02-04, E02-05, E02-14, E02-19 a E02-21). Arte em `Resources/UI16/extra/`.

## Passos
1. Construída sem plano separado e já no repositório. Este arquivo guarda o que precisa ser verdade para aceitar.
2. Revisão por quem não construiu, e textos lidos por quem não escreveu.

## Fora desta tarefa
Pênalti (T012), retrospectiva do ano e encerrar a carreira (E07).

## Evidência

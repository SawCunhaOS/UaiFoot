---
id: T032
status: backlog
milestone: E08
skills: unity-build-pipeline, game-platforms
depends: none
created: 2027-01-02
---
# T032 Jogo sem internet e instalável

## Resultado
Quem joga passa a poder: abrir o jogo sem internet, instalar no aparelho e escolher quando atualizar.

## Pronto quando
- [ ] Dado o jogo aberto uma vez até 100%, quando a rede acaba, então ele abre e a carreira continua
- [ ] Dada uma versão nova, quando aparece, então pergunta antes de trocar, e o save fica
- [ ] Dado `node tools/web-page/test/offline.mjs`, quando roda, então os sete passos passam

## Contexto
Documentos e decisões que valem aqui: `docs/technical/web.md` e `plans/T032.md`. Pedido do responsável em 02/01/2027.

## Passos
1. Esperar o envio de quem escreve E08-04 a E08-08.
2. P1 e P2 juntos; P3 depois.

## Fora desta tarefa
Publicar. Mudar `release.yml`. Isso é decisão do responsável.

## Evidência

# Retorno para o game-production-skills

summary: o que as skills não cobriram ao levar o UaiFoot para a Unity; levar para o repositório das skills

Versão usada: 1.9.0. Anotado em 01/01/2027.

## K01. Ninguém com a Unity aberta
State: open
**How it appeared.** O dono estava em viagem, só com o celular, e o ambiente na nuvem não tem licença.
**What the skill asks and what was done.** `game-tester` e `game-test-rounds` pedem o jogo rodando no editor. Usei compilação contra as DLLs da Unity, testes do motor com `dotnet` e um vídeo montado com os sprites.
**Effect.** O marco fica em `review`, sem caminho descrito para sair dele.
**Causes.** Conferido: as skills partem de um computador com o editor.
**Suggestion.** Um caminho "sem editor" em `game-tools` e `unity-run`: compilar contra as DLLs, motor fora da Unity, GitHub Actions com a licença nos segredos e passeio automático que fotografa as telas.
**How to know it was solved.** Um projeto feito só pelo celular chega a um build fotografado.

## K02. Licença da Unity pelo celular
State: open
**How it appeared.** Os três caminhos que o conjunto traz para o servidor não servem a quem só tem celular e a Personal: `game-teamwork/assets/unity-ci.yml` (GameCI) pede o arquivo `.ulf`, criado no Unity Hub de um computador; `using-unity` pede login pelo navegador na própria máquina; a conta de serviço não ativa licença.
**What the skill asks and what was done.** O workflow foi escrito antes de abrir `game-teamwork`, que era a skill do assunto: erro meu, a busca de `route.py` teria mostrado. O caminho usado foi o `Unity.Licensing.Client`, que vem no editor: `--activate-ulf --include-personal --username --password`.
**Effect.** Só arquivos oficiais, sem entregar a senha a terceiros. **Ainda não provado**: falta rodar com uma conta. O manual da Unity diz que a Personal se ativa pelo Hub.
**Causes.** Conferido: `game-teamwork` manda os segredos irem direto na tela do servidor, o que foi seguido. Provável: a descrição dela fala de trabalho em grupo, e por isso não parece a skill de build automático.
**Suggestion.** Depois de provado, uma segunda opção em `game-teamwork`, a partir de `unity/tools/ci/unity.sh`, e citar "automatic build, CI, Unity license" no começo da descrição.
**How to know it was solved.** Alguém só com o celular ativa e gera build em um repositório novo.

## K03. Ações de terceiros bloqueadas no repositório
State: open
**How it appeared.** `startup_failure`, sem mensagem na API: o repositório só aceita ações de uma lista.
**Suggestion.** Antes de escrever um workflow, olhar as regras do repositório (aqui, `scripts/github-protect.sh`) e preferir passos com ferramentas oficiais.
**How to know it was solved.** O primeiro envio do workflow começa a rodar.

## K04. Reescrita de um jogo que já existe em outra linguagem
State: open
**How it appeared.** `game-adopt` converte projetos Unity ou Unreal; o UaiFoot estava em Rust com Bevy.
**What the skill asks and what was done.** Não há skill de troca de engine. Usei o jogo antigo como gabarito: 417 partidas exportadas e comparadas evento por evento.
**Effect.** O método funcionou bem e a skill não o ensina.
**Suggestion.** Skill ou guia `game-port`: exportar dados e gabaritos, portar por fatias jogáveis, manter o antigo publicado.
**How to know it was solved.** Outro porte segue o guia sem inventar o método.

## K05. Arquivos que só o editor cria
State: open
**How it appeared.** A skill manda não inventar `.meta`, mas sem editor ninguém cria cena, `.meta` nem `ProjectSettings/`.
**What was done.** Um `ProjectSetup` com `InitializeOnLoad` cria a cena e os ajustes, e o GitHub Actions devolve os arquivos gerados para o commit.
**Suggestion.** Incluir esse padrão em `unity-editor-scene-prefabs` e `game-tools`.
**How to know it was solved.** O projeto abre pela primeira vez sem passo manual.

## K06. Status avisa de documentos que não cabem em uma reescrita
State: open
**How it appeared.** `project.py status` pede `idea.md`, `idea-validation.md`, `concept.md`, `loop.md` e `scope.md` de um jogo já lançado.
**Suggestion.** Aceitar "o design está em X" quando o projeto é porte ou adoção.
**How to know it was solved.** O status de um porte não mostra esse aviso.

## K07. Formato do campo `used:` no plano
State: open
**How it appeared.** `plan.py check` recusou `used: skill (regra aplicada), outra (regra)`, mas `team.md` pede para anotar a regra aplicada.
**Suggestion.** Aceitar o texto entre parênteses, ou dizer no modelo que só entram nomes.
**How to know it was solved.** O exemplo do modelo passa no `check`.

## O que funcionou e vale manter
- Contrato escrito antes, três pacotes ao mesmo tempo, sem conflito de arquivos.
- Revisor separado: achou 10 defeitos reais que os testes não pegaram.
- Folha de sprites única com cores-chave, que veste os 345 clubes.

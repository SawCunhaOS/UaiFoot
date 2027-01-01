# UaiFoot na Unity

Reescrita do UaiFoot em C# na Unity, para PC e navegador. A versão em Rust, na raiz do repositório, continua sendo a publicada.

**Hoje dá para:** jogar um amistoso completo entre dois clubes, com a partida em sprites, trocas, postura, conversa no intervalo, mata-mata com pênaltis e notas no fim. Carreira, calendário, mercado e o resto vêm nos marcos de `docs/versions/v0.1.0/milestones/`.

## Abrir

1. Instale a Unity **6000.3.31f1** (Unity 6.3 LTS) pelo Unity Hub, com os módulos Windows, Linux e Web que for usar.
2. No Hub, *Add project from disk* e escolha a pasta `unity/`.
3. Na primeira vez, o projeto cria a cena `Assets/UaiFoot/Scenes/Main.unity` sozinho. Abra-a e aperte Play.
4. Faça o commit dos `.meta`, da cena e de `ProjectSettings/` que a Unity criar.

Builds: menu **UaiFoot**, opções Windows, Linux e Web.

## Testar sem a Unity

```bash
cd tools/dotnet && dotnet test -m:1     # motor em C# contra os gabaritos do Rust (.NET 10)
```

Os dados e gabaritos saem do motor em Rust: `cargo run --release --manifest-path tools/parity-export/Cargo.toml`.

## Trabalhar com as skills

As skills do [game-production-skills](https://github.com/SawCunha/game-production-skills) estão em `.claude/skills/`. Abra o Claude Code **nesta pasta** para ele usá-las. O estado do projeto está em `docs/INDEX.md`. Para atualizar:

```bash
curl -fsSL https://github.com/SawCunha/game-production-skills/releases/latest/download/install.sh | sh
```

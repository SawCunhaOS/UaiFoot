---
id: T001
status: review
milestone: E01
skills: code-tests-unity, code-quality-csharp
depends: none
created: 2027-01-01
---
# T001 Motor de partida em C# igual ao Rust

## Resultado
Quem joga passa a poder: rodar uma partida inteira só com o C#, igual à do Rust.

## Pronto quando
- [x] Dado um gabarito do Rust, quando o C# joga a mesma partida, então eventos, placar e notas são iguais
- [x] Dado o lado do usuário, quando ele troca ou muda a postura, então as regras de limite valem e a recusa explica o motivo

## Contexto
Documentos e decisões que valem aqui: `docs/technical/architecture.md`, `docs/decisions.md` e `plans/T001.md`, que cobre as três tarefas do marco.

## Passos
1. Ver o plano.

## Fora desta tarefa

## Evidência
- 430 testes do motor passam com `dotnet test` em `tools/dotnet` (01/01/2027): 417 partidas de gabarito do Rust, 80 delas com comandos do técnico.

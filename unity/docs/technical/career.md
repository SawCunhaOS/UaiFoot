# Carreira longa: o que E05 e E06 já precisam deixar pronto

summary: requisitos de E07 para save e histórico, com o que se grava desde já, leitura por versão, vagas de calendário, ids reservados e o contrato em linhas gerais

Não é plano: E07 se planeja quando E06 fechar. Isto existe para que save e histórico não precisem ser refeitos. O que está marcado **(E05)** ou **(E06)** já está nos contratos dessas etapas.

## Princípio
**O que não foi gravado no dia não existe depois.** Os números da temporada zeram na virada, as fichas de quem se aposenta mudam de dono, e as tabelas de um ano somem. Por isso os fatos começam a ser escritos em E05, mesmo sem tela que os mostre.

## O que cada tela de E07 lê
| Tela | Precisa de | De onde vem | Desde |
|---|---|---|---|
| E07-01 Retrospectiva | 6 fatos do ano | `Memories` com `Year`, `History`, `CupHistory`, `Deals` antes da virada | E05 |
| E07-02 Recordes | Melhor e pior da carreira, do clube e das séries | `Spells`, `CupHistory`, `Leagues` | E05 |
| E07-03 Jogadores marcantes | Jogos e gols por jogador e passagem | `Legends`, somados na virada, na venda e na demissão | E05 |
| E07-04 Libertadores | Quem se classificou; grupos | `Leagues` e `CupHistory` do ano anterior; `CupState.Groups` | E05 |
| E07-05 Alguém do passado | Quem foi vendido, promovido, demitido | `Memories` e `Legends` | E05 |
| E07-06 Ex-jogador vira técnico | Aposentado com 50 jogos comigo | `Legends` com nome e rosto | E05 |
| E07-07 Encerrar a carreira | Tudo acima, e uma marca de fim | `CareerPhase.Retired`, no fim do enum | E07 |
| 30% das mensagens citam o passado | Fato com ano, clube e nome | `Memories` e o sujeito `Remembered` | E07 |

## Requisitos para o histórico
1. **Nome como texto, no dia.** `ScorerName`, `PlayerName`, `Legend.Name`. `PlayerId` sozinho não serve: a ficha é reaproveitada.
2. **Chave de jogador é `PlayerId` e `Generation`.** Vale em `Legends` e em qualquer busca.
3. **Rosto congelado:** `Legend.Look` guarda `LookOf` do dia.
4. **Clube pelo id.** Clubes não mudam de nome nem de id. Nada de guardar nome de clube.
5. **Enums salvos só crescem no fim:** `Cup`, `MemoryKind`, `Medal`, `Front`, `DealKind`, `Work`, `CareerPhase`.
6. **Vetor do tamanho de um enum** cresce ao abrir o save: `FrontUses`, `Rehearsal`, `ClubBook.Levels`.
7. **Listas com teto e regra de saída:** `Memories` 120, sai a mais antiga que não seja título, acesso, queda nem demissão; `Legends` 200, sai quem tem menos jogos; `Leagues` e `CupHistory` sem teto, com 3 por ano; `Clippings` 60, como hoje.
8. **O último ano fica.** `Leagues` e `CupHistory` são escritos antes de zerar, em `CloseYearBook`.

## Requisitos para o save
| Regra | Motivo |
|---|---|
| `ReadState(r, format)` desde E05, com `format >= N ? ler : padrão` | Uma linha por campo, sem reescrever o leitor |
| Campo novo no fim de cada bloco, nunca no meio | O leitor antigo se lê junto do novo |
| `MinFormat`, ao lado de `Format` | Hoje é igual a `Format`, porque nada foi publicado. Na primeira versão pública passa a ser o dela e nunca mais sobe |
| Um save de verdade de cada versão publicada em `Tests/EditMode/Saves/` | O teste abre todos, joga uma rodada e salva |
| Recusar não apaga | Já é assim |
| Teto de 300 KB com 10 anos | Conta abaixo |

| Parte | 10 anos |
|---|---|
| Jogadores e jogos do ano | 95 KB |
| Copas do ano, com Libertadores | 4 KB |
| `Leagues`, `CupHistory`, `History`, `Spells` | 5 KB |
| `Legends`, `Memories`, `Clippings` | 20 KB |
| Livros dos clubes, base, patrocínio | 2 KB |
| **Total** | **perto de 126 KB** |

Formatos previstos: 5 em E05, 6 em E06, 7 em E07. **O teste aberto (E08) é a primeira publicação:** antes dele, conferir `MinFormat`, guardar o primeiro save de verdade e congelar a ordem dos campos.

## Calendário e ids reservados
- **Quartas livres depois da copa:** as do 1º, 5º, 8º, 10º e 13º domingos. São cinco. A final cabe no domingo depois da final da copa.
- **Formato que cabe:** 16 clubes, 4 grupos de 4, só ida (3 datas), quartas e semifinal em jogo único, final. Seis datas no máximo. Quem está na Libertadores entra na Copa do Brasil nas oitavas, duas datas a menos: a temporada continua em 3 horas.
- **Vagas:** 4 primeiros da Série A e o campeão da copa do ano anterior. Repetido, desce para o 5º.
- **Ids de partida:** 800 a 999 em cada ano.
- **Adversários:** clubes `ext-argental`, `ext-paraqui`, `ext-uruvia`, `ext-mexara` e `ext-estadana`, com a escalação dos dados, como clube sem ficha (E05). A base de E06 não pode usar os jogadores deles.

## O que E07 vai acrescentar
Só para saber o tamanho. Nada disto se constrói antes.

```csharp
public enum CareerPhase { /* ... */ Retired }                // at the end
public sealed class CareerState { public int[] ContinentalIds; public List<ExPlayerCoach> Coaches; public int RetiredDate; }
public sealed class ExPlayerCoach { public int ClubId, LegendIndex, Since; }
public sealed partial class Career {                         // Career.Long.cs
    public IReadOnlyList<RecapPage> Recap(int year);          // up to 6, only facts
    public IReadOnlyList<RecordRow> Records(RecordScope scope);
    public void Retire();
}
```

`CareerRecords.cs`, na camada do jogo, já calcula recordes de passagens e temporadas: E07 passa a ler também `Leagues` e `CupHistory`.

## Como saber que deu certo
Uma carreira começada em E05 e aberta em E07 mostra retrospectiva e recordes dos anos de E05. Se algum quadro ficar vazio por falta de dado, E05 deixou de gravar algo desta lista.

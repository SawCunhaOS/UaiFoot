# Versão de navegador: sem internet, instalável e no celular

summary: contrato da página de E08, com service worker, manifesto, versão, atualização que pergunta, save, iPhone e Android, toque, memória, endereço fixo e o teste local com a rede desligada

Conferido no código e em um pacote pronto em 02/01/2027. Roteiro do teste com gente: `design/open-test.md`.

## Como está
| Peça | Onde | Faz |
|---|---|---|
| Página | `tools/web-page/index.html` | Barra, baixa `Web.data.txt` e `Web.wasm.txt`, troca toque por mouse, acorda o som no toque |
| Pacote | `tools/web-page/pack.sh BUILD SAIDA` | Junta a página e os arquivos, com nomes que qualquer servidor aceita |
| Teclado do celular | `Plugins/WebGL/Keyboard.jslib`, `TouchKeyboard.cs` | Caixa da página por cima do jogo |
| Arquivos, aba privada, recarregar | `Plugins/WebGL/Files.jslib`, `Support.cs` | Base de E08-04 a E08-08 |
| Save | `Plugins/WebGL/SaveSync.jslib` | Escreve no IndexedDB |
| Versão nova | `App.OfferUpdate(version, go)` | Janela pronta, no início. **Ninguém chama ainda** |

Pacote de hoje: 34,2 MB. `Web.wasm.txt` 13,5; `Web.data.txt` 8,6; `abertura.mp4` 10,9; `vinheta.mp4` 0,8; o resto 0,4.

## Regras
1. **Nada sai do aparelho.** A página só busca os próprios arquivos, no próprio endereço.
2. **O save não é da página.** Nenhum código de cache toca no IndexedDB. Apagar cache só pelo nome `uaifoot-`.
3. **Uma versão por vez.** A página, o motor e os dados saem todos do mesmo cache. Nunca metade de cada.
4. **Trocar de versão só com um sim,** e só na tela inicial.
5. **Endereço fixo.** Ver "Endereço e save".
6. Sem biblioteca: `sw.js` à mão. São cinco regras, e cabem em um arquivo.

## Arquivos do pacote
`pack.sh BUILD SAIDA [VERSAO]` passa a gerar também:

| Arquivo | Conteúdo |
|---|---|
| `sw.js` | De `tools/web-page/sw.js`, com `VERSION` e `FILES = [{url, size, hash}]` preenchidos |
| `manifest.webmanifest` | Nome, `start_url`, `scope` e `id` em `./`; `display: fullscreen`; `orientation: landscape`; `lang: pt-BR`; cores de `art.md` |
| `icons/` | 192 e 512; `maskable-512`, com o desenho em 384 no centro; `apple-touch-icon` de 192 |
| `version.txt` | `VERSAO`, ou os 8 primeiros sinais do hash de tudo |

Todo caminho é relativo. Escopo do service worker é a pasta dele: funciona em `https://x.github.io/uaifoot/` sem cabeçalho especial. Precisa de HTTPS, ou `localhost`.

## Fluxo

```mermaid
flowchart TD
    Open[Open the address] --> Ctl{Controlled by sw.js?}
    Ctl -->|no, first visit| Net[Load from the network, game starts]
    Net --> Reg[Title screen up: register sw.js]
    Reg --> Pre[Precache every file, with progress]
    Pre --> Ready[Ready to play offline]
    Ctl -->|yes| Cache[Load from the cache, network not needed]
    Cache --> Upd[Online: look for a new sw.js]
    Upd -->|changed| Bg[Fill a new cache in the background]
    Bg --> Wait[Waiting: tell the game]
    Wait -->|Atualizar agora| Skip[Finish the save, skipWaiting, reload]
    Wait -->|Depois| Keep[Old version stays, ask at the next opening]
```

| Momento | Regra |
|---|---|
| Registrar | Só depois de o jogo abrir: a primeira visita não espera 34 MB |
| `install` | Um arquivo por vez, menores primeiro, vídeo por último. `fetch` com `force-cache`, que reaproveita o que o navegador acabou de baixar. Arquivo com o mesmo `hash` no cache antigo é copiado, não baixado |
| Conferir | Tamanho de cada resposta igual a `size`. Diferente, ou erro: apaga o cache novo e tenta na próxima abertura |
| Progresso | `postMessage({kind:'progress', done, total})`, em bytes |
| `activate` | Apaga os outros caches `uaifoot-*`; só roda com o novo completo. `clients.claim()` |
| `fetch` | Só GET da própria pasta: cache primeiro; fora da lista, rede. Navegação devolve `index.html` |
| **Vídeo** | Pedido com `Range` recebe **206** com `Content-Range`, cortado do arquivo inteiro. O Safari não toca sem isso |
| Espaço cheio | O jogo segue pela rede. A tela diz "Não coube" |
| Sem service worker | Nada muda em relação a hoje |
| **Saída de emergência** | `pack.sh --no-offline` gera um `sw.js` que apaga os caches e se desliga. É a volta se uma versão ruim prender alguém |

## Ponte com o jogo
A página guarda o estado em `window.uaifoot`; `Files.jslib` só lê.

```js
window.uaifoot = {
  version,                       // of the page now running
  offline,                       // -2 did not fit, -1 not possible, 0..99 downloading, 100 ready
  update,                        // "" or the version waiting
  install,                       // 0 cannot, 1 the browser offers it, 2 iPhone: show how, 3 already installed
  ask(),                         // opens the install window of the page, with a real button
  apply(),                       // finishes the save, skipWaiting, reload on controllerchange
};
```

```csharp
public static partial class Support {            // neutral on the PC
    public static string PageVersion { get; }    // "" on the PC
    public static int Offline { get; }
    public static string UpdateReady { get; }    // App calls OfferUpdate(UpdateReady, ApplyUpdate) once
    public static int Install { get; }
    public static void AskInstall();
    public static void ApplyUpdate();
    public static void KeepStorage();            // navigator.storage.persist(), after the first career is saved
    public static int StorageKept { get; }       // 0 unknown, 1 yes, 2 no
}
```

- `apply` espera `Module.uaiFootSyncing` ficar falso, no máximo 5 s. Passou disso: não troca, e avisa.
- Só a aba que pediu recarrega. As outras seguem com o que já está na memória.
- `KeepStorage` uma vez por instalação: o Firefox pergunta à pessoa, e pedir antes de haver save não se explica.
- O relato leva `PageVersion`: `Application.version` é "1.0" em todo pacote.

**Na tela:** linha "Sem internet" nas Configurações, só no navegador (E08-09): "Baixando 40%", "Pronto: abre sem internet", "Não coube" ou "Este navegador não guarda". Botão "Instalar", ou o passo a passo do iPhone.

## Endereço e save
- No navegador, a Unity põe o save em uma pasta com nome tirado do endereço da página. **Mudou o endereço, o save some da vista.** Por isso o teste usa um endereço só, e cada versão nova entra no mesmo lugar.
- Hoje `release.yml` publica o jogo antigo em `/vX.Y.Z/`, uma pasta por versão. **Esse caminho não serve para este jogo.** Trocar é mudança de publicação: decisão do responsável.
- Teste da regra: a mesma pasta, versão 1 e depois versão 2, e o save da 1 abre na 2.

## iPhone e Android
| Assunto | Android (Chrome) | iPhone (Safari) |
|---|---|---|
| Instalar | O navegador oferece; botão do jogo abre | Só por Compartilhar > Adicionar à Tela de Início. A tela ensina |
| Save ao instalar | O mesmo | **Tratar como outro:** o app da tela de início não divide o que o Safari guardou. Instalar antes de começar, ou levar o arquivo do save |
| Guardar de verdade | `persist()` costuma ser dado ao instalado | O WebKit decide, e o app da tela de início é um dos critérios. Não é garantia |
| Sem uso | | Os dados podem ser apagados depois de um tempo sem abrir. A tela recomenda instalar |
| Vídeo do cache | 206 | 206, obrigatório |
| Girar a tela | O manifesto trava deitado | O aviso "Vire o celular" continua |
| Tela cheia | `fullscreen` | Vira `standalone`; respeitar a área segura das bordas |

Fontes: WebKit, "Updates to Storage Policy" e bug 181849; Chrome, "Serving cached audio and video". Comportamento de iPhone muda por versão: **a tabela só vale depois do teste em aparelho de verdade.**

## Celular
Conta com a regra de hoje: painel de 1600x900 e escala em quartos.

| Aparelho deitado | Escala | Botão de 64 | Letra de 24 |
|---|---|---|---|
| iPhone, 844x390, tela 3x | 1,25 | 27 px | 10 px |
| Android, 914x411, tela 2,625x | 1,00 | 24 px | 9 px |
| **Mínimo desejado** | | **44 px** | **12 px** |

Medidas em px de página. **Está abaixo nas duas.** Refazer 40 telas não cabe em E08. A saída pequena:

1. **Dedo perto vale.** Toque que não acerta controle vai para o mais próximo, até 22 px de página do dedo. Dois empatados, ou janela aberta por baixo: nada acontece. Ação sem volta (apagar, encerrar, demitir) exige acerto.
2. **Lupa.** Dois dedos aumentam de 1 a 2,5 vezes, e um arrasta; dois toques rápidos voltam. É a página que aumenta a tela do jogo: nenhuma tela muda.
3. Depois do teste, só as telas que alguém não conseguiu usar ganham arranjo próprio.

| Assunto | Regra |
|---|---|
| É toque? | Uma resposta só: `UaiFootTouch()`. Hoje `Ui.Touch` usa `isMobilePlatform`, e um iPad pode se dizer computador |
| Som | Acorda em todo `touchend`. Na volta de ligação ou de outra aba, acorda de novo no próximo toque |
| Chave de silêncio do iPhone | Pode calar o jogo. A pergunta sobre som do roteiro lembra disso |
| Memória | Soltar os dois endereços `blob:` depois de abrir. Tela do jogo com no máximo 4 milhões de pixels. Meta: até 512 MB de memória do motor ao fim de uma temporada **(sugestão)** |
| Aba escondida | O jogo para; o save já foi feito no último dia |

## Números do teste, no aparelho
`TestLog`, em `PlayerPrefs`. Nunca sai sozinho: entra no arquivo de "Contar um problema", que a pessoa lê e manda se quiser.

```csharp
public static class TestLog {
    public static void Mark(TestMark mark);      // keeps the first time only, in seconds of play
    public static void Count(TestCount count);
    public static void Seen(string screen);      // the last one, to know where who stopped was
    public static string Summary();              // 12 lines at most, in Portuguese
    public static void Clear();
}
public enum TestMark { Menu, FirstMatchStart, FirstMatchEnd, CareerStart, FirstDecision, SeasonEnd }
public enum TestCount { Opens, OfflineOpens, Matches, Seasons, Errors, SaveFailures }
```

## Teste local com a rede desligada
`node tools/web-page/test/offline.mjs PACOTE`, com o Chromium do Playwright que já existe. Servidor próprio, em `http://localhost:PORTA/uaifoot/`. **Desligar é matar o servidor,** e não só marcar a aba como sem rede: a marca pode não valer para o service worker.

| Passo | Confere |
|---|---|
| 1. Abrir, esperar `offline == 100` | Progresso só sobe; o servidor entregou no máximo 1,5 vez o pacote |
| 2. Começar carreira, salvar, matar o servidor, recarregar | Chega ao início, e "Continuar" abre a carreira |
| 3. Pedir pedaço do vídeo sem servidor | 206, com o tamanho certo |
| 4. Voltar com a versão 2 | O jogo avisa; "Depois" mantém a 1 depois de recarregar |
| 5. "Atualizar agora" | Abre a 2, com a mesma carreira; um cache só |
| 6. Cortar o servidor no meio da atualização | A 1 continua inteira |
| 7. Pacote `--no-offline` | Caches apagados, save intacto |
| 8. Celular simulado, 844x390 e 914x411 | Toque perto acerta; lupa; teclado abre; som acordado |

A versão 2 do teste é o mesmo pacote com outro carimbo. Simulado não prova iPhone: isso é da lista de entrada.

## Arquivos por dono
| Pacote | Arquivos |
|---|---|
| T032-P1 | `tools/web-page/` sem `test/` |
| T032-P2 | `Support.cs`, `Files.jslib`, `App.cs`, `SettingsView.cs`, `ReportView.cs` |
| T032-P3 | `tools/web-page/test/offline.mjs` |
| T033-P1 | `index.html`, `NearTap.cs`, `Ui.cs`, `TouchKeyboard.cs`, `Keyboard.jslib`, `tools/web-page/test/phone.mjs` |
| T033-P2 | `TestLog.cs`, `ReportView.cs`, `App.cs` |

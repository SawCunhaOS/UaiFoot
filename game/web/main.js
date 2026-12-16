// Arranque do jogo web. Fica fora do index.html porque a CSP (AD-13) nao
// aceita script inline.
import init from "./uaifoot.js";

const aviso = document.getElementById("carregando");
// o winit sai do `run_app` por uma excecao de controle de fluxo: nao e erro
init().then(() => aviso.remove(), (e) => {
  if (String(e).includes("Using exceptions for control flow")) return aviso.remove();
  aviso.textContent = "Não deu para abrir o jogo: " + e;
  throw e;
});

// Instalavel e abre sem rede (so em https ou localhost). Versao nova so entra
// com a recarga confirmada pelo jogador (AD-13): o service worker novo espera,
// o jogo le `uaifootNovaVersao` e mostra o aviso; o clique chama
// `uaifootRecarregar`, que ativa o worker novo e recarrega a pagina.
if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("sw.js").then((reg) => {
    // sem controller e a primeira instalacao: nada para trocar
    const avisar = () => {
      if (reg.waiting && navigator.serviceWorker.controller) window.uaifootNovaVersao = true;
    };
    avisar();
    reg.addEventListener("updatefound", () => {
      reg.installing?.addEventListener("statechange", avisar);
    });
    window.uaifootRecarregar = () => {
      pediu = true;
      reg.waiting?.postMessage("ativar");
    };
  });
  // so recarrega a pedido: na primeira instalacao o `clients.claim` tambem
  // troca o controller, e ali nao ha o que recarregar
  let pediu = false;
  navigator.serviceWorker.addEventListener("controllerchange", () => {
    if (pediu) {
      pediu = false;
      location.reload();
    }
  });
}

// Arranque do jogo web. Fica fora do index.html porque a CSP (AD-13) nao
// aceita script inline.
import init from "./uaifoot.js";

// Fase 6: o `bevy_audio` cria o AudioContext ao abrir, antes de qualquer
// gesto, e o navegador o deixa suspenso. Guarda cada contexto criado e os
// retoma no primeiro clique ou tecla (o mesmo remendo dos exemplos web do Bevy).
const contextos = [];
for (const nome of ["AudioContext", "webkitAudioContext"]) {
  const Original = window[nome];
  if (!Original) continue;
  window[nome] = new Proxy(Original, {
    construct(alvo, args) {
      const ctx = new alvo(...args);
      contextos.push(ctx);
      return ctx;
    },
  });
}
const retomar = () => {
  for (const ctx of contextos) if (ctx.state !== "running") ctx.resume();
};
for (const ev of ["pointerdown", "keydown", "touchend"]) {
  document.addEventListener(ev, retomar, { capture: true });
}

// Teclado virtual do celular: o jogo e um <canvas> e o celular so abre o
// teclado com um campo HTML focado. O jogo avisa quando um campo de texto
// dele ganha ou perde o foco (`uaifootTeclado`, web.rs) e este <input>
// escondido recebe o foco; o que se digita nele vai para a fila
// `uaifootTeclas` como a edicao [antes, depois] do valor (o jogo traduz em
// teclas, teclado.rs), sem depender do `keydown`, que no Android chega como
// "Unidentified". O sentinela mantem o valor nunca vazio: o Backspace sempre
// muda o valor e chega ao jogo. So o toque abre: no PC o canvas segue com o
// foco e o teclado fisico vai direto ao jogo, sem letra duplicada.
window.uaifootTeclas = [];
{
  const campo = document.getElementById("teclado");
  const canvas = document.getElementById("uaifoot");
  const SENTINELA = "\u200b";
  let anterior = SENTINELA;
  let toque = false;
  const zerar = () => {
    campo.value = SENTINELA;
    anterior = SENTINELA;
    campo.setSelectionRange(SENTINELA.length, SENTINELA.length);
  };
  const abrir = (modo) => {
    campo.inputMode = modo;
    if (document.activeElement === campo) return;
    campo.focus({ preventScroll: true });
    zerar();
  };
  const enviar = () => {
    if (campo.value !== anterior) window.uaifootTeclas.push([anterior, campo.value]);
    anterior = campo.value;
  };
  document.addEventListener("pointerdown", (e) => (toque = e.pointerType !== "mouse"), {
    capture: true,
  });
  // o iOS so abre o teclado com `focus()` dentro do gesto: o jogo arma o
  // input ao apertar o campo (`uaifootTecladoArmado`) e o soltar foca aqui
  canvas.addEventListener("touchend", () => {
    const modo = window.uaifootTecladoArmado;
    if (modo) abrir(modo);
  });
  // o Android abre tambem com o foco pedido pelo jogo, um quadro depois
  window.uaifootTeclado = (modo) => {
    if (modo) {
      if (toque) abrir(modo);
    } else if (document.activeElement === campo) {
      campo.blur();
      canvas.focus({ preventScroll: true });
    }
  };
  // a composicao (Gboard, autocorrecao) troca a palavra no meio: so volta ao
  // sentinela quando ela termina
  campo.addEventListener("input", (e) => {
    enviar();
    if (!e.isComposing) zerar();
  });
  campo.addEventListener("compositionend", () => {
    enviar();
    zerar();
  });
  // Enter, Esc e Tab nao mudam o valor: vao pelo nome
  campo.addEventListener("keydown", (e) => {
    if (e.key === "Enter" || e.key === "Escape" || e.key === "Tab") {
      e.preventDefault();
      window.uaifootTeclas.push(e.key);
    }
  });
}

// Um aviso discreto num canto, sem cobrir o jogo: `conteudo` e um texto ou um
// link. Fecha no x ou, com `ms`, sozinho.
const notar = (conteudo, ms) => {
  document.querySelector(".nota")?.remove();
  const nota = document.createElement("div");
  nota.className = "nota";
  nota.setAttribute("role", "status");
  const fechar = document.createElement("button");
  fechar.type = "button";
  fechar.textContent = "×";
  fechar.setAttribute("aria-label", "Fechar aviso");
  fechar.addEventListener("click", () => nota.remove());
  nota.append(conteudo, fechar);
  document.body.append(nota);
  if (ms) setTimeout(() => nota.remove(), ms);
};

const aviso = document.getElementById("carregando");
// o winit sai do `run_app` por uma excecao de controle de fluxo: nao e erro
const aberto = init().then(() => aviso.remove(), (e) => {
  if (String(e).includes("Using exceptions for control flow")) return aviso.remove();
  aviso.textContent = "Não deu para abrir o jogo: " + e;
  throw e;
});

// Frente SB: o PWA instalado fica na versao dele (/vX.Y.Z/, AD-13). A raiz do
// site tem o `versao.json` da release mais nova (scripts/build-web.sh
// --release); fora do escopo do service worker, ele vem sempre da rede. Com
// uma versao maior, um aviso discreto leva a ela; sem rede, nada.
const MINHA = "__RELEASE__";
const maior = (a, b) => {
  const [x, y] = [a, b].map((v) => v.split(".").map(Number));
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i];
  return false;
};
if (/^\d+\.\d+\.\d+$/.test(MINHA)) {
  fetch("../versao.json", { cache: "no-store" })
    .then((r) => (r.ok ? r.json() : null))
    .then((v) => {
      const atual = v?.atual;
      if (typeof atual !== "string" || !/^\d+\.\d+\.\d+$/.test(atual) || !maior(atual, MINHA)) return;
      const link = document.createElement("a");
      link.href = `../v${atual}/`;
      link.textContent = `UaiFoot ${atual} disponível`;
      notar(link);
    })
    .catch(() => {});
}

// Instalavel e abre sem rede (so em https ou localhost). Versao nova so entra
// com a recarga confirmada pelo jogador (AD-13): o service worker novo espera,
// o jogo le `uaifootNovaVersao` e mostra o aviso; o clique chama
// `uaifootRecarregar`, que ativa o worker novo e recarrega a pagina.
if ("serviceWorker" in navigator) {
  const registrar = async () => {
    const reg = await navigator.serviceWorker.register("sw.js");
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
    // a primeira instalacao baixa o jogo inteiro: diz quando ja da para jogar
    // sem internet, ou que nao deu (no celular nao ha outro jeito de saber)
    const novo = !reg.active && (reg.installing ?? reg.waiting);
    if (!novo) return;
    novo.addEventListener("statechange", () => {
      if (novo.state === "activated") {
        notar("Pronto para jogar sem internet.", 8000);
        // pede para o navegador nao apagar o jogo e os saves quando faltar
        // espaco; se ele recusar, nada muda
        navigator.storage?.persist?.().catch(() => {});
      } else if (novo.state === "redundant") {
        notar("O jogo ainda não foi guardado para jogar sem internet. Ele tenta de novo quando a conexão voltar.");
        window.addEventListener("online", tentar, { once: true });
      }
    });
  };
  const tentar = () => registrar().catch((e) => console.warn("service worker:", e));
  // depois de o jogo abrir: o wasm ja baixado vem do cache HTTP, sem disputar a
  // rede com a abertura
  aberto.finally(() => {
    tentar();
    // a raiz do site tambem abre sem rede (web-raiz/sw.js); so existe nas releases
    if (/^\d+\.\d+\.\d+$/.test(MINHA)) {
      navigator.serviceWorker.register("../sw.js", { scope: "../" }).catch(() => {});
    }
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

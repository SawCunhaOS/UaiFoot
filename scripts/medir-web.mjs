// Frente PQ (17/12/2026): mede a memória do jogo web com um pack de fora no
// Chrome headless, pelo roteiro de playtest (`importar`, `pack:1`, `comecar`,
// `virada`, `A:salvar`). Nada vai para o repositório nem para a pasta de
// dados do jogo: o perfil do Chrome (com o IndexedDB) fica em <perfil>.
//
//   ./scripts/build-web.sh --out /tmp/web
//   (cd /tmp/web && python3 -m http.server 8123 --bind 127.0.0.1 &)
//   mkdir -p /tmp/pw && cp scripts/medir-web.mjs /tmp/pw/   # fora do repo
//   (cd /tmp/pw && npm i playwright-core@1)
//   node /tmp/pw/medir-web.mjs http://127.0.0.1:8123 ~/Downloads/Brasfoot/uaipacks/brasfoot-full.uaipack  \
//     brasfoot-full /tmp/perfil-full 240
//
// O último número é a espera (s) da importação e da escolha do pack. Imprime
// o pico de cada etapa: memória linear do wasm, RSS da aba (renderer) e do
// processo da GPU, heap do JS.
import { chromium } from "playwright-core";
import { execSync } from "node:child_process";
import fs from "node:fs";

const [base, pack, rotulo, perfil] = process.argv.slice(2);
fs.rmSync(perfil, { recursive: true, force: true });
const espera = Number(process.argv[6] ?? 90);
const roteiro = [
  "w:4", "importar", `w:${espera}`, "pack:1", `w:${espera}`, "comecar", "w:40",
  "virada", "w:10", "A:salvar", "w:30", "q",
].join("+");

const ctx = await chromium.launchPersistentContext(perfil, {
  executablePath: "/usr/bin/google-chrome",
  headless: true,
  viewport: { width: 1440, height: 900 },
  args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--enable-precise-memory-info"],
});
const page = ctx.pages()[0] ?? (await ctx.newPage());
await page.addInitScript(() => {
  const guarda = (r) => {
    const inst = r.instance ?? r;
    if (inst?.exports?.memory) window.__mem = inst.exports.memory;
    return r;
  };
  const is = WebAssembly.instantiateStreaming;
  WebAssembly.instantiateStreaming = (...a) => is(...a).then(guarda);
  const i = WebAssembly.instantiate;
  WebAssembly.instantiate = (...a) => i(...a).then(guarda);
});
const t0 = Date.now();
const seg = () => ((Date.now() - t0) / 1000).toFixed(1);
let etapa = "abrir";
page.on("console", (m) => {
  const t = m.text();
  const k = t.match(/playtest: (\S+)/);
  if (k && !k[1].startsWith("w:")) etapa = k[1];
  if (/playtest|ERROR|panicked|virada/.test(t)) console.log(`[${seg()}s] ${t.replace(/\x1b\[[0-9;]*m/g, "").slice(0, 200)}`);
});
page.on("pageerror", (e) => console.log(`[${seg()}s] pageerror ${e}`));
page.on("filechooser", async (fc) => {
  console.log(`[${seg()}s] seletor aberto: ${pack}`);
  await fc.setFiles(pack);
});

// RSS (MB) dos processos do Chrome deste perfil, por tipo
const rss = () => {
  const out = execSync("ps -eo pid,rss,args --no-headers").toString().split("\n");
  const r = { renderer: 0, gpu: 0, total: 0 };
  for (const l of out) {
    if (!l.includes(perfil)) continue;
    const kb = Number(l.trim().split(/\s+/)[1]);
    r.total += kb;
    if (l.includes("--type=renderer")) r.renderer = Math.max(r.renderer, kb);
    if (l.includes("--type=gpu-process")) r.gpu += kb;
  }
  for (const k in r) r[k] = Math.round(r[k] / 1024);
  return r;
};

const picos = {};
await page.goto(`${base}/index.html#script=${roteiro}`);
let fim = false;
page.on("close", () => (fim = true));
while (!fim && Date.now() - t0 < 30 * 60 * 1000) {
  await new Promise((r) => setTimeout(r, 1000));
  let wasm = 0, heap = 0;
  try {
    [wasm, heap] = await page.evaluate(() => [
      Math.round((window.__mem?.buffer.byteLength ?? 0) / 1048576),
      Math.round((performance.memory?.usedJSHeapSize ?? 0) / 1048576),
    ]);
  } catch {
    break;
  }
  const m = { ...rss(), wasm, heap };
  const p = (picos[etapa] ??= { ...m });
  for (const k in m) p[k] = Math.max(p[k], m[k]);
  if (etapa === "q") break;
}
console.log(`\n${rotulo}: pico por etapa (MB; wasm = memória linear, renderer = RSS da aba)`);
console.table(picos);
await ctx.close();

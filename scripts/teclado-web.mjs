// Teclado virtual do celular (18/12/2026): no Chrome headless com toque e
// 360x640, toca um campo do jogo, digita pelo <input> escondido (insertText),
// apaga (Backspace e o `input` deleteContentBackward com keydown 229 do
// Android) e sai com Enter; capturas em <saida>. `pc` confere o teclado
// fisico a 1900x1000 (sem letra duplicada).
//
//   ./scripts/build-web.sh --out /tmp/web
//   (cd /tmp/web && python3 -m http.server 8137 --bind 127.0.0.1 &)
//   mkdir -p /tmp/pw && cp scripts/teclado-web.mjs /tmp/pw/ && (cd /tmp/pw && npm i playwright-core@1)
//   # nome do tecnico: Novo jogo, Enter (passo 2), toca o campo
//   node /tmp/pw/teclado-web.mjs http://127.0.0.1:8137 /tmp/cap celular " Samuel" 180 341 k:Enter 180 198
//   node /tmp/pw/teclado-web.mjs http://127.0.0.1:8137 /tmp/cap-pc pc " Samuel" k:Enter k:Enter 880 356
//
// Passos: "x y" toca (ou clica, no pc); "k:Tecla" aperta a tecla no canvas.
import { chromium } from "playwright-core";
const [base, out, modo, texto, ...xy] = process.argv.slice(2);
const celular = !modo.endsWith("pc"); // "olhar"/"celular" ou "pc"/"olhar-pc"
const browser = await chromium.launch({
  executablePath: "/usr/bin/google-chrome", headless: true,
  args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader"],
});
const ctx = await browser.newContext(celular
  ? { viewport: { width: 360, height: 640 }, hasTouch: true, isMobile: true, deviceScaleFactor: 1 }
  : { viewport: { width: 1900, height: 1000 } });
const page = await ctx.newPage();
const erros = [];
page.on("pageerror", (e) => erros.push(String(e)));
page.on("console", (m) => { if (m.type() === "error") erros.push(m.text()); });
await page.goto(base);
await page.waitForTimeout(12000);
const shot = (n) => page.screenshot({ path: `${out}/${n}.png` });
const ativo = () => page.evaluate(() => document.activeElement?.id || document.activeElement?.tagName);
const cdp = await ctx.newCDPSession(page);
// dedo de verdade: 120 ms entre tocar e soltar (o tap instantaneo do
// Playwright aperta e solta no mesmo quadro e o Bevy nao ve o clique)
const tocar = async (x, y) => {
  if (!celular) return page.mouse.click(x, y, { delay: 80 });
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
  await page.waitForTimeout(120);
  await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
};
// passos: pares "x y" tocam; "k:Tecla" aperta a tecla no canvas
const passos = [];
for (let i = 0; i < xy.length; i++) {
  if (xy[i].startsWith("k:")) passos.push(xy[i]);
  else passos.push([Number(xy[i]), Number(xy[++i])]);
}
await shot("0-inicio");
for (const [i, p] of passos.entries()) {
  if (typeof p === "string") await page.keyboard.press(p.slice(2));
  else await tocar(p[0], p[1]);
  await page.waitForTimeout(1500);
  await shot(`${i + 1}-passo`);
}
console.log("foco depois dos toques:", await ativo(), "inputmode:", await page.evaluate(() => document.getElementById("teclado").inputMode));
if (modo === "celular") {
  await page.keyboard.insertText(texto);
  await page.waitForTimeout(800);
  await shot("a-digitou");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Backspace");
  await page.waitForTimeout(800);
  await shot("b-apagou-2");
  await page.keyboard.insertText("x");
  await page.waitForTimeout(800);
  await shot("c-digitou-x");
  // Android: keydown 229/Unidentified e o input deleteContentBackward
  await page.evaluate(() => {
    const c = document.getElementById("teclado");
    c.dispatchEvent(new KeyboardEvent("keydown", { key: "Unidentified", keyCode: 229, bubbles: true }));
    c.value = c.value.slice(0, -1);
    c.dispatchEvent(new InputEvent("input", { inputType: "deleteContentBackward", bubbles: true }));
  });
  await page.waitForTimeout(800);
  await shot("d-backspace-android");
  console.log("foco antes do Enter:", await ativo());
  await page.keyboard.press("Enter");
  await page.waitForTimeout(800);
  await shot("e-enter");
  console.log("foco depois do Enter:", await ativo());
} else if (modo === "pc") {
  await page.keyboard.type(texto);
  await page.keyboard.press("Backspace");
  await page.waitForTimeout(800);
  await shot("a-pc-digitou");
  console.log("foco no pc:", await ativo());
}
console.log("erros:", JSON.stringify(erros));
await browser.close();

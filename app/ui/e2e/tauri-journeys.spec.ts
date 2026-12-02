import { execFileSync, spawn, type ChildProcess } from 'node:child_process';
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { expect, test } from '@playwright/test';

const REPO_ROOT = resolve(import.meta.dirname, '../../..');
const FIXTURE_UJ3 = resolve(import.meta.dirname, 'fixtures/uj3-low-confidence.uaifoot');
const PACK_PATH = resolve(REPO_ROOT, 'app/ui/public/packs/sample-2027.uaipack');

function runCli(args: string[]): string {
  return execFileSync('cargo', ['run', '--quiet', '-p', 'uaifoot-cli', '--', ...args], {
    cwd: REPO_ROOT,
    encoding: 'utf-8',
    timeout: 120_000,
  });
}

function parseReplayHash(output: string): string {
  const match = /content_hash\s+([0-9a-f]{64})/.exec(output);
  if (!match?.[1]) {
    throw new Error(`content_hash blake3 nao encontrado na saida do CLI:\n${output}`);
  }
  return match[1];
}

function resolveDesktopBinary(): string {
  const fromEnv = process.env.TAURI_APP_BINARY?.trim();
  if (fromEnv && existsSync(fromEnv)) {
    return fromEnv;
  }
  const exe = process.platform === 'win32' ? 'uaifoot-desktop.exe' : 'uaifoot-desktop';
  const candidates = [
    resolve(REPO_ROOT, 'app/src-tauri/target/release', exe),
    resolve(REPO_ROOT, 'app/src-tauri/target/debug', exe),
  ];
  for (const candidate of candidates) {
    if (existsSync(candidate)) {
      return candidate;
    }
  }
  throw new Error(
    `Binario desktop Tauri nao encontrado. Compile com \`cargo build --manifest-path app/src-tauri/Cargo.toml\` ou defina TAURI_APP_BINARY.`,
  );
}

class WebDriverClient {
  constructor(
    private readonly baseUrl: string,
    private readonly sessionId: string,
  ) {}

  static async create(baseUrl: string, appBinary: string): Promise<WebDriverClient> {
    const res = await fetch(`${baseUrl}/session`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        capabilities: {
          alwaysMatch: {
            'tauri:options': {
              application: appBinary,
            },
          },
        },
      }),
    });
    const json = (await res.json()) as {
      value?: { sessionId?: string; error?: string; message?: string };
      sessionId?: string;
    };
    const sid = json.value?.sessionId ?? json.sessionId;
    if (!res.ok || !sid) {
      throw new Error(
        `Falha ao criar sessao tauri-driver (${res.status}): ${JSON.stringify(json)}`,
      );
    }
    return new WebDriverClient(baseUrl, sid);
  }

  async execute<T>(script: string, args: unknown[] = []): Promise<T> {
    const res = await fetch(`${this.baseUrl}/session/${this.sessionId}/execute/sync`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ script, args }),
    });
    const json = (await res.json()) as { value: T & { error?: string; message?: string } };
    if (!res.ok || (json.value && typeof json.value === 'object' && 'error' in json.value)) {
      throw new Error(`WebDriver execute falhou: ${JSON.stringify(json)}`);
    }
    return json.value;
  }

  async waitFor<T>(
    predicateScript: string,
    args: unknown[] = [],
    timeoutMs = 30_000,
    description = 'condicao WebDriver',
  ): Promise<T> {
    const deadline = Date.now() + timeoutMs;
    while (Date.now() < deadline) {
      const value = await this.execute<T>(predicateScript, args);
      if (value) {
        return value;
      }
      await new Promise((r) => setTimeout(r, 150));
    }
    throw new Error(`Timeout aguardando ${description} apos ${timeoutMs}ms`);
  }

  async click(selector: string): Promise<void> {
    await this.waitFor<boolean>(
      `const el = document.querySelector(arguments[0]);
       if (!el || el.disabled) return false;
       el.click();
       return true;`,
      [selector],
      20_000,
      `clique em ${selector}`,
    );
  }

  async setInputValue(selector: string, value: string): Promise<void> {
    await this.waitFor<boolean>(
      `const el = document.querySelector(arguments[0]);
       if (!el) return false;
       const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value')?.set;
       setter?.call(el, arguments[1]);
       el.dispatchEvent(new Event('input', { bubbles: true }));
       el.dispatchEvent(new Event('change', { bubbles: true }));
       return true;`,
      [selector, value],
      20_000,
      `preenchimento de ${selector}`,
    );
  }

  async assertNoHorizontalOverflow(): Promise<void> {
    const metrics = await this.execute<{
      scrollWidth: number;
      clientWidth: number;
      innerWidth: number;
      innerHeight: number;
    }>(`return {
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
      innerWidth: window.innerWidth,
      innerHeight: window.innerHeight,
    };`);
    expect(metrics.scrollWidth, 'scroll horizontal no desktop').toBeLessThanOrEqual(
      metrics.clientWidth,
    );
    expect(metrics.innerWidth).toBeGreaterThanOrEqual(1366);
    expect(metrics.innerHeight).toBeGreaterThanOrEqual(700);
  }

  async close(): Promise<void> {
    await fetch(`${this.baseUrl}/session/${this.sessionId}`, { method: 'DELETE' }).catch(
      () => undefined,
    );
  }
}

async function waitForDriverReady(baseUrl: string, timeoutMs = 15_000): Promise<void> {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(`${baseUrl}/status`);
      if (res.ok) {
        return;
      }
    } catch {
      // driver ainda subindo
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`tauri-driver nao respondeu em ${baseUrl} apos ${timeoutMs}ms`);
}

interface Uj5HandoffMeta {
  clubName: string;
  gameDateBr: string;
  blake3Hash: string;
}

test.describe('Jornadas UJ-1, UJ-3 e UJ-5 no Desktop via tauri-driver (1366x768)', () => {
  let workDir: string;
  let savesDir: string;
  let driverProc: ChildProcess | null = null;
  let driver: WebDriverClient | null = null;
  let driverLogs = '';
  let driverError: Error | null = null;
  let uj5Expected: Uj5HandoffMeta;
  let uj5FromHandoff = false;

  test.beforeAll(async () => {
    workDir = mkdtempSync(join(tmpdir(), 'uaifoot-tauri-e2e-'));
    savesDir = join(workDir, 'saves');
    const configDir = join(workDir, 'config');
    mkdirSync(savesDir, { recursive: true });
    mkdirSync(configDir, { recursive: true });

    // Garante sample-2027.uaipack disponivel para UAIFOOT_PACKS_DIR
    const packsDir = join(workDir, 'packs');
    mkdirSync(packsDir, { recursive: true });
    const targetPack = join(packsDir, 'sample-2027.uaipack');
    if (existsSync(PACK_PATH)) {
      copyFileSync(PACK_PATH, targetPack);
    } else {
      runCli(['pack', 'build', 'data/sample', '-o', targetPack]);
    }

    // Copia fixture UJ-3 para a pasta de saves isolada do desktop
    copyFileSync(FIXTURE_UJ3, join(savesDir, 'uj3-low-confidence.uaifoot'));

    // Prepara save UJ-5: se UAIFOOT_UJ5_HANDOFF_DIR estiver definido, exige os dois arquivos sem fallback silencioso
    const handoffDir = process.env.UAIFOOT_UJ5_HANDOFF_DIR?.trim();
    if (handoffDir) {
      const handoffSave = join(handoffDir, 'uj5-browser-export.uaifoot');
      const handoffMeta = join(handoffDir, 'uj5-browser-export.json');
      if (!existsSync(handoffSave) || !existsSync(handoffMeta)) {
        throw new Error(
          `UAIFOOT_UJ5_HANDOFF_DIR definido (${handoffDir}), mas artefatos ausentes: ${handoffSave} / ${handoffMeta}`,
        );
      }
      copyFileSync(handoffSave, join(savesDir, 'uj5-browser-export.uaifoot'));
      uj5Expected = JSON.parse(readFileSync(handoffMeta, 'utf-8')) as Uj5HandoffMeta;
      uj5FromHandoff = true;
    } else {
      // Execucao standalone sem handoff do navegador: usa fixture data/sample com hash blake3 verificado
      const fallbackSave = join(savesDir, 'uj5-browser-export.uaifoot');
      copyFileSync(FIXTURE_UJ3, fallbackSave);
      const blake3Hash = parseReplayHash(runCli(['replay', fallbackSave]));
      uj5Expected = {
        clubName: '',
        gameDateBr: '',
        blake3Hash,
      };
    }

    const appBinary = resolveDesktopBinary();
    const driverUrl = process.env.TAURI_DRIVER_URL?.trim() || 'http://127.0.0.1:4444';

    if (!process.env.TAURI_DRIVER_URL) {
      const driverBin = process.platform === 'win32' ? 'tauri-driver.exe' : 'tauri-driver';
      const env: NodeJS.ProcessEnv = {
        ...process.env,
        UAIFOOT_PACKS_DIR: packsDir,
        UAIFOOT_SAVES_DIR: savesDir,
        XDG_CONFIG_HOME: configDir,
        XDG_DATA_HOME: join(workDir, 'data'),
      };
      driverProc = spawn(driverBin, [], {
        env,
        stdio: 'pipe',
      });
      const appendLog = (chunk: Buffer) => {
        driverLogs = (driverLogs + chunk.toString('utf-8')).slice(-8192);
      };
      driverProc.stdout?.on('data', appendLog);
      driverProc.stderr?.on('data', appendLog);
      driverProc.on('error', (err) => {
        driverError = err;
      });
      try {
        await waitForDriverReady(driverUrl);
      } catch (err) {
        const detail = driverError ? `${driverError.message}\n` : '';
        throw new Error(`${String(err)}\n${detail}tauri-driver logs:\n${driverLogs}`);
      }
      if (driverError) {
        throw driverError;
      }
    }

    driver = await WebDriverClient.create(driverUrl, appBinary);
  });

  test.afterAll(async () => {
    if (driver) {
      await driver.close();
      driver = null;
    }
    if (driverProc) {
      driverProc.kill();
      driverProc = null;
    }
    if (workDir) {
      rmSync(workDir, { recursive: true, force: true });
    }
  });

  test('UJ-1 no desktop: novo jogo -> ficha -> proposta -> Inicio sem overflow em 1366x768', async () => {
    expect(driver).not.toBeNull();
    const wd = driver!;

    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="pack-step"]'));`,
      [],
      20_000,
      'tela novo-jogo',
    );
    await wd.assertNoHorizontalOverflow();

    // Etapa 1 -> Ficha
    await wd.click('button.uaifoot-btn-primary');
    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="ficha-step"]'));`,
      [],
      15_000,
      'etapa ficha',
    );
    await wd.setInputValue('[data-testid="ficha-step"] input[type="text"]', 'Tecnico Desktop');
    await wd.waitFor<boolean>(
      `const el = document.querySelector('[data-testid="previsao-reputacao"]');
       return Boolean(el && /\\d+/.test(el.textContent || ''));`,
      [],
      20_000,
      'previsao de reputacao',
    );
    await wd.click('button.uaifoot-btn-primary');

    // Etapa 3 (opcoes) -> Etapa 4 (criar)
    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="opcoes-step"]'));`,
      [],
      10_000,
      'etapa opcoes',
    );
    await wd.click('button.uaifoot-btn-primary');
    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="criar-step"]'));`,
      [],
      10_000,
      'etapa criar',
    );
    await wd.click('button.uaifoot-btn-primary');

    // Propostas
    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="propostas-screen"]'));`,
      [],
      20_000,
      'tela propostas',
    );
    for (let i = 0; i < 6; i += 1) {
      const hasGrid = await wd.execute<boolean>(
        `return Boolean(document.querySelector('[data-testid="offer-compare-grid"]'));`,
      );
      if (hasGrid) break;
      await wd.execute(`
        const btn = document.querySelector('main button.uaifoot-btn-primary');
        if (btn && !btn.disabled) btn.click();
      `);
      await new Promise((r) => setTimeout(r, 250));
    }

    const chosenClub = await wd.waitFor<string>(
      `const h3 = document.querySelector('article[data-testid^="offer-card-"] h3');
       return h3 ? (h3.textContent || '').trim() : '';`,
      [],
      15_000,
      'lista de propostas',
    );
    await wd.click('article[data-testid^="offer-card-"] button.uaifoot-btn-primary');
    await wd.click('[role="dialog"] button.uaifoot-btn-primary');

    const clubOnInicio = await wd.waitFor<string>(
      `if (!document.querySelector('[data-testid="inicio-screen"]')) return '';
       const el = document.querySelector('[data-testid="topbar-club-name"]');
       return el ? (el.textContent || '').trim() : '';`,
      [],
      20_000,
      'Inicio com clube ativo',
    );
    expect(clubOnInicio).toBe(chosenClub);
    await wd.assertNoHorizontalOverflow();
  });

  test('UJ-3 no desktop: fixture baixa confianca -> Alerta -> Ultimato -> Demissao -> novas propostas', async () => {
    expect(driver).not.toBeNull();
    const wd = driver!;

    await wd.click('[data-testid="topbar-saves-link"]');
    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="save-slot-uj3-low-confidence"]'));`,
      [],
      15_000,
      'slot uj3-low-confidence',
    );
    await wd.click('[data-testid="save-slot-load-uj3-low-confidence"]');
    await wd.waitFor<boolean>(
      `const status = document.querySelector('[role="status"]');
       const loadBtn = document.querySelector('[data-testid="save-slot-load-uj3-low-confidence"]');
       const text = status ? (status.textContent || '') : '';
       return /Carreira ".*uj3-low-confidence.*" carregada/i.test(text) &&
              Boolean(loadBtn && !loadBtn.disabled) &&
              Boolean(document.querySelector('[data-testid="saves-continue-btn"]'));`,
      [],
      15_000,
      'toast de confirmacao do save UJ-3 carregado',
    );
    await wd.click('[data-testid="saves-continue-btn"]');

    let sawAlert = false;
    let sawUltimatum = false;
    let sawDismissal = false;

    for (let step = 0; step < 30; step += 1) {
      const state = await wd.execute<{
        path: string;
        goalText: string;
        boardVal: number | null;
        blocked: boolean;
      }>(`
        const goal = document.querySelector('[data-testid="confidence-goal"]');
        const bar = document.querySelector('[data-testid="confidence-board"] [role="meter"]');
        const blocked = Boolean(document.querySelector('[data-testid="topbar-advance-blocked"]'));
        return {
          path: window.location.pathname,
          goalText: goal ? (goal.textContent || '').trim() : '',
          boardVal: bar ? Number(bar.getAttribute('aria-valuenow')) : null,
          blocked,
        };
      `);

      if (state.path.includes('/demissao')) {
        sawDismissal = true;
        break;
      }

      if (state.path.includes('/caixa-entrada') || state.blocked) {
        if (!state.path.includes('/caixa-entrada')) {
          await wd.click('[data-testid="nav-item-caixa-entrada"]');
        }
        await wd.waitFor<boolean>(
          `return Boolean(document.querySelector('[data-testid="inbox-screen"]'));`,
          [],
          10_000,
          'caixa de entrada',
        );
        for (let i = 0; i < 8; i += 1) {
          const clicked = await wd.execute<boolean>(`
            const btn = document.querySelector('[data-testid="inbox-screen"] article button');
            if (!btn || btn.disabled) return false;
            btn.click();
            return true;
          `);
          if (!clicked) break;
          await new Promise((r) => setTimeout(r, 150));
        }
        await wd.click('[data-testid="nav-item-inicio"]');
        continue;
      }

      if (!sawAlert && /Alerta:/i.test(state.goalText)) {
        expect(state.boardVal).not.toBeNull();
        expect(state.boardVal!).toBeLessThan(50);
        expect(sawUltimatum).toBe(false);
        sawAlert = true;
      }
      if (!sawUltimatum && /Ultimato:/i.test(state.goalText)) {
        expect(sawAlert).toBe(true);
        expect(state.boardVal).not.toBeNull();
        expect(state.boardVal!).toBeLessThan(30);
        sawUltimatum = true;
      }

      const prevDate = await wd.execute<string>(
        `return (document.querySelector('[data-testid="topbar-date"]')?.textContent || '').trim();`,
      );
      await wd.click('[data-testid="topbar-advance-btn"]');
      await wd.waitFor<boolean>(
        `if (window.location.pathname.includes('/demissao')) return true;
         if (window.location.pathname.includes('/caixa-entrada')) return true;
         if (document.querySelector('[data-testid="topbar-advance-blocked"]')) return true;
         const dateEl = document.querySelector('[data-testid="topbar-date"]');
         const btn = document.querySelector('[data-testid="topbar-advance-btn"]');
         const curDate = dateEl ? (dateEl.textContent || '').trim() : '';
         return Boolean(btn && !btn.disabled && curDate && curDate !== arguments[0]);`,
        [prevDate],
        30_000,
        'conclusao do avanco UJ-3',
      );
    }

    expect(sawAlert).toBe(true);
    expect(sawUltimatum).toBe(true);
    expect(sawDismissal).toBe(true);

    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="demissao-screen"]'));`,
      [],
      10_000,
      'tela de demissao',
    );
    await wd.assertNoHorizontalOverflow();
    await wd.click('[data-testid="demissao-go-offers"]');

    for (let i = 0; i < 20; i += 1) {
      const count = await wd.execute<number>(
        `return document.querySelectorAll('article[data-testid^="offer-card-"]').length;`,
      );
      if (count >= 1) break;
      await wd.execute(`
        const btn = document.querySelector('main button.uaifoot-btn-primary');
        if (btn && !btn.disabled) btn.click();
      `);
      await new Promise((r) => setTimeout(r, 200));
    }

    const offerCount = await wd.execute<number>(
      `return document.querySelectorAll('article[data-testid^="offer-card-"]').length;`,
    );
    expect(offerCount).toBeGreaterThanOrEqual(1);
    await wd.assertNoHorizontalOverflow();
  });

  test('UJ-5 no desktop: importa .uaifoot exportado no navegador e confirma mesmo dia, clube e hash blake3', async () => {
    expect(driver).not.toBeNull();
    const wd = driver!;

    // Abre /saves via navegacao SPA
    await wd.execute(`window.history.pushState({}, '', '/saves'); window.dispatchEvent(new PopStateEvent('popstate'));`);
    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="save-slot-uj5-browser-export"]'));`,
      [],
      15_000,
      'slot uj5-browser-export',
    );

    await wd.click('[data-testid="save-slot-load-uj5-browser-export"]');
    await wd.waitFor<boolean>(
      `const status = document.querySelector('[role="status"]');
       const loadBtn = document.querySelector('[data-testid="save-slot-load-uj5-browser-export"]');
       const text = status ? (status.textContent || '') : '';
       return /Carreira ".*uj5-browser-export.*" carregada/i.test(text) &&
              Boolean(loadBtn && !loadBtn.disabled) &&
              Boolean(document.querySelector('[data-testid="saves-continue-btn"]'));`,
      [],
      15_000,
      'toast de confirmacao do save UJ-5 carregado',
    );

    // Grava um novo slot no desktop a partir da sessao recem-carregada para validar o hash blake3 no host desktop
    await wd.setInputValue('[data-testid="save-slot-name-input"]', 'UJ5 Desktop Verify');
    await wd.click('[data-testid="save-slot-submit"]');
    await wd.waitFor<boolean>(
      `return Boolean(document.querySelector('[data-testid="save-slot-uj5-desktop-verify"]'));`,
      [],
      15_000,
      'slot uj5-desktop-verify',
    );

    const desktopSavedPath = join(savesDir, 'uj5-desktop-verify.uaifoot');
    expect(existsSync(desktopSavedPath)).toBe(true);
    const desktopBlake3 = parseReplayHash(runCli(['replay', desktopSavedPath]));
    expect(desktopBlake3).toBe(uj5Expected.blake3Hash);

    await wd.click('[data-testid="saves-continue-btn"]');
    const loadedInfo = await wd.waitFor<{ club: string; date: string }>(
      `if (!document.querySelector('[data-testid="inicio-screen"]')) return null;
       const club = document.querySelector('[data-testid="topbar-club-name"]')?.textContent?.trim() || '';
       const date = document.querySelector('[data-testid="topbar-date"]')?.textContent?.trim() || '';
       return club && date ? { club, date } : null;`,
      [],
      15_000,
      'Inicio apos carregar save UJ-5',
    );

    if (uj5FromHandoff) {
      expect(uj5Expected.clubName.length).toBeGreaterThan(0);
      expect(uj5Expected.gameDateBr.length).toBeGreaterThan(0);
      expect(loadedInfo.club).toBe(uj5Expected.clubName);
      expect(loadedInfo.date).toBe(uj5Expected.gameDateBr);
    } else {
      expect(loadedInfo.club.length).toBeGreaterThan(0);
      expect(loadedInfo.date).toMatch(/^\d{2}\/\d{2}\/\d{4}$/);
    }
    await wd.assertNoHorizontalOverflow();
  });
});

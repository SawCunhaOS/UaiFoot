import { existsSync } from 'node:fs';
import { chromium, defineConfig } from '@playwright/test';

function resolveChromiumLaunch(): { channel?: string; launchOptions?: { executablePath: string } } {
  if (process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH) {
    return { launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH } };
  }
  try {
    const bundled = chromium.executablePath();
    if (bundled && existsSync(bundled)) {
      return {};
    }
  } catch {
    // Fallback para browser do sistema abaixo
  }
  if (existsSync('/usr/bin/google-chrome')) {
    return { channel: 'chrome' };
  }
  return {};
}

const launch = resolveChromiumLaunch();

export default defineConfig({
  testDir: './e2e',
  fullyParallel: false,
  retries: 0,
  reporter: 'list',
  use: {
    baseURL: 'http://127.0.0.1:1420',
    viewport: { width: 1366, height: 768 },
    ...launch,
  },
  webServer: {
    command: 'pnpm dev --host 127.0.0.1 --port 1420',
    url: 'http://127.0.0.1:1420',
    reuseExistingServer: !process.env.CI,
    timeout: 30_000,
  },
});

import { defineConfig, devices } from '@playwright/test';

const runningTauri = process.argv.some(
  (arg) => arg.includes('tauri-journeys') || arg.includes('tauri-driver'),
);

export default defineConfig({
  testDir: './e2e',
  fullyParallel: false,
  retries: 0,
  timeout: 120_000,
  expect: {
    timeout: 20_000,
  },
  reporter: 'list',
  use: {
    baseURL: 'http://127.0.0.1:1420',
    viewport: { width: 1366, height: 768 },
  },
  projects: runningTauri
    ? [
        {
          name: 'tauri-driver',
          testMatch: /tauri-journeys\.spec\.ts/,
        },
      ]
    : [
        {
          name: 'chromium',
          testIgnore: /tauri-journeys\.spec\.ts/,
          use: {
            ...devices['Desktop Chrome'],
            viewport: { width: 1366, height: 768 },
            ...(process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH
              ? {
                  launchOptions: {
                    executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH,
                  },
                }
              : {}),
          },
        },
        {
          name: 'firefox',
          testIgnore: /tauri-journeys\.spec\.ts/,
          use: {
            ...devices['Desktop Firefox'],
            viewport: { width: 1366, height: 768 },
            ...(process.env.PLAYWRIGHT_FIREFOX_EXECUTABLE_PATH
              ? {
                  launchOptions: {
                    executablePath: process.env.PLAYWRIGHT_FIREFOX_EXECUTABLE_PATH,
                  },
                }
              : {}),
          },
        },
        {
          name: 'webkit',
          testIgnore: /tauri-journeys\.spec\.ts/,
          use: {
            ...devices['Desktop Safari'],
            viewport: { width: 1366, height: 768 },
            ...(process.env.PLAYWRIGHT_WEBKIT_EXECUTABLE_PATH
              ? {
                  launchOptions: {
                    executablePath: process.env.PLAYWRIGHT_WEBKIT_EXECUTABLE_PATH,
                  },
                }
              : {}),
          },
        },
      ],
  ...(runningTauri
    ? {}
    : {
        webServer: {
          command: 'pnpm preview --host 127.0.0.1 --port 1420 --strictPort',
          url: 'http://127.0.0.1:1420',
          reuseExistingServer: !process.env.CI,
          timeout: 30_000,
        },
      }),
});

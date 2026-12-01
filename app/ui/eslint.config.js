import js from '@eslint/js';
import globals from 'globals';
import reactHooks from 'eslint-plugin-react-hooks';
import tseslint from 'typescript-eslint';

export default tseslint.config(
  { ignores: ['dist/**', 'src/wasm/**', 'node_modules/**', 'test-results/**', 'playwright-report/**'] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: ['src/**/*.{ts,tsx}'],
    languageOptions: {
      ecmaVersion: 2022,
      globals: {
        ...globals.browser,
        ...globals.worker,
      },
    },
    plugins: {
      'react-hooks': reactHooks,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
      '@typescript-eslint/no-unused-vars': ['error', { argsIgnorePattern: '^_' }],
    },
  },
  {
    // Regra de fronteira da Story 6.1: telas e componentes nunca importam
    // adaptadores de plataforma nem acessam storage direto do navegador.
    files: [
      'src/screens/**/*.{ts,tsx}',
      'src/components/**/*.{ts,tsx}',
      'src/theme/**/*.{ts,tsx}',
    ],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            {
              group: ['@tauri-apps/*'],
              message: 'Telas e componentes devem usar apenas GameClient, nunca @tauri-apps/*.',
            },
            {
              group: ['**/worker', '**/worker.ts', '**/TauriClient*', '**/WorkerClient*'],
              message: 'Importe apenas a fronteira GameClient, nunca transportes concretos.',
            },
          ],
        },
      ],
      'no-restricted-globals': [
        'error',
        {
          name: 'localStorage',
          message: 'Use GameClient.settings em vez de localStorage direto.',
        },
        {
          name: 'sessionStorage',
          message: 'Use estado em memoria ou GameClient em vez de sessionStorage.',
        },
        {
          name: 'indexedDB',
          message: 'IndexedDB e exclusivo do Web Worker (GameClient.saves).',
        },
      ],
    },
  },
);

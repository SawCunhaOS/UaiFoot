/// <reference lib="webworker" />

import type { WorkerRequest, WorkerResponse } from './WorkerClient';

interface WasmBindings {
  default: () => Promise<unknown>;
  init_web: () => void;
  app_info_json: () => string;
}

let wasmReady: Promise<WasmBindings | null> | null = null;

async function loadWasm(): Promise<WasmBindings | null> {
  if (!wasmReady) {
    wasmReady = (async () => {
      try {
        // Artefato gerado por `pnpm wasm:build` (ignorado pelo Git).
        const specifier = '../wasm/uaifoot_web.js';
        const mod = (await import(/* @vite-ignore */ specifier)) as WasmBindings;
        await mod.default();
        mod.init_web();
        return mod;
      } catch {
        return null;
      }
    })();
  }
  return wasmReady;
}

async function handleRequest(req: WorkerRequest): Promise<string> {
  switch (req.method) {
    case 'app_info_json': {
      const wasm = await loadWasm();
      if (wasm) {
        return wasm.app_info_json();
      }
      return JSON.stringify({
        appVersion: '0.1.0',
        packId: null,
        platform: 'web',
      });
    }
    case 'saves_list_json':
      return JSON.stringify([]);
    case 'settings_get_json':
      return JSON.stringify({ theme: 'dark', fontScale: 1 });
  }
}

self.addEventListener('message', (event: MessageEvent<WorkerRequest>) => {
  const req = event.data;
  void handleRequest(req)
    .then((payload) => {
      const res: WorkerResponse = { id: req.id, ok: true, payload };
      self.postMessage(res);
    })
    .catch((err: unknown) => {
      const message = err instanceof Error ? err.message : String(err);
      const res: WorkerResponse = { id: req.id, ok: false, code: 'engine', message };
      self.postMessage(res);
    });
});

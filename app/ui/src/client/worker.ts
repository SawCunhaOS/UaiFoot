/// <reference lib="webworker" />

import type { WorkerRequest, WorkerResponse } from './WorkerClient';
import type { AppSettings, GameClientErrorCode, ViewKey } from './types';

interface WasmBindings {
  default: () => Promise<unknown>;
  init_web: () => void;
  app_info_json: () => string;
  view_json: (keyJson: string) => string;
  new_game_json: (reqJson: string) => void;
  send_command_json: (cmdJson: string) => void;
  saves_list_json: () => string;
  saves_load: (id: string) => void;
  saves_export_bytes: (id: string) => Uint8Array;
  settings_get_json: () => string;
  settings_set_json: (nextJson: string) => void;
}

interface WasmFalhaLike {
  tipo?: string;
  mensagem?: string;
  logs?: string[];
}

let wasmReady: Promise<WasmBindings | null> | null = null;
let fallbackSettings: AppSettings = { theme: 'dark', fontScale: 1 };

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

export function mapErrorCode(err: unknown): {
  code: GameClientErrorCode;
  message: string;
  logs?: string[];
} {
  if (err && typeof err === 'object' && 'tipo' in err && 'mensagem' in err) {
    const falha = err as WasmFalhaLike;
    const code: GameClientErrorCode =
      falha.tipo === 'panico' || falha.tipo === 'inutilizada'
        ? 'panic'
        : falha.tipo === 'serializacao'
          ? 'serialization'
          : 'engine';
    return {
      code,
      message: falha.mensagem ?? 'Falha no motor WASM',
      ...(Array.isArray(falha.logs) ? { logs: falha.logs } : {}),
    };
  }
  if (err instanceof SyntaxError) {
    return {
      code: 'serialization',
      message: err.message,
    };
  }
  return {
    code: 'engine',
    message: err instanceof Error ? err.message : String(err),
  };
}

function parseFallbackSettings(nextJson: string): AppSettings {
  const parsed: unknown = JSON.parse(nextJson);
  if (!parsed || typeof parsed !== 'object') {
    throw new SyntaxError('Configuracoes invalidas: objeto esperado');
  }
  const candidate = parsed as Record<string, unknown>;
  const theme = candidate.theme;
  if (theme !== 'dark' && theme !== 'light') {
    throw new SyntaxError(`Tema invalido nas configuracoes: ${String(theme)}`);
  }
  const fontScale = candidate.fontScale;
  if (typeof fontScale !== 'number' || !Number.isFinite(fontScale)) {
    throw new SyntaxError(`Escala de fonte invalida nas configuracoes: ${String(fontScale)}`);
  }
  return { theme, fontScale };
}

export function fallbackViewJson(keyJson: string): string {
  const key = JSON.parse(keyJson) as ViewKey;
  switch (key) {
    case 'about':
      return JSON.stringify({
        appVersion: '0.1.0',
        packId: null,
        hasSession: false,
        currentDate: null,
        seed: null,
      });
    case 'home':
      return JSON.stringify({
        packId: null,
        currentDate: null,
        clubName: null,
        pendingUrgentCount: 0,
        balanceCents: 0,
        metadata: [],
      });
    case 'inbox':
      return JSON.stringify({ unreadCount: 0, urgentCount: 0 });
    case 'calendar':
      return JSON.stringify({ currentDate: null, upcomingMatches: 0 });
    case 'career':
      return JSON.stringify({ hasSession: false, packId: null, coachName: null });
    default:
      throw new SyntaxError(`ViewKey desconhecida: ${String(key)}`);
  }
}

export async function handleRequest(
  req: WorkerRequest,
): Promise<{ payload?: string; bytes?: Uint8Array }> {
  const wasm = await loadWasm();
  switch (req.method) {
    case 'app_info_json':
      return {
        payload: wasm
          ? wasm.app_info_json()
          : JSON.stringify({
              appVersion: '0.1.0',
              packId: null,
              platform: 'web',
            }),
      };
    case 'view_json': {
      const keyJson = req.payload ?? '"about"';
      return {
        payload: wasm ? wasm.view_json(keyJson) : fallbackViewJson(keyJson),
      };
    }
    case 'new_game_json': {
      const reqJson = req.payload ?? '{}';
      if (wasm) {
        wasm.new_game_json(reqJson);
        return {};
      }
      throw new Error('Modulo WASM indisponivel para iniciar novo jogo');
    }
    case 'send_command_json': {
      const cmdJson = req.payload ?? '{}';
      if (wasm) {
        wasm.send_command_json(cmdJson);
        return {};
      }
      throw new Error('Modulo WASM indisponivel para enviar comando');
    }
    case 'saves_list_json':
      return {
        payload: wasm ? wasm.saves_list_json() : JSON.stringify([]),
      };
    case 'saves_save':
      throw new Error('Salvar no navegador disponivel a partir da Story 6.13');
    case 'saves_load': {
      const id = req.payload ?? '';
      if (wasm) {
        wasm.saves_load(id);
        return {};
      }
      throw new Error(`save \`${id}\` nao encontrado`);
    }
    case 'saves_delete':
      throw new Error('Excluir save no navegador disponivel a partir da Story 6.13');
    case 'saves_import_bytes':
      throw new Error('Importar save no navegador disponivel a partir da Story 6.13');
    case 'saves_export_bytes': {
      const id = req.payload ?? '';
      if (wasm) {
        return { bytes: wasm.saves_export_bytes(id) };
      }
      throw new Error(`save \`${id}\` nao encontrado`);
    }
    case 'settings_get_json':
      return {
        payload: wasm ? wasm.settings_get_json() : JSON.stringify(fallbackSettings),
      };
    case 'settings_set_json': {
      const nextJson = req.payload ?? '{}';
      if (wasm) {
        wasm.settings_set_json(nextJson);
      } else {
        fallbackSettings = parseFallbackSettings(nextJson);
      }
      return {};
    }
    default:
      throw new Error(`Metodo desconhecido no Web Worker: ${String((req as { method?: unknown }).method)}`);
  }
}

if (typeof WorkerGlobalScope !== 'undefined' && self instanceof WorkerGlobalScope) {
  self.addEventListener('message', (event: MessageEvent<WorkerRequest>) => {
    const req = event.data;
    void handleRequest(req)
      .then((result) => {
        const res: WorkerResponse = {
          id: req.id,
          ok: true,
          ...(result.payload !== undefined ? { payload: result.payload } : {}),
          ...(result.bytes !== undefined ? { bytes: result.bytes } : {}),
        };
        self.postMessage(res);
      })
      .catch((err: unknown) => {
        const mapped = mapErrorCode(err);
        const res: WorkerResponse = {
          id: req.id,
          ok: false,
          code: mapped.code,
          message: mapped.message,
          ...(mapped.logs ? { logs: mapped.logs } : {}),
        };
        self.postMessage(res);
      });
  });
}

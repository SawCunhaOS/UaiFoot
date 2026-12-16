/// <reference lib="webworker" />

import {
  IdbSaveStorage,
  IdbSettingsStorage,
  sanitizeSlotId,
  toStructuredStorageError,
  validateSlotId,
} from './idbStorage';
import type { WorkerRequest, WorkerResponse } from './WorkerClient';
import type {
  AppSettings,
  CalendarRequest,
  CalendarView,
  GameClientErrorCode,
  HomeView,
  OffersView,
  ViewKey,
} from './types';

export interface WasmBindings {
  default: () => Promise<unknown>;
  init_web: () => void;
  app_info_json: () => string;
  view_json: (keyJson: string) => string;
  calendar_json?: (requestJson: string) => string;
  player_json?: (playerId: number) => string;
  new_game_json: (reqJson: string, packBytes: Uint8Array) => void;
  preview_new_game_json?: (reqJson: string, packBytes: Uint8Array) => string;
  send_command_json: (cmdJson: string) => void;
  advance_step_json?: () => string;
  match_step_json?: (untilJson: string) => string;
  autosave_bytes?: () => Uint8Array;
  saves_list_json: () => string;
  saves_load: (id: string) => void;
  saves_export_bytes: (id: string) => Uint8Array;
  saves_validate_bytes_json?: (bytes: Uint8Array) => string;
  saves_load_bytes_json?: (bytes: Uint8Array) => string;
  saves_encode_current_bytes?: () => Uint8Array;
  session_summary_json?: () => string;
  settings_get_json: () => string;
  settings_set_json: (nextJson: string) => void;
  log_lines_json?: () => string;
  replay_log_json?: () => string;
}

interface WebSaveSummary {
  clubName: string;
  gameDate: string;
  appVersion: string;
  packId: string;
  formatVersion: number;
  contentHash: string;
}

interface WasmFalhaLike {
  tipo?: string;
  mensagem?: string;
  logs?: string[];
}

export interface WorkerHandleDeps {
  wasm?: WasmBindings | null;
  fetchPack?: (packId: string) => Promise<Uint8Array>;
  storage?: IdbSaveStorage;
  settingsStorage?: IdbSettingsStorage;
}

let wasmReady: Promise<WasmBindings | null> | null = null;
let fallbackSettings: AppSettings = { theme: 'dark', fontScale: 1 };
let defaultStorage: IdbSaveStorage | null = null;
let defaultSettingsStorage: IdbSettingsStorage | null = null;

function hasIndexedDb(): boolean {
  return typeof self !== 'undefined' && 'indexedDB' in self && Boolean(self.indexedDB);
}

function getStorage(injected?: IdbSaveStorage): IdbSaveStorage {
  if (injected) {
    return injected;
  }
  if (!defaultStorage) {
    defaultStorage = new IdbSaveStorage();
  }
  return defaultStorage;
}

function getSettingsStorage(injected?: IdbSettingsStorage): IdbSettingsStorage {
  if (injected) {
    return injected;
  }
  if (!defaultSettingsStorage) {
    defaultSettingsStorage = new IdbSettingsStorage();
  }
  return defaultSettingsStorage;
}

function structuredError(code: string, message: string): Error {
  return new Error(JSON.stringify({ code, message }));
}

function resolveSlotId(rawName: string): { id: string; displayName: string } {
  const trimmed = rawName.trim();
  const displayName = trimmed.length > 0 ? trimmed : 'Carreira';
  const rawId = sanitizeSlotId(displayName);
  const id = rawId.startsWith('autosave-') ? `slot-${rawId}` : rawId;
  validateSlotId(id);
  return { id, displayName };
}

const wasmModules =
  typeof import.meta.glob === 'function'
    ? import.meta.glob<WasmBindings>('../wasm/uaifoot_web.js')
    : {};

async function loadWasm(): Promise<WasmBindings | null> {
  if (!wasmReady) {
    wasmReady = (async () => {
      try {
        // Artefato gerado por `pnpm wasm:build` (ignorado pelo Git).
        const loader = wasmModules['../wasm/uaifoot_web.js'];
        const mod = loader
          ? await loader()
          : ((await import(/* @vite-ignore */ '../wasm/uaifoot_web.js')) as WasmBindings);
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
  const structuredStorage = toStructuredStorageError(err);
  if (structuredStorage) {
    return {
      code: 'engine',
      message: structuredStorage,
    };
  }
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
  if (
    typeof fontScale !== 'number' ||
    !Number.isFinite(fontScale) ||
    fontScale < 0.85 ||
    fontScale > 1.35
  ) {
    throw new SyntaxError(`Escala de fonte invalida nas configuracoes: ${String(fontScale)}`);
  }
  const sanitized: AppSettings = { theme, fontScale };
  if (candidate.language !== undefined) {
    if (candidate.language !== 'pt-BR') {
      throw new SyntaxError(`Idioma invalido nas configuracoes: ${String(candidate.language)}`);
    }
    sanitized.language = candidate.language;
  }
  if (candidate.liveSpeed !== undefined) {
    if (candidate.liveSpeed !== 1 && candidate.liveSpeed !== 2 && candidate.liveSpeed !== 4) {
      throw new SyntaxError(
        `Velocidade da rodada ao vivo invalida: ${String(candidate.liveSpeed)}`,
      );
    }
    sanitized.liveSpeed = candidate.liveSpeed;
  }
  return sanitized;
}

const WEB_AUTOSAVE_ID = 'autosave-1';

const PACK_ID_RE = /^[A-Za-z0-9._-]+$/;

/** Le `packs/<packId>.uaipack` do proprio site (pre-cache do Service Worker). */
async function defaultFetchPack(packId: string): Promise<Uint8Array> {
  const baseHref =
    typeof self !== 'undefined' && self.location ? self.location.href : import.meta.url;
  const relPath = baseHref.includes('/src/client/')
    ? `../../packs/${packId}.uaipack`
    : `../packs/${packId}.uaipack`;
  const res = await fetch(new URL(relPath, baseHref));
  if (!res.ok) {
    throw new Error(`pack \`${packId}\` ausente ou ilegivel`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

async function loadPackFor(reqJson: string, deps: WorkerHandleDeps): Promise<Uint8Array> {
  const packId = (JSON.parse(reqJson) as { packId?: unknown }).packId;
  if (typeof packId !== 'string' || !PACK_ID_RE.test(packId) || packId.includes('..')) {
    throw new Error(`pack \`${String(packId)}\` ausente ou ilegivel`);
  }
  return (deps.fetchPack ?? defaultFetchPack)(packId);
}

const EMPTY_HOME: HomeView = {
  currentDate: null,
  club: null,
  nextMatch: null,
  confidence: null,
  mainStandings: null,
  feed: [],
};

const EMPTY_OFFERS: OffersView = {
  mode: null,
  currentDate: null,
  hasClub: false,
  offers: [],
  awaitingNextBatch: false,
  pendingResponse: false,
  freeClubs: [],
  divisions: [],
  states: [],
};

/** O mes corrente do meu clube, o mesmo recorte de `view('calendar')`. */
const DEFAULT_CALENDAR_REQUEST = '{"year":null,"month":null,"scope":"myClub"}';

/** Sem motor: o mesmo `CalendarView` vazio que ele devolve sem sessao. */
function fallbackCalendarJson(requestJson: string): string {
  const request = JSON.parse(requestJson) as CalendarRequest;
  const view: CalendarView = {
    today: null,
    hasClub: false,
    year: request.year ?? 0,
    month: request.month ?? 0,
    scope: request.scope,
    days: [],
    upcoming: [],
  };
  return JSON.stringify(view);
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
      return JSON.stringify(EMPTY_HOME);
    case 'inbox':
      return JSON.stringify({
        hasSession: false,
        items: [],
        pendingCount: 0,
        urgentCount: 0,
        blockingCount: 0,
      });
    case 'calendar':
      return fallbackCalendarJson(DEFAULT_CALENDAR_REQUEST);
    case 'career':
      return JSON.stringify({ hasSession: false, packId: null, coachName: null });
    case 'offers':
      return JSON.stringify(EMPTY_OFFERS);
    case 'settings':
      return JSON.stringify({ hasSession: false, fixed: null, adjustable: null });
    case 'seasonEnd':
      return JSON.stringify({
        hasSeasonEnd: false,
        seasonYear: null,
        nextSeasonYear: null,
        boardEvaluation: null,
        competitions: [],
        bestPlayer: null,
        teamOfTheSeason: [],
      });
    case 'dismissal':
      return JSON.stringify({
        active: false,
        clubId: null,
        club: null,
        date: null,
        severanceCents: 0,
        reputationBefore: 0,
        reputationAfter: 0,
        reputationDelta: 0,
        reasonKey: '',
        seed: 0,
      });
    case 'tactics':
      return JSON.stringify({
        clubId: null,
        grid: [],
        players: [],
        panel: null,
        suggestions: [],
        problems: [],
      });
    case 'preMatch':
    case 'matchLive':
      return 'null';
    case 'squad':
      return JSON.stringify({ clubId: null, clubName: null, professionals: [], youth: [] });
    default:
      throw new SyntaxError(`ViewKey desconhecida: ${String(key)}`);
  }
}

export async function handleRequest(
  req: WorkerRequest,
  deps: WorkerHandleDeps = {},
): Promise<{ payload?: string; bytes?: Uint8Array }> {
  const wasm = deps.wasm !== undefined ? deps.wasm : await loadWasm();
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
    case 'calendar_json': {
      const requestJson = req.payload ?? DEFAULT_CALENDAR_REQUEST;
      if (!wasm) {
        return { payload: fallbackCalendarJson(requestJson) };
      }
      if (!wasm.calendar_json) {
        throw structuredError('internal', 'Modulo WASM sem suporte ao calendario');
      }
      return { payload: wasm.calendar_json(requestJson) };
    }
    case 'player_json': {
      // sem motor nao ha atleta: a UI trata a recusa como ficha inexistente
      if (!wasm?.player_json) {
        throw structuredError('internal', 'Modulo WASM sem suporte a ficha do jogador');
      }
      return { payload: wasm.player_json(Number(req.payload)) };
    }
    case 'new_game_json': {
      const reqJson = req.payload ?? '{}';
      if (wasm) {
        wasm.new_game_json(reqJson, await loadPackFor(reqJson, deps));
        (deps.storage ?? defaultStorage)?.releaseAllLocks();
        return {};
      }
      throw new Error('Modulo WASM indisponivel para iniciar novo jogo');
    }
    case 'preview_new_game_json': {
      const reqJson = req.payload ?? '{}';
      if (wasm?.preview_new_game_json) {
        return {
          payload: wasm.preview_new_game_json(reqJson, await loadPackFor(reqJson, deps)),
        };
      }
      throw new Error('Modulo WASM indisponivel para a previa do novo jogo');
    }
    case 'send_command_json': {
      const cmdJson = req.payload ?? '{}';
      if (wasm) {
        wasm.send_command_json(cmdJson);
        return {};
      }
      throw new Error('Modulo WASM indisponivel para enviar comando');
    }
    case 'advance_step_json': {
      if (wasm?.advance_step_json) {
        return { payload: wasm.advance_step_json() };
      }
      throw new Error('Modulo WASM indisponivel para avancar o tempo');
    }
    case 'match_step_json': {
      if (wasm?.match_step_json) {
        return { payload: wasm.match_step_json(req.payload ?? '') };
      }
      throw new Error('Modulo WASM indisponivel para a rodada ao vivo');
    }
    case 'saves_autosave': {
      if (!wasm?.autosave_bytes || !wasm?.session_summary_json) {
        throw structuredError('internal', 'Modulo WASM indisponivel para o autosave');
      }
      // `autosave_bytes` zera o contador no motor: o resumo (e o hash) so valem depois dele.
      // A gravacao roda no Worker, fora da thread de UI.
      // ponytail: um unico slot de autosave na web (o desktop guarda os 2 ultimos)
      const bytes = wasm.autosave_bytes();
      const summary = JSON.parse(wasm.session_summary_json()) as WebSaveSummary | null;
      if (!summary) {
        throw structuredError('not_found', 'Nenhuma sessao ativa para o autosave');
      }
      await getStorage(deps.storage).putSlot({
        id: WEB_AUTOSAVE_ID,
        name: 'Autosave',
        clubName: summary.clubName,
        gameDate: summary.gameDate,
        appVersion: summary.appVersion,
        packId: summary.packId,
        formatVersion: summary.formatVersion,
        isAutosave: true,
        updatedAtIso: new Date().toISOString(),
        status: 'ok',
        bytes,
        contentHash: summary.contentHash,
      });
      return {};
    }
    case 'saves_list_json': {
      if (!deps.storage && !hasIndexedDb()) {
        return { payload: wasm ? wasm.saves_list_json() : JSON.stringify([]) };
      }
      const storage = getStorage(deps.storage);
      const slots = await storage.listSlots();
      return { payload: JSON.stringify(slots) };
    }
    case 'saves_save': {
      if (!wasm?.saves_encode_current_bytes || !wasm?.session_summary_json) {
        throw structuredError('internal', 'Modulo WASM indisponivel para salvar carreira');
      }
      const storage = getStorage(deps.storage);
      const { id, displayName } = resolveSlotId(req.payload ?? '');
      const bytes = wasm.saves_encode_current_bytes();
      const summaryRaw = wasm.session_summary_json();
      const summary = JSON.parse(summaryRaw) as WebSaveSummary | null;
      if (!summary) {
        throw structuredError('not_found', 'Nenhuma sessao ativa para salvar');
      }
      const meta = await storage.putSlot(
        {
          id,
          name: displayName,
          clubName: summary.clubName,
          gameDate: summary.gameDate,
          appVersion: summary.appVersion,
          packId: summary.packId,
          formatVersion: summary.formatVersion,
          isAutosave: false,
          updatedAtIso: new Date().toISOString(),
          status: 'ok',
          bytes,
          contentHash: summary.contentHash,
        },
        { holdOwnership: true },
      );
      return { payload: JSON.stringify(meta) };
    }
    case 'saves_load': {
      const id = req.payload ?? '';
      validateSlotId(id);
      if (!wasm?.saves_load_bytes_json) {
        throw structuredError('internal', 'Modulo WASM indisponivel para carregar carreira');
      }
      const storage = getStorage(deps.storage);
      const alreadyOwned = storage.getOwnedSlotIds().includes(id);
      const record = await storage.getSlot(id, { holdOwnership: true, releaseOthers: false });
      if (!record) {
        throw structuredError('not_found', `save \`${id}\` nao encontrado`);
      }
      try {
        const summaryJson = wasm.saves_load_bytes_json(record.bytes);
        storage.releaseOtherLocks(id);
        return { payload: summaryJson };
      } catch (err) {
        if (!alreadyOwned) {
          storage.releaseSlotLock(id);
        }
        throw err;
      }
    }
    case 'saves_delete': {
      const id = req.payload ?? '';
      validateSlotId(id);
      const storage = getStorage(deps.storage);
      await storage.deleteSlot(id);
      return {};
    }
    case 'saves_import_bytes': {
      if (!wasm?.saves_validate_bytes_json) {
        throw structuredError('internal', 'Modulo WASM indisponivel para validar .uaifoot');
      }
      if (!(req.bytes instanceof Uint8Array)) {
        throw structuredError('corrupted', 'Arquivo .uaifoot vazio ou invalido');
      }
      // Validacao obrigatoria em `uaifoot-save` (via `uaifoot-web`) antes de gravar no IndexedDB.
      const summaryRaw = wasm.saves_validate_bytes_json(req.bytes);
      const summary = JSON.parse(summaryRaw) as WebSaveSummary;
      const suggestedName = (req.payload ?? '').trim() || summary.clubName || 'Carreira Importada';
      const { id: baseId, displayName: baseDisplayName } = resolveSlotId(suggestedName);
      const storage = getStorage(deps.storage);
      const existingIds = new Set((await storage.listSlots()).map((slot) => slot.id));
      let id = baseId;
      let displayName = baseDisplayName;
      if (existingIds.has(id)) {
        let suffix = 2;
        while (existingIds.has(`${baseId}-${suffix}`)) {
          suffix += 1;
        }
        id = `${baseId}-${suffix}`;
        displayName = `${baseDisplayName} (${suffix})`;
        validateSlotId(id);
      }
      const meta = await storage.putSlot(
        {
          id,
          name: displayName,
          clubName: summary.clubName,
          gameDate: summary.gameDate,
          appVersion: summary.appVersion,
          packId: summary.packId,
          formatVersion: summary.formatVersion,
          isAutosave: false,
          updatedAtIso: new Date().toISOString(),
          status: 'ok',
          bytes: req.bytes,
          contentHash: summary.contentHash,
        },
        { holdOwnership: false },
      );
      return { payload: JSON.stringify(meta) };
    }
    case 'saves_export_bytes': {
      const id = req.payload ?? '';
      validateSlotId(id);
      const storage = getStorage(deps.storage);
      const record = await storage.getSlot(id, { holdOwnership: false });
      if (!record) {
        throw structuredError('not_found', `save \`${id}\` nao encontrado`);
      }
      return { bytes: record.bytes };
    }
    case 'saves_status_json': {
      if (!deps.storage && !hasIndexedDb()) {
        return { payload: JSON.stringify({ lockHeldByOtherTab: false }) };
      }
      const storage = getStorage(deps.storage);
      const lockState = await storage.detectOtherTabLock();
      return { payload: JSON.stringify(lockState) };
    }
    case 'settings_get_json': {
      if (deps.settingsStorage || hasIndexedDb()) {
        try {
          const persisted = await getSettingsStorage(deps.settingsStorage).getSettings();
          if (persisted) {
            return { payload: JSON.stringify(parseFallbackSettings(JSON.stringify(persisted))) };
          }
        } catch {
          // Fallback para memoria/WASM se o IndexedDB estiver indisponivel ou o registro invalido
        }
      }
      return {
        payload: wasm ? wasm.settings_get_json() : JSON.stringify(fallbackSettings),
      };
    }
    case 'settings_set_json': {
      const nextJson = req.payload ?? '{}';
      const sanitized = parseFallbackSettings(nextJson);
      const sanitizedJson = JSON.stringify(sanitized);
      // WASM primeiro: se recusar, o IndexedDB nao guarda o que o motor nao aceitou
      if (wasm) {
        wasm.settings_set_json(sanitizedJson);
      }
      if (deps.settingsStorage || hasIndexedDb()) {
        await getSettingsStorage(deps.settingsStorage).putSettings(sanitized);
      }
      fallbackSettings = sanitized;
      return {};
    }
    case 'bug_report_collect': {
      let autosaveBytes: Uint8Array | undefined;
      if (deps.storage || hasIndexedDb()) {
        try {
          const storage = getStorage(deps.storage);
          const slots = await storage.listSlots();
          const latestAutosave = slots
            .filter((s) => s.isAutosave)
            .sort((a, b) => b.updatedAtIso.localeCompare(a.updatedAtIso))[0];
          const targetId = latestAutosave?.id ?? WEB_AUTOSAVE_ID;
          const record = await storage.getSlot(targetId, { holdOwnership: false });
          if (record && record.bytes.byteLength > 0) {
            autosaveBytes = record.bytes;
          }
        } catch {
          // Sem autosave acessivel: relatorio continua apenas com replay e logs
        }
      }

      let replayJson = '[]';
      if (wasm?.replay_log_json) {
        try {
          replayJson = wasm.replay_log_json();
        } catch {
          replayJson = '[]';
        }
      }

      let logs: string[] = [];
      if (wasm?.log_lines_json) {
        try {
          const parsed: unknown = JSON.parse(wasm.log_lines_json());
          if (Array.isArray(parsed)) {
            logs = parsed.filter((line): line is string => typeof line === 'string');
          }
        } catch {
          logs = [];
        }
      }

      return {
        payload: JSON.stringify({ replayJson, logs }),
        ...(autosaveBytes ? { bytes: autosaveBytes } : {}),
      };
    }
    default:
      throw new Error(
        `Metodo desconhecido no Web Worker: ${String((req as { method?: unknown }).method)}`,
      );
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

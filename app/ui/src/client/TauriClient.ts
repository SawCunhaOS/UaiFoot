import { invoke } from '@tauri-apps/api/core';
import type { GameClient } from './GameClient';
import {
  GameClientError,
  normalizeGlobalSettings,
  parseJsonContract,
  parseStructuredEngineError,
  parseStructuredSaveError,
  type AdvanceStepDto,
  type AppInfo,
  type AppSettings,
  type BugReportResult,
  type GlobalSettings,
  type GlobalSettingsPatch,
  type MatchStepOutcomeDto,
  type MatchStepUntilDto,
  type NewGamePreview,
  type NewGameRequest,
  type PlayerDrawerView,
  type SaveSlotMeta,
  type SettingsCapabilities,
  type UserCommand,
  type CalendarRequest,
  type CalendarView,
  type ViewKey,
  type ViewMap,
} from './types';

export type TauriInvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

export class TauriClient implements GameClient {
  private readonly invokeFn: TauriInvokeFn;

  constructor(invokeFn: TauriInvokeFn = invoke) {
    this.invokeFn = invokeFn;
  }

  private async call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    try {
      return await this.invokeFn<T>(cmd, args);
    } catch (err) {
      if (err instanceof GameClientError) {
        throw err;
      }
      const message = err instanceof Error ? err.message : String(err);
      const saveError = parseStructuredSaveError(message);
      if (saveError) {
        throw new GameClientError('engine', saveError.message, [], saveError);
      }
      const engineError = parseStructuredEngineError(message);
      if (engineError) {
        throw new GameClientError(engineError.kind, engineError.message);
      }
      throw new GameClientError('transport', message);
    }
  }

  readonly jogo = {
    appInfoRaw: async (): Promise<string> => this.call<string>('app_info_json'),
    appInfo: async (): Promise<AppInfo> =>
      parseJsonContract<AppInfo>(await this.call<string>('app_info_json')),
    newGame: async (cfg: NewGameRequest): Promise<void> => {
      await this.call<void>('new_game_json', { reqJson: JSON.stringify(cfg) });
    },
    previewNewGame: async (cfg: NewGameRequest): Promise<NewGamePreview> =>
      parseJsonContract<NewGamePreview>(
        await this.call<string>('preview_new_game_json', { reqJson: JSON.stringify(cfg) }),
      ),
    send: async (cmd: UserCommand): Promise<void> => {
      await this.call<void>('send_command_json', { cmdJson: JSON.stringify(cmd) });
    },
    advanceStep: async (): Promise<AdvanceStepDto> =>
      parseJsonContract<AdvanceStepDto>(await this.call<string>('advance_step_json')),
    matchStep: async (until: MatchStepUntilDto): Promise<MatchStepOutcomeDto> =>
      parseJsonContract<MatchStepOutcomeDto>(
        await this.call<string>('match_step_json', { untilJson: JSON.stringify(until) }),
      ),
    calendar: async (request: CalendarRequest): Promise<CalendarView> =>
      parseJsonContract<CalendarView>(await this.call<string>('calendar_json', { request })),
    player: async (playerId: number): Promise<PlayerDrawerView> =>
      parseJsonContract<PlayerDrawerView>(await this.call<string>('player_json', { playerId })),
    autosave: async (): Promise<void> => {
      await this.call<string>('save_autosave');
    },
    viewRaw: async (key: ViewKey): Promise<string> => this.call<string>('view_json', { key }),
    view: async <K extends ViewKey>(key: K): Promise<ViewMap[K]> =>
      parseJsonContract<ViewMap[K]>(await this.call<string>('view_json', { key })),
  };

  readonly saves = {
    list: async (): Promise<SaveSlotMeta[]> =>
      parseJsonContract<SaveSlotMeta[]>(await this.call<string>('saves_list_json')),
    save: async (name: string): Promise<SaveSlotMeta> =>
      parseJsonContract<SaveSlotMeta>(await this.call<string>('save_slot', { name })),
    load: async (id: string): Promise<void> => {
      await this.call<void>('saves_load', { id });
    },
    delete: async (id: string): Promise<void> => {
      await this.call<void>('delete_slot', { id });
    },
    exportSave: async (id: string): Promise<string | null> =>
      this.call<string | null>('export_save', { id }),
    importSave: async (): Promise<SaveSlotMeta | null> => {
      const raw = await this.call<string | null>('import_save');
      return raw ? parseJsonContract<SaveSlotMeta>(raw) : null;
    },
    exportBytes: async (id: string): Promise<Uint8Array> => {
      const raw = await this.call<unknown>('saves_export_bytes', { id });
      if (raw instanceof Uint8Array) {
        return raw;
      }
      if (Array.isArray(raw)) {
        return new Uint8Array(raw);
      }
      throw new GameClientError(
        'invalid_response',
        'Resposta binaria invalida ao exportar save pelo host desktop',
      );
    },
  };

  readonly settings = {
    capabilities: {
      supportsThreads: true,
      supportsCustomSavesDir: true,
    } satisfies SettingsCapabilities,
    get: async (): Promise<AppSettings> =>
      parseJsonContract<AppSettings>(await this.call<string>('settings_get_json')),
    set: async (next: AppSettings): Promise<void> => {
      await this.call<void>('settings_set_json', { nextJson: JSON.stringify(next) });
    },
    update: async (patch: GlobalSettingsPatch): Promise<GlobalSettings> => {
      const current = normalizeGlobalSettings(
        await this.settings.get(),
        this.settings.capabilities,
      );
      const merged = normalizeGlobalSettings(
        {
          ...current,
          ...patch,
          ...(patch.threads === undefined && 'threads' in patch ? { threads: undefined } : {}),
          ...(patch.savesDir === undefined && 'savesDir' in patch ? { savesDir: undefined } : {}),
        },
        this.settings.capabilities,
      );
      await this.settings.set(merged);
      return merged;
    },
  };

  readonly bugReport = {
    generate: async (extraLogs?: readonly string[]): Promise<BugReportResult> =>
      parseJsonContract<BugReportResult>(
        await this.call<string>('generate_bug_report', {
          extraLogs: extraLogs ? [...extraLogs] : [],
        }),
      ),
  };

  readonly recover = async (): Promise<void> => {
    // No desktop o motor roda em thread isolada; retornar ao inicio e suficiente.
  };
}

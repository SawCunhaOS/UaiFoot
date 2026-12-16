import { describe, expect, it, vi } from 'vitest';
import { fallbackViewJson, handleRequest, mapErrorCode, type WasmBindings } from '@/client/worker';
import type { IdbSettingsStorage } from '@/client/idbStorage';
import type { WorkerRequest } from '@/client/WorkerClient';

describe('worker.ts (dispatch, fallback views e mapeamento de erros)', () => {
  it('mapeia erros WASM, SyntaxError e Error generico para GameClientErrorCode', () => {
    expect(
      mapErrorCode({ tipo: 'engine', mensagem: 'pack ausente', logs: ['ERROR pack'] }),
    ).toEqual({
      code: 'engine',
      message: 'pack ausente',
      logs: ['ERROR pack'],
    });
    expect(mapErrorCode({ tipo: 'serializacao', mensagem: 'json invalido' })).toEqual({
      code: 'serialization',
      message: 'json invalido',
    });
    expect(mapErrorCode({ tipo: 'panico', mensagem: 'unreachable' })).toEqual({
      code: 'panic',
      message: 'unreachable',
    });
    expect(mapErrorCode({ tipo: 'inutilizada', mensagem: 'instancia morta' })).toEqual({
      code: 'panic',
      message: 'instancia morta',
    });
    expect(mapErrorCode(new SyntaxError('Unexpected token'))).toEqual({
      code: 'serialization',
      message: 'Unexpected token',
    });
    expect(mapErrorCode(new Error('falha generica'))).toEqual({
      code: 'engine',
      message: 'falha generica',
    });
  });

  it('gera JSON valido para todas as ViewKeys no fallback e rejeita chave desconhecida', () => {
    for (const key of [
      'about',
      'home',
      'inbox',
      'calendar',
      'career',
      'offers',
      'settings',
      'seasonEnd',
      'dismissal',
      'squad',
      'tactics',
      'preMatch',
      'matchLive',
    ] as const) {
      const raw = fallbackViewJson(JSON.stringify(key));
      expect(() => JSON.parse(raw)).not.toThrow();
    }
    expect(JSON.parse(fallbackViewJson('"preMatch"'))).toBeNull();
    expect(JSON.parse(fallbackViewJson('"tactics"'))).toEqual({
      clubId: null,
      grid: [],
      players: [],
      panel: null,
      suggestions: [],
      problems: [],
    });
    expect(Object.keys(JSON.parse(fallbackViewJson('"home"'))).sort()).toEqual(
      ['club', 'confidence', 'currentDate', 'feed', 'mainStandings', 'nextMatch'],
    );
    expect(Object.keys(JSON.parse(fallbackViewJson('"calendar"'))).sort()).toEqual([
      'days',
      'hasClub',
      'month',
      'scope',
      'today',
      'upcoming',
      'year',
    ]);
    expect(Object.keys(JSON.parse(fallbackViewJson('"offers"'))).sort()).toEqual([
      'awaitingNextBatch',
      'currentDate',
      'divisions',
      'freeClubs',
      'hasClub',
      'mode',
      'offers',
      'pendingResponse',
      'states',
    ]);
    expect(Object.keys(JSON.parse(fallbackViewJson('"inbox"'))).sort()).toEqual([
      'blockingCount',
      'hasSession',
      'items',
      'pendingCount',
      'urgentCount',
    ]);
    expect(() => fallbackViewJson('"desconhecida"')).toThrow(SyntaxError);
  });

  it('player_json entrega o id numerico ao wasm e recusa sem motor', async () => {
    const player_json = vi.fn(() => '{"id":7}');
    const wasm = { player_json } as unknown as WasmBindings;
    const req = { id: 1, method: 'player_json', payload: '7' } as const;
    const res = await handleRequest(req, { wasm });
    expect(player_json).toHaveBeenCalledWith(7);
    expect(res.payload).toBe('{"id":7}');
    await expect(handleRequest(req, { wasm: null })).rejects.toThrow();
  });

  it('calendar_json no fallback ecoa o recorte pedido', async () => {
    const res = await handleRequest(
      { id: 1, method: 'calendar_json', payload: '{"year":2027,"month":3,"scope":"allCompetitions"}' },
      { wasm: null },
    );
    expect(JSON.parse(res.payload ?? '{}')).toMatchObject({
      year: 2027,
      month: 3,
      scope: 'allCompetitions',
      days: [],
    });
  });

  it('calendar_json repassa o pedido ao wasm e devolve a resposta dele', async () => {
    const calendar_json = vi.fn(() => '{"year":2027}');
    const wasm = { calendar_json } as unknown as WasmBindings;
    const payload = '{"year":2027,"month":3,"scope":"allCompetitions"}';
    const res = await handleRequest({ id: 1, method: 'calendar_json', payload }, { wasm });
    expect(calendar_json).toHaveBeenCalledWith(payload);
    expect(res.payload).toBe('{"year":2027}');
  });

  it('despacha requisicoes no modo fallback e valida settings_set_json', async () => {
    const info = await handleRequest({ id: 1, method: 'app_info_json' });
    expect(JSON.parse(info.payload ?? '{}')).toEqual({
      appVersion: '0.1.0',
      packId: null,
      platform: 'web',
    });

    const about = await handleRequest({ id: 2, method: 'view_json', payload: '"about"' });
    expect(JSON.parse(about.payload ?? '{}')).toMatchObject({
      appVersion: '0.1.0',
      packId: null,
      hasSession: false,
    });

    const saves = await handleRequest({ id: 3, method: 'saves_list_json' });
    expect(saves.payload).toBe('[]');

    await handleRequest({
      id: 4,
      method: 'settings_set_json',
      payload: JSON.stringify({ theme: 'light', fontScale: 1.25 }),
    });
    const updated = await handleRequest({ id: 5, method: 'settings_get_json' });
    expect(JSON.parse(updated.payload ?? '{}')).toEqual({ theme: 'light', fontScale: 1.25 });

    // Restaura padrao e verifica validacao de tema/fontScale invalidos
    await handleRequest({
      id: 6,
      method: 'settings_set_json',
      payload: JSON.stringify({ theme: 'dark', fontScale: 1 }),
    });

    await expect(
      handleRequest({
        id: 7,
        method: 'settings_set_json',
        payload: JSON.stringify({ theme: 'sepia', fontScale: 1 }),
      }),
    ).rejects.toBeInstanceOf(SyntaxError);

    await expect(
      handleRequest({
        id: 8,
        method: 'settings_set_json',
        payload: JSON.stringify({ theme: 'dark', fontScale: null }),
      }),
    ).rejects.toBeInstanceOf(SyntaxError);

    await expect(
      handleRequest({ id: 9, method: 'metodo_invalido' } as unknown as WorkerRequest),
    ).rejects.toThrow('Metodo desconhecido');
  });
});

describe('worker.ts (pack, wasm e settings)', () => {
  const pack = new Uint8Array([1, 2, 3]);
  const reqJson = JSON.stringify({ packId: 'mini', seed: '1', modo: 'livre' });

  function fakeWasm(extra: Partial<WasmBindings> = {}) {
    return {
      new_game_json: vi.fn(),
      preview_new_game_json: vi.fn(() => '{"previsao":null,"competicoes":[]}'),
      settings_get_json: vi.fn(() => '{"theme":"dark","fontScale":1}'),
      settings_set_json: vi.fn(),
      ...extra,
    } as unknown as WasmBindings & {
      new_game_json: ReturnType<typeof vi.fn>;
      preview_new_game_json: ReturnType<typeof vi.fn>;
      settings_set_json: ReturnType<typeof vi.fn>;
    };
  }

  it('entrega os bytes do pack ao wasm em new_game_json e preview_new_game_json', async () => {
    const wasm = fakeWasm();
    const fetchPack = vi.fn(async () => pack);
    await handleRequest({ id: 1, method: 'new_game_json', payload: reqJson }, { wasm, fetchPack });
    expect(fetchPack).toHaveBeenCalledWith('mini');
    expect(wasm.new_game_json).toHaveBeenCalledWith(reqJson, pack);
    const out = await handleRequest(
      { id: 2, method: 'preview_new_game_json', payload: reqJson },
      { wasm, fetchPack },
    );
    expect(wasm.preview_new_game_json).toHaveBeenCalledWith(reqJson, pack);
    expect(out.payload).toBe('{"previsao":null,"competicoes":[]}');
  });

  it('packId com caminho lanca antes de chamar fetchPack', async () => {
    const wasm = fakeWasm();
    const fetchPack = vi.fn(async () => pack);
    const bad = JSON.stringify({ packId: '../x' });
    for (const method of ['new_game_json', 'preview_new_game_json'] as const) {
      await expect(
        handleRequest({ id: 1, method, payload: bad }, { wasm, fetchPack }),
      ).rejects.toThrow('ausente ou ilegivel');
    }
    expect(fetchPack).not.toHaveBeenCalled();
  });

  it('rejeita fontScale fora de 0,85-1,35', async () => {
    for (const fontScale of [0.84, 1.36]) {
      await expect(
        handleRequest({
          id: 1,
          method: 'settings_set_json',
          payload: JSON.stringify({ theme: 'dark', fontScale }),
        }),
      ).rejects.toBeInstanceOf(SyntaxError);
    }
  });

  it('settings_set_json grava no wasm antes do IndexedDB', async () => {
    const ordem: string[] = [];
    const wasm = fakeWasm({ settings_set_json: vi.fn(() => void ordem.push('wasm')) });
    const settingsStorage = {
      putSettings: vi.fn(async () => void ordem.push('idb')),
    } as unknown as IdbSettingsStorage;
    await handleRequest(
      { id: 1, method: 'settings_set_json', payload: '{"theme":"dark","fontScale":1}' },
      { wasm, settingsStorage },
    );
    expect(ordem).toEqual(['wasm', 'idb']);

    const recusa = fakeWasm({
      settings_set_json: vi.fn(() => {
        throw new Error('recusado');
      }),
    });
    const idb = { putSettings: vi.fn() } as unknown as IdbSettingsStorage;
    await expect(
      handleRequest(
        { id: 2, method: 'settings_set_json', payload: '{"theme":"dark","fontScale":1}' },
        { wasm: recusa, settingsStorage: idb },
      ),
    ).rejects.toThrow('recusado');
    expect(idb.putSettings).not.toHaveBeenCalled();
  });

  it('settings_get_json ignora registro invalido do IndexedDB', async () => {
    const wasm = fakeWasm();
    const invalido = {
      getSettings: vi.fn(async () => ({ theme: 'dark', fontScale: 9 })),
    } as unknown as IdbSettingsStorage;
    const out = await handleRequest(
      { id: 1, method: 'settings_get_json' },
      { wasm, settingsStorage: invalido },
    );
    expect(JSON.parse(out.payload ?? '{}')).toEqual({ theme: 'dark', fontScale: 1 });
    const valido = {
      getSettings: vi.fn(async () => ({ theme: 'light', fontScale: 1.2 })),
    } as unknown as IdbSettingsStorage;
    const ok = await handleRequest(
      { id: 2, method: 'settings_get_json' },
      { wasm, settingsStorage: valido },
    );
    expect(JSON.parse(ok.payload ?? '{}')).toEqual({ theme: 'light', fontScale: 1.2 });
  });
});

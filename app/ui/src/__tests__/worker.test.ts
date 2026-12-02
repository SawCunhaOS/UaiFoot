import { describe, expect, it } from 'vitest';
import { fallbackViewJson, handleRequest, mapErrorCode } from '@/client/worker';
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
    for (const key of ['about', 'home', 'inbox', 'calendar', 'career'] as const) {
      const raw = fallbackViewJson(JSON.stringify(key));
      expect(() => JSON.parse(raw)).not.toThrow();
    }
    expect(() => fallbackViewJson('"desconhecida"')).toThrow(SyntaxError);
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

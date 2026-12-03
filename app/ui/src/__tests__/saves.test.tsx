import { createElement } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import { TauriClient } from '@/client/TauriClient';
import { GameClientError, type SaveSlotMeta } from '@/client/types';
import { SavesScreen } from '@/screens/saves/SavesScreen';
import { useSessionStore } from '@/state/sessionStore';

function makeSlot(overrides: Partial<SaveSlotMeta> = {}): SaveSlotMeta {
  return {
    id: 'carreira-mg',
    name: 'Carreira MG',
    clubName: 'Jatoba Rubro',
    gameDate: '2027-03-15',
    appVersion: '0.1.0',
    packId: 'sample-2027',
    formatVersion: 33,
    isAutosave: false,
    updatedAtIso: '2027-03-15T12:00:00Z',
    status: 'ok',
    ...overrides,
  };
}

function createMockGameClient(overrides: Partial<GameClient['saves']> = {}): GameClient {
  return {
    jogo: {
      appInfo: vi.fn(async () => ({
        appVersion: '0.1.0',
        packId: 'sample-2027',
        platform: 'desktop' as const,
      })),
      appInfoRaw: vi.fn(async () => '{}'),
      calendar: async () => ({}) as never,
      player: async () => ({}) as never,
      newGame: vi.fn(async () => undefined),
      send: vi.fn(async () => undefined),
      view: vi.fn(async () => ({}) as never),
      viewRaw: vi.fn(async () => '{}'),
    },
    saves: {
      list: vi.fn(async () => []),
      save: vi.fn(async (name: string) => makeSlot({ id: 'novo', name: name || 'Carreira' })),
      load: vi.fn(async () => undefined),
      delete: vi.fn(async () => undefined),
      exportSave: vi.fn(async () => '/tmp/carreira-mg.uaifoot'),
      importSave: vi.fn(async () => makeSlot({ id: 'importado', name: 'Importado' })),
      exportBytes: vi.fn(async () => new Uint8Array([1, 2, 3])),
      ...overrides,
    },
    settings: {
      get: vi.fn(async () => ({ theme: 'dark' as const, fontScale: 1 })),
      set: vi.fn(async () => undefined),
    },
  };
}

function renderSavesScreen(client: GameClient, queryClient?: QueryClient) {
  const qc =
    queryClient ??
    new QueryClient({
      defaultOptions: {
        queries: { retry: false },
      },
    });
  return {
    queryClient: qc,
    ...render(
      createElement(
        QueryClientProvider,
        { client: qc },
        createElement(GameClientContext.Provider, { value: client }, createElement(SavesScreen)),
      ),
    ),
  };
}

describe('SavesScreen e TauriClient.saves (Story 6.12)', () => {
  afterEach(() => {
    cleanup();
    useSessionStore.getState().resetSession();
  });
  it('lista slots exibindo nome, clube, data do jogo, versao, pack e sinaliza ilegivel sem quebrar lista', async () => {
    const slots: SaveSlotMeta[] = [
      makeSlot({
        id: 'slot-principal',
        name: 'Carreira Serie D',
        clubName: 'Jatoba Rubro',
        gameDate: '2027-04-20',
        appVersion: '0.1.0',
        packId: 'sample-2027',
      }),
      makeSlot({
        id: 'autosave-000002',
        name: 'Autosave #2',
        clubName: 'Jatoba Rubro',
        gameDate: '2027-04-19',
        isAutosave: true,
      }),
      makeSlot({
        id: 'slot-corrompido',
        name: 'Arquivo Quebrado',
        clubName: '',
        gameDate: '',
        appVersion: '',
        packId: '',
        formatVersion: 0,
        status: 'corrupted',
      }),
    ];

    const client = createMockGameClient({
      list: vi.fn(async () => slots),
    });

    renderSavesScreen(client);

    await screen.findByTestId('saves-list');

    const mainRow = screen.getByTestId('save-slot-slot-principal');
    expect(within(mainRow).getByText('Carreira Serie D')).toBeInTheDocument();
    expect(within(mainRow).getByText('Jatoba Rubro')).toBeInTheDocument();
    expect(within(mainRow).getByText('20/04/2027')).toBeInTheDocument();
    expect(within(mainRow).getByText('0.1.0')).toBeInTheDocument();
    expect(within(mainRow).getByText('sample-2027')).toBeInTheDocument();

    expect(screen.getByTestId('save-slot-autosave-autosave-000002')).toHaveTextContent('Autosave');

    const corruptedRow = screen.getByTestId('save-slot-slot-corrompido');
    expect(within(corruptedRow).getByTestId('save-slot-corrupted-slot-corrompido')).toBeInTheDocument();
    expect(within(corruptedRow).getByTestId('save-slot-load-slot-corrompido')).toBeDisabled();
  });

  it('exige ConfirmDialog explicito antes de excluir slot e so exclui ao confirmar', async () => {
    const slot = makeSlot({ id: 'slot-excluir', name: 'Slot Antigo' });
    const deleteFn = vi.fn(async () => undefined);
    const listFn = vi
      .fn<() => Promise<SaveSlotMeta[]>>()
      .mockResolvedValueOnce([slot])
      .mockResolvedValueOnce([]);

    const client = createMockGameClient({
      list: listFn,
      delete: deleteFn,
    });

    renderSavesScreen(client);
    await screen.findByTestId('save-slot-slot-excluir');

    // Clicar em Excluir abre ConfirmDialog sem chamar delete
    fireEvent.click(screen.getByTestId('save-slot-delete-slot-excluir'));
    const dialog = screen.getByTestId('confirm-dialog');
    expect(dialog).toBeInTheDocument();
    expect(within(dialog).getByText(/Slot Antigo/)).toBeInTheDocument();
    expect(deleteFn).not.toHaveBeenCalled();

    // Cancelar fecha sem excluir
    fireEvent.click(screen.getByTestId('confirm-dialog-cancel'));
    expect(screen.queryByTestId('confirm-dialog')).not.toBeInTheDocument();
    expect(deleteFn).not.toHaveBeenCalled();

    // Reabrir e confirmar executa a exclusao
    fireEvent.click(screen.getByTestId('save-slot-delete-slot-excluir'));
    fireEvent.click(screen.getByTestId('confirm-dialog-confirm'));

    await waitFor(() => {
      expect(deleteFn).toHaveBeenCalledTimes(1);
      expect(deleteFn).toHaveBeenCalledWith('slot-excluir');
    });
  });

  it('exibe mensagem i18n clara quando tenta carregar save com format_version incompativel', async () => {
    const incompatSlot = makeSlot({
      id: 'save-v99',
      name: 'Save Futuro',
      formatVersion: 99,
      status: 'incompatibleVersion',
    });

    const tauri = new TauriClient(async (cmd) => {
      if (cmd === 'saves_list_json') {
        return JSON.stringify([incompatSlot]) as never;
      }
      if (cmd === 'saves_load') {
        throw new Error(
          JSON.stringify({
            code: 'incompatible_version',
            foundVersion: 99,
            expectedVersion: 33,
            message: 'versao de formato incompativel',
          }),
        );
      }
      return null as never;
    });

    renderSavesScreen(tauri);
    await screen.findByTestId('save-slot-save-v99');

    expect(screen.getByTestId('save-slot-incompatible-save-v99')).toBeInTheDocument();

    fireEvent.click(screen.getByTestId('save-slot-load-save-v99'));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent(/v99/);
    expect(alert).toHaveTextContent(/v33/);
    expect(alert).toHaveTextContent(/sessão atual foi mantida/i);
  });

  it('exibe erro tipado em banner ao importar .uaifoot adulterado e trata erro de disco ao salvar', async () => {
    const client = createMockGameClient({
      list: vi.fn(async () => []),
      importSave: vi.fn(async () => {
        throw new GameClientError('engine', 'hash divergente', [], {
          code: 'hash_mismatch',
          message: 'save corrompido: o content_hash nao confere',
        });
      }),
      save: vi.fn(async () => {
        throw new GameClientError('engine', 'sem espaco', [], {
          code: 'io_error',
          message: 'erro de disco: no space left on device',
        });
      }),
    });

    renderSavesScreen(client);
    await screen.findByTestId('empty-state');

    // Importacao de arquivo adulterado
    fireEvent.click(screen.getByTestId('import-save-btn'));
    const importAlert = await screen.findByRole('alert');
    expect(importAlert).toHaveTextContent(/checksum inválido/i);

    // Erro de disco ao salvar
    fireEvent.change(screen.getByTestId('save-slot-name-input'), {
      target: { value: 'Carreira Teste' },
    });
    fireEvent.submit(screen.getByTestId('save-slot-form'));

    await waitFor(() => {
      expect(screen.getByRole('alert')).toHaveTextContent(/Falha ao gravar ou ler no disco/i);
    });
  });

  it('conecta TauriClient.saves aos comandos Tauri de salvar, exportar, importar e excluir', async () => {
    const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    const slot = makeSlot({ id: 'carreira-1', name: 'Carreira 1' });

    const tauri = new TauriClient(async (cmd, args) => {
      calls.push({ cmd, ...(args ? { args } : {}) });
      if (cmd === 'save_slot') return JSON.stringify(slot) as never;
      if (cmd === 'export_save') return '/tmp/carreira-1.uaifoot' as never;
      if (cmd === 'import_save') return JSON.stringify(slot) as never;
      if (cmd === 'delete_slot') return undefined as never;
      return '[]' as never;
    });

    const saved = await tauri.saves.save('Carreira 1');
    expect(saved.id).toBe('carreira-1');
    expect(await tauri.saves.exportSave('carreira-1')).toBe('/tmp/carreira-1.uaifoot');
    expect((await tauri.saves.importSave())?.id).toBe('carreira-1');
    await tauri.saves.delete('carreira-1');

    expect(calls).toEqual([
      { cmd: 'save_slot', args: { name: 'Carreira 1' } },
      { cmd: 'export_save', args: { id: 'carreira-1' } },
      { cmd: 'import_save' },
      { cmd: 'delete_slot', args: { id: 'carreira-1' } },
    ]);
  });

  it('cobre fluxos felizes de salvar, carregar (invalidando query jogo), exportar e importar', async () => {
    const initialSlot = makeSlot({ id: 'carreira-mg', name: 'Carreira MG' });
    const savedSlot = makeSlot({ id: 'nova-carreira', name: 'Nova Carreira' });
    const importedSlot = makeSlot({ id: 'importado', name: 'Carreira Importada' });

    const saveFn = vi.fn(async () => savedSlot);
    const loadFn = vi.fn(async () => undefined);
    const exportFn = vi.fn(async () => '/tmp/carreira-mg.uaifoot');
    const importFn = vi.fn(async () => importedSlot);

    const client = createMockGameClient({
      list: vi.fn(async () => [initialSlot]),
      save: saveFn,
      load: loadFn,
      exportSave: exportFn,
      importSave: importFn,
    });

    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries');

    renderSavesScreen(client, queryClient);
    await screen.findByTestId('save-slot-carreira-mg');

    // Salvar
    fireEvent.change(screen.getByTestId('save-slot-name-input'), {
      target: { value: 'Nova Carreira' },
    });
    fireEvent.submit(screen.getByTestId('save-slot-form'));
    await waitFor(() => {
      expect(saveFn).toHaveBeenCalledWith('Nova Carreira');
      expect(screen.getByRole('status')).toHaveTextContent(/Nova Carreira/);
    });

    // Carregar + invalidar queries ['jogo']
    fireEvent.click(screen.getByTestId('save-slot-load-carreira-mg'));
    await waitFor(() => {
      expect(loadFn).toHaveBeenCalledWith('carreira-mg');
      expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: ['jogo'] });
      expect(screen.getByRole('status')).toHaveTextContent(/Carreira MG/);
    });

    // Exportar
    fireEvent.click(screen.getByTestId('save-slot-export-carreira-mg'));
    await waitFor(() => {
      expect(exportFn).toHaveBeenCalledWith('carreira-mg');
      expect(screen.getByRole('status')).toHaveTextContent(/\/tmp\/carreira-mg\.uaifoot/);
    });

    // Importar
    fireEvent.click(screen.getByTestId('import-save-btn'));
    await waitFor(() => {
      expect(importFn).toHaveBeenCalledTimes(1);
      expect(screen.getByRole('status')).toHaveTextContent(/Carreira Importada/);
    });
  });

  it('nao exibe banner de sucesso quando o usuario cancela o dialogo de exportar ou importar', async () => {
    const slot = makeSlot({ id: 'slot-1', name: 'Carreira 1' });
    const client = createMockGameClient({
      list: vi.fn(async () => [slot]),
      exportSave: vi.fn(async () => null),
      importSave: vi.fn(async () => null),
    });

    renderSavesScreen(client);
    await screen.findByTestId('save-slot-slot-1');

    fireEvent.click(screen.getByTestId('save-slot-export-slot-1'));
    await waitFor(() => {
      expect(client.saves.exportSave).toHaveBeenCalledWith('slot-1');
    });
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();

    fireEvent.click(screen.getByTestId('import-save-btn'));
    await waitFor(() => {
      expect(client.saves.importSave).toHaveBeenCalledTimes(1);
    });
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('mapeia erro estruturado de exclusao para mensagem i18n no ConfirmDialog', async () => {
    const slot = makeSlot({ id: 'slot-bad', name: 'Slot Invalido' });
    const client = createMockGameClient({
      list: vi.fn(async () => [slot]),
      delete: vi.fn(async () => {
        throw new GameClientError('engine', 'raw rust error', [], {
          code: 'invalid_slot',
          message: 'identificador de slot invalido: `../x`',
        });
      }),
    });

    renderSavesScreen(client);
    await screen.findByTestId('save-slot-slot-bad');

    fireEvent.click(screen.getByTestId('save-slot-delete-slot-bad'));
    fireEvent.click(screen.getByTestId('confirm-dialog-confirm'));

    const dialogError = await screen.findByTestId('confirm-dialog-error');
    expect(dialogError).toHaveTextContent('Identificador de slot inválido.');
    expect(dialogError).not.toHaveTextContent('raw rust error');
  });

  it('sincroniza sessionStore ao carregar save com clube, limpa campos obsoletos e navega para /inicio', async () => {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: '99', name: 'Clube Antigo' },
      nextCommitment: 'Jogo antigo',
      unreadInboxCount: 5,
      advanceToast: { id: 1, tone: 'warning', message: 'Aviso antigo' },
    });

    const slot = makeSlot({ id: 'slot-clube', name: 'Carreira Com Clube' });
    const client = createMockGameClient({
      list: vi.fn(async () => [slot]),
    });
    vi.mocked(client.jogo.view).mockResolvedValue({
      currentDate: '2027-04-10',
      club: { id: 7, name: 'Jatoba Rubro' },
      nextMatch: null,
      confidence: null,
      mainStandings: null,
      feed: [],
    } as never);

    const onContinue = vi.fn();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      createElement(
        QueryClientProvider,
        { client: qc },
        createElement(
          GameClientContext.Provider,
          { value: client },
          <SavesScreen onContinue={onContinue} />,
        ),
      ),
    );

    await screen.findByTestId('save-slot-slot-clube');
    fireEvent.click(screen.getByTestId('save-slot-load-slot-clube'));

    await waitFor(() => {
      expect(screen.getByRole('status')).toHaveTextContent(/Carreira "Carreira Com Clube" carregada/);
    });

    const state = useSessionStore.getState();
    expect(state.hasSave).toBe(true);
    expect(state.activeClub).toEqual({ id: '7', name: 'Jatoba Rubro' });
    expect(state.currentDate).toBe('10/04/2027');
    expect(state.season).toBe(2027);
    expect(state.nextCommitment).toBeNull();
    expect(state.unreadInboxCount).toBe(0);
    expect(state.advanceToast).toBeNull();

    fireEvent.click(screen.getByTestId('saves-continue-btn'));
    expect(onContinue).toHaveBeenCalledWith('/inicio');
  });

  it('limpa activeClub obsoleto ao carregar save sem clube e navega para /propostas', async () => {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: '7', name: 'Jatoba Rubro' },
      nextCommitment: 'Proximo jogo',
      unreadInboxCount: 3,
      advanceToast: { id: 2, tone: 'info', message: 'Autosave' },
    });

    const slot = makeSlot({ id: 'slot-livre', name: 'Sem Clube' });
    const client = createMockGameClient({
      list: vi.fn(async () => [slot]),
    });
    vi.mocked(client.jogo.view).mockResolvedValue({
      currentDate: '2027-01-05',
      club: null,
      nextMatch: null,
      confidence: null,
      mainStandings: null,
      feed: [],
    } as never);

    const onContinue = vi.fn();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      createElement(
        QueryClientProvider,
        { client: qc },
        createElement(
          GameClientContext.Provider,
          { value: client },
          <SavesScreen onContinue={onContinue} />,
        ),
      ),
    );

    await screen.findByTestId('save-slot-slot-livre');
    fireEvent.click(screen.getByTestId('save-slot-load-slot-livre'));

    await waitFor(() => {
      expect(screen.getByRole('status')).toHaveTextContent(/Carreira "Sem Clube" carregada/);
    });

    const state = useSessionStore.getState();
    expect(state.hasSave).toBe(true);
    expect(state.activeClub).toBeNull();
    expect(state.nextCommitment).toBeNull();
    expect(state.unreadInboxCount).toBe(0);
    expect(state.advanceToast).toBeNull();

    fireEvent.click(screen.getByTestId('saves-continue-btn'));
    expect(onContinue).toHaveBeenCalledWith('/propostas');
  });
});

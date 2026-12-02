import { useId, useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useGameClient } from '@/client/GameClient';
import {
  DEFAULT_GLOBAL_SETTINGS,
  normalizeGlobalSettings,
  type GlobalSettings,
  type GlobalSettingsPatch,
  type LiveSpeedOption,
  type SettingsCapabilities,
  type ThemePreference,
} from '@/client/types';
import { ToastBanner, type ToastBannerTone } from '@/components/ToastBanner';
import { useOptionalTheme } from '@/theme/ThemeProvider';

const FONT_SCALE_OPTIONS = [1, 1.125, 1.25] as const;
const LIVE_SPEED_OPTIONS: readonly LiveSpeedOption[] = [1, 2, 4];
const AUTOSAVE_PRESETS = [1, 7, 14, 30] as const;

const INTERRUPT_EVENT_KEYS = [
  'mesIniciado',
  'viradaDeTemporada',
  'jogadorLesionado',
  'reuniaoDeAlerta',
  'ultimatoDado',
  'protestoDaTorcida',
  'conviteDeSelecao',
  'janelaDeConvocacao',
] as const;

const DEFAULT_CAPABILITIES: SettingsCapabilities = {
  supportsThreads: false,
  supportsCustomSavesDir: false,
};

interface FeedbackToast {
  tone: ToastBannerTone;
  message: string;
}

export function ConfiguracoesScreen() {
  const { t } = useTranslation('settings');
  const client = useGameClient();
  const queryClient = useQueryClient();
  const themeCtx = useOptionalTheme();

  const languageId = useId();
  const chaosId = useId();
  const autosaveId = useId();
  const threadsId = useId();
  const savesDirId = useId();

  const capabilities = client.settings.capabilities ?? DEFAULT_CAPABILITIES;

  const [toast, setToast] = useState<FeedbackToast | null>(null);
  const [threadsDraft, setThreadsDraft] = useState<string | null>(null);
  const [savesDirDraft, setSavesDirDraft] = useState<string | null>(null);
  const [chaosDraft, setChaosDraft] = useState<number | null>(null);

  const settingsViewQuery = useQuery({
    queryKey: ['jogo', 'view', 'settings'],
    queryFn: () => client.jogo.view('settings'),
  });

  const globalSettingsQuery = useQuery({
    queryKey: ['settings', 'global'],
    queryFn: async () => normalizeGlobalSettings(await client.settings.get(), capabilities),
  });

  const globalSettings: GlobalSettings = globalSettingsQuery.data ?? DEFAULT_GLOBAL_SETTINGS;
  const threadsValue =
    threadsDraft ?? (globalSettings.threads !== undefined ? String(globalSettings.threads) : '');
  const savesDirValue = savesDirDraft ?? globalSettings.savesDir ?? '';

  const sendOptionMutation = useMutation({
    mutationFn: async ({ chave, valor }: { chave: string; valor: string }) => {
      await client.jogo.send({
        type: 'definirOpcao',
        data: { chave, valor },
      });
    },
    onSuccess: async () => {
      setToast({ tone: 'success', message: t('adjustable.savedToast') });
      await queryClient.invalidateQueries({ queryKey: ['jogo', 'view', 'settings'] });
    },
    onError: () => {
      setToast({ tone: 'danger', message: t('adjustable.errorToast') });
    },
  });

  const updateGlobalMutation = useMutation({
    mutationFn: async (patch: GlobalSettingsPatch) => {
      if (client.settings.update) {
        return client.settings.update(patch);
      }
      const next = normalizeGlobalSettings(
        {
          ...globalSettings,
          ...patch,
          ...(patch.threads === undefined && 'threads' in patch ? { threads: undefined } : {}),
          ...(patch.savesDir === undefined && 'savesDir' in patch ? { savesDir: undefined } : {}),
        },
        capabilities,
      );
      await client.settings.set(next);
      return next;
    },
    onSuccess: async (saved) => {
      queryClient.setQueryData(['settings', 'global'], saved);
      setToast({ tone: 'success', message: t('global.savedToast') });
    },
    onError: () => {
      setToast({ tone: 'danger', message: t('global.errorToast') });
    },
  });

  const globalBusy = updateGlobalMutation.isPending;

  // aplica na hora e volta ao valor anterior se o host recusar
  const handleThemeChange = (nextTheme: ThemePreference) => {
    const previous = themeCtx?.theme;
    themeCtx?.setTheme(nextTheme);
    updateGlobalMutation.mutate(
      { theme: nextTheme },
      { onError: () => previous && themeCtx?.setTheme(previous) },
    );
  };

  const handleFontScaleChange = (nextScale: number) => {
    const previous = themeCtx?.fontScale;
    themeCtx?.setFontScale(nextScale);
    updateGlobalMutation.mutate(
      { fontScale: nextScale },
      { onError: () => previous !== undefined && themeCtx?.setFontScale(previous) },
    );
  };

  const handleLiveSpeedChange = (nextSpeed: LiveSpeedOption) => {
    updateGlobalMutation.mutate({ liveSpeed: nextSpeed });
  };

  const handleLanguageChange = (nextLanguage: string) => {
    if (nextLanguage !== 'pt-BR') return;
    updateGlobalMutation.mutate({ language: 'pt-BR' });
  };

  const handleDesktopSave = () => {
    const trimmedThreads = threadsValue.trim();
    const parsedThreads = trimmedThreads.length > 0 ? Number(trimmedThreads) : undefined;
    if (
      parsedThreads !== undefined &&
      (!Number.isInteger(parsedThreads) || parsedThreads < 1 || parsedThreads > 64)
    ) {
      setToast({ tone: 'danger', message: t('global.errorToast') });
      return;
    }
    const trimmedDir = savesDirValue.trim();
    const patch: GlobalSettingsPatch = {
      ...(capabilities.supportsThreads ? { threads: parsedThreads } : {}),
      ...(capabilities.supportsCustomSavesDir
        ? { savesDir: trimmedDir.length > 0 ? trimmedDir : undefined }
        : {}),
    };
    updateGlobalMutation.mutate(patch, {
      onSuccess: () => {
        setThreadsDraft(null);
        setSavesDirDraft(null);
        setToast({ tone: 'success', message: t('global.restartNotice') });
      },
    });
  };

  const handleToggleVar = (competitionId: number, enabled: boolean) => {
    sendOptionMutation.mutate({
      chave: `var:${competitionId}`,
      valor: enabled ? 'true' : 'false',
    });
  };

  // o arrasto so atualiza o rascunho local; o valor vai ao motor ao soltar/sair
  const handleChaosCommit = (value: number) => {
    const clamped = Math.max(0, Math.min(100, Math.round(value)));
    if (clamped === settingsViewQuery.data?.adjustable?.caos) {
      setChaosDraft(null);
      return;
    }
    setChaosDraft(clamped);
    sendOptionMutation.mutate(
      { chave: 'caos', valor: String(clamped) },
      { onSuccess: () => setChaosDraft(null), onError: () => setChaosDraft(null) },
    );
  };

  const handleToggleInterrupt = async (eventKey: string, checked: boolean) => {
    // lista fresca: dois cliques rapidos nao podem sobrescrever um ao outro
    const fresh = await queryClient
      .fetchQuery({
        queryKey: ['jogo', 'view', 'settings'],
        queryFn: () => client.jogo.view('settings'),
        staleTime: 0,
      })
      .catch(() => null);
    if (!fresh) {
      setToast({ tone: 'danger', message: t('adjustable.errorToast') });
      return;
    }
    const current = fresh.adjustable?.interrupcoes ?? [];
    const nextSet = new Set(current);
    if (checked) {
      nextSet.add(eventKey);
    } else {
      nextSet.delete(eventKey);
    }
    sendOptionMutation.mutate({
      chave: 'interrupcoes',
      valor: JSON.stringify([...nextSet]),
    });
  };

  const handleAutosaveChange = (days: number) => {
    if (!Number.isInteger(days) || days < 1) return;
    sendOptionMutation.mutate({
      chave: 'autosaveDias',
      valor: String(days),
    });
  };

  const settingsView = settingsViewQuery.data;
  const hasSession = Boolean(settingsView?.hasSession && settingsView.fixed && settingsView.adjustable);
  const activeTheme = themeCtx?.theme ?? globalSettings.theme;
  const activeFontScale = themeCtx?.fontScale ?? globalSettings.fontScale;

  const currentAutosaveDays = settingsView?.adjustable?.autosaveDias ?? 7;
  const hasCustomAutosave = !AUTOSAVE_PRESETS.includes(
    currentAutosaveDays as (typeof AUTOSAVE_PRESETS)[number],
  );

  return (
    <div
      className="uaifoot-grid"
      data-testid="configuracoes-screen"
      style={{ maxWidth: '100%', minWidth: 0 }}
    >
      <header className="uaifoot-card" style={{ display: 'grid', gap: 'var(--space-xs)' }}>
        <h1>{t('heading')}</h1>
        <p className="uaifoot-muted">{t('subtitle')}</p>
      </header>

      {toast && (
        <ToastBanner
          tone={toast.tone}
          variant="toast"
          message={toast.message}
          onDismiss={() => setToast(null)}
        />
      )}

      {!settingsViewQuery.isPending && !hasSession && (
        <p className="uaifoot-muted" data-testid="settings-no-save-notice">
          {t('noSaveNotice')}
        </p>
      )}

      {hasSession && settingsView?.fixed && (
        <section
          className="uaifoot-card"
          aria-labelledby="settings-fixed-heading"
          data-testid="settings-fixed-section"
          style={{ display: 'grid', gap: 'var(--space-md)', minWidth: 0 }}
        >
          <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between' }}>
            <h2 id="settings-fixed-heading">{t('fixed.heading')}</h2>
            <span className="uaifoot-badge uaifoot-badge-info">{t('fixed.badge')}</span>
          </div>
          <p className="uaifoot-muted">{t('fixed.description')}</p>

          <dl className="uaifoot-dl">
            <dt>{t('fixed.packLabel')}</dt>
            <dd className="uaifoot-mono" data-testid="fixed-pack-id">
              {settingsView.fixed.packId || t('fixed.noPack')}
            </dd>

            <dt>{t('fixed.seedLabel')}</dt>
            <dd className="uaifoot-mono" data-testid="fixed-seed">
              {settingsView.fixed.seed}
            </dd>

            <dt>{t('fixed.modeLabel')}</dt>
            <dd data-testid="fixed-mode">
              {t(`fixed.modes.${settingsView.fixed.modo}`)}
            </dd>

            <dt>{t('fixed.nationalTargetLabel')}</dt>
            <dd data-testid="fixed-national-target">
              {settingsView.fixed.selecaoAlvo ?? t('fixed.noNationalTarget')}
            </dd>
          </dl>
        </section>
      )}

      {hasSession && settingsView?.adjustable && (
        <section
          className="uaifoot-card"
          aria-labelledby="settings-adjustable-heading"
          data-testid="settings-adjustable-section"
          style={{ display: 'grid', gap: 'var(--space-lg)', minWidth: 0 }}
        >
          <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between' }}>
            <h2 id="settings-adjustable-heading">{t('adjustable.heading')}</h2>
            <span className="uaifoot-badge uaifoot-badge-success">{t('adjustable.badge')}</span>
          </div>
          <p className="uaifoot-muted">{t('adjustable.description')}</p>

          <div style={{ display: 'grid', gap: 'var(--space-sm)' }}>
            <h3>{t('adjustable.varHeading')}</h3>
            {settingsView.adjustable.varPorCompeticao.length === 0 ? (
              <p className="uaifoot-muted" data-testid="var-empty">
                {t('adjustable.varEmpty')}
              </p>
            ) : (
              <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
                {settingsView.adjustable.varPorCompeticao.map((comp) => (
                  <label
                    key={comp.competitionId}
                    className="uaifoot-row-wrap"
                    style={{
                      justifyContent: 'space-between',
                      minHeight: 'var(--target-min)',
                    }}
                  >
                    <span>
                      {comp.name}
                      {!comp.varAvailable && (
                        <span className="uaifoot-muted"> ({t('adjustable.varUnavailable')})</span>
                      )}
                    </span>
                    <input
                      type="checkbox"
                      data-testid={`var-toggle-${comp.competitionId}`}
                      checked={comp.enabled}
                      disabled={!comp.varAvailable || sendOptionMutation.isPending}
                      onChange={(ev) => handleToggleVar(comp.competitionId, ev.target.checked)}
                    />
                  </label>
                ))}
              </div>
            )}
          </div>

          <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
            <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between' }}>
              <label htmlFor={chaosId}>{t('adjustable.chaosLabel')}</label>
              <span className="uaifoot-mono" data-testid="chaos-value">
                {chaosDraft ?? settingsView.adjustable.caos}
              </span>
            </div>
            <input
              id={chaosId}
              type="range"
              min={0}
              max={100}
              step={1}
              data-testid="chaos-slider"
              value={chaosDraft ?? settingsView.adjustable.caos}
              onChange={(ev) => setChaosDraft(Number(ev.target.value))}
              onPointerUp={(ev) => handleChaosCommit(Number(ev.currentTarget.value))}
              onKeyUp={(ev) => handleChaosCommit(Number(ev.currentTarget.value))}
              onBlur={(ev) => handleChaosCommit(Number(ev.currentTarget.value))}
            />
            <p className="uaifoot-muted">{t('adjustable.chaosHint')}</p>
          </div>

          <fieldset
            style={{
              border: 'none',
              padding: 0,
              margin: 0,
              display: 'grid',
              gap: 'var(--space-xs)',
            }}
          >
            <legend style={{ fontWeight: 600, marginBottom: 'var(--space-xs)' }}>
              {t('adjustable.interruptsHeading')}
            </legend>
            <p className="uaifoot-muted">{t('adjustable.interruptsHint')}</p>
            <div className="uaifoot-row-wrap">
              {INTERRUPT_EVENT_KEYS.map((eventKey) => {
                const checked = settingsView.adjustable?.interrupcoes.includes(eventKey) ?? false;
                return (
                  <label
                    key={eventKey}
                    className="uaifoot-row-wrap"
                    style={{
                      minHeight: 'var(--target-min)',
                      gap: 'var(--space-xs)',
                      paddingRight: 'var(--space-md)',
                    }}
                  >
                    <input
                      type="checkbox"
                      data-testid={`interrupt-toggle-${eventKey}`}
                      checked={checked}
                      disabled={sendOptionMutation.isPending}
                      onChange={(ev) => void handleToggleInterrupt(eventKey, ev.target.checked)}
                    />
                    <span>{t(`adjustable.events.${eventKey}`)}</span>
                  </label>
                );
              })}
            </div>
          </fieldset>

          <div style={{ display: 'grid', gap: 'var(--space-xs)', maxWidth: '24rem' }}>
            <label htmlFor={autosaveId}>{t('adjustable.autosaveLabel')}</label>
            <select
              id={autosaveId}
              data-testid="autosave-select"
              value={String(currentAutosaveDays)}
              disabled={sendOptionMutation.isPending}
              onChange={(ev) => handleAutosaveChange(Number(ev.target.value))}
            >
              {AUTOSAVE_PRESETS.map((days) => (
                <option key={days} value={String(days)}>
                  {t(`adjustable.autosaveOptions.${days}`)}
                </option>
              ))}
              {hasCustomAutosave && (
                <option value={String(currentAutosaveDays)}>
                  {t('adjustable.autosaveOptions.custom', { days: currentAutosaveDays })}
                </option>
              )}
            </select>
          </div>
        </section>
      )}

      <section
        className="uaifoot-card"
        aria-labelledby="settings-global-heading"
        data-testid="settings-global-section"
        style={{ display: 'grid', gap: 'var(--space-lg)', minWidth: 0 }}
      >
        <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between' }}>
          <h2 id="settings-global-heading">{t('global.heading')}</h2>
          <span className="uaifoot-badge">{t('global.badge')}</span>
        </div>
        <p className="uaifoot-muted">{t('global.description')}</p>

        <div style={{ display: 'grid', gap: 'var(--space-xs)', maxWidth: '24rem' }}>
          <label htmlFor={languageId}>{t('global.languageLabel')}</label>
          <select
            id={languageId}
            data-testid="global-language-select"
            value={globalSettings.language}
            disabled={globalBusy}
            onChange={(ev) => handleLanguageChange(ev.target.value)}
          >
            <option value="pt-BR">{t('global.languages.pt-BR')}</option>
          </select>
        </div>

        <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
          <span>{t('global.themeLabel')}</span>
          <div className="uaifoot-row-wrap" role="group" aria-label={t('global.themeLabel')}>
            {(['dark', 'light'] as const).map((mode) => (
              <button
                key={mode}
                type="button"
                data-testid={`global-theme-${mode}`}
                className={activeTheme === mode ? 'uaifoot-btn-active' : undefined}
                aria-pressed={activeTheme === mode}
                disabled={globalBusy}
                onClick={() => handleThemeChange(mode)}
              >
                {t(`global.themes.${mode}`)}
              </button>
            ))}
          </div>
        </div>

        <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
          <span>{t('global.fontScaleLabel')}</span>
          <div className="uaifoot-row-wrap" role="group" aria-label={t('global.fontScaleLabel')}>
            {FONT_SCALE_OPTIONS.map((scale) => {
              const isSelected = Math.abs(activeFontScale - scale) < 0.01;
              return (
                <button
                  key={scale}
                  type="button"
                  data-testid={`global-font-scale-${String(scale).replace('.', '_')}`}
                  className={isSelected ? 'uaifoot-btn-active' : undefined}
                  aria-pressed={isSelected}
                  disabled={globalBusy}
                  onClick={() => handleFontScaleChange(scale)}
                >
                  {t(`global.fontScales.${scale}`)}
                </button>
              );
            })}
          </div>
        </div>

        <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
          <span>{t('global.liveSpeedLabel')}</span>
          <div className="uaifoot-row-wrap" role="group" aria-label={t('global.liveSpeedLabel')}>
            {LIVE_SPEED_OPTIONS.map((speed) => (
              <button
                key={speed}
                type="button"
                data-testid={`global-live-speed-${speed}`}
                className={globalSettings.liveSpeed === speed ? 'uaifoot-btn-active' : undefined}
                aria-pressed={globalSettings.liveSpeed === speed}
                disabled={globalBusy}
                onClick={() => handleLiveSpeedChange(speed)}
              >
                {t(`global.liveSpeeds.${speed}`)}
              </button>
            ))}
          </div>
        </div>

        {(capabilities.supportsThreads || capabilities.supportsCustomSavesDir) && (
          <div style={{ display: 'grid', gap: 'var(--space-md)' }}>
            {capabilities.supportsThreads && (
              <div style={{ display: 'grid', gap: 'var(--space-xs)', maxWidth: '24rem' }}>
                <label htmlFor={threadsId}>{t('global.threadsLabel')}</label>
                <input
                  id={threadsId}
                  type="number"
                  min={1}
                  max={64}
                  data-testid="global-threads-input"
                  value={threadsValue}
                  placeholder={t('global.threadsPlaceholder')}
                  onChange={(ev) => setThreadsDraft(ev.target.value)}
                />
                <p className="uaifoot-muted">{t('global.threadsHint')}</p>
              </div>
            )}

            {capabilities.supportsCustomSavesDir && (
              <div style={{ display: 'grid', gap: 'var(--space-xs)', maxWidth: '36rem' }}>
                <label htmlFor={savesDirId}>{t('global.savesDirLabel')}</label>
                <input
                  id={savesDirId}
                  type="text"
                  data-testid="global-saves-dir-input"
                  value={savesDirValue}
                  placeholder={t('global.savesDirPlaceholder')}
                  onChange={(ev) => setSavesDirDraft(ev.target.value)}
                />
                <p className="uaifoot-muted">{t('global.savesDirHint')}</p>
              </div>
            )}

            <div className="uaifoot-row-wrap">
              <button
                type="button"
                className="uaifoot-btn-primary"
                data-testid="global-desktop-save-btn"
                disabled={globalBusy}
                onClick={handleDesktopSave}
              >
                {t('global.applyDesktopAction')}
              </button>
            </div>
          </div>
        )}
      </section>
    </div>
  );
}

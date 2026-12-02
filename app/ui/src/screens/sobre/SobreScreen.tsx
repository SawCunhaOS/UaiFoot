import { useId, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useGameClient } from '@/client/GameClient';
import { useOptionalTheme } from '@/theme/ThemeProvider';
import { TYPOGRAPHY } from '@/theme/tokens';
import commonPtBr from '@/i18n/pt-BR/common.json';

const FONT_SCALE_OPTIONS = [
  { label: '100%', value: TYPOGRAPHY.scales.md },
  { label: '115%', value: TYPOGRAPHY.scales.lg },
  { label: '125%', value: TYPOGRAPHY.scales.xl },
] as const;

const SEMANTIC_BADGES = [
  { key: 'success', className: 'uaifoot-badge-success', label: commonPtBr.theme.tones.success },
  { key: 'warning', className: 'uaifoot-badge-warning', label: commonPtBr.theme.tones.warning },
  { key: 'danger', className: 'uaifoot-badge-danger', label: commonPtBr.theme.tones.danger },
  { key: 'info', className: 'uaifoot-badge-info', label: commonPtBr.theme.tones.info },
  {
    key: 'zonePromotion',
    className: 'uaifoot-badge-zone-promotion',
    label: commonPtBr.theme.tones.zonePromotion,
  },
  {
    key: 'zoneRelegation',
    className: 'uaifoot-badge-zone-relegation',
    label: commonPtBr.theme.tones.zoneRelegation,
  },
] as const;

export function SobreScreen() {
  const { t } = useTranslation('settings');
  const client = useGameClient();
  const themeCtx = useOptionalTheme();
  const filterId = useId();
  const [filterQuery, setFilterQuery] = useState('');

  const normalizedFilter = filterQuery.trim().toLocaleLowerCase('pt-BR');
  const visibleSemanticBadges = normalizedFilter
    ? SEMANTIC_BADGES.filter((badge) =>
        badge.label.toLocaleLowerCase('pt-BR').includes(normalizedFilter),
      )
    : SEMANTIC_BADGES;

  const { data, isPending, error } = useQuery({
    queryKey: ['jogo', 'appInfo'],
    queryFn: () => client.jogo.appInfo(),
  });

  const renderInfoBody = () => {
    if (isPending) {
      return <p className="uaifoot-muted">{commonPtBr.sobre.loading}</p>;
    }
    if (error) {
      const message = error instanceof Error ? error.message : String(error);
      return (
        <p role="alert" className="uaifoot-badge uaifoot-badge-danger">
          {commonPtBr.sobre.errorPrefix} {message}
        </p>
      );
    }
    return (
      <dl className="uaifoot-dl">
        <dt>{t('sobre.versionLabel')}</dt>
        <dd className="uaifoot-mono" data-testid="app-version">
          {data.appVersion}
        </dd>
        <dt>{t('sobre.packLabel')}</dt>
        <dd className="uaifoot-mono" data-testid="pack-id">
          {data.packId ?? t('sobre.noPackFallback')}
        </dd>
        <dt>{t('sobre.platformLabel')}</dt>
        <dd className="uaifoot-mono" data-testid="host-platform">
          {data.platform}
        </dd>
        <dt>{t('sobre.licenseLabel')}</dt>
        <dd className="uaifoot-mono" data-testid="app-license">
          {t('sobre.licenseValue')}
        </dd>
        <dt>{t('sobre.repositoryLabel')}</dt>
        <dd>
          <a
            href={t('sobre.repositoryUrl')}
            target="_blank"
            rel="noopener noreferrer"
            data-testid="app-repository-link"
          >
            {t('sobre.repositoryLinkText')}
          </a>
        </dd>
      </dl>
    );
  };

  return (
    <div>
      <header className="uaifoot-topbar-glass">
        <div
          className="uaifoot-shell-container uaifoot-row-wrap"
          style={{ justifyContent: 'space-between' }}
        >
          <div className="uaifoot-row-wrap">
            <span className="uaifoot-display" style={{ fontWeight: 700 }}>
              {commonPtBr.appTitle}
            </span>
            <span className="uaifoot-badge uaifoot-badge-success">
              <span className="uaifoot-live-dot" aria-hidden="true" />
              {commonPtBr.theme.liveLabel}
            </span>
          </div>

          {themeCtx && (
            <div className="uaifoot-row-wrap" role="group" aria-label={commonPtBr.theme.themeLabel}>
              <button
                type="button"
                data-testid="theme-dark-btn"
                className={themeCtx.theme === 'dark' ? 'uaifoot-btn-active' : undefined}
                aria-pressed={themeCtx.theme === 'dark'}
                onClick={() => themeCtx.setTheme('dark')}
              >
                {commonPtBr.theme.dark}
              </button>
              <button
                type="button"
                data-testid="theme-light-btn"
                className={themeCtx.theme === 'light' ? 'uaifoot-btn-active' : undefined}
                aria-pressed={themeCtx.theme === 'light'}
                onClick={() => themeCtx.setTheme('light')}
              >
                {commonPtBr.theme.light}
              </button>
            </div>
          )}
        </div>
      </header>

      <main className="uaifoot-shell-container">
        <div className="uaifoot-grid">
          <section className="uaifoot-card uaifoot-hero-match" aria-labelledby="sobre-heading">
            <div className="uaifoot-hero-match-glow" aria-hidden="true" />
            <div style={{ display: 'grid', gap: 'var(--space-md)' }}>
              <h1 id="sobre-heading">{commonPtBr.sobre.heading}</h1>
              {renderInfoBody()}
              {themeCtx && (
                <div className="uaifoot-row-wrap">
                  <button
                    type="button"
                    data-testid="primary-theme-toggle"
                    className="uaifoot-btn-primary"
                    onClick={themeCtx.toggleTheme}
                  >
                    {commonPtBr.theme.primaryAction}
                  </button>
                </div>
              )}
            </div>
          </section>

          <section className="uaifoot-card" aria-labelledby="appearance-heading">
            <div style={{ display: 'grid', gap: 'var(--space-md)' }}>
              <h2 id="appearance-heading">{commonPtBr.theme.appearanceHeading}</h2>

              {themeCtx && (
                <div
                  className="uaifoot-row-wrap"
                  role="group"
                  aria-label={commonPtBr.theme.fontScaleLabel}
                >
                  {FONT_SCALE_OPTIONS.map((opt) => (
                    <button
                      key={opt.label}
                      type="button"
                      data-testid={`font-scale-${opt.label.replace('%', '')}`}
                      className={
                        Math.abs(themeCtx.fontScale - opt.value) < 0.01
                          ? 'uaifoot-btn-active'
                          : undefined
                      }
                      aria-pressed={Math.abs(themeCtx.fontScale - opt.value) < 0.01}
                      onClick={() => themeCtx.setFontScale(opt.value)}
                    >
                      {opt.label}
                    </button>
                  ))}
                </div>
              )}

              <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
                <label htmlFor={filterId} className="uaifoot-muted">
                  {commonPtBr.theme.filterLabel}
                </label>
                <input
                  id={filterId}
                  type="search"
                  value={filterQuery}
                  onChange={(ev) => setFilterQuery(ev.target.value)}
                  placeholder={commonPtBr.theme.filterPlaceholder}
                />
              </div>

              <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
                <h3>{commonPtBr.theme.semanticHeading}</h3>
                <div className="uaifoot-row-wrap">
                  {visibleSemanticBadges.map((badge) => (
                    <span key={badge.key} className={`uaifoot-badge ${badge.className}`}>
                      {badge.label}
                    </span>
                  ))}
                </div>
              </div>

              <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
                <h3>{commonPtBr.theme.strengthHeading}</h3>
                <div className="uaifoot-row-wrap">
                  <span className="uaifoot-ovr-pill elite">86 {commonPtBr.theme.ovr.elite}</span>
                  <span className="uaifoot-ovr-pill good">74 {commonPtBr.theme.ovr.good}</span>
                  <span className="uaifoot-ovr-pill mid">63 {commonPtBr.theme.ovr.mid}</span>
                </div>
              </div>
            </div>
          </section>
        </div>
      </main>
    </div>
  );
}

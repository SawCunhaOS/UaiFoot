import { useId, useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { FreeModeClubDto } from '@/client/types';
import { ClubCrest } from '@/components/ClubCrest';

export interface FreeModePickerProps {
  clubs: readonly FreeModeClubDto[];
  divisions: readonly number[];
  states: readonly string[];
  busy?: boolean;
  onChoose: (entry: FreeModeClubDto) => Promise<boolean>;
}

export function FreeModePicker({ clubs, divisions, states, busy = false, onChoose }: FreeModePickerProps) {
  const { t } = useTranslation('propostas');
  const divisionId = useId();
  const stateId = useId();
  const [division, setDivision] = useState('');
  const [uf, setUf] = useState('');

  // o motor ja entrega as listas de divisao e UF; aqui so se esconde o resto
  const shown = clubs.filter(
    (c) => (division === '' || String(c.division) === division) && (uf === '' || c.state === uf),
  );

  return (
    <section aria-labelledby="propostas-free" data-testid="free-mode-picker">
      <h2 id="propostas-free">{t('free.heading')}</h2>
      <p className="uaifoot-muted">{t('free.hint')}</p>
      <div className="uaifoot-row-wrap">
        <label htmlFor={divisionId}>{t('free.filterDivision')}</label>
        <select id={divisionId} value={division} onChange={(e) => setDivision(e.target.value)}>
          <option value="">{t('free.all')}</option>
          {divisions.map((d) => (
            <option key={d} value={d}>
              {t('free.division', { n: d })}
            </option>
          ))}
        </select>
        <label htmlFor={stateId}>{t('free.filterState')}</label>
        <select id={stateId} value={uf} onChange={(e) => setUf(e.target.value)}>
          <option value="">{t('free.all')}</option>
          {states.map((s) => (
            <option key={s} value={s}>
              {s}
            </option>
          ))}
        </select>
        <span className="uaifoot-muted" data-testid="free-count">
          {t('free.count', { count: shown.length })}
        </span>
      </div>
      {shown.length === 0 ? (
        <p data-testid="free-empty">{t('free.empty')}</p>
      ) : (
        <ul style={{ listStyle: 'none', padding: 0, display: 'grid', gap: 'var(--space-sm)' }}>
          {shown.map((entry) => (
            <li
              key={entry.club.id}
              className="uaifoot-card uaifoot-row-wrap"
              data-testid={`free-club-${entry.club.id}`}
            >
              <ClubCrest
                escudo={entry.club.escudo}
                clubName={entry.club.name}
                hostPackId={entry.club.escudo.type === 'pack' ? entry.club.escudo.data.packId : null}
                size={40}
                decorative
              />
              <strong style={{ flex: 1, minWidth: 0 }}>{entry.club.name}</strong>
              <span className="uaifoot-badge">{t('free.division', { n: entry.division })}</span>
              <span className="uaifoot-badge">{entry.state ?? t('free.stateUnknown')}</span>
              <button
                type="button"
                className="uaifoot-btn uaifoot-btn-primary"
                disabled={busy}
                aria-label={t('free.takeAria', { club: entry.club.name })}
                onClick={() => void onChoose(entry)}
              >
                {t('free.take')}
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

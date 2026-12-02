import { useId } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { AttributeTooltip } from '@/components/AttributeTooltip';
import {
  ATRIBUTO_MAX,
  ATRIBUTO_MIN,
  FICHA_TOTAL_PONTOS,
  somaAtributos,
  validarFichaLocal,
  type FichaTecnicoStepProps,
} from '@/api/ficha';
import { COACH_ATTR_KEYS, type CoachAttrKey } from '@/store/uiStore';

export function FichaTecnicoStep({ draft, onChange, preview, engineError }: FichaTecnicoStepProps) {
  const { t } = useTranslation('novoJogo');
  const nameId = useId();
  const nameErrId = useId();
  const sumErrId = useId();
  const soma = somaAtributos(draft.attributes);
  const restantes = FICHA_TOTAL_PONTOS - soma;
  const erro = validarFichaLocal(draft);
  const showNameError = erro === 'nomeVazio' && draft.coachName.length > 0;

  const setAttr = (key: CoachAttrKey, raw: string) => {
    const parsed = Number.parseInt(raw, 10);
    const value = Number.isNaN(parsed) ? ATRIBUTO_MIN : parsed;
    onChange({
      attributes: {
        ...draft.attributes,
        [key]: Math.min(ATRIBUTO_MAX, Math.max(ATRIBUTO_MIN, value)),
      },
    });
  };

  return (
    <section style={{ display: 'grid', gap: 'var(--space-md)' }} data-testid="ficha-step">
      <label htmlFor={nameId} style={{ display: 'grid', gap: 'var(--space-xs)' }}>
        <span>{t('ficha.nomeLabel')}</span>
        <input
          id={nameId}
          type="text"
          value={draft.coachName}
          aria-invalid={showNameError}
          aria-describedby={showNameError ? nameErrId : undefined}
          onChange={(e) => onChange({ coachName: e.target.value })}
        />
      </label>
      {showNameError && (
        <p id={nameErrId} role="alert" data-testid="erro-nome">
          {t('erroNomeVazio')}
        </p>
      )}

      <fieldset style={{ display: 'grid', gap: 'var(--space-sm)' }}>
        <legend>{t('ficha.atributosTitulo')}</legend>
        <p aria-live="polite" data-testid="pontos-restantes">
          {t('ficha.pontosRestantes', { restantes, total: FICHA_TOTAL_PONTOS })}
        </p>
        {COACH_ATTR_KEYS.map((key) => (
          <div key={key} className="uaifoot-row-wrap" style={{ alignItems: 'center' }}>
            <AttributeTooltip
              label={t(`ficha.atributo.${key}`)}
              description={t(`ficha.descricao.${key}`)}
            />
            <input
              type="number"
              min={ATRIBUTO_MIN}
              max={ATRIBUTO_MAX}
              value={draft.attributes[key]}
              aria-label={t('ficha.valorDe', { atributo: t(`ficha.atributo.${key}`) })}
              aria-describedby={erro === 'somaMaior' ? sumErrId : undefined}
              data-testid={`attr-${key}`}
              onChange={(e) => setAttr(key, e.target.value)}
            />
          </div>
        ))}
        {erro === 'somaMaior' && (
          <p id={sumErrId} role="alert" data-testid="erro-soma">
            {t('erroSomaMaior', { total: FICHA_TOTAL_PONTOS, excesso: -restantes })}
          </p>
        )}
        {erro === null && restantes > 0 && (
          <p className="uaifoot-muted" data-testid="erro-pontos">
            {t('erroPontosInvalidos', { total: FICHA_TOTAL_PONTOS })}
          </p>
        )}
      </fieldset>

      <div data-testid="previsao-reputacao" aria-live="polite">
        <strong>{t('ficha.previsaoTitulo')}</strong>{' '}
        {preview.data?.previsao ? (
          <span>{t('ficha.previsaoValor', { valor: preview.data.previsao.reputacao })}</span>
        ) : preview.isFetching ? (
          <span className="uaifoot-muted">{t('ficha.previsaoCarregando')}</span>
        ) : null}
      </div>
      {engineError && (
        <p role="alert" data-testid="erro-engine">
          {engineError}
        </p>
      )}
    </section>
  );
}

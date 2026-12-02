import { useTranslation } from 'react-i18next';
import '@/i18n';

const ONE_DECIMAL = new Intl.NumberFormat('pt-BR', {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});

/** Nota em estrelas (`0,5..10`) vinda do motor em decimos; `null` = `s/n`. */
export function StarRating({ tenths }: { tenths: number | null }) {
  const { t } = useTranslation('common');
  const value = tenths === null ? null : ONE_DECIMAL.format(tenths / 10);
  return (
    <span className="uaifoot-stars">
      <span aria-hidden="true">{value === null ? t('stars.none') : `★ ${value}`}</span>
      <span className="uaifoot-sr-only">
        {value === null ? t('stars.noneLabel') : t('stars.label', { value })}
      </span>
    </span>
  );
}

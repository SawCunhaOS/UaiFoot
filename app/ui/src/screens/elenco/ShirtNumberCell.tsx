import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

export interface ShirtNumberCellProps {
  name: string;
  number: number | null;
  disabled: boolean;
  onSubmit: (numero: number) => void;
}

/** O numero vira campo ao clicar: `Enter` envia, `Esc` ou sair do campo desiste. */
export function ShirtNumberCell({ name, number, disabled, onSubmit }: ShirtNumberCellProps) {
  const { t } = useTranslation('squad');
  const [draft, setDraft] = useState<string | null>(null);
  const buttonRef = useRef<HTMLButtonElement | null>(null);
  const restoreFocus = useRef(false);

  useEffect(() => {
    if (draft === null && restoreFocus.current) {
      restoreFocus.current = false;
      buttonRef.current?.focus();
    }
  }, [draft]);

  const close = () => {
    restoreFocus.current = true;
    setDraft(null);
  };

  if (draft === null) {
    return (
      <button
        ref={buttonRef}
        type="button"
        className="uaifoot-shirt"
        // `aria-disabled`: o botao segue focavel enquanto a troca esta em voo
        aria-disabled={disabled || undefined}
        aria-label={t('shirt.edit', { name, number: number ?? t('shirt.none') })}
        onClick={() => {
          if (!disabled) {
            setDraft(number === null ? '' : String(number));
          }
        }}
      >
        {number ?? t('shirt.empty')}
      </button>
    );
  }
  return (
    <form
      // a faixa e conferida pelo motor, que recusa sem mudar nada
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const value = draft.trim();
        close();
        if (value !== '' && Number(value) !== number) {
          onSubmit(Number(value));
        }
      }}
    >
      <input
        className="uaifoot-shirt-input"
        type="number"
        min={1}
        max={99}
        autoFocus
        aria-label={t('shirt.input', { name })}
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        onBlur={() => setDraft(null)}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            event.preventDefault();
            event.stopPropagation();
            close();
          }
        }}
      />
    </form>
  );
}

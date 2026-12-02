import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';

/** Entrada do app sem carreira aberta. */
export function TelaInicialScreen() {
  const { t } = useTranslation('nav');
  return (
    <main className="uaifoot-title-screen" data-testid="tela-inicial">
      <h1 className="uaifoot-title-logo">{t('appName')}</h1>
      <p className="uaifoot-muted">{t('home.tagline')}</p>
      <nav className="uaifoot-title-actions" aria-label={t('home.menu')}>
        <Link to="/novo-jogo" className="uaifoot-btn uaifoot-btn-primary">
          {t('home.newGame')}
        </Link>
        <Link to="/saves" className="uaifoot-btn">
          {t('home.load')}
        </Link>
        <Link to="/sobre" className="uaifoot-btn">
          {t('home.about')}
        </Link>
      </nav>
    </main>
  );
}

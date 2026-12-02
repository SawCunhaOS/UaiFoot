import { useTranslation } from 'react-i18next';
import '@/i18n';
import { ToastBanner } from '@/components/ToastBanner';
import {
  applyServiceWorkerUpdate,
  dismissOfflineResourceError,
  dismissServiceWorkerUpdate,
  useServiceWorkerState,
} from '@/pwa/serviceWorker';

export interface SwStatusBannersProps {
  onApplyUpdate?: () => void;
}

export function SwStatusBanners({ onApplyUpdate }: SwStatusBannersProps) {
  const { t } = useTranslation('common');
  const { updateAvailable, updateDismissed, offlineResourceError } = useServiceWorkerState();

  const showUpdateBanner = updateAvailable && !updateDismissed;
  const showOfflineErrorBanner = Boolean(offlineResourceError);

  if (!showUpdateBanner && !showOfflineErrorBanner) {
    return null;
  }

  return (
    <div
      className="uaifoot-sw-banners"
      data-testid="sw-status-banners"
      style={{ display: 'grid', gap: 'var(--space-sm)', marginBottom: 'var(--space-md)' }}
    >
      {showUpdateBanner && (
        <div data-testid="sw-update-banner">
          <ToastBanner
            tone="info"
            variant="banner"
            title={t('pwa.updateTitle')}
            message={t('pwa.updateMessage')}
            action={{
              label: t('pwa.updateAction'),
              onClick: () => {
                if (onApplyUpdate) {
                  onApplyUpdate();
                } else {
                  applyServiceWorkerUpdate();
                }
              },
            }}
            onDismiss={dismissServiceWorkerUpdate}
            dismissLabel={t('pwa.updateDismiss')}
          />
        </div>
      )}

      {showOfflineErrorBanner && (
        <div data-testid="sw-offline-error-banner">
          <ToastBanner
            tone="warning"
            variant="banner"
            title={t('pwa.offlineErrorTitle')}
            message={t('pwa.offlineErrorMessage')}
            onDismiss={dismissOfflineResourceError}
          />
        </div>
      )}
    </div>
  );
}

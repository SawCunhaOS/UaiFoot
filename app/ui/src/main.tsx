import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider } from '@tanstack/react-router';
import { GameClientContext, createGameClient } from '@/client/GameClient';
import { AppErrorBoundary } from '@/components/ErrorReportScreen';
import { ThemeProvider, applyThemeToDocument } from '@/theme/ThemeProvider';
import { router } from '@/router';
import {
  registerServiceWorker,
  setupCspViolationListener,
  setupSwMessageListener,
} from '@/pwa/serviceWorker';
import '@/i18n';
import '@/theme/global.css';

applyThemeToDocument('dark', 1);
setupCspViolationListener();
setupSwMessageListener();
void registerServiceWorker();

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: false,
      refetchOnWindowFocus: false,
    },
  },
});

const gameClient = createGameClient();

const rootEl = document.getElementById('root');
if (!rootEl) {
  throw new Error('Elemento #root nao encontrado em index.html');
}

createRoot(rootEl).render(
  <StrictMode>
    <GameClientContext.Provider value={gameClient}>
      <ThemeProvider>
        <AppErrorBoundary
          onRecover={async () => {
            await router.navigate({ to: '/inicio' });
          }}
        >
          <QueryClientProvider client={queryClient}>
            <RouterProvider router={router} />
          </QueryClientProvider>
        </AppErrorBoundary>
      </ThemeProvider>
    </GameClientContext.Provider>
  </StrictMode>,
);

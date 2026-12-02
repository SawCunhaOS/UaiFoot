import { useSyncExternalStore } from 'react';

export interface CspViolationRecord {
  blockedURI: string;
  violatedDirective: string;
  effectiveDirective: string;
  disposition: string;
  timestamp: number;
}

export interface ServiceWorkerState {
  updateAvailable: boolean;
  updateDismissed: boolean;
  offlineResourceError: string | null;
  cspViolations: readonly CspViolationRecord[];
}

export interface ServiceWorkerLike {
  state?: string;
  postMessage(message: { type: string }): void;
  addEventListener(type: 'statechange', listener: () => void): void;
  removeEventListener?(type: 'statechange', listener: () => void): void;
}

export interface ServiceWorkerRegistrationLike {
  installing: ServiceWorkerLike | null;
  waiting: ServiceWorkerLike | null;
  active?: ServiceWorkerLike | null;
  update?: () => Promise<void>;
  addEventListener(type: 'updatefound', listener: () => void): void;
  removeEventListener?(type: 'updatefound', listener: () => void): void;
}

export interface ServiceWorkerContainerLike {
  controller: unknown;
  register(scriptURL: string, options?: RegistrationOptions): Promise<ServiceWorkerRegistrationLike>;
  addEventListener(type: string, listener: EventListener): void;
  removeEventListener(type: string, listener: EventListener): void;
}

export interface RegisterServiceWorkerOptions {
  swUrl?: string;
  scope?: string;
  container?: ServiceWorkerContainerLike | null;
  pathname?: string;
}

declare global {
  interface Window {
    __uaifootCspViolations?: CspViolationRecord[];
  }
}

const MAX_CSP_VIOLATIONS = 50;

let state: ServiceWorkerState = {
  updateAvailable: false,
  updateDismissed: false,
  offlineResourceError: null,
  cspViolations: [],
};

let waitingWorker: ServiceWorkerLike | null = null;
let reloadScheduled = false;
let cspListenerAttached = false;
let swMessageListenerAttached = false;
let activeRegistration: ServiceWorkerRegistrationLike | null = null;

const listeners = new Set<() => void>();

function emitChange(): void {
  for (const listener of listeners) {
    listener();
  }
}

function updateState(partial: Partial<ServiceWorkerState>): void {
  state = { ...state, ...partial };
  emitChange();
}

export function detectVersionBasepath(pathname: string): string {
  const match = pathname.match(/^(\/v\d+\.\d+\.\d+(?:-[^/]+)?)(?:\/|$)/);
  return match?.[1] ?? '/';
}

export function getServiceWorkerState(): ServiceWorkerState {
  return state;
}

export function subscribeServiceWorkerState(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useServiceWorkerState(): ServiceWorkerState {
  return useSyncExternalStore(
    subscribeServiceWorkerState,
    getServiceWorkerState,
    getServiceWorkerState,
  );
}

function isTauriEnvironment(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function getServiceWorkerContainer(): ServiceWorkerContainerLike | null {
  if (typeof navigator === 'undefined' || !('serviceWorker' in navigator)) {
    return null;
  }
  return navigator.serviceWorker as unknown as ServiceWorkerContainerLike;
}

function markWaitingWorker(worker: ServiceWorkerLike | null): void {
  if (!worker) {
    return;
  }
  waitingWorker = worker;
  updateState({
    updateAvailable: true,
    updateDismissed: false,
  });
}

function clearWaitingWorker(): void {
  waitingWorker = null;
  if (state.updateAvailable || state.updateDismissed) {
    updateState({
      updateAvailable: false,
      updateDismissed: false,
    });
  }
}

export function observeServiceWorkerRegistration(
  registration: ServiceWorkerRegistrationLike,
  container: ServiceWorkerContainerLike | null = getServiceWorkerContainer(),
): () => void {
  activeRegistration = registration;

  const trackedWorkers = new Map<ServiceWorkerLike, () => void>();

  const trackWorker = (worker: ServiceWorkerLike | null) => {
    if (!worker || trackedWorkers.has(worker)) {
      return;
    }
    const handleStateChange = () => {
      if (worker.state === 'installed' && container?.controller) {
        const nextWaiting = registration.waiting ?? worker;
        markWaitingWorker(nextWaiting);
        trackWorker(nextWaiting);
      } else if (worker.state === 'redundant' || worker.state === 'activated') {
        if (waitingWorker === worker) {
          clearWaitingWorker();
        }
      }
    };
    trackedWorkers.set(worker, handleStateChange);
    worker.addEventListener('statechange', handleStateChange);
  };

  if (registration.waiting && container?.controller) {
    markWaitingWorker(registration.waiting);
    trackWorker(registration.waiting);
  }

  if (registration.installing) {
    trackWorker(registration.installing);
  }

  const handleUpdateFound = () => {
    trackWorker(registration.installing);
  };

  const handleControllerChange: EventListener = () => {
    clearWaitingWorker();
  };

  registration.addEventListener('updatefound', handleUpdateFound);
  container?.addEventListener('controllerchange', handleControllerChange);

  return () => {
    registration.removeEventListener?.('updatefound', handleUpdateFound);
    container?.removeEventListener('controllerchange', handleControllerChange);
    for (const [worker, listener] of trackedWorkers) {
      worker.removeEventListener?.('statechange', listener);
    }
    trackedWorkers.clear();
  };
}

export async function registerServiceWorker(
  options?: RegisterServiceWorkerOptions,
): Promise<ServiceWorkerRegistrationLike | null> {
  if (typeof window === 'undefined' || isTauriEnvironment()) {
    return null;
  }
  const hasExplicitContainer = options?.container !== undefined;
  if (!hasExplicitContainer && import.meta.env.DEV) {
    return null;
  }
  const container = hasExplicitContainer
    ? (options?.container ?? null)
    : getServiceWorkerContainer();
  if (!container) {
    return null;
  }

  const base = detectVersionBasepath(options?.pathname ?? window.location.pathname);
  const swUrl = options?.swUrl ?? (base === '/' ? '/sw.js' : `${base}/sw.js`);
  const scope = options?.scope ?? (base === '/' ? '/' : `${base}/`);

  try {
    const registration = await container.register(swUrl, { scope, updateViaCache: 'none' });
    observeServiceWorkerRegistration(registration, container);
    return registration;
  } catch (err) {
    console.warn('[UaiFoot SW] Falha ao registrar Service Worker:', err);
    return null;
  }
}

export function applyServiceWorkerUpdate(
  reload: () => void = () => window.location.reload(),
  container: ServiceWorkerContainerLike | null = getServiceWorkerContainer(),
): boolean {
  const target = waitingWorker ?? activeRegistration?.waiting ?? null;
  if (!target) {
    return false;
  }

  let onControllerChange: EventListener | null = null;
  if (container && !reloadScheduled) {
    reloadScheduled = true;
    onControllerChange = () => {
      if (onControllerChange) {
        container.removeEventListener('controllerchange', onControllerChange);
      }
      reloadScheduled = false;
      clearWaitingWorker();
      reload();
    };
    container.addEventListener('controllerchange', onControllerChange);
  }

  try {
    target.postMessage({ type: 'SKIP_WAITING' });
    return true;
  } catch {
    if (container && onControllerChange) {
      container.removeEventListener('controllerchange', onControllerChange);
    }
    reloadScheduled = false;
    return false;
  }
}

export function dismissServiceWorkerUpdate(): void {
  updateState({ updateDismissed: true });
}

export function dismissOfflineResourceError(): void {
  updateState({ offlineResourceError: null });
}

export function reportOfflineResourceError(url: string): void {
  updateState({ offlineResourceError: url });
}

export function setupSwMessageListener(
  container: ServiceWorkerContainerLike | null = getServiceWorkerContainer(),
): () => void {
  if (!container || swMessageListenerAttached) {
    return () => {};
  }

  const onMessage: EventListener = (event) => {
    const data = (event as MessageEvent<{ type?: string; url?: string }>).data;
    if (data && data.type === 'OFFLINE_RESOURCE_ERROR' && typeof data.url === 'string') {
      reportOfflineResourceError(data.url);
    }
  };

  swMessageListenerAttached = true;
  container.addEventListener('message', onMessage);

  return () => {
    swMessageListenerAttached = false;
    container.removeEventListener('message', onMessage);
  };
}

export function setupCspViolationListener(): () => void {
  if (typeof document === 'undefined' || cspListenerAttached) {
    return () => {};
  }

  const onViolation: EventListener = (event) => {
    const cspEvent = event as SecurityPolicyViolationEvent;
    const record: CspViolationRecord = {
      blockedURI: cspEvent.blockedURI || '',
      violatedDirective: cspEvent.violatedDirective || '',
      effectiveDirective: cspEvent.effectiveDirective || '',
      disposition: cspEvent.disposition || 'enforce',
      timestamp: Date.now(),
    };

    const nextViolations = [...state.cspViolations, record].slice(-MAX_CSP_VIOLATIONS);
    if (typeof window !== 'undefined') {
      window.__uaifootCspViolations = [...nextViolations];
    }
    updateState({ cspViolations: nextViolations });
    console.warn('[UaiFoot CSP] Violacao bloqueada localmente:', record);
  };

  cspListenerAttached = true;
  if (typeof window !== 'undefined' && !Array.isArray(window.__uaifootCspViolations)) {
    window.__uaifootCspViolations = [];
  }
  document.addEventListener('securitypolicyviolation', onViolation);

  return () => {
    cspListenerAttached = false;
    document.removeEventListener('securitypolicyviolation', onViolation);
  };
}

export function resetServiceWorkerStateForTests(): void {
  state = {
    updateAvailable: false,
    updateDismissed: false,
    offlineResourceError: null,
    cspViolations: [],
  };
  waitingWorker = null;
  activeRegistration = null;
  reloadScheduled = false;
  cspListenerAttached = false;
  swMessageListenerAttached = false;
  if (typeof window !== 'undefined') {
    window.__uaifootCspViolations = [];
  }
  emitChange();
}

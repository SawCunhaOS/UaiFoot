import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { GameClientContext } from '@/client/GameClient';
import {
  TYPOGRAPHY,
  clampFontScale,
  getThemeTokens,
  resolveThemeMode,
  themeToCssVariables,
  type ThemeMode,
  type ThemeTokens,
} from './tokens';

export interface ThemeContextValue {
  theme: ThemeMode;
  fontScale: number;
  tokens: ThemeTokens;
  setTheme: (next: ThemeMode) => void;
  toggleTheme: () => void;
  setFontScale: (next: number) => void;
}

export interface ThemeProviderProps {
  children: ReactNode;
  initialTheme?: ThemeMode;
  initialFontScale?: number;
  syncWithClient?: boolean;
}

const ThemeContext = createContext<ThemeContextValue | null>(null);

export function applyThemeToDocument(
  mode: unknown,
  fontScale: unknown = TYPOGRAPHY.scales.md,
  root: HTMLElement | null = typeof document !== 'undefined' ? document.documentElement : null,
): { theme: ThemeMode; fontScale: number } {
  const resolvedTheme = resolveThemeMode(mode);
  const clampedScale = clampFontScale(fontScale);

  if (root) {
    root.dataset.theme = resolvedTheme;
    root.style.colorScheme = resolvedTheme;
    const vars = themeToCssVariables(resolvedTheme, clampedScale);
    for (const [key, value] of Object.entries(vars)) {
      root.style.setProperty(key, value);
    }
  }

  return { theme: resolvedTheme, fontScale: clampedScale };
}

export function ThemeProvider({
  children,
  initialTheme = 'dark',
  initialFontScale = TYPOGRAPHY.scales.md,
  syncWithClient = true,
}: ThemeProviderProps) {
  const client = useContext(GameClientContext);
  const [theme, setThemeState] = useState<ThemeMode>(() => resolveThemeMode(initialTheme));
  const [fontScale, setFontScaleState] = useState<number>(() => clampFontScale(initialFontScale));
  const userModifiedThemeRef = useRef(false);
  const userModifiedScaleRef = useRef(false);

  useEffect(() => {
    if (!syncWithClient || !client) {
      return;
    }

    let cancelled = false;
    client.settings
      .get()
      .then((settings) => {
        if (cancelled || !settings) return;
        if (!userModifiedThemeRef.current) {
          setThemeState(resolveThemeMode(settings.theme));
        }
        if (!userModifiedScaleRef.current) {
          setFontScaleState(clampFontScale(settings.fontScale));
        }
      })
      .catch(() => {
        // Fallback seguro ja aplicado ('dark', 1)
      });

    return () => {
      cancelled = true;
    };
  }, [client, syncWithClient]);

  useLayoutEffect(() => {
    applyThemeToDocument(theme, fontScale);
  }, [theme, fontScale]);

  const setTheme = useCallback((next: ThemeMode) => {
    userModifiedThemeRef.current = true;
    setThemeState(resolveThemeMode(next));
  }, []);

  const toggleTheme = useCallback(() => {
    userModifiedThemeRef.current = true;
    setThemeState((prev) => (prev === 'dark' ? 'light' : 'dark'));
  }, []);

  const setFontScale = useCallback((next: number) => {
    userModifiedScaleRef.current = true;
    setFontScaleState(clampFontScale(next));
  }, []);

  const value = useMemo<ThemeContextValue>(
    () => ({
      theme,
      fontScale,
      tokens: getThemeTokens(theme),
      setTheme,
      toggleTheme,
      setFontScale,
    }),
    [theme, fontScale, setTheme, toggleTheme, setFontScale],
  );

  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}

export function useTheme(): ThemeContextValue {
  const ctx = useContext(ThemeContext);
  if (!ctx) {
    throw new Error('useTheme precisa ser usado dentro de ThemeProvider');
  }
  return ctx;
}

export function useOptionalTheme(): ThemeContextValue | null {
  return useContext(ThemeContext);
}

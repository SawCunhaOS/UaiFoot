export type ThemeMode = 'dark' | 'light';

export type SemanticTone =
  | 'success'
  | 'warning'
  | 'danger'
  | 'info'
  | 'zonePromotion'
  | 'zoneRelegation';

export type OvrTier = 'elite' | 'good' | 'mid';

export interface ThemeTokens {
  bg: {
    base: string;
    surface: string;
    elevated: string;
    subtle: string;
  };
  border: {
    default: string;
    subtle: string;
  };
  text: {
    primary: string;
    secondary: string;
    onAccent: string;
  };
  accent: string;
  focusRing: string;
  semantic: Record<SemanticTone, string>;
  tints: {
    accentBg: string;
    accentBorder: string;
    warningBg: string;
    warningBorder: string;
    dangerBg: string;
    dangerBorder: string;
    infoBg: string;
    infoBorder: string;
    glassSurface: string;
    cardSheen: string;
    shadowCard: string;
    shadowElevated: string;
    liveGlow: string;
    liveGlowFade: string;
    primaryGlow: string;
    primaryGlowHover: string;
    heroGlowDefault: string;
  };
}

export const FOCUS_RING_COLOR = '#4ADE80';

export const DARK_TOKENS: ThemeTokens = {
  bg: {
    base: '#0F1512',
    surface: '#17201B',
    elevated: '#1E2A23',
    subtle: '#25342B',
  },
  border: {
    default: '#2A3830',
    subtle: '#22302A',
  },
  text: {
    primary: '#E8EFEA',
    secondary: '#9FB0A5',
    onAccent: '#06210F',
  },
  accent: '#4ADE80',
  focusRing: FOCUS_RING_COLOR,
  semantic: {
    success: '#4ADE80',
    warning: '#F5B841',
    danger: '#F87171',
    info: '#93C5FD',
    zonePromotion: '#4ADE80',
    zoneRelegation: '#F87171',
  },
  tints: {
    accentBg: 'rgba(74, 222, 128, 0.14)',
    accentBorder: 'rgba(74, 222, 128, 0.38)',
    warningBg: 'rgba(245, 184, 65, 0.15)',
    warningBorder: 'rgba(245, 184, 65, 0.45)',
    dangerBg: 'rgba(248, 113, 113, 0.15)',
    dangerBorder: 'rgba(248, 113, 113, 0.45)',
    infoBg: 'rgba(147, 197, 253, 0.15)',
    infoBorder: 'rgba(147, 197, 253, 0.45)',
    glassSurface: 'rgba(23, 32, 27, 0.88)',
    cardSheen: 'linear-gradient(180deg, rgba(255, 255, 255, 0.03) 0%, rgba(255, 255, 255, 0) 42%)',
    shadowCard: 'inset 0 1px 0 rgba(255, 255, 255, 0.05), 0 4px 16px rgba(0, 0, 0, 0.2)',
    shadowElevated: 'inset 0 1px 0 rgba(255, 255, 255, 0.06), 0 12px 32px rgba(0, 0, 0, 0.45)',
    liveGlow: 'rgba(74, 222, 128, 0.55)',
    liveGlowFade: 'rgba(74, 222, 128, 0)',
    primaryGlow: '0 4px 16px rgba(74, 222, 128, 0.26)',
    primaryGlowHover: '0 6px 22px rgba(74, 222, 128, 0.42)',
    heroGlowDefault:
      'linear-gradient(125deg, rgba(74, 222, 128, 0.22) 0%, rgba(147, 197, 253, 0.14) 100%)',
  },
};

export const LIGHT_TOKENS: ThemeTokens = {
  bg: {
    base: '#F2F6F3',
    surface: '#FFFFFF',
    elevated: '#EAF0EC',
    subtle: '#DDE7E0',
  },
  border: {
    default: '#C5D4CA',
    subtle: '#D7E2DB',
  },
  text: {
    primary: '#102016',
    secondary: '#405448',
    onAccent: '#FFFFFF',
  },
  accent: '#147236',
  // verde escuro: >= 3:1 contra os fundos claros (o #4ADE80 do escuro some no branco)
  focusRing: '#147236',
  semantic: {
    success: '#147236',
    warning: '#9A4A07',
    danger: '#B91C1C',
    info: '#1D4ED8',
    zonePromotion: '#147236',
    zoneRelegation: '#B91C1C',
  },
  tints: {
    accentBg: 'rgba(20, 114, 54, 0.12)',
    accentBorder: 'rgba(20, 114, 54, 0.35)',
    warningBg: 'rgba(154, 74, 7, 0.12)',
    warningBorder: 'rgba(154, 74, 7, 0.38)',
    dangerBg: 'rgba(185, 28, 28, 0.12)',
    dangerBorder: 'rgba(185, 28, 28, 0.38)',
    infoBg: 'rgba(29, 78, 216, 0.12)',
    infoBorder: 'rgba(29, 78, 216, 0.38)',
    glassSurface: 'rgba(255, 255, 255, 0.88)',
    cardSheen: 'linear-gradient(180deg, rgba(255, 255, 255, 0.7) 0%, rgba(255, 255, 255, 0) 42%)',
    shadowCard: '0 2px 10px rgba(16, 32, 22, 0.06)',
    shadowElevated: '0 10px 26px rgba(16, 32, 22, 0.12)',
    liveGlow: 'rgba(20, 114, 54, 0.45)',
    liveGlowFade: 'rgba(20, 114, 54, 0)',
    primaryGlow: '0 4px 14px rgba(20, 114, 54, 0.22)',
    primaryGlowHover: '0 6px 18px rgba(20, 114, 54, 0.34)',
    heroGlowDefault:
      'linear-gradient(125deg, rgba(20, 114, 54, 0.14) 0%, rgba(29, 78, 216, 0.1) 100%)',
  },
};

export const THEMES: Record<ThemeMode, ThemeTokens> = {
  dark: DARK_TOKENS,
  light: LIGHT_TOKENS,
};

export const SPACING = {
  xs: '0.25rem',
  sm: '0.5rem',
  md: '0.75rem',
  lg: '1rem',
  xl: '1.5rem',
  xxl: '2rem',
} as const;

export const RADII = {
  sm: '7px',
  md: '10px',
  lg: '14px',
  pill: '9999px',
} as const;

export const TARGETS = {
  min: '36px',
  primary: '44px',
} as const;

export const TYPOGRAPHY = {
  fontSans: "'Inter', system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif",
  fontDisplay: "'Space Grotesk', 'Inter', system-ui, sans-serif",
  fontMono: "'Space Grotesk', ui-monospace, SFMono-Regular, Menlo, Consolas, monospace",
  basePx: 14,
  minScale: 0.85,
  maxScale: 1.35,
  scales: {
    sm: 0.92,
    md: 1,
    lg: 1.15,
    xl: 1.25,
  },
  sizes: {
    xs: '0.785rem',
    sm: '0.875rem',
    base: '1rem',
    md: '1.125rem',
    lg: '1.35rem',
    xl: '1.75rem',
    xxl: '2.25rem',
  },
} as const;

export function resolveThemeMode(value: unknown): ThemeMode {
  return value === 'light' ? 'light' : 'dark';
}

export function clampFontScale(value: unknown): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    return TYPOGRAPHY.scales.md;
  }
  return Math.min(TYPOGRAPHY.maxScale, Math.max(TYPOGRAPHY.minScale, value));
}

export function getThemeTokens(mode: unknown): ThemeTokens {
  return THEMES[resolveThemeMode(mode)];
}

export function themeToCssVariables(
  mode: ThemeMode,
  fontScale: number = TYPOGRAPHY.scales.md,
): Record<string, string> {
  const tokens = getThemeTokens(mode);
  const scale = clampFontScale(fontScale);

  return {
    '--bg-base': tokens.bg.base,
    '--bg-surface': tokens.bg.surface,
    '--bg-elevated': tokens.bg.elevated,
    '--bg-subtle': tokens.bg.subtle,
    '--border-default': tokens.border.default,
    '--border-subtle': tokens.border.subtle,
    '--text-primary': tokens.text.primary,
    '--text-secondary': tokens.text.secondary,
    '--text-on-accent': tokens.text.onAccent,
    '--accent': tokens.accent,
    '--focus-ring': tokens.focusRing,
    '--semantic-success': tokens.semantic.success,
    '--semantic-warning': tokens.semantic.warning,
    '--semantic-danger': tokens.semantic.danger,
    '--semantic-info': tokens.semantic.info,
    '--semantic-zone-promotion': tokens.semantic.zonePromotion,
    '--semantic-zone-relegation': tokens.semantic.zoneRelegation,
    '--tint-accent-bg': tokens.tints.accentBg,
    '--tint-accent-border': tokens.tints.accentBorder,
    '--tint-warning-bg': tokens.tints.warningBg,
    '--tint-warning-border': tokens.tints.warningBorder,
    '--tint-danger-bg': tokens.tints.dangerBg,
    '--tint-danger-border': tokens.tints.dangerBorder,
    '--tint-info-bg': tokens.tints.infoBg,
    '--tint-info-border': tokens.tints.infoBorder,
    '--glass-surface': tokens.tints.glassSurface,
    '--card-sheen': tokens.tints.cardSheen,
    '--shadow-card': tokens.tints.shadowCard,
    '--shadow-elevated': tokens.tints.shadowElevated,
    '--live-glow': tokens.tints.liveGlow,
    '--live-glow-fade': tokens.tints.liveGlowFade,
    '--primary-glow': tokens.tints.primaryGlow,
    '--primary-glow-hover': tokens.tints.primaryGlowHover,
    '--hero-glow-default': tokens.tints.heroGlowDefault,
    '--space-xs': SPACING.xs,
    '--space-sm': SPACING.sm,
    '--space-md': SPACING.md,
    '--space-lg': SPACING.lg,
    '--space-xl': SPACING.xl,
    '--space-xxl': SPACING.xxl,
    '--radius-sm': RADII.sm,
    '--radius-md': RADII.md,
    '--radius-lg': RADII.lg,
    '--radius-pill': RADII.pill,
    '--target-min': TARGETS.min,
    '--target-primary': TARGETS.primary,
    '--font-sans': TYPOGRAPHY.fontSans,
    '--font-display': TYPOGRAPHY.fontDisplay,
    '--font-mono': TYPOGRAPHY.fontMono,
    '--font-size-base': `${TYPOGRAPHY.basePx}px`,
    '--font-scale': String(scale),
    '--text-xs': TYPOGRAPHY.sizes.xs,
    '--text-sm': TYPOGRAPHY.sizes.sm,
    '--text-base': TYPOGRAPHY.sizes.base,
    '--text-md': TYPOGRAPHY.sizes.md,
    '--text-lg': TYPOGRAPHY.sizes.lg,
    '--text-xl': TYPOGRAPHY.sizes.xl,
    '--text-xxl': TYPOGRAPHY.sizes.xxl,
  };
}

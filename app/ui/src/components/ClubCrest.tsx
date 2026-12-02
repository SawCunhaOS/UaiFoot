import { useId, useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { Escudo, EscudoCores, PadraoVisual } from '@/client/types';
import { pickContrastText, sanitizeSvgId, textBackdropColors } from '@/components/KitSvg';
import { TYPOGRAPHY } from '@/theme/tokens';

export type { Escudo, EscudoCores, PadraoVisual };

export interface ClubCrestProps {
  escudo: Escudo;
  clubName: string;
  hostPackId?: string | null;
  fallbackCores?: EscudoCores;
  fallbackPadrao?: PadraoVisual;
  initials?: string;
  resolvePackAssetUrl?: (packId: string, slug: string) => string;
  size?: number;
  decorative?: boolean;
  className?: string;
}

const SHIELD_PATH =
  'M32 4 L54 11 V29 C54 44.5 44.2 54.4 32 60 C19.8 54.4 10 44.5 10 29 V11 Z';

const IGNORED_WORDS = new Set(['de', 'da', 'do', 'das', 'dos', 'e', 'del', 'la', 'el']);

const NEUTRAL_CORES: EscudoCores = {
  primaria: 'var(--bg-elevated)',
  secundaria: 'var(--border-default)',
};

const PADROES: readonly PadraoVisual[] = ['lisa', 'faixa', 'diagonal', 'meio', 'listras'];

const take3 = (value: string): string => Array.from(value.toUpperCase()).slice(0, 3).join('');

export function deriveClubInitials(clubName: string, override?: string): string {
  if (override !== undefined) {
    const cleaned = take3(override.replace(/[^\p{L}\p{N}]/gu, ''));
    if (cleaned.length > 0) {
      return cleaned;
    }
  }

  const words = clubName
    .trim()
    .split(/\s+/)
    .map((word) => word.replace(/[^\p{L}\p{N}]/gu, ''))
    .filter((word) => word.length > 0);

  if (words.length === 0) {
    return '?';
  }

  const significant = words.filter((word) => !IGNORED_WORDS.has(word.toLowerCase()));
  const source = significant.length > 0 ? significant : words;

  if (source.length === 1) {
    return take3(source[0] ?? '') || '?';
  }

  return take3(
    source
      .slice(0, 3)
      .map((word) => Array.from(word)[0] ?? '')
      .join(''),
  );
}

function isLocalAssetUrl(url: string): boolean {
  const trimmed = url.trim();
  if (trimmed.length === 0 || trimmed.startsWith('//')) {
    return false;
  }
  return (
    trimmed.startsWith('./') ||
    trimmed.startsWith('/') ||
    /^asset:\/\//i.test(trimmed) ||
    /^tauri:\/\//i.test(trimmed) ||
    /^blob:/i.test(trimmed) ||
    /^data:image\//i.test(trimmed)
  );
}

function isSafePathSegment(segment: string): boolean {
  const trimmed = segment.trim();
  return (
    trimmed.length > 0 &&
    trimmed !== '.' &&
    trimmed !== '..' &&
    !trimmed.includes('/') &&
    !trimmed.includes('\\')
  );
}

function defaultPackAssetUrl(packId: string, slug: string): string {
  if (!isSafePathSegment(packId) || !isSafePathSegment(slug)) {
    return '';
  }
  return `./packs/${encodeURIComponent(packId.trim())}/assets/escudos/${encodeURIComponent(slug.trim())}.png`;
}

export function ClubCrest({
  escudo,
  clubName,
  hostPackId = null,
  fallbackCores,
  fallbackPadrao = 'lisa',
  initials,
  resolvePackAssetUrl = defaultPackAssetUrl,
  size = 40,
  decorative = false,
  className,
}: ClubCrestProps) {
  const { t } = useTranslation('common');
  const rawId = useId();
  const uid = sanitizeSvgId(rawId);
  const clipId = `crest-clip-${uid}`;
  const patternId = `crest-stripes-${uid}`;

  const [failedAssetKey, setFailedAssetKey] = useState<string | null>(null);

  const altText = t('identity.crestAlt', { club: clubName });

  if (escudo?.type === 'pack') {
    const { packId, slug } = escudo.data;
    const hostHasPack = typeof hostPackId === 'string' && hostPackId.length > 0 && hostPackId === packId;
    let candidateUrl: string | null = null;
    if (hostHasPack) {
      try {
        const resolved: unknown = resolvePackAssetUrl(packId, slug);
        candidateUrl = typeof resolved === 'string' ? resolved : null;
      } catch {
        candidateUrl = null;
      }
    }

    if (
      hostHasPack &&
      candidateUrl !== null &&
      isLocalAssetUrl(candidateUrl) &&
      failedAssetKey !== candidateUrl
    ) {
      return (
        <img
          src={candidateUrl}
          alt={decorative ? '' : altText}
          aria-hidden={decorative ? true : undefined}
          width={size}
          height={size}
          className={className}
          style={{ objectFit: 'contain', display: 'inline-block', flexShrink: 0 }}
          onError={() => setFailedAssetKey(candidateUrl)}
          data-testid="club-crest-image"
          data-crest-source="pack"
          data-pack-id={packId}
        />
      );
    }
  }

  const gerado = escudo?.type === 'gerado' ? escudo.data : null;
  const usesNeutralCores = !gerado?.cores && fallbackCores === undefined;
  const cores: EscudoCores = gerado?.cores ?? fallbackCores ?? NEUTRAL_CORES;
  const rawPadrao = gerado ? gerado.padrao : fallbackPadrao;
  const padrao: PadraoVisual = PADROES.includes(rawPadrao) ? rawPadrao : 'lisa';
  const monogram = deriveClubInitials(clubName, initials);
  const textTone = usesNeutralCores
    ? { fill: 'var(--text-primary)', stroke: 'var(--bg-base)' }
    : pickContrastText(...textBackdropColors(padrao, cores.primaria, cores.secundaria));

  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 64 64"
      width={size}
      height={size}
      className={className}
      role={decorative ? undefined : 'img'}
      aria-label={decorative ? undefined : altText}
      aria-hidden={decorative ? true : undefined}
      data-testid="club-crest-svg"
      data-crest-source="gerado"
      data-crest-pattern={padrao}
    >
      <defs>
        <clipPath id={clipId}>
          <path d={SHIELD_PATH} />
        </clipPath>
        {padrao === 'listras' ? (
          <pattern id={patternId} width="10" height="64" patternUnits="userSpaceOnUse">
            <rect x="0" y="0" width="10" height="64" fill={cores.primaria} />
            <rect x="5" y="0" width="5" height="64" fill={cores.secundaria} />
          </pattern>
        ) : null}
      </defs>

      <g clipPath={`url(#${clipId})`}>
        <rect
          x="0"
          y="0"
          width="64"
          height="64"
          fill={padrao === 'listras' ? `url(#${patternId})` : cores.primaria}
        />

        {padrao === 'faixa' ? (
          <rect x="0" y="23" width="64" height="16" fill={cores.secundaria} />
        ) : null}

        {padrao === 'diagonal' ? (
          <polygon points="4,8 19,8 60,56 45,56" fill={cores.secundaria} />
        ) : null}

        {padrao === 'meio' ? (
          <rect x="32" y="0" width="32" height="64" fill={cores.secundaria} />
        ) : null}
      </g>

      <path
        d={SHIELD_PATH}
        fill="none"
        stroke={cores.secundaria}
        strokeWidth="2.5"
        strokeLinejoin="round"
      />
      <path
        d={SHIELD_PATH}
        fill="none"
        stroke="rgba(0, 0, 0, 0.28)"
        strokeWidth="1"
        strokeLinejoin="round"
      />

      <text
        x="32"
        y="34"
        textAnchor="middle"
        dominantBaseline="middle"
        fontFamily={TYPOGRAPHY.fontDisplay}
        fontSize={monogram.length >= 3 ? '15' : '17'}
        fontWeight="700"
        fill={textTone.fill}
        stroke={textTone.stroke}
        strokeWidth="2.4"
        paintOrder="stroke"
        data-testid="club-crest-initials"
      >
        {monogram}
      </text>
    </svg>
  );
}

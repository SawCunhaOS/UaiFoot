import { useId } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { PadraoVisual } from '@/client/types';
import { TYPOGRAPHY } from '@/theme/tokens';

export type KitPattern = PadraoVisual;

export interface KitSvgProps {
  pattern: KitPattern;
  primaryColor: string;
  secondaryColor: string;
  number?: number | null;
  clubName: string;
  size?: number;
  decorative?: boolean;
  className?: string;
}

const SHIRT_PATH =
  'M21 8 L26 11 C28.2 12.4 35.8 12.4 38 11 L43 8 L56 15 L51 27 L45 24 L45 56 L19 56 L19 24 L13 27 L8 15 Z';

export function sanitizeSvgId(raw: string): string {
  return raw.replace(/[^a-zA-Z0-9_-]/g, '');
}

function hexLuminance(color: string): number | null {
  const match = /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.exec(color.trim());
  if (!match?.[1]) {
    return null;
  }
  const raw = match[1];
  const hex =
    raw.length === 3
      ? `${raw.charAt(0)}${raw.charAt(0)}${raw.charAt(1)}${raw.charAt(1)}${raw.charAt(2)}${raw.charAt(2)}`
      : raw;
  const r = parseInt(hex.slice(0, 2), 16) / 255;
  const g = parseInt(hex.slice(2, 4), 16) / 255;
  const b = parseInt(hex.slice(4, 6), 16) / 255;
  const linear = [r, g, b].map((c) =>
    c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4),
  );
  return 0.2126 * (linear[0] ?? 0) + 0.7152 * (linear[1] ?? 0) + 0.0722 * (linear[2] ?? 0);
}

export function pickContrastText(bgColor: string): { fill: string; stroke: string } {
  const lum = hexLuminance(bgColor);
  if (lum !== null && lum > 0.45) {
    return { fill: '#102016', stroke: '#FFFFFF' };
  }
  return { fill: '#FFFFFF', stroke: '#0F1512' };
}

export function KitSvg({
  pattern,
  primaryColor,
  secondaryColor,
  number,
  clubName,
  size = 48,
  decorative = false,
  className,
}: KitSvgProps) {
  const { t } = useTranslation('common');
  const rawId = useId();
  const uid = sanitizeSvgId(rawId);
  const clipId = `kit-clip-${uid}`;
  const patternId = `kit-stripes-${uid}`;

  const hasNumber = typeof number === 'number' && Number.isInteger(number) && number >= 0;
  const ariaLabel = hasNumber
    ? t('identity.kitWithNumberAlt', { club: clubName, number })
    : t('identity.kitAlt', { club: clubName });

  const numberTone = pickContrastText(
    pattern === 'faixa' || pattern === 'diagonal' ? secondaryColor : primaryColor,
  );
  const numberY = pattern === 'faixa' ? 32 : 39;
  const numberFontSize = hasNumber && number >= 100 ? '14' : '19';

  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 64 64"
      width={size}
      height={size}
      className={className}
      role={decorative ? undefined : 'img'}
      aria-label={decorative ? undefined : ariaLabel}
      aria-hidden={decorative ? true : undefined}
      data-testid="kit-svg"
      data-kit-pattern={pattern}
    >
      <defs>
        <clipPath id={clipId}>
          <path d={SHIRT_PATH} />
        </clipPath>
        {pattern === 'listras' ? (
          <pattern id={patternId} width="10" height="64" patternUnits="userSpaceOnUse">
            <rect x="0" y="0" width="10" height="64" fill={primaryColor} />
            <rect x="5" y="0" width="5" height="64" fill={secondaryColor} />
          </pattern>
        ) : null}
      </defs>

      <g clipPath={`url(#${clipId})`}>
        <rect
          x="0"
          y="0"
          width="64"
          height="64"
          fill={pattern === 'listras' ? `url(#${patternId})` : primaryColor}
          data-kit-layer="base"
        />

        {pattern === 'faixa' ? (
          <rect
            x="0"
            y="24"
            width="64"
            height="14"
            fill={secondaryColor}
            data-kit-layer="faixa"
          />
        ) : null}

        {pattern === 'diagonal' ? (
          <polygon
            points="10,4 23,4 58,60 45,60"
            fill={secondaryColor}
            data-kit-layer="diagonal"
          />
        ) : null}

        {pattern === 'meio' ? (
          <rect
            x="32"
            y="0"
            width="32"
            height="64"
            fill={secondaryColor}
            data-kit-layer="meio"
          />
        ) : null}

        {pattern === 'lisa' ? (
          <path
            d="M21 8 L26 11 C28.2 12.4 35.8 12.4 38 11 L43 8"
            fill="none"
            stroke={secondaryColor}
            strokeWidth="3.5"
            strokeLinecap="round"
            data-kit-layer="collar-trim"
          />
        ) : null}
      </g>

      <path
        d={SHIRT_PATH}
        fill="none"
        stroke="rgba(0, 0, 0, 0.35)"
        strokeWidth="1.75"
        strokeLinejoin="round"
      />
      <path
        d="M25 10 C28.5 14 35.5 14 39 10"
        fill="none"
        stroke={secondaryColor}
        strokeWidth="2"
        strokeLinecap="round"
      />

      {hasNumber ? (
        <text
          x="32"
          y={numberY}
          textAnchor="middle"
          dominantBaseline="middle"
          fontFamily={TYPOGRAPHY.fontDisplay}
          fontSize={numberFontSize}
          fontWeight="700"
          fill={numberTone.fill}
          stroke={numberTone.stroke}
          strokeWidth="2.4"
          paintOrder="stroke"
          style={{ fontVariantNumeric: 'tabular-nums' }}
          data-testid="kit-number"
        >
          {number}
        </text>
      ) : null}
    </svg>
  );
}

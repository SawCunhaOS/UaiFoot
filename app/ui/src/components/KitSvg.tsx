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

function parseRgb(color: string): [number, number, number] | null {
  const c = color.trim();
  const hex = /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.exec(c)?.[1];
  if (hex) {
    const full =
      hex.length === 3
        ? hex
            .split('')
            .map((ch) => ch + ch)
            .join('')
        : hex;
    return [0, 2, 4].map((i) => parseInt(full.slice(i, i + 2), 16)) as [number, number, number];
  }
  const fn =
    /^rgba?\(\s*(\d{1,3})\s*[,\s]\s*(\d{1,3})\s*[,\s]\s*(\d{1,3})\s*(?:[,/]\s*[\d.]+%?\s*)?\)$/i.exec(
      c,
    );
  if (fn) {
    return [fn[1], fn[2], fn[3]].map((v) => Math.min(255, Number(v))) as [number, number, number];
  }
  return null;
}

function relativeLuminance(color: string): number | null {
  const rgb = parseRgb(color);
  if (!rgb) {
    return null;
  }
  const [r = 0, g = 0, b = 0] = rgb.map((v) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

const DARK_TEXT = { fill: '#102016', stroke: '#FFFFFF' };
const LIGHT_TEXT = { fill: '#FFFFFF', stroke: '#0F1512' };

/**
 * Escolhe texto escuro ou claro maximizando o menor contraste contra TODAS as
 * cores informadas (referencia preto/branco: cruzamento WCAG em L ~= 0,179).
 * Cor nao parseavel (ex.: `var(--x)`) e ignorada; sem nenhuma parseavel, texto
 * claro (fundo padrao escuro do app).
 */
export function pickContrastText(...colors: string[]): { fill: string; stroke: string } {
  const lums = colors.map(relativeLuminance).filter((l): l is number => l !== null);
  if (lums.length === 0) {
    return LIGHT_TEXT;
  }
  const vsBlack = Math.min(...lums.map((l) => (l + 0.05) / 0.05));
  const vsWhite = Math.min(...lums.map((l) => 1.05 / (l + 0.05)));
  return vsBlack > vsWhite ? DARK_TEXT : LIGHT_TEXT;
}

/** Cores sob o numero/monograma: faixa fica so na secundaria; padroes que cruzam a fronteira usam as duas. */
export function textBackdropColors(
  pattern: string,
  primaryColor: string,
  secondaryColor: string,
): string[] {
  if (pattern === 'faixa') {
    return [secondaryColor];
  }
  if (pattern === 'meio' || pattern === 'listras' || pattern === 'diagonal') {
    return [primaryColor, secondaryColor];
  }
  return [primaryColor];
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

  const hasNumber = typeof number === 'number' && Number.isSafeInteger(number) && number >= 0 && number <= 999;
  const ariaLabel = hasNumber
    ? t('identity.kitWithNumberAlt', { club: clubName, number })
    : t('identity.kitAlt', { club: clubName });

  const numberTone = pickContrastText(...textBackdropColors(pattern, primaryColor, secondaryColor));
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

import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { KitSvg, pickContrastText, type KitPattern } from '@/components/KitSvg';
import { ClubCrest, deriveClubInitials, type Escudo } from '@/components/ClubCrest';
import { CountryFlag } from '@/components/CountryFlag';

afterEach(() => {
  cleanup();
});

describe('KitSvg', () => {
  const patterns: KitPattern[] = ['lisa', 'listras', 'faixa', 'diagonal', 'meio'];

  it.each(patterns)(
    'renderiza o padrao %s com cores da View, numero em Space Grotesk e nome acessivel',
    (pattern) => {
      render(
        <KitSvg
          pattern={pattern}
          primaryColor="#D91023"
          secondaryColor="#111111"
          number={10}
          clubName="Rubro-Negro FC"
        />,
      );

      const svg = screen.getByRole('img', {
        name: 'Uniforme número 10 de Rubro-Negro FC',
      });
      expect(svg).toHaveAttribute('data-kit-pattern', pattern);

      const numberEl = screen.getByTestId('kit-number');
      expect(numberEl).toHaveTextContent('10');
      expect(numberEl.getAttribute('font-family')).toContain('Space Grotesk');

      if (pattern === 'listras') {
        const patternEl = svg.querySelector('pattern');
        expect(patternEl).not.toBeNull();
        expect(svg.innerHTML).toContain('#D91023');
        expect(svg.innerHTML).toContain('#111111');
      } else if (pattern === 'lisa') {
        expect(svg.querySelector('[data-kit-layer="collar-trim"]')).toHaveAttribute(
          'stroke',
          '#111111',
        );
      } else {
        expect(svg.querySelector(`[data-kit-layer="${pattern}"]`)).toHaveAttribute(
          'fill',
          '#111111',
        );
      }
    },
  );

  it('omite o texto do numero quando number nao e informado, e null, negativo ou decimal', () => {
    const { rerender } = render(
      <KitSvg
        pattern="faixa"
        primaryColor="#00529B"
        secondaryColor="#FFFFFF"
        clubName="Cruzeiro Sul"
      />,
    );

    expect(screen.getByRole('img', { name: 'Uniforme de Cruzeiro Sul' })).toBeInTheDocument();
    expect(screen.queryByTestId('kit-number')).toBeNull();

    for (const invalid of [null, -1, 1.5, Number.NaN]) {
      rerender(
        <KitSvg
          pattern="faixa"
          primaryColor="#00529B"
          secondaryColor="#FFFFFF"
          number={invalid}
          clubName="Cruzeiro Sul"
        />,
      );
      expect(screen.queryByTestId('kit-number')).toBeNull();
    }
  });

  it('ajusta contraste com hex 3/6 digitos, centraliza numero em faixa/diagonal e reduz fonte para 3 digitos', () => {
    expect(pickContrastText('#FFFFFF').fill).toBe('#102016');
    expect(pickContrastText('#FFF').fill).toBe('#102016');
    expect(pickContrastText('#111').fill).toBe('#FFFFFF');

    const { rerender } = render(
      <KitSvg
        pattern="faixa"
        primaryColor="#111111"
        secondaryColor="#FFF"
        number={10}
        clubName="Faixa Clara FC"
      />,
    );
    const faixaNum = screen.getByTestId('kit-number');
    expect(faixaNum).toHaveAttribute('fill', '#102016');
    expect(faixaNum).toHaveAttribute('y', '32');
    expect(faixaNum).toHaveAttribute('font-size', '19');

    rerender(
      <KitSvg
        pattern="diagonal"
        primaryColor="#111111"
        secondaryColor="#FFFFFF"
        number={100}
        clubName="Diagonal Clara FC"
      />,
    );
    const diagNum = screen.getByTestId('kit-number');
    expect(diagNum).toHaveAttribute('fill', '#102016');
    expect(diagNum).toHaveAttribute('y', '39');
    expect(diagNum).toHaveAttribute('font-size', '14');
  });

  it('gera IDs unicos de clipPath e pattern quando varias camisas aparecem juntas', () => {
    const { container } = render(
      <div>
        <KitSvg
          pattern="listras"
          primaryColor="#000000"
          secondaryColor="#FFFFFF"
          clubName="Clube A"
        />
        <KitSvg
          pattern="listras"
          primaryColor="#006600"
          secondaryColor="#FFFFFF"
          clubName="Clube B"
        />
      </div>,
    );

    const clipIds = Array.from(container.querySelectorAll('clipPath')).map((el) => el.id);
    const patternIds = Array.from(container.querySelectorAll('pattern')).map((el) => el.id);

    expect(clipIds).toHaveLength(2);
    expect(new Set(clipIds).size).toBe(2);
    expect(patternIds).toHaveLength(2);
    expect(new Set(patternIds).size).toBe(2);
  });

  it('suporta modo decorativo com aria-hidden quando ha rotulo redundante explicito', () => {
    render(
      <KitSvg
        pattern="lisa"
        primaryColor="#006600"
        secondaryColor="#FFFFFF"
        clubName="Palmeiral"
        decorative
      />,
    );

    const svg = screen.getByTestId('kit-svg');
    expect(svg).toHaveAttribute('aria-hidden', 'true');
    expect(svg).not.toHaveAttribute('role');
    expect(svg).not.toHaveAttribute('aria-label');
  });
});

describe('ClubCrest', () => {
  const packEscudo: Escudo = {
    type: 'pack',
    data: {
      packId: 'br-2026',
      slug: 'galo-bh',
    },
  };

  it('exibe imagem local do pack quando hostPackId coincide com packId e cai para SVG em onError', () => {
    render(
      <ClubCrest
        escudo={packEscudo}
        hostPackId="br-2026"
        clubName="Atlético Mineiro"
        fallbackCores={{ primaria: '#111111', secundaria: '#FFFFFF' }}
        fallbackPadrao="listras"
      />,
    );

    const img = screen.getByRole('img', { name: 'Escudo de Atlético Mineiro' });
    expect(img.tagName).toBe('IMG');
    const src = img.getAttribute('src') ?? '';
    expect(src).toBe('./packs/br-2026/assets/escudos/galo-bh.png');
    expect(src).not.toMatch(/^https?:\/\//i);

    fireEvent.error(img);

    const fallbackSvg = screen.getByRole('img', { name: 'Escudo de Atlético Mineiro' });
    expect(fallbackSvg.tagName.toLowerCase()).toBe('svg');
    expect(fallbackSvg).toHaveAttribute('data-crest-source', 'gerado');
    expect(screen.getByTestId('club-crest-initials')).toHaveTextContent('AM');
  });

  it('recupera exibicao da imagem do pack apos onError quando rerender recebe novo slug', () => {
    const { rerender } = render(
      <ClubCrest
        escudo={packEscudo}
        hostPackId="br-2026"
        clubName="Atlético Mineiro"
      />,
    );

    fireEvent.error(screen.getByTestId('club-crest-image'));
    expect(screen.getByTestId('club-crest-svg')).toBeInTheDocument();
    expect(screen.getByTestId('club-crest-initials')).toHaveAttribute('fill', 'var(--text-primary)');

    rerender(
      <ClubCrest
        escudo={{ type: 'pack', data: { packId: 'br-2026', slug: 'cruzeiro-bh' } }}
        hostPackId="br-2026"
        clubName="Cruzeiro"
      />,
    );

    const recoveredImg = screen.getByTestId('club-crest-image');
    expect(recoveredImg).toHaveAttribute('src', './packs/br-2026/assets/escudos/cruzeiro-bh.png');
  });

  it('renderiza escudo gerado quando hostPackId e diferente ou ausente', () => {
    const { rerender } = render(
      <ClubCrest
        escudo={packEscudo}
        hostPackId="outro-pack"
        clubName="Esporte Clube Bahia"
        fallbackCores={{ primaria: '#0047AB', secundaria: '#D91023' }}
        fallbackPadrao="faixa"
      />,
    );

    expect(screen.queryByTestId('club-crest-image')).toBeNull();
    const svg = screen.getByRole('img', { name: 'Escudo de Esporte Clube Bahia' });
    expect(svg).toHaveAttribute('data-crest-source', 'gerado');
    expect(svg).toHaveAttribute('data-crest-pattern', 'faixa');
    expect(screen.getByTestId('club-crest-initials')).toHaveTextContent('ECB');

    rerender(<ClubCrest escudo={packEscudo} hostPackId={null} clubName="Esporte Clube Bahia" />);
    expect(screen.getByTestId('club-crest-svg')).toBeInTheDocument();
  });

  it('bloqueia URLs externas/inseguras e segmentos de path traversal (.. ou vazio)', () => {
    const { rerender } = render(
      <ClubCrest
        escudo={packEscudo}
        hostPackId="br-2026"
        clubName="Clube Seguro"
        resolvePackAssetUrl={() => 'https://cdn.example.com/escudo.png'}
      />,
    );
    expect(screen.queryByTestId('club-crest-image')).toBeNull();
    expect(screen.getByTestId('club-crest-svg')).toBeInTheDocument();

    for (const unsafeUrl of ['javascript:alert(1)', 'ftp://host/a.png', '//cdn.example.com/a.png']) {
      rerender(
        <ClubCrest
          escudo={packEscudo}
          hostPackId="br-2026"
          clubName="Clube Seguro"
          resolvePackAssetUrl={() => unsafeUrl}
        />,
      );
      expect(screen.queryByTestId('club-crest-image')).toBeNull();
    }

    rerender(
      <ClubCrest
        escudo={{ type: 'pack', data: { packId: 'br-2026', slug: '..' } }}
        hostPackId="br-2026"
        clubName="Clube Seguro"
      />,
    );
    expect(screen.queryByTestId('club-crest-image')).toBeNull();
  });

  it.each<KitPattern>(['lisa', 'listras', 'faixa', 'diagonal', 'meio'])(
    'renderiza Escudo::Gerado no padrao %s com contraste adequado',
    (padrao) => {
      const gerado: Escudo = {
        type: 'gerado',
        data: {
          cores: { primaria: '#111111', secundaria: '#FFF' },
          padrao,
        },
      };

      render(<ClubCrest escudo={gerado} clubName="Clube Teste" />);
      const svg = screen.getByRole('img', { name: 'Escudo de Clube Teste' });
      expect(svg).toHaveAttribute('data-crest-pattern', padrao);
      const expectedFill = padrao === 'faixa' || padrao === 'diagonal' ? '#102016' : '#FFFFFF';
      expect(screen.getByTestId('club-crest-initials')).toHaveAttribute('fill', expectedFill);
    },
  );

  it('renderiza Escudo::Gerado com cores, padrao, iniciais em Space Grotesk e limpa pontuacao', () => {
    const gerado: Escudo = {
      type: 'gerado',
      data: {
        cores: { primaria: '#006437', secundaria: '#FFFFFF' },
        padrao: 'diagonal',
      },
    };

    render(
      <ClubCrest
        escudo={gerado}
        clubName="Associação Atlética Ponte Preta de Campinas"
        initials="A.A-PP!"
      />,
    );

    const svg = screen.getByRole('img', {
      name: 'Escudo de Associação Atlética Ponte Preta de Campinas',
    });
    expect(svg).toHaveAttribute('data-crest-pattern', 'diagonal');
    expect(svg.innerHTML).toContain('#006437');

    const initialsEl = screen.getByTestId('club-crest-initials');
    expect(initialsEl).toHaveTextContent('AAP');
    expect(initialsEl.textContent?.length).toBeLessThanOrEqual(3);
    expect(initialsEl.getAttribute('font-family')).toContain('Space Grotesk');

    expect(deriveClubInitials('Flamengo')).toBe('FLA');
    expect(deriveClubInitials('Clube de Regatas do Flamengo')).toBe('CRF');
    expect(deriveClubInitials('Sport Club do Recife de Pernambuco')).toBe('SCR');
    expect(deriveClubInitials('"São" (Paulo) - FC!')).toBe('SPF');
    expect(deriveClubInitials('Clube', 'S.C-I.')).toBe('SCI');
  });

  it('suporta modo decorative em ClubCrest tanto para pack quanto para gerado', () => {
    const { rerender } = render(
      <ClubCrest escudo={packEscudo} hostPackId="br-2026" clubName="Galo" decorative />,
    );
    const img = screen.getByTestId('club-crest-image');
    expect(img).toHaveAttribute('aria-hidden', 'true');
    expect(img).toHaveAttribute('alt', '');

    rerender(<ClubCrest escudo={packEscudo} hostPackId={null} clubName="Galo" decorative />);
    const svg = screen.getByTestId('club-crest-svg');
    expect(svg).toHaveAttribute('aria-hidden', 'true');
    expect(svg).not.toHaveAttribute('role');
    expect(svg).not.toHaveAttribute('aria-label');
  });

  it('gera IDs unicos de clipPath e pattern em listas de escudos', () => {
    const gerado: Escudo = {
      type: 'gerado',
      data: {
        cores: { primaria: '#111111', secundaria: '#FFFFFF' },
        padrao: 'listras',
      },
    };

    const { container } = render(
      <div>
        <ClubCrest escudo={gerado} clubName="Clube Um" />
        <ClubCrest escudo={gerado} clubName="Clube Dois" />
      </div>,
    );

    const clipIds = Array.from(container.querySelectorAll('clipPath')).map((el) => el.id);
    const patternIds = Array.from(container.querySelectorAll('pattern')).map((el) => el.id);
    expect(new Set(clipIds).size).toBe(2);
    expect(new Set(patternIds).size).toBe(2);
  });
});

describe('CountryFlag', () => {
  it('renderiza bandeiras conhecidas localmente em SVG inline sem requisicoes externas', () => {
    render(
      <div>
        <CountryFlag code="BRA" />
        <CountryFlag code="ar" />
        <CountryFlag code="brasil" />
      </div>,
    );

    const brFlags = screen.getAllByRole('img', { name: 'Bandeira de Brasil' });
    expect(brFlags).toHaveLength(2);
    for (const flag of brFlags) {
      expect(flag.tagName.toLowerCase()).toBe('svg');
      expect(flag).toHaveAttribute('data-country-code', 'BRA');
      expect(flag).toHaveAttribute('data-flag-known', 'true');
      expect(flag.innerHTML).not.toMatch(/https?:\/\//i);
    }

    const argFlag = screen.getByRole('img', { name: 'Bandeira de Argentina' });
    expect(argFlag).toHaveAttribute('data-country-code', 'ARG');
    expect(argFlag).toHaveAttribute('data-flag-known', 'true');
  });

  it('renderiza bandeira neutra local sem erro quando o codigo nao esta mapeado', () => {
    render(<CountryFlag code="ZZZ" />);

    const flag = screen.getByRole('img', {
      name: 'Bandeira de País desconhecido (ZZZ)',
    });
    expect(flag).toHaveAttribute('data-flag-known', 'false');
    expect(screen.getByTestId('country-flag-neutral')).toBeInTheDocument();
  });

  it('usa countryName informado, ignora countryName vazio, resolve aliases PT e suporta decorative', () => {
    const { rerender } = render(<CountryFlag code="XYZ" countryName="País Fictício" />);
    expect(screen.getByRole('img', { name: 'Bandeira de País Fictício' })).toBeInTheDocument();

    rerender(<CountryFlag code="BRA" countryName="   " />);
    expect(screen.getByRole('img', { name: 'Bandeira de Brasil' })).toBeInTheDocument();

    rerender(
      <div>
        <CountryFlag code="Países Baixos" />
        <CountryFlag code="Estados Unidos" />
        <CountryFlag code="Coreia do Sul" />
      </div>,
    );
    expect(screen.getByRole('img', { name: 'Bandeira de Países Baixos' })).toHaveAttribute(
      'data-country-code',
      'NED',
    );
    expect(screen.getByRole('img', { name: 'Bandeira de Estados Unidos' })).toHaveAttribute(
      'data-country-code',
      'USA',
    );
    expect(screen.getByRole('img', { name: 'Bandeira de Coreia do Sul' })).toHaveAttribute(
      'data-country-code',
      'KOR',
    );

    rerender(<CountryFlag code="POR" decorative />);
    const flag = screen.getByTestId('country-flag');
    expect(flag).toHaveAttribute('aria-hidden', 'true');
    expect(flag).not.toHaveAttribute('role');
  });
});

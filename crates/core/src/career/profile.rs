//! Validacao da ficha e reputacao inicial: funcoes puras, sem RNG nem mundo.

use uaifoot_rules::ReputacaoInicialRules;

use crate::FichaError;
use crate::entities::coach::{Ficha, Licenca, NivelPassado};

/// Teto da reputacao, em pontos-base.
pub const REPUTACAO_MAX: u16 = 10_000;
/// Faixa de cada atributo da ficha do tecnico (tela 77), inclusiva.
pub const ATRIBUTO_MIN: u8 = 1;
pub const ATRIBUTO_MAX: u8 = 20;

/// Recusa a ficha invalida. A existencia das selecoes depende do mundo e e
/// conferida em `apply`.
pub fn validar_ficha(f: &Ficha, r: &ReputacaoInicialRules) -> Result<(), FichaError> {
    if f.nome.trim().is_empty() {
        return Err(FichaError::NomeVazio);
    }
    if !(r.idade_minima..=r.idade_maxima).contains(&f.idade) {
        return Err(FichaError::IdadeInvalida { idade: f.idade });
    }
    let mut soma: u32 = 0;
    for (atributo, valor) in f.atributos.lista() {
        if !(ATRIBUTO_MIN..=ATRIBUTO_MAX).contains(&valor) {
            return Err(FichaError::AtributoForaDaEscala { atributo, valor });
        }
        soma += u32::from(valor);
    }
    if soma != u32::from(r.soma_atributos) {
        return Err(FichaError::PontosInvalidos { soma });
    }
    Ok(())
}

/// Reputacao em pontos-base `0..=10_000`: base + passado + licenca + atributos,
/// saturada. A mesma funcao serve ao `new_game` e a previsao.
pub fn reputacao_inicial(f: &Ficha, r: &ReputacaoInicialRules) -> u16 {
    let passado = f.passado.map_or(0, |p| match p.nivel {
        NivelPassado::Amador => r.passado.amador,
        NivelPassado::Profissional => r.passado.profissional,
        NivelPassado::Internacional => r.passado.internacional,
    });
    let licenca = match f.licenca {
        Licenca::C => r.licenca.c,
        Licenca::B => r.licenca.b,
        Licenca::A => r.licenca.a,
        Licenca::Pro => r.licenca.pro,
    };
    let (p, a) = (&r.atributos, &f.atributos);
    let atributos = [
        (a.tatica, p.tatica),
        (a.leitura_de_jogo, p.leitura_de_jogo),
        (a.motivacao, p.motivacao),
        (a.gestao_de_elenco, p.gestao_de_elenco),
        (a.desenvolvimento, p.desenvolvimento),
        (a.negociacao, p.negociacao),
    ]
    .iter()
    .fold(0u32, |acc, &(v, w)| {
        acc.saturating_add(u32::from(v).saturating_mul(u32::from(w)))
    });
    let total = u32::from(r.base)
        .saturating_add(u32::from(passado))
        .saturating_add(u32::from(licenca))
        .saturating_add(atributos)
        .min(u32::from(REPUTACAO_MAX));
    u16::try_from(total).unwrap_or(REPUTACAO_MAX)
}

#[cfg(test)]
mod tests {
    use uaifoot_rules::{PesosAtributos, PesosLicenca, PesosPassado};

    use super::*;
    use crate::NationId;
    use crate::entities::coach::{AtributosTecnico, PassadoAtleta, Pretensoes};
    use uaifoot_rules::{FormationId, PlayStyle, Position};

    fn regras() -> ReputacaoInicialRules {
        ReputacaoInicialRules {
            idade_minima: 18,
            idade_maxima: 80,
            soma_atributos: 30,
            base: 500,
            passado: PesosPassado {
                amador: 200,
                profissional: 600,
                internacional: 1200,
            },
            licenca: PesosLicenca {
                c: 0,
                b: 300,
                a: 700,
                pro: 1200,
            },
            atributos: PesosAtributos {
                tatica: 60,
                leitura_de_jogo: 50,
                motivacao: 40,
                gestao_de_elenco: 40,
                desenvolvimento: 30,
                negociacao: 30,
            },
        }
    }

    fn ficha() -> Ficha {
        Ficha {
            nome: "Fulano".to_owned(),
            idade: 40,
            nacionalidade: NationId(0),
            estado_natal: "MG".to_owned(),
            passado: Some(PassadoAtleta {
                posicao: Position::Zag,
                nivel: NivelPassado::Profissional,
            }),
            licenca: Licenca::B,
            estilo: PlayStyle::ToqueCurto,
            formacao_preferida: FormationId("4-3-3".to_owned()),
            pretensoes: Pretensoes {
                salario: crate::Money(1_000_000),
                divisao_minima: 2,
            },
            apresentacao: String::new(),
            selecao_alvo: None,
            atributos: AtributosTecnico {
                tatica: 5,
                leitura_de_jogo: 5,
                motivacao: 5,
                gestao_de_elenco: 5,
                desenvolvimento: 5,
                negociacao: 5,
                lideranca: 5,
            },
        }
    }

    #[test]
    fn ficha_valida_e_reputacao() {
        let (f, r) = (ficha(), regras());
        assert_eq!(validar_ficha(&f, &r), Ok(()));
        // 500 + 600 + 300 + 5 * (60+50+40+40+30+30)
        assert_eq!(reputacao_inicial(&f, &r), 500 + 600 + 300 + 5 * 250);
    }

    #[test]
    fn sem_passado_licenca_c_e_o_minimo() {
        let (mut f, r) = (ficha(), regras());
        f.passado = None;
        f.licenca = Licenca::C;
        assert_eq!(reputacao_inicial(&f, &r), 500 + 5 * 250);
    }

    #[test]
    fn reputacao_satura() {
        let (f, mut r) = (ficha(), regras());
        r.base = u16::MAX;
        assert_eq!(reputacao_inicial(&f, &r), REPUTACAO_MAX);
    }

    #[test]
    fn pesos_e_limites_por_entrada_diferenciadora() {
        let (mut f, mut r) = (ficha(), regras());
        f.atributos = AtributosTecnico {
            tatica: 10,
            leitura_de_jogo: 1,
            motivacao: 2,
            gestao_de_elenco: 3,
            desenvolvimento: 4,
            negociacao: 10,
            lideranca: 5,
        };
        assert_eq!(validar_ficha(&f, &r), Ok(()));
        // atributos: 600 + 50 + 80 + 120 + 120 + 300 = 1270
        let attrs = 1270;
        for (nivel, p) in [
            (NivelPassado::Amador, 200),
            (NivelPassado::Profissional, 600),
            (NivelPassado::Internacional, 1200),
        ] {
            f.passado = Some(PassadoAtleta {
                posicao: Position::Zag,
                nivel,
            });
            f.licenca = Licenca::C;
            assert_eq!(reputacao_inicial(&f, &r), 500 + p + attrs);
        }
        f.passado = None;
        f.licenca = Licenca::A;
        assert_eq!(reputacao_inicial(&f, &r), 500 + 700 + attrs);
        f.licenca = Licenca::Pro;
        assert_eq!(reputacao_inicial(&f, &r), 500 + 1200 + attrs);
        for idade in [18, 80] {
            f.idade = idade;
            assert_eq!(validar_ficha(&f, &r), Ok(()));
        }
        r.base = 9_000;
        assert_eq!(reputacao_inicial(&f, &r), REPUTACAO_MAX);
    }

    #[test]
    fn soma_diferente_de_30() {
        let (mut f, r) = (ficha(), regras());
        f.atributos.tatica = 4;
        assert_eq!(
            validar_ficha(&f, &r),
            Err(FichaError::PontosInvalidos { soma: 29 })
        );
        f.atributos.tatica = 6;
        assert_eq!(
            validar_ficha(&f, &r),
            Err(FichaError::PontosInvalidos { soma: 31 })
        );
    }

    #[test]
    fn atributo_fora_da_escala() {
        let (mut f, r) = (ficha(), regras());
        f.atributos.motivacao = 0;
        assert_eq!(
            validar_ficha(&f, &r),
            Err(FichaError::AtributoForaDaEscala {
                atributo: "motivacao",
                valor: 0
            })
        );
        f.atributos.motivacao = 21;
        assert!(matches!(
            validar_ficha(&f, &r),
            Err(FichaError::AtributoForaDaEscala { valor: 21, .. })
        ));
    }

    #[test]
    fn campos_invalidos() {
        let (mut f, r) = (ficha(), regras());
        f.nome = "  ".to_owned();
        assert_eq!(validar_ficha(&f, &r), Err(FichaError::NomeVazio));
        let mut f = ficha();
        f.idade = 17;
        assert_eq!(
            validar_ficha(&f, &r),
            Err(FichaError::IdadeInvalida { idade: 17 })
        );
        f.idade = 81;
        assert!(matches!(
            validar_ficha(&f, &r),
            Err(FichaError::IdadeInvalida { idade: 81 })
        ));
    }
}

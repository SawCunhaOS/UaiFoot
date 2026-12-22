//! Os registros inventados do pack ficticio: clubes com elenco e tecnico,
//! estadios e arbitros. O nome, as cores e a UF de cada clube vem de
//! [`crate::clubes_ficticios`]; os nomes de pessoas e estadios sao silabas
//! sorteadas pelo [`SeedTree`].

use std::collections::BTreeMap;

use uaifoot_pack::rules::{Familiarity, Position, TraitId};
use uaifoot_pack::schema::{
    Arbitro, Attributes, Clube, Cores, Estadio, Estado, GoalkeeperAttrs, Jogador, MentalAttrs,
    Pessoa, PhysicalAttrs, TechnicalAttrs, Uniforme,
};
use uaifoot_pack::{Date, Sampling, SeedTree, SystemTag};

use crate::build::BuilderError;
use crate::clubes_ficticios::{CLASSICOS, CLUBES};
use crate::convert::slugify;

/// `id` do unico pais do pack.
pub const PAIS: &str = "brasil";
/// Sede das finais em campo neutro.
pub const SEDE_NEUTRA: &str = "estadio-neutro";

/// `(UF, regiao)`, da mais forte para a mais fraca no pack ficticio.
pub const UFS: [(&str, &str); 27] = [
    ("SP", "sudeste"),
    ("RJ", "sudeste"),
    ("MG", "sudeste"),
    ("RS", "sul"),
    ("PR", "sul"),
    ("BA", "nordeste"),
    ("PE", "nordeste"),
    ("CE", "nordeste"),
    ("SC", "sul"),
    ("GO", "centro-oeste"),
    ("PA", "norte"),
    ("AL", "nordeste"),
    ("MT", "centro-oeste"),
    ("ES", "sudeste"),
    ("AM", "norte"),
    ("MA", "nordeste"),
    ("RN", "nordeste"),
    ("PB", "nordeste"),
    ("MS", "centro-oeste"),
    ("SE", "nordeste"),
    ("PI", "nordeste"),
    ("DF", "centro-oeste"),
    ("TO", "norte"),
    ("AC", "norte"),
    ("AP", "norte"),
    ("RO", "norte"),
    ("RR", "norte"),
];
const ARBITROS: u32 = 200;

/// Os 23 profissionais: 3 GOL, 8 DEF, 7 MEI e 5 ATA.
const PROFISSIONAIS: [Position; 23] = {
    use Position::{Ala, Ca, Gol, Ld, Le, Mc, Mei, Pd, Pe, Sa, Vol, Zag};
    [
        Gol, Gol, Gol, Zag, Zag, Zag, Zag, Zag, Ld, Le, Ala, Vol, Vol, Vol, Mc, Mc, Mc, Mei, Ca,
        Ca, Pd, Pe, Sa,
    ]
};
const JUNIORES: [Position; 7] = {
    use Position::{Ca, Gol, Ld, Mc, Pe, Vol, Zag};
    [Gol, Zag, Ld, Vol, Mc, Pe, Ca]
};

// `proposito`s de `SystemTag::GeracaoInicial` (1 e a moral inicial do pack);
// cada um preso a um tipo de ID
const PROP_CLUBE: u32 = 101;
const PROP_JOGADOR: u32 = 102;
const PROP_ARBITRO: u32 = 103;

const SILABAS: [&str; 40] = [
    "ba", "bru", "ca", "ci", "da", "do", "fer", "ga", "gor", "jo", "la", "li", "lu", "ma", "mi",
    "mo", "na", "ne", "pa", "qua", "ra", "ri", "ro", "sa", "se", "ta", "ti", "tor", "va", "vel",
    "vi", "za", "ze", "zim", "dran", "brim", "nel", "ru", "fi", "pe",
];
const TERMINACOES: [&str; 10] = [
    "ra", "lia", "nto", "res", "vel", "ssu", "rim", "dal", "ne", "xi",
];
/// O pack ficticio antes das competicoes.
pub struct Mundo {
    /// Em ordem de forca, que e a do Ranking CBF do ano-base.
    pub clubes: Vec<Clube>,
    pub estadios: Vec<Estadio>,
    pub arbitros: Vec<Arbitro>,
}

/// Um stream de sorteios com erros do `core` virando [`BuilderError`].
struct Dados<R>(R);

impl<R: Sampling> Dados<R> {
    fn entre(&mut self, min: i32, max: i32) -> Result<i32, BuilderError> {
        Ok(self.0.range_inclusive(min, max)?)
    }

    fn um<'a, T>(&mut self, lista: &'a [T]) -> Result<&'a T, BuilderError> {
        let n = u32::try_from(lista.len()).unwrap_or(u32::MAX);
        let i = self.0.below(n)? as usize;
        lista.get(i).ok_or(BuilderError::Interno("sorteio vazio"))
    }

    /// Uma palavra inventada, com inicial maiuscula.
    fn palavra(&mut self) -> Result<String, BuilderError> {
        let mut texto = String::new();
        for _ in 0..self.entre(1, 2)? {
            texto.push_str(self.um(&SILABAS)?);
        }
        texto.push_str(self.um(&TERMINACOES)?);
        let mut letras = texto.chars();
        Ok(letras
            .next()
            .map(|c| c.to_ascii_uppercase())
            .into_iter()
            .chain(letras)
            .collect())
    }

    /// Valor `1..=99` em torno de `base`.
    fn atributo(&mut self, base: i32) -> Result<u8, BuilderError> {
        let valor = (base + self.entre(-5, 5)?).clamp(1, 99);
        Ok(u8::try_from(valor).unwrap_or(1))
    }
}

fn stream(seed: u64, proposito: u32, data: Date, id: u32) -> Dados<impl Sampling> {
    let tag = SystemTag::GeracaoInicial;
    Dados(SeedTree::stream(seed, tag, proposito, data, id, None))
}

/// Os clubes de [`CLUBES`] com os estadios, mais o quadro de arbitros.
pub fn gerar(seed: u64, ano: u16, catalogo: &[TraitId]) -> Result<Mundo, BuilderError> {
    let data = Date::new(i32::from(ano), 1, 1)?;
    let mut estadios = vec![Estadio {
        id: SEDE_NEUTRA.to_owned(),
        nome: "Estádio Nacional do Planalto".to_owned(),
        capacidade: 70_000,
        altitude_m: 0,
    }];
    let mut clubes = Vec::with_capacity(CLUBES.len());
    let total = i32::try_from(CLUBES.len()).unwrap_or(i32::MAX);
    for (n, (uf, nome, primaria, secundaria)) in (0u32..).zip(CLUBES) {
        let regiao = UFS
            .iter()
            .find(|(sigla, _)| *sigla == uf)
            .map(|(_, regiao)| *regiao)
            .ok_or(BuilderError::Interno("clube com UF desconhecida"))?;
        let mut d = stream(seed, PROP_CLUBE, data, n);
        // dois clubes de UFs diferentes podem ter nomes parecidos: a UF entra
        // no `id` do clube e do estadio
        let id = slugify(&format!("{nome} {uf}"), "clube", 48);
        // de 70 (o mais forte) a 40
        let posicao = i32::try_from(n).unwrap_or(0);
        let forca = 70 - posicao * 30 / total + d.entre(-2, 2)?;
        let kit = |camisa: &str, calcao: &str| Uniforme {
            camisa: camisa.to_owned(),
            calcao: calcao.to_owned(),
            meiao: camisa.to_owned(),
        };
        let estadio = Estadio {
            id: format!("estadio-{id}"),
            nome: format!("Estádio {}", d.palavra()?),
            capacidade: u32::try_from((forca - 35) * 1_000 + d.entre(0, 40)? * 100).unwrap_or(0),
            altitude_m: 0,
        };
        let tecnico = Pessoa {
            id: format!("tec-{n:03}"),
            nome: format!("{} {}", d.palavra()?, d.palavra()?),
            pais: PAIS.to_owned(),
            tatica: u8::try_from(d.entre(5, 18)?).unwrap_or(10),
        };
        let mut profissionais = Vec::with_capacity(PROFISSIONAIS.len());
        let mut juniores = Vec::with_capacity(JUNIORES.len());
        let elenco = PROFISSIONAIS
            .iter()
            .map(|&p| (p, false))
            .chain(JUNIORES.iter().map(|&p| (p, true)));
        for (k, (posicao, junior)) in (0u32..).zip(elenco) {
            let jogador_n = n * 100 + k;
            let mut d = stream(seed, PROP_JOGADOR, data, jogador_n);
            let jogador = jogador(&mut d, jogador_n, posicao, junior, forca, ano, catalogo)?;
            if junior {
                juniores.push(jogador);
            } else {
                profissionais.push(jogador);
            }
        }
        clubes.push(Clube {
            nome: nome.to_owned(),
            id,
            pais: PAIS.to_owned(),
            estadio: estadio.id.clone(),
            uniformes: vec![kit(primaria, secundaria), kit(secundaria, primaria)],
            cores: Cores {
                primaria: primaria.to_owned(),
                secundaria: secundaria.to_owned(),
            },
            tecnico,
            profissionais,
            juniores,
            estado: Some(uf.to_owned()),
            regiao: Some(regiao.to_owned()),
            rivais: Vec::new(),
            fundacao: None,
            titulos: Vec::new(),
            so_continental: false,
        });
        estadios.push(estadio);
    }
    // os classicos valem para os dois lados (FR-44)
    for (a, b) in CLASSICOS {
        let posicao = |nome: &str| {
            clubes
                .iter()
                .position(|c| c.nome == nome)
                .ok_or(BuilderError::Interno("classico com clube desconhecido"))
        };
        let (a, b) = (posicao(a)?, posicao(b)?);
        let (id_a, id_b) = (clubes[a].id.clone(), clubes[b].id.clone());
        clubes[a].rivais.push(id_b);
        clubes[b].rivais.push(id_a);
    }
    let arbitros = (0..ARBITROS)
        .map(|n| {
            let mut d = stream(seed, PROP_ARBITRO, data, n);
            Ok(Arbitro {
                id: format!("arb-{n:03}"),
                nome: format!("{} {}", d.palavra()?, d.palavra()?),
                pais: PAIS.to_owned(),
                precisao: d.atributo(72)?,
                rigor_cartoes: d.atributo(60)?,
                condicionamento: d.atributo(72)?,
            })
        })
        .collect::<Result<_, BuilderError>>()?;
    Ok(Mundo {
        clubes,
        estadios,
        arbitros,
    })
}

fn jogador<R: Sampling>(
    d: &mut Dados<R>,
    n: u32,
    posicao: Position,
    junior: bool,
    forca_do_clube: i32,
    ano: u16,
    catalogo: &[TraitId],
) -> Result<Jogador, BuilderError> {
    let idade = if junior {
        d.entre(16, 19)?
    } else {
        d.entre(19, 34)?
    };
    let nascimento = format!(
        "{:04}-{:02}-{:02}",
        i32::from(ano) - idade,
        d.entre(1, 12)?,
        d.entre(1, 28)?
    );
    let nivel = forca_do_clube + d.entre(-6, 6)? - if junior { 12 } else { 0 };
    // (finalizacao, passe, drible, desarme, cabeceio) em relacao ao nivel
    let (fin, pas, dri, des, cab) = match posicao {
        Position::Gol => (-35, -15, -30, -30, -25),
        Position::Zag | Position::Ld | Position::Le | Position::Ala => (-15, -4, -7, 5, 4),
        Position::Vol | Position::Mc | Position::Mei => (-4, 5, 2, -2, -5),
        Position::Pd | Position::Pe | Position::Sa | Position::Ca => (6, -3, 4, -18, 0),
    };
    let goleiro = if posicao == Position::Gol {
        nivel + 3
    } else {
        10
    };
    let atributos = Attributes {
        tecnicos: TechnicalAttrs {
            finalizacao: d.atributo(nivel + fin)?,
            passe: d.atributo(nivel + pas)?,
            drible: d.atributo(nivel + dri)?,
            cruzamento: d.atributo(nivel - 5)?,
            desarme: d.atributo(nivel + des)?,
            cabeceio: d.atributo(nivel + cab)?,
        },
        fisicos: PhysicalAttrs {
            velocidade: d.atributo(nivel - 2)?,
            resistencia: d.atributo(nivel)?,
            forca: d.atributo(nivel - 1)?,
        },
        mentais: MentalAttrs {
            posicionamento: d.atributo(nivel)?,
            decisao: d.atributo(nivel - 1)?,
            lideranca: d.atributo(nivel - 5)?,
            temperamento: d.atributo(nivel - 5)?,
        },
        goleiro: GoalkeeperAttrs {
            reflexo: d.atributo(goleiro)?,
            posicionamento: d.atributo(goleiro)?,
            saida_do_gol: d.atributo(goleiro)?,
        },
    };
    let margem = if junior {
        d.entre(15, 30)?
    } else {
        d.entre(2, 14)?
    };
    let caracteristicas = if d.entre(1, 4)? == 1 {
        vec![d.um(catalogo)?.clone()]
    } else {
        Vec::new()
    };
    Ok(Jogador {
        id: format!("jog-{n:05}"),
        nome: format!("{} {}", d.palavra()?, d.palavra()?),
        pais: PAIS.to_owned(),
        nascimento,
        atributos,
        potencial: u8::try_from((nivel + margem).clamp(1, 99)).unwrap_or(99),
        caracteristicas,
        posicoes: BTreeMap::from([(posicao, Familiarity::Natural)]),
        estado: Estado {
            moral: None,
            condicao: u8::try_from(d.entre(90, 100)?).unwrap_or(100),
            forma: d.atributo(50)?,
            lesao: 0,
            suspensao: 0,
        },
    })
}

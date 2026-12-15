//! Atletas que atuam no exterior, gerados no `new_game` (o pack nunca os traz).
//!
//! Um stream por atleta, derivado de `(seed, GeracaoInicial, PROPOSITO, data,
//! PlayerId)`; as nacoes seguem em ordem de `NationId`, entao o mesmo pack e a
//! mesma seed dao os mesmos IDs, nomes e atributos.

use std::collections::BTreeMap;

use uaifoot_rules::{Familiarity, Position};

use crate::{
    Attributes, CoreError, Date, GoalkeeperAttrs, MentalAttrs, NationDef, NationId, PhysicalAttrs,
    Player, PlayerId, PlayerState, Sampling, SeasonRatingStats, SeedTree, Setor, SystemTag,
    TechnicalAttrs, World,
};

/// `proposito` do stream de cada atleta gerado; o `id` e sempre um [`PlayerId`].
/// (O `1` e a moral inicial dos jogadores do pack.)
const PROPOSITO_EXTERIOR: u32 = 2;

/// Cota minima por setor (goleiros, defesa, meio, ataque) no elenco de uma nacao.
pub(super) const COTA: [u32; 4] = [3, 8, 8, 6];
/// Piso gerado por setor mesmo com a cota cheia no pack: a nacao sempre tem
/// atletas no exterior (inclusive o Brasil).
const MINIMO_EXTERIOR: u32 = 1;

pub(super) const SETORES: [(Setor, &[Position]); 4] = [
    (Setor::Goleiro, &[Position::Gol]),
    (Setor::Defesa, &[Position::Zag, Position::Ld, Position::Le]),
    (Setor::Meio, &[Position::Vol, Position::Mc, Position::Mei]),
    (
        Setor::Ataque,
        &[Position::Pd, Position::Pe, Position::Sa, Position::Ca],
    ),
];

fn indice(setor: Setor) -> Result<usize, CoreError> {
    SETORES
        .iter()
        .position(|&(s, _)| s == setor)
        .ok_or(CoreError::InvalidRange)
}

/// Atributo em `1..=99` perto de `base`, com variancia de +-6.
fn atributo(rng: &mut impl Sampling, base: i32) -> Result<u8, CoreError> {
    let v = base + rng.range_inclusive(-6, 6)?;
    Ok(v.clamp(1, 99) as u8)
}

/// Gera, por nacao em `nations`, o que falta para a cota de cada setor (no
/// minimo [`MINIMO_EXTERIOR`]), com nomes de `NationDef` e nivel pela forca.
pub fn generate_foreign_based_players(
    world: &mut World,
    nations: &[NationDef],
    seed: u64,
) -> Result<(), CoreError> {
    let mut ordenadas: Vec<&NationDef> = nations.iter().collect();
    ordenadas.sort_by_key(|n| n.nacao);

    // jogadores do pack por nacao e setor
    let mut domesticos: BTreeMap<NationId, [u32; 4]> = BTreeMap::new();
    for (_, p) in world.jogadores.iter() {
        if let Some(setor) = p.setor() {
            domesticos.entry(p.pais).or_default()[indice(setor)?] += 1;
        }
    }

    for def in ordenadas {
        if def.nomes.is_empty() || def.sobrenomes.is_empty() || !(1..=100).contains(&def.forca) {
            return Err(CoreError::InvalidRange);
        }
        let base = 15 + i32::from(def.forca) * 70 / 100;
        let ja = domesticos.get(&def.nacao).copied().unwrap_or_default();
        for (n, &(setor, posicoes)) in SETORES.iter().enumerate() {
            let falta = COTA[n].saturating_sub(ja[n]).max(MINIMO_EXTERIOR);
            for _ in 0..falta {
                let id = PlayerId(world.ids.player);
                let mut rng = SeedTree::stream(
                    seed,
                    SystemTag::GeracaoInicial,
                    PROPOSITO_EXTERIOR,
                    world.data,
                    id.0,
                    None,
                );
                let posicao = *posicoes
                    .get(rng.below(posicoes.len() as u32)? as usize)
                    .ok_or(CoreError::InvalidRange)?;
                let nome = format!(
                    "{} {}",
                    pick(&def.nomes, &mut rng)?,
                    pick(&def.sobrenomes, &mut rng)?
                );
                let idade = rng.range_inclusive(19, 35)?;
                let nascimento = Date::new(
                    world.data.year() - idade,
                    rng.range_inclusive(1, 12)? as u8,
                    rng.range_inclusive(1, 28)? as u8,
                )?;
                let (tec, fis, men, gol) = if setor == Setor::Goleiro {
                    (base / 3, base, base, base)
                } else {
                    (base, base, base, base / 4)
                };
                let atributos = Attributes {
                    tecnicos: TechnicalAttrs {
                        finalizacao: atributo(&mut rng, tec)?,
                        passe: atributo(&mut rng, tec)?,
                        drible: atributo(&mut rng, tec)?,
                        cruzamento: atributo(&mut rng, tec)?,
                        desarme: atributo(&mut rng, tec)?,
                        cabeceio: atributo(&mut rng, tec)?,
                    },
                    fisicos: PhysicalAttrs {
                        velocidade: atributo(&mut rng, fis)?,
                        resistencia: atributo(&mut rng, fis)?,
                        forca: atributo(&mut rng, fis)?,
                    },
                    mentais: MentalAttrs {
                        posicionamento: atributo(&mut rng, men)?,
                        decisao: atributo(&mut rng, men)?,
                        lideranca: atributo(&mut rng, men)?,
                        temperamento: atributo(&mut rng, men)?,
                    },
                    goleiro: GoalkeeperAttrs {
                        reflexo: atributo(&mut rng, gol)?,
                        posicionamento: atributo(&mut rng, gol)?,
                        saida_do_gol: atributo(&mut rng, gol)?,
                    },
                };
                let potencial = (base + rng.range_inclusive(0, 10)?).clamp(1, 99) as u8;
                let moral = rng.range_inclusive(50, 70)? as u8;
                let player = Player {
                    origem: None,
                    nome: world.nomes.intern(&nome)?,
                    pais: def.nacao,
                    nascimento,
                    atributos,
                    potencial,
                    caracteristicas: Vec::new(),
                    posicoes: [(posicao, Familiarity::Natural)].into(),
                    estado: PlayerState {
                        moral,
                        condicao: 100,
                        forma: 50,
                        lesao: 0,
                        suspensao: 0,
                        amarelos: 0,
                        lesao_desde: None,
                        suspensao_desde: None,
                        craque_bicho_dobrado: false,
                        atuou_no_dia: None,
                    },
                    notas_temporada: SeasonRatingStats::default(),
                    no_exterior: true,
                    aposentado: false,
                };
                world.jogadores.insert(id, player)?;
                world.ids.player = world
                    .ids
                    .player
                    .checked_add(1)
                    .ok_or(CoreError::InvalidRange)?;
            }
        }
    }
    Ok(())
}

fn pick<'a>(lista: &'a [String], rng: &mut impl Sampling) -> Result<&'a str, CoreError> {
    let i = rng.below(lista.len() as u32)? as usize;
    lista
        .get(i)
        .map(String::as_str)
        .ok_or(CoreError::InvalidRange)
}

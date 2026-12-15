//! Atletas que atuam no exterior, gerados no `new_game` (o pack nunca os traz).
//!
//! Um stream por atleta, derivado de `(seed, GeracaoInicial, PROPOSITO, data,
//! PlayerId)`; as nacoes seguem em ordem de `NationId`, entao o mesmo pack e a
//! mesma seed dao os mesmos IDs, nomes e atributos.

use std::collections::BTreeMap;

use uaifoot_rules::{Familiarity, Position};

use crate::{
    Attributes, Club, ClubId, Coach, CoachId, Controle, CoreError, Date, GoalkeeperAttrs,
    MentalAttrs, NationDef, NationId, PhysicalAttrs, Player, PlayerId, PlayerState, Sampling,
    SeasonRatingStats, SeedTree, Setor, Slug, Stadium, StadiumId, SystemTag, TechnicalAttrs,
    Uniforme, World,
};

/// `proposito` do stream de cada atleta gerado; o `id` e sempre um [`PlayerId`].
/// (O `1` e a moral inicial dos jogadores do pack.)
const PROPOSITO_EXTERIOR: u32 = 2;

/// `proposito` do stream que nomeia o tecnico de cada clube gerado; o `id` e
/// sempre um [`ClubId`].
const PROPOSITO_TECNICO_CLUBE: u32 = 4;
/// Elenco de um clube gerado por setor (goleiros, defesa, meio, ataque).
const ELENCO_CLUBE: [u32; 4] = [2, 6, 6, 4];
/// Forca que cada clube seguinte da mesma nacao perde.
const QUEDA_POR_CLUBE: i32 = 3;
const NOMES_CLUBE: [&str; 8] = [
    "Atlético",
    "Deportivo",
    "Real",
    "Racing",
    "Sporting",
    "Unión",
    "Nacional",
    "Independiente",
];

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
                gerar_atleta(world, def, base, (setor, posicoes), seed, true)?;
            }
        }
    }
    Ok(())
}

/// Gera os [`NationDef::clubes`] de cada nacao, em ordem de `NationId`: estadio,
/// tecnico da IA e elenco proprio, do mais forte para o mais fraco. O `id`
/// textual e `ext-<nacao>-<n>`; os clubes entram em
/// [`World::clubes_estrangeiros`] e so disputam as continentais.
pub fn generate_foreign_clubs(
    world: &mut World,
    nations: &[NationDef],
    seed: u64,
) -> Result<(), CoreError> {
    let mut ordenadas: Vec<&NationDef> = nations.iter().filter(|n| n.clubes > 0).collect();
    ordenadas.sort_by_key(|n| n.nacao);
    for def in ordenadas {
        let nacao = world.selecoes.get(def.nacao)?.clone();
        let slug = nacao.origem.as_ref().ok_or(CoreError::InvalidRange)?;
        let pais = world.nomes.get(nacao.nome)?.to_owned();
        for k in 0..def.clubes {
            let forca = (i32::from(def.forca) - QUEDA_POR_CLUBE * i32::from(k)).max(1);
            let base = 15 + forca * 70 / 100;
            let prefixo = NOMES_CLUBE[usize::from(k) % NOMES_CLUBE.len()];
            let nome = match usize::from(k) / NOMES_CLUBE.len() {
                0 => format!("{prefixo} {pais}"),
                n => format!("{prefixo} {pais} {}", n + 1),
            };
            let id = ClubId(world.ids.club);
            let origem = Slug::try_from(format!("ext-{}-{}", slug.as_str(), k + 1))?;
            if world
                .clubes
                .iter()
                .any(|(_, c)| c.origem.as_ref() == Some(&origem))
            {
                return Err(CoreError::InvalidSlug(origem.into()));
            }

            let estadio = StadiumId(world.ids.stadium);
            let stadium = Stadium {
                origem: None,
                nome: world.nomes.intern(&format!("Estádio {nome}"))?,
                capacidade: 15_000 + forca.unsigned_abs() * 500,
                altitude_m: 0,
            };
            world.estadios.insert(estadio, stadium)?;
            world.ids.stadium = proximo(world.ids.stadium)?;

            let mut rng = SeedTree::stream(
                seed,
                SystemTag::GeracaoInicial,
                PROPOSITO_TECNICO_CLUBE,
                world.data,
                id.0,
                None,
            );
            let nome_tecnico = format!(
                "{} {}",
                pick(&def.nomes, &mut rng)?,
                pick(&def.sobrenomes, &mut rng)?
            );
            let tecnico = CoachId(world.ids.coach);
            let coach = Coach {
                origem: None,
                nome: world.nomes.intern(&nome_tecnico)?,
                pais: def.nacao,
                tatica: 10,
                controle: Controle::Ia,
                ficha: None,
                reputacao: 0,
                objetivo_selecao: None,
                fidelidade: 10_000,
                salario_mercado: Default::default(),
                ranking: Default::default(),
            };
            world.tecnicos.insert(tecnico, coach)?;
            world.ids.coach = proximo(world.ids.coach)?;

            let mut profissionais = Vec::new();
            for (n, &setor) in SETORES.iter().enumerate() {
                for _ in 0..ELENCO_CLUBE[n] {
                    profissionais.push(gerar_atleta(world, def, base, setor, seed, false)?);
                }
            }
            let club = Club {
                origem: Some(origem),
                nome: world.nomes.intern(&nome)?,
                pais: def.nacao,
                estadio,
                uniformes: vec![Uniforme {
                    camisa: nacao.cores.primaria.clone(),
                    calcao: nacao.cores.secundaria.clone(),
                    meiao: nacao.cores.primaria.clone(),
                }],
                cores: nacao.cores.clone(),
                tecnico,
                profissionais,
                juniores: Vec::new(),
                escalacao: None,
                numeracao: Default::default(),
                estado: None,
                regiao: None,
                fator_publico_bps: 0,
                selecao: None,
                rivais: Vec::new(),
            };
            world.clubes.insert(id, club)?;
            world.ids.club = proximo(world.ids.club)?;
            world.clubes_estrangeiros.insert(id);
        }
    }
    Ok(())
}

fn proximo(n: u32) -> Result<u32, CoreError> {
    n.checked_add(1).ok_or(CoreError::InvalidRange)
}

/// Um atleta da nacao de `def` em `setor`, com nivel `base`; o stream e o do
/// seu [`PlayerId`].
fn gerar_atleta(
    world: &mut World,
    def: &NationDef,
    base: i32,
    (setor, posicoes): (Setor, &[Position]),
    seed: u64,
    no_exterior: bool,
) -> Result<PlayerId, CoreError> {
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
        no_exterior,
        aposentado: false,
    };
    world.jogadores.insert(id, player)?;
    world.ids.player = world
        .ids
        .player
        .checked_add(1)
        .ok_or(CoreError::InvalidRange)?;
    Ok(id)
}

fn pick<'a>(lista: &'a [String], rng: &mut impl Sampling) -> Result<&'a str, CoreError> {
    let i = rng.below(lista.len() as u32)? as usize;
    lista
        .get(i)
        .map(String::as_str)
        .ok_or(CoreError::InvalidRange)
}

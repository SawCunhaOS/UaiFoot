//! Atletas que atuam no exterior, gerados no `new_game` (o pack nunca os traz).
//!
//! Um stream por atleta, derivado de `(seed, GeracaoInicial, PROPOSITO, data,
//! PlayerId)`; as nacoes seguem em ordem de `NationId`, entao o mesmo pack e a
//! mesma seed dao os mesmos IDs, nomes e atributos.

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_rules::{Confederation, EntrySource, Familiarity, Position};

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

/// Quantos clubes gerados cada confederacao precisa: a maior faixa de
/// classificacao sorteada (`from_rank - 1 + count`) que uma fase das
/// competicoes pede a ela. Conta como se nenhuma liga ativa da confederacao
/// cedesse vaga (o pior caso do [`EntrySource::ConfederationQualifiers`]).
fn demanda_estrangeira(world: &World) -> BTreeMap<Confederation, u16> {
    let mut demanda: BTreeMap<Confederation, u16> = BTreeMap::new();
    let fontes = world
        .competicoes
        .iter()
        .flat_map(|(_, c)| c.def.fases.iter())
        .flat_map(|f| f.entrada().fontes());
    for fonte in fontes {
        let (EntrySource::ForeignDraw {
            confederacao,
            from_rank,
            count,
        }
        | EntrySource::ConfederationQualifiers {
            confederacao,
            from_rank,
            count,
            ..
        }) = fonte
        else {
            continue;
        };
        let ate = from_rank.saturating_sub(1).saturating_add(*count);
        let d = demanda.entry(*confederacao).or_default();
        *d = (*d).max(ate);
    }
    demanda
}

/// As `nations` com os clubes que faltam a cada confederacao para as vagas
/// sorteadas das continentais (a fase de grupos pede mais do que o pack
/// traz, entre gerados e reais `so_continental`): um a um, da nacao mais forte para a mais fraca (empate, menor
/// `NationId`), em rodizio. So nas confederacoes em que alguma nacao ja gera
/// clubes, e nunca para um pais com clube de liga no pack (frente SC: o
/// Brasil do `data/sample` ganhava 8 "estrangeiros" e uma liga propria).
fn com_clubes_que_faltam(world: &World, nations: &[NationDef]) -> Vec<NationDef> {
    let mut defs = nations.to_vec();
    let confederacao = |n: NationId| world.selecoes.get(n).ok().and_then(|s| s.confederacao);
    let de_liga: BTreeSet<NationId> = world
        .clubes
        .iter()
        .filter(|(id, c)| !world.clubes_estrangeiros.contains(id) && c.selecao.is_none())
        .map(|(_, c)| c.pais)
        .collect();
    for (conf, demanda) in demanda_estrangeira(world) {
        let mut da: Vec<usize> = (0..defs.len())
            .filter(|&i| {
                confederacao(defs[i].nacao) == Some(conf) && !de_liga.contains(&defs[i].nacao)
            })
            .collect();
        da.sort_by_key(|&i| (std::cmp::Reverse(defs[i].forca), defs[i].nacao));
        // frente SD: os clubes reais so das continentais (`so_continental`
        // no pack), ja em `clubes_estrangeiros`, contam como os gerados
        let reais = world
            .clubes_estrangeiros
            .iter()
            .filter(|&&c| {
                world
                    .clubes
                    .get(c)
                    .is_ok_and(|k| confederacao(k.pais) == Some(conf))
            })
            .count();
        let tem: u16 = da.iter().map(|&i| defs[i].clubes).sum::<u16>()
            + u16::try_from(reais).unwrap_or(u16::MAX);
        // a confederacao sem clube gerado nem real no pack (o importado,
        // cujas continentais o recorte encolhe para as vagas das ligas) nao
        // ganha clubes: seriam gerados e nunca jogariam
        if tem == 0 {
            continue;
        }
        for k in 0..demanda.saturating_sub(tem) {
            let Some(&i) = da.get(usize::from(k) % da.len().max(1)) else {
                break;
            };
            defs[i].clubes += 1;
        }
    }
    defs
}

/// Gera os [`NationDef::clubes`] de cada nacao, em ordem de `NationId`: estadio,
/// tecnico da IA e elenco proprio, do mais forte para o mais fraco. O `id`
/// textual e `ext-<nacao>-<n>`; os clubes entram em
/// [`World::clubes_estrangeiros`] e so disputam as continentais. Se as
/// competicoes pedem mais clubes sorteados de uma confederacao do que o pack
/// traz, gera os que faltam (veja [`com_clubes_que_faltam`]).
pub fn generate_foreign_clubs(
    world: &mut World,
    nations: &[NationDef],
    seed: u64,
) -> Result<(), CoreError> {
    let nations = com_clubes_que_faltam(world, nations);
    let mut ordenadas: Vec<&NationDef> = nations.iter().filter(|n| n.clubes > 0).collect();
    ordenadas.sort_by_key(|n| n.nacao);
    // as origens já usadas, montadas uma vez: varrer os clubes a cada clube
    // gerado era quadrático no pack full
    let mut origens: BTreeSet<Slug> = world
        .clubes
        .iter()
        .filter_map(|(_, c)| c.origem.clone())
        .collect();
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
            if !origens.insert(origem.clone()) {
                return Err(CoreError::InvalidSlug(origem.into()));
            }

            let estadio = StadiumId(world.ids.stadium);
            let stadium = Stadium {
                origem: None,
                nome: world.nomes.intern(&format!("Estádio {nome}"))?,
                capacidade: capacidade_gerada(forca),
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

/// Frente SB (17/12/2026): a capacidade do estadio de um clube gerado pela
/// `forca` dele, `1_000 * (forca - 38)`, ao menos [`CAPACIDADE_MINIMA`]. Era
/// `15_000 + 500 * forca`: o gerado fraco (forca ~46, divisao 5 pela folha)
/// tinha 38 mil lugares contra 12 mil do clube de liga da divisao 5, e com a
/// liga propria a bilheteria passava a faixa da divisao. Assim fica perto da
/// media do pack de exemplo por divisao (12, 21, 27 e 33 mil da 5 a 2).
fn capacidade_gerada(forca: i32) -> u32 {
    u32::try_from((forca - 38).saturating_mul(1_000))
        .unwrap_or(0)
        .max(CAPACIDADE_MINIMA)
}

/// Menor estadio de um clube gerado.
const CAPACIDADE_MINIMA: u32 = 5_000;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estadio_gerado_cresce_com_a_forca_e_tem_piso() {
        assert_eq!(capacidade_gerada(0), CAPACIDADE_MINIMA);
        assert_eq!(capacidade_gerada(40), CAPACIDADE_MINIMA);
        // o fraco da divisao 5 fica perto dos 12 mil do clube de liga dela
        assert_eq!(capacidade_gerada(50), 12_000);
        assert_eq!(capacidade_gerada(75), 37_000);
    }
}

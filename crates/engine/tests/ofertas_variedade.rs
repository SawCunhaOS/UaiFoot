//! Variedade das propostas de emprego (frente J): no pack de exemplo, seeds
//! diferentes e levas em datas diferentes (cada demissao) trazem clubes
//! diferentes, a mesma seed repete a lista e toda oferta e elegivel.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::career::offers::{OPCAO_RECUSAR, Proposta, comandos_carreira, divisao_do_clube};
use uaifoot_core::career::patrimonio::licenca_basta;
use uaifoot_core::{ClubId, Command, InboxItem, InboxItemId, InboxStatus, NewEntity, World};
use uaifoot_engine::dto::{ModoJogoDto, NewGameRequest};
use uaifoot_engine::novo_jogo::{AtributosTecnicoDto, CoachDraftDto, new_game_from_request};
use uaifoot_engine::{PackFiles, build_pack};

type TestResult = Result<(), Box<dyn Error>>;

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

fn pack() -> Result<(Vec<u8>, String), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let mut files = PackFiles::new();
    read_dir(&root, "", &mut files)?;
    let (bytes, resumo) = build_pack(&files)?;
    Ok((bytes, resumo.pack_id))
}

/// O mundo recem-criado de uma carreira (tecnico sem clube).
fn mundo(pack: &(Vec<u8>, String), seed: u64) -> Result<World, Box<dyn Error>> {
    let req = NewGameRequest {
        pack_id: pack.1.clone(),
        seed,
        modo: ModoJogoDto::Carreira,
        coach: Some(CoachDraftDto {
            nome: "Variedade".to_owned(),
            atributos: AtributosTecnicoDto {
                tatica: 5,
                leitura_de_jogo: 5,
                motivacao: 5,
                gestao_de_elenco: 5,
                desenvolvimento: 5,
                negociacao: 5,
            },
        }),
        options: None,
    };
    Ok(new_game_from_request(&pack.0, &req)?
        .sim_state()
        .world
        .clone())
}

/// A leva que a `Career` pediria hoje, na ordem da caixa.
fn itens(world: &World, seed: u64) -> Result<Vec<InboxItem>, Box<dyn Error>> {
    Ok(comandos_carreira(world, seed)?
        .into_iter()
        .filter_map(|c| match c {
            Command::Create {
                entity: NewEntity::Inbox(i),
                ..
            } if i.proposta.is_some() => Some(i),
            _ => None,
        })
        .collect())
}

fn clubes(itens: &[InboxItem]) -> Vec<ClubId> {
    itens
        .iter()
        .filter_map(|i| i.proposta.map(|p| p.clube))
        .collect()
}

/// A leva de `seed` no mundo recem-criado.
fn leva(pack: &(Vec<u8>, String), seed: u64) -> Result<Vec<ClubId>, Box<dyn Error>> {
    Ok(clubes(&itens(&mundo(pack, seed)?, seed)?))
}

/// Uma carreira que, a cada 120 dias, recebe uma leva e recusa todas (como
/// depois de cada demissao): os clubes de cada leva, em ordem.
fn levas_seguidas(
    pack: &(Vec<u8>, String),
    seed: u64,
    quantas: i32,
) -> Result<Vec<Vec<ClubId>>, Box<dyn Error>> {
    let mut w = mundo(pack, seed)?;
    let inicio = w.data;
    let mut proximo = 10_000;
    let mut levas = Vec::new();
    for k in 0..quantas {
        w.data = inicio.add_days(120 * k)?;
        let leva = itens(&w, seed)?;
        levas.push(clubes(&leva));
        for mut item in leva {
            item.estado = InboxStatus::Expirado(OPCAO_RECUSAR);
            item.proposta = item.proposta.map(|p| Proposta {
                processada: true,
                ..p
            });
            w.inbox.insert(InboxItemId(proximo), item)?;
            proximo += 1;
        }
    }
    Ok(levas)
}

#[test]
fn seeds_diferentes_dao_levas_iniciais_diferentes() -> TestResult {
    let pack = pack()?;
    let levas = (1..=6u64)
        .map(|seed| leva(&pack, seed))
        .collect::<Result<BTreeSet<_>, _>>()?;
    assert_eq!(levas.len(), 6, "{levas:?}");
    Ok(())
}

#[test]
fn a_mesma_seed_repete_a_leva() -> TestResult {
    let pack = pack()?;
    assert_eq!(leva(&pack, 42)?, leva(&pack, 42)?);
    Ok(())
}

#[test]
fn levas_em_datas_diferentes_trazem_clubes_novos() -> TestResult {
    let pack = pack()?;
    let levas = levas_seguidas(&pack, 42, 3)?;
    let [a, b, c] = levas.as_slice() else {
        return Err("tres levas".into());
    };
    assert!(!a.is_empty() && !b.is_empty() && !c.is_empty(), "{levas:?}");
    // com elegiveis de sobra, quem ja ofertou fica para o fim da fila
    assert!(b.iter().all(|x| !a.contains(x)), "{levas:?}");
    assert!(
        c.iter().all(|x| !a.contains(x) && !b.contains(x)),
        "{levas:?}"
    );
    Ok(())
}

#[test]
fn toda_oferta_respeita_a_elegibilidade() -> TestResult {
    let pack = pack()?;
    for seed in 1..=6u64 {
        let w = mundo(&pack, seed)?;
        let coach = w.tecnico_do_usuario().ok_or("sem tecnico")?;
        let r = &w.regras_carreira()?.ofertas;
        let sem_passado = w
            .tecnicos
            .get(coach)?
            .ficha
            .as_ref()
            .is_some_and(|f| f.passado.is_none());
        let leva = itens(&w, seed)?;
        assert!(
            (usize::from(r.propostas_min)..=usize::from(r.propostas_max)).contains(&leva.len()),
            "seed {seed}: {}",
            leva.len()
        );
        for p in leva.iter().filter_map(|i| i.proposta) {
            let clube = w.clubes.get(p.clube)?;
            assert!(clube.selecao.is_none(), "seed {seed}: selecao");
            assert!(!w.clubes_estrangeiros.contains(&p.clube), "seed {seed}");
            assert_eq!(p.divisao, divisao_do_clube(&w, clube, r), "seed {seed}");
            assert!(licenca_basta(&w, coach, p.divisao), "seed {seed}: licenca");
            assert!(
                !sem_passado || p.divisao >= r.divisao_minima_sem_passado,
                "seed {seed}: divisao {}",
                p.divisao
            );
        }
    }
    Ok(())
}

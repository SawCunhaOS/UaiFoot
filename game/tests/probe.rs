//! Sonda: joga uma temporada de carreira so pelo protocolo do motor e grava
//! amostras das Views em `target/probe/`. E ferramenta, sem assert: fica fora
//! da rodada normal. `cargo test --test probe -- --ignored --nocapture`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use uaifoot_engine::dto::{
    AdvanceStopDto, AdvanceTransitionDto, MatchStepOutcomeDto, MatchStepUntilDto, ModoJogoDto,
    NewGameRequest, UserCommandDto, ViewKey, advance_step, apply_user_command_dto, match_step,
    serialize_view,
};
use uaifoot_engine::novo_jogo::{AtributosTecnicoDto, CoachDraftDto, new_game_from_request};
use uaifoot_engine::{PackFiles, build_pack};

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

#[test]
#[ignore = "sonda sem assert; rode com --ignored --nocapture"]
fn probe_one_season() -> Result<(), Box<dyn Error>> {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/probe");
    fs::create_dir_all(&out)?;
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sample"),
        "",
        &mut files,
    )?;
    let t = Instant::now();
    let (pack, summary) = build_pack(&files)?;
    println!("pack {:?} em {:?}", summary.pack_id, t.elapsed());
    let req = NewGameRequest {
        pack_id: summary.pack_id.clone(),
        seed: 7,
        modo: ModoJogoDto::Carreira,
        coach: Some(CoachDraftDto {
            nome: "Probe".into(),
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
    let t = Instant::now();
    let mut s = new_game_from_request(&pack, &req)?;
    println!("new game em {:?}", t.elapsed());
    let dump = |s: &uaifoot_engine::GameSession, key: ViewKey, name: &str| {
        if let Ok(j) = serialize_view(Some(s), key) {
            let _ = fs::write(out.join(format!("{name}.json")), j);
        }
    };
    dump(&s, ViewKey::Offers, "offers0");
    dump(&s, ViewKey::Home, "home0");
    dump(&s, ViewKey::Inbox, "inbox0");
    let t = Instant::now();
    let mut days = 0;
    let mut matches = 0;
    let mut dumped_match = false;
    loop {
        let offers = uaifoot_engine::views::career::offers_view(Some(s.sim_state()))?;
        if !offers.has_club
            && !offers.pending_response
            && let Some(o) = offers.offers.last()
        {
            println!("aceita proposta {}", serde_json::to_string(o)?);
            let _ = fs::write(out.join("offers.json"), serde_json::to_string(&offers)?);
            apply_user_command_dto(
                &mut s,
                UserCommandDto::AceitarProposta { item_id: o.item_id },
            )?;
        }
        let step = advance_step(&mut s)?;
        days += 1;
        if days > 800 {
            return Err("nao terminou a temporada".into());
        }
        match step.stop {
            Some(AdvanceStopDto::Blocked) => {
                let offers = uaifoot_engine::views::career::offers_view(Some(s.sim_state()))?;
                if let Some(o) = offers.offers.first() {
                    println!(
                        "{} aceita proposta {}",
                        step.date,
                        serde_json::to_string(o)?
                    );
                    apply_user_command_dto(
                        &mut s,
                        UserCommandDto::AceitarProposta { item_id: o.item_id },
                    )?;
                } else if let Some((item, acao)) =
                    uaifoot_engine::views::inbox::inbox_dto(Some(s.sim_state()))
                        .items
                        .iter()
                        .filter(|i| {
                            i.urgent
                                && i.status == uaifoot_engine::views::inbox::InboxStatusDto::Pending
                        })
                        .find_map(|i| {
                            let acao = i.actions.iter().find(|a| a.is_default && a.direct)?;
                            Some((i.item_id, acao.action_id))
                        })
                {
                    // aviso urgente (ex.: ultimato da diretoria): a acao padrao
                    apply_user_command_dto(
                        &mut s,
                        UserCommandDto::ResponderInbox {
                            item_id: item,
                            opcao_id: acao,
                        },
                    )?;
                } else {
                    dump(&s, ViewKey::Inbox, "inbox_blocked");
                    let inbox = uaifoot_engine::views::inbox::inbox_dto(Some(s.sim_state()));
                    println!(
                        "{} bloqueado: {}",
                        step.date,
                        serde_json::to_string(&inbox)?
                    );
                    return Err("bloqueio sem proposta".into());
                }
            }
            Some(AdvanceStopDto::PreMatch) => {
                if !dumped_match {
                    dump(&s, ViewKey::PreMatch, "prematch");
                    dump(&s, ViewKey::Home, "home_match");
                    dump(&s, ViewKey::Tactics, "tactics");
                    dump(&s, ViewKey::Squad, "squad");
                }
                let mut n = 0;
                loop {
                    let r = match_step(&mut s, MatchStepUntilDto::Minutes(15))?;
                    n += 1;
                    if !dumped_match && n == 3 {
                        dump(&s, ViewKey::MatchLive, "matchlive");
                    }
                    if let MatchStepOutcomeDto::DayClosed(d) = r {
                        if !dumped_match {
                            dump(&s, ViewKey::MatchLive, "matchlive_end");
                            dumped_match = true;
                        }
                        if d.transition.is_some() {
                            println!("{} transicao pos-jogo {:?}", d.date, d.transition);
                        }
                        break;
                    }
                }
                matches += 1;
            }
            _ => {}
        }
        if let Some(tr) = step.transition {
            println!("{} transicao {:?} apos {matches} jogos", step.date, tr);
            dump(&s, ViewKey::SeasonEnd, "season_end");
            dump(&s, ViewKey::Home, "home_end");
            if tr == AdvanceTransitionDto::SeasonEnd {
                break;
            }
        }
    }
    println!("{days} dias, {matches} jogos em {:?}", t.elapsed());
    Ok(())
}

//! Frente VI (pedido de 16/12/2026): as duas importações do `game/` com os
//! packs reais, pelos botões, até um jogo novo jogado até a virada.
//!
//! Ignorado (os packs e a base do Brasfoot ficam fora do repositório). As
//! variáveis escolhem o caminho:
//! - `UAIFOOT_VI_ORIGEM`: a pasta da base (com `teams/`) ou o `.uaipack`;
//! - `UAIFOOT_VI_ROTA`: `brasfoot` ("Importar do Brasfoot" no Editor, o
//!   padrão), `novo` ("Importar .uaipack" do Novo jogo) ou `saves` (o da
//!   tela Saves); as duas últimas pegam o arquivo de `troca/`, como o
//!   diálogo nativo faria;
//! - `UAIFOOT_VI_PAISES`: países da base (`BRA` por padrão; vazio = todos);
//! - `UAIFOOT_VI_SEM_IMAGENS`: importa a base sem escudos e camisas;
//! - `UAIFOOT_VI_DIAS`: teto de jogos até a virada (padrão 120).
//!
//! Cada etapa imprime `[medida] <etapa>: <ms>, pico <MB>` (rodar com
//! `--test-threads=1 --nocapture`, em release, para o pico ser só dela).

use super::Ui;
use crate::career::side_tests::etapa;
use crate::{Action, Screen};

/// O pack importado vira jogo: escolher, criar a carreira, jogar a 1ª
/// partida ao vivo, abrir as telas e simular até a virada.
#[test]
#[ignore = "packs reais fora do repo"]
fn vi_importacao_real_ate_a_virada() {
    use crate::editor::Ed;
    let origem = std::env::var("UAIFOOT_VI_ORIGEM").expect("defina UAIFOOT_VI_ORIGEM");
    let rota = std::env::var("UAIFOOT_VI_ROTA").unwrap_or_else(|_| "brasfoot".into());
    let mut ui = Ui::new();
    let antes = crate::career::installed_packs();

    match rota.as_str() {
        "brasfoot" => {
            click!(ui, Action::Ed(Ed::Start));
            ui.g.editor.bf_dir = origem;
            if let Ok(p) = std::env::var("UAIFOOT_VI_PAISES") {
                ui.g.editor.bf_paises = Some(p);
            }
            if std::env::var_os("UAIFOOT_VI_SEM_IMAGENS").is_some() {
                click!(ui, Action::Ed(Ed::BfImagens));
                assert!(ui.g.editor.bf_sem_imagens);
            }
            etapa("importar do Brasfoot", || {
                click!(ui, Action::Ed(Ed::BfImport));
                while ui.g.editor.bf_job.is_some() {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    ui.g.bf_poll();
                }
            });
            let (msg, _) = ui.g.toast.clone().expect("sem aviso");
            assert!(!ui.g.toast_erro, "importação recusada: {msg}");
            eprintln!("[vi] {msg}");
            click!(ui, Action::Go(Screen::Title));
            click!(ui, Action::NewGame);
            ui.wait_job();
        }
        "novo" | "saves" => {
            // o diálogo nativo dos testes devolve tudo o que está em troca/
            let troca = crate::career::exchange_dir();
            std::fs::create_dir_all(&troca).expect("troca/");
            std::fs::copy(&origem, troca.join("vi.uaipack")).expect("copia para troca/");
            if rota == "novo" {
                click!(ui, Action::NewGame);
                ui.wait_job();
            } else {
                click!(ui, Action::Go(Screen::Saves));
            }
            etapa("importar .uaipack", || click!(ui, Action::ImportSaves));
            let _ = std::fs::remove_file(troca.join("vi.uaipack"));
            if rota == "saves" {
                click!(ui, Action::Go(Screen::Title));
                click!(ui, Action::NewGame);
                ui.wait_job();
            }
        }
        r => panic!("UAIFOOT_VI_ROTA desconhecida: {r}"),
    }

    // o pack novo no assistente
    let packs = ui.g.wizard.packs.clone();
    let nome = packs
        .iter()
        .find(|p| !antes.contains(p))
        .cloned()
        .expect("o pack importado não aparece no Novo jogo");
    let i = packs.iter().position(|p| *p == nome).unwrap_or_default();
    etapa("assistente: escolher o pack", || {
        click!(ui, Action::WizPack(x) if *x == i);
        ui.wait_job();
    });
    assert_eq!(ui.g.wizard.pack_idx, i, "{:?}", ui.g.toast);
    etapa("criar a carreira", || ui.fill_wizard(5, "VI"));
    let id = ui.wait_offers()[0];
    ui.sign(id);

    // a 1ª partida, ao vivo
    etapa("1ª partida ao vivo", || {
        assert!(ui.ate_o_jogo(), "a temporada fechou sem jogo");
        click!(ui, Action::StartMatch);
        for _ in 0..600 {
            if ui.g.screen != Screen::Live {
                break;
            }
            if let Some(hurt) = ui.g.live.injury {
                click!(ui, Action::PickOut(p) if *p == hurt);
                click!(ui, Action::PlayHurt(p) if *p == hurt);
            } else if ui.g.live.ext.red.is_some() {
                click!(ui, Action::Ao(crate::ao_vivo::Edit::RedLater));
            } else if ui.g.live.halftime {
                // o 2º tempo só começa depois da preleção
                if !ui.g.live.talked {
                    click!(ui, Action::Talk(_));
                }
                click!(ui, Action::TogglePause);
            }
            ui.frame();
        }
        let l = &ui.g.live;
        assert_eq!(
            ui.g.screen,
            Screen::PostMatch,
            "pausado {} intervalo {} lesão {:?} vermelho {} pênaltis {} toast {:?}",
            l.paused,
            l.halftime,
            l.injury,
            l.ext.red.is_some(),
            l.ext.shootout.is_some(),
            ui.g.toast
        );
        click!(ui, Action::AfterMatch);
    });

    // cada tela monta com o pack real
    etapa("telas", || {
        for s in [
            Screen::Squad,
            Screen::Tactics,
            Screen::Table,
            Screen::Clubs,
            Screen::Contratacoes,
            Screen::Finance,
            Screen::Hub,
        ] {
            ui.g.handle(Action::Go(s));
            assert!(!ui.actions().is_empty(), "{s:?} sem botões");
        }
    });

    // simula até a virada
    let teto: u32 = std::env::var("UAIFOOT_VI_DIAS")
        .ok()
        .and_then(|d| d.parse().ok())
        .unwrap_or(120);
    let mut jogos = 1;
    let virou = etapa("até a virada", || {
        while jogos < teto && ui.ate_o_jogo() {
            ui.skip_match();
            jogos += 1;
        }
        ui.g.screen == Screen::SeasonEnd
    });
    eprintln!(
        "[vi] {jogos} jogos, virada: {virou}, tela {:?}",
        ui.g.screen
    );
    if virou {
        etapa("virada", || click!(ui, Action::AfterSeason));
    }
    etapa("salvar", || click!(ui, Action::Save));
    eprintln!(
        "[vi] pico no fim: {} MB",
        crate::career::side_tests::pico_mb()
    );

    // o /tmp costuma ser tmpfs (RAM): o pack real não fica para trás
    let _ = std::fs::remove_file(crate::career::data_dir().join(&nome));
}

/// Frente VI: o Início só diz "Escalação inválida" com trava (a mesma regra
/// do apito); só com aviso de posição, "Escalação com avisos". No pack do
/// Brasfoot o clube assumido no modo livre caía em "inválida" por um aviso.
#[test]
fn inicio_separa_aviso_de_trava() {
    use uaifoot_engine::dto::SeverityDto;
    let mut ui = Ui::new();
    ui.new_career(7, "VI2");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Tactics));
    ui.piora_o_time();
    ui.g.handle(Action::Go(Screen::Hub));
    let t = ui.career().tactics().expect("Tática");
    assert!(!t.problems.is_empty(), "o time piorado ficou sem aviso");
    assert!(
        t.problems
            .iter()
            .all(|p| p.severity == SeverityDto::Warning)
    );
    let textos = super::texts(&ui.g);
    assert!(
        textos.iter().any(|s| s == "Escalação com avisos"),
        "{textos:?}"
    );
    assert!(!textos.iter().any(|s| s == "Escalação inválida"));
}

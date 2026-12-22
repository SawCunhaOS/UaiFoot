//! Jornadas da frente FE (fechamento das histórias parciais 16.1, 16.2,
//! 17.1, 17.3, 17.5 e 21.3), pelos botões da tela como as do PRD.

use super::Ui;
use crate::{Action, Screen};

/// Stories 16.1 e 16.2: o save gravado por "Salvar" some no filtro dos
/// autosaves e volta nos manuais; um save de outro formato não carrega, e
/// Continuar o pula.
#[test]
fn saves_filtram_e_o_de_outro_formato_nao_abre() {
    let mut ui = Ui::new();
    ui.new_career(21, "FE162");
    click!(ui, Action::Save);
    let slot = ui.career().slot.clone();
    click!(ui, Action::Go(Screen::Saves));
    let exportar = |ui: &Ui| ui.has(|a| matches!(a, Action::ExportSave(s) if *s == slot));
    assert!(exportar(&ui));
    click!(ui, Action::SavesFiltro(2));
    assert!(!exportar(&ui), "o save manual na lista dos autosaves");
    click!(ui, Action::SavesFiltro(1));
    assert!(exportar(&ui));
    click!(ui, Action::SavesFiltro(0));
    click!(ui, Action::AskExit);
    assert_eq!(ui.g.screen, Screen::Title);

    // o `.meta` diz outro formato: a linha fica, sem "Carregar"
    let meta = format!("{slot}.meta");
    let store = crate::career::store();
    let texto = String::from_utf8(store.read(&meta, 1 << 16).expect("meta")).expect("utf8");
    let atual = format!("\"format\":{}", uaifoot_engine::FORMAT_VERSION);
    assert!(texto.contains(&atual), "{texto}");
    let velho = texto.replace(&atual, "\"format\":1");
    store.write(&meta, velho.as_bytes()).expect("grava meta");
    click!(ui, Action::Go(Screen::Saves));
    assert!(exportar(&ui));
    assert!(!ui.has(|a| matches!(a, Action::LoadSave(s) if *s == slot)));
    let pulado = crate::career::continuar(&crate::career::list_saves()).map(|s| s.slot.clone());
    assert_ne!(pulado.as_deref(), Some(slot.as_str()));
    // limpa: o save nao abre mais e so ocuparia a pasta dos outros testes
    click!(ui, Action::AskDelete(s) if *s == slot);
    click!(ui, Action::DeleteSave(s) if *s == slot);
}

/// Criar o técnico já grava a carreira, sem clicar em Salvar: fechar o jogo
/// logo depois do assistente não a perde, e o save abre com o mesmo técnico.
#[test]
fn criar_o_tecnico_ja_salva() {
    let mut ui = Ui::new();
    ui.new_career(24, "SalvaAoCriar");
    assert!(ui.g.autosave_falhou.is_none());
    assert!(!ui.career().unsaved());
    let slot = ui.career().slot.clone();
    let saves = crate::career::list_saves();
    let salvo = saves.iter().find(|s| s.slot == slot).expect("sem save");
    assert!(salvo.auto && salvo.compativel());
    assert_eq!(salvo.coach, "SalvaAoCriar");
    let aberta = crate::career::Career::load(&slot).expect("o save abre");
    assert_eq!(aberta.today(), ui.career().today());
    crate::career::delete_save(&slot).expect("limpa");
}

/// Stories 17.1 e 17.5: pelos botões, o Editor (da tela de título) abre o
/// pack de exemplo, troca o escudo por um PNG e o tira de volta (o arquivo
/// que não é PNG é recusado sem mudar nada), renomeia o clube, exporta, e
/// o Novo jogo com o pack exportado começa a carreira e joga a 1a partida
/// com o escudo do PNG.
#[test]
fn editor_troca_escudo_exporta_e_vira_jogo() {
    use crate::editor::Ed;
    use uaifoot_engine::ImagemPack;
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let png_bom = assets.join("icone/uaifoot.png");
    let escolhe = |p: Option<std::path::PathBuf>| {
        crate::career::PNG_ESCOLHIDO.with(|c| *c.borrow_mut() = p);
    };
    let mut ui = Ui::new();
    click!(ui, Action::Ed(Ed::Start));
    assert_eq!(ui.g.screen, Screen::PackEditor);
    // o primeiro clube da lista abre no detalhe
    let clube = ui
        .actions()
        .into_iter()
        .find_map(|a| match a {
            Action::Ed(Ed::Pick(0, id)) => Some(id),
            _ => None,
        })
        .expect("sem clube na lista");
    click!(ui, Action::Ed(Ed::Pick(0, id)) if *id == clube);
    let escudo = |ui: &Ui| {
        ui.g.editor
            .ed
            .as_ref()
            .and_then(|e| e.imagem(&clube, ImagemPack::Escudo))
            .map(<[u8]>::to_vec)
    };
    let tirar = |a: &Action| matches!(a, Action::Ed(Ed::Imagem(c, ImagemPack::Escudo, false)) if *c == clube);

    // o que nao e PNG: recusado, o pack fica como estava
    let antes = escudo(&ui);
    escolhe(Some(assets.join("../Cargo.toml")));
    ui.g.handle(Action::Ed(Ed::Imagem(
        clube.clone(),
        ImagemPack::Escudo,
        true,
    )));
    assert!(ui.g.toast_erro, "aceitou um arquivo que não é PNG");
    assert_eq!(escudo(&ui), antes);
    // cancelar o diálogo não muda nada
    escolhe(None);
    click!(ui, Action::Ed(Ed::Imagem(c, ImagemPack::Escudo, true)) if *c == clube);
    assert_eq!(escudo(&ui), antes);

    escolhe(Some(png_bom.clone()));
    click!(ui, Action::Ed(Ed::Imagem(c, ImagemPack::Escudo, true)) if *c == clube);
    escolhe(None);
    let png = std::fs::read(&png_bom).expect("png");
    assert_eq!(escudo(&ui).as_ref(), Some(&png));
    assert!(ui.has(tirar), "sem Remover depois de trocar");
    click!(ui, Action::Ed(Ed::Imagem(c, ImagemPack::Escudo, false)) if *c == clube);
    assert_eq!(escudo(&ui), None);
    assert!(!ui.has(tirar));
    escolhe(Some(png_bom));
    click!(ui, Action::Ed(Ed::Imagem(c, ImagemPack::Escudo, true)) if *c == clube);
    escolhe(None);

    // renomeia e exporta
    click!(ui, Action::Ed(Ed::Rename(id, _)) if *id == clube);
    ui.g.editor.text = "FE Editado".into();
    ui.g.handle(Action::Ed(Ed::CommitName));
    let (_, pack_id) =
        ui.g.editor
            .ed
            .as_ref()
            .expect("editor")
            .exportar()
            .expect("exporta");
    click!(ui, Action::Ed(Ed::Export));
    let nome = crate::career::pack_file(&pack_id);

    // Novo jogo com o pack exportado
    click!(ui, Action::Go(Screen::Title));
    click!(ui, Action::NewGame);
    ui.wait_job();
    let i =
        ui.g.wizard
            .packs
            .iter()
            .position(|p| *p == nome)
            .expect("pack exportado no assistente");
    click!(ui, Action::WizPack(x) if *x == i);
    ui.wait_job();
    assert_eq!(ui.g.wizard.pack_idx, i);
    ui.fill_wizard(17, "FE175");
    let w = &ui.career().session.sim_state().world;
    let (id, nome_no_mundo) = w
        .clubes
        .iter()
        .find(|(_, k)| k.origem.as_ref().is_some_and(|o| o.as_str() == clube))
        .map(|(id, k)| (id.0, w.nomes.get(k.nome).ok()))
        .expect("clube editado no mundo");
    assert_eq!(nome_no_mundo, Some("FE Editado"));
    let pngs = ui.career().pack_pngs().expect("índice de PNGs");
    assert_eq!(pngs.ler(id).escudo.as_ref(), Some(&png));
    let oferta = ui.wait_offers()[0];
    ui.sign(oferta);
    assert!(ui.ate_o_jogo());
    ui.skip_match();
    let _ = std::fs::remove_file(crate::career::data_dir().join(&nome));
}

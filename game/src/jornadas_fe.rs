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

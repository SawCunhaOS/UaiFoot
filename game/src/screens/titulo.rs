//! A tela de título: Continuar (escudo, técnico, clube, data), Novo jogo,
//! Carregar e o rodapé de atalhos; o escudo e a etiqueta de autosave do save.

use super::*;
use crate::ui::{Kind, button, col, crest, label, row, strong, txt};
use crate::{Action, Game, Screen};

pub(super) fn title(p: P, _g: &Game, f: &Fonts) {
    // celular (200-m-titulo): margem de 14 e o nome numa linha só, menor
    let ph = phone();
    let marca = if ph { 36.0 } else { 64.0 };
    centered(p).with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Start,
            width: px(480),
            max_width: Val::Percent(100.0),
            padding: UiRect::horizontal(px(if ph { 14.0 } else { 0.0 })),
            ..col(14)
        })
        .with_children(|p| {
            pill(p, f, tr!("Motor em Rust · 100% offline"), ui::WARN());
            // `line`, não `row`: no celular a linha que quebra media a altura
            // de uma linha só e a versão caía por cima do subtítulo (14D)
            p.spawn(ui::line(14)).with_children(|p| {
                txt(p, &f.mono, marca, ui::TEXT(), "UaiFoot");
                txt(p, &f.mono, marca, ui::ACCENT(), ui::VERSAO);
            });
            txt(
                p,
                &f.regular,
                17.0,
                ui::MUTED(),
                tr!(
                    "Futebol brasileiro em que o mundo vive sozinho. Você é o técnico: \
                 comece de baixo e construa uma carreira de décadas."
                ),
            );
            p.spawn(Node {
                height: px(8),
                ..default()
            });
            p.spawn(Node {
                width: Val::Percent(100.0),
                ..col(10)
            })
            .with_children(|p| {
                let enter = Some((KeyCode::Enter, tr!("Enter")));
                // story 16.1: o save mais recente que abre, lido do `.meta`
                let saves = crate::career::list_saves();
                let alvo = crate::career::continuar(&saves);
                if let Some(s) = alvo {
                    continue_card(p, f, s);
                    // um mais novo de outro formato fica para trás, com aviso
                    if let Some(novo) = saves.first().filter(|n| n.slot != s.slot) {
                        label(
                            p,
                            f,
                            trf!(
                                "O save {} é de outro formato e não abre aqui; Continuar abre o anterior.",
                                novo.slot
                            ),
                        );
                    }
                    button(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Continuar carreira"),
                        Action::Continue,
                        enter,
                    );
                    let n = Some((KeyCode::KeyN, "N"));
                    button(
                        p,
                        f,
                        Kind::Secondary,
                        tr!("Novo jogo (assistente)"),
                        Action::NewGame,
                        n,
                    );
                } else {
                    // sem save que abra: Continuar fica à vista, desabilitado
                    // com o motivo, e o Novo jogo vira a ação primária
                    let why = if saves.is_empty() {
                        tr!("Nenhum save ainda")
                    } else {
                        tr!("Nenhum save abre nesta versão")
                    };
                    let detail = tr!("Comece um novo jogo; ele aparece aqui.");
                    ui::button_off(
                        p,
                        f,
                        Kind::Secondary,
                        tr!("Continuar carreira"),
                        None,
                        why,
                        detail,
                    );
                    button(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Novo jogo (assistente)"),
                        Action::NewGame,
                        enter,
                    );
                }
                let l = Some((KeyCode::KeyL, "L"));
                let go = Action::Go(Screen::Saves);
                button(p, f, Kind::Secondary, tr!("Carregar jogo"), go, l);
                let e = Some((KeyCode::KeyE, "E"));
                let ed = Action::Ed(crate::editor::Ed::Start);
                button(p, f, Kind::Secondary, tr!("Editor de packs"), ed, e);
                // no navegador quem fecha e a aba
                if !cfg!(target_arch = "wasm32") {
                    button(
                        p,
                        f,
                        Kind::Ghost,
                        tr!("Sair"),
                        Action::Quit,
                        Some((KeyCode::Escape, tr!("Esc"))),
                    );
                }
            });
        });
        p.spawn(Node {
            height: px(40),
            ..default()
        });
        label(
            p,
            f,
            tr!("Espaço (Avançar) · letras abrem as telas · Esc (Voltar)"),
        );
    });
}

/// O que "Continuar" abre: escudo, técnico, clube, temporada e data.
fn continue_card(p: P, f: &Fonts, s: &crate::career::SaveSlot) {
    sized_card(
        p,
        Node {
            width: Val::Percent(100.0),
            ..card_node()
        },
    )
    .with_children(|p| {
        p.spawn(row(12)).with_children(|p| {
            save_crest(p, f, s, 40.0);
            p.spawn(col(2)).with_children(|p| {
                strong(p, f, format!("{} — {}", s.coach, s.club));
                label(
                    p,
                    f,
                    trf!(
                        "Temporada {} · {} · pack {}{}",
                        s.season,
                        s.date,
                        pack_curto(&s.pack),
                        auto_tag(s)
                    ),
                );
            });
        });
    });
}

/// Escudo do clube do save; as cores vêm do `.meta`.
pub fn save_crest(p: P, f: &Fonts, s: &crate::career::SaveSlot, size: f32) {
    let colors = s.colors.clone().unwrap_or_else(|| {
        let (a, b) = ui::CLUB_FALLBACK;
        (a.into(), b.into())
    });
    // frente FU2: o PNG pequeno gravado ao lado do `.meta`, sem ler o pack;
    // sem ele (save antigo, clube sem escudo), o escudo pelas cores
    if let Some(img) = f.imagens.escudo_do_save(&s.slot) {
        p.spawn((
            Node {
                width: px(size),
                height: px(size * 1.12),
                ..default()
            },
            ImageNode::new(img),
        ));
        return;
    }
    crest(p, f, &s.club, None, &colors, size);
}

/// O `pack_id` sem o hash (`nome@data`), como a tela Saves o mostra.
pub fn pack_curto(pack: &str) -> &str {
    pack.split('+').next().unwrap_or_default()
}

/// ` · autosave` quando o último a gravar foi o autosave.
pub fn auto_tag(s: &crate::career::SaveSlot) -> &'static str {
    if s.auto { tr!(" · autosave") } else { "" }
}

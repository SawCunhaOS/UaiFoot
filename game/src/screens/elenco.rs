//! Elenco (telas 06, 52 e 62, item 20): uma linha por jogador, com colunas
//! que nunca quebram. No desktop, os quatro números do topo (força média,
//! folha, condição e contratos) e a tabela inteira; no compacto, menos
//! colunas e o clique na linha abre a ficha; no celular, um cartão por
//! jogador com a linha "21 anos · cond. 100% · moral 56%".

use crate::career::Shown;
use bevy::prelude::*;
use uaifoot_engine::dto::{SquadPlayerDto, SquadStatusDto};
use uaifoot_engine::views::career::PlayerSectorDto;
use uaifoot_engine::views::home::GoalStateDto;

use super::{
    P, badge, card_node, condition_tone, filter_box, mercado, num, passes, pill, sized_card,
    sort_head, sort_rows, text, tone,
};
use crate::ui::{self, Fonts, Kind, button, col, label, row, txt};
use crate::{Action, Game, Screen};

/// O ano em que o contrato acaba: o fim vale a partir de 1º/jan, então o
/// último ano é o anterior.
fn contract_year(pl: &SquadPlayerDto) -> Option<i32> {
    pl.contract_end
        .as_deref()
        .and_then(|d| d.get(..4)?.parse::<i32>().ok())
        .map(|a| a - 1)
}

/// O selo da posição pelo setor (GOL âmbar, defesa azul, meio verde,
/// ataque vermelho), como na Tática.
fn pos_pill(p: P, f: &Fonts, pl: &SquadPlayerDto) {
    let color = match pl.sector {
        PlayerSectorDto::Goleiro => ui::WARN(),
        PlayerSectorDto::Defesa => ui::INFO(),
        PlayerSectorDto::Meio => ui::ACCENT(),
        _ => ui::DANGER(),
    };
    pill(p, f, crate::i18n::td(&pl.pos).to_owned(), color);
}

/// A situação: "Apto" em texto, o resto num selo colorido.
fn situation(p: P, f: &Fonts, pl: &SquadPlayerDto, year: i32) {
    match pl.status_tag {
        SquadStatusDto::Apto if contract_year(pl) == Some(year) => {
            pill(p, f, tr!("Contrato acaba"), ui::WARN());
        }
        SquadStatusDto::Apto => txt(p, &f.regular, 13.0, ui::MUTED(), tr!("Apto")),
        SquadStatusDto::Pendurado => {
            p.spawn(Node {
                align_items: AlignItems::Center,
                ..row(6)
            })
            .with_children(|p| {
                super::lineup::card_mark(p);
                txt(p, &f.regular, 13.0, ui::TEXT(), tr!("Pendurado"));
            });
        }
        SquadStatusDto::Duvida => pill(p, f, tr!("Dúvida"), ui::WARN()),
        SquadStatusDto::Suspenso { jogos } => {
            pill(p, f, trf!("Suspenso {}j", jogos), ui::DANGER());
        }
        SquadStatusDto::Lesionado { dias } => {
            pill(p, f, trf!("Lesão {}d", dias), ui::DANGER());
        }
    }
}

fn cell(w: f32) -> Node {
    Node {
        width: px(w),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        ..default()
    }
}

pub(super) fn squad(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(v) = c.squad().shown() else {
        return crate::erros::view_falhou(p, f);
    };
    let list = if g.squad_youth {
        &v.youth
    } else {
        &v.professionals
    };
    let year = c.today().year();
    // título e "Ir para Tática"
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        display: if g.phone {
            Display::None
        } else {
            Display::Flex
        },
        ..row(10)
    })
    .with_children(|p| {
        p.spawn(col(4)).with_children(|p| {
            if g.compact {
                ui::heading(p, f, trf!("Elenco · {}", v.professionals.len()));
            } else {
                ui::heading(p, f, tr!("Elenco"));
                let n = (v.professionals.len(), v.youth.len());
                label(p, f, trf!("{} profissionais · {} na base sub-21", n.0, n.1));
            }
        });
        if !g.compact {
            let go = Action::Go(Screen::Tactics);
            button(
                p,
                f,
                Kind::Secondary,
                tr!("Ir para Tática"),
                go,
                Some((KeyCode::KeyA, "A")),
            );
        }
    });
    if !g.compact {
        kpis(p, c, f, &v.professionals, year);
    }
    filters(p, g, f, &v);
    let sector_ok = |s: &PlayerSectorDto| match g.squad_filter {
        1 => matches!(s, PlayerSectorDto::Goleiro),
        2 => matches!(s, PlayerSectorDto::Defesa),
        3 => matches!(s, PlayerSectorDto::Meio),
        4 => matches!(s, PlayerSectorDto::Ataque),
        _ => true,
    };
    let mut rows: Vec<_> = list
        .iter()
        .filter(|pl| sector_ok(&pl.sector) && passes(g, &[&pl.name, &pl.pos]))
        .collect();
    // as colunas que ordenam vêm na mesma ordem nos três tamanhos
    sort_rows(g, &mut rows, |pl, col| match col {
        0 => text(&pl.pos),
        1 => text(&pl.name),
        2 => num(pl.age),
        3 => num(pl.overall),
        4 => num(pl.condition),
        5 => num(pl.morale),
        6 => num(pl.salary.map_or(0, |s| s.0)),
        _ => text(pl.contract_end.as_deref().unwrap_or("")),
    });
    let total = list.len();
    if g.phone {
        for pl in &rows {
            phone_card(p, g, c, f, pl);
        }
        if rows.is_empty() {
            label(p, f, tr!("Ninguém com esse filtro."));
        }
        return;
    }
    sized_card(
        p,
        Node {
            padding: UiRect::all(px(10)),
            row_gap: px(2),
            ..card_node()
        },
    )
    .with_children(|p| {
        let head = Node {
            padding: UiRect::axes(px(10), px(6)),
            ..row(10)
        };
        let mut cols: Vec<(&str, f32, bool)> = vec![
            (tr!("POS"), 52.0, true),
            (tr!("JOGADOR"), 0.0, true),
            (tr!("IDADE"), 52.0, true),
            (tr!("FORÇA"), 58.0, true),
            (tr!("COND."), 110.0, true),
        ];
        if !g.compact {
            cols.extend([
                (tr!("MORAL"), 60.0, true),
                (tr!("SALÁRIO"), 96.0, true),
                (tr!("CONTRATO"), 70.0, true),
            ]);
        }
        cols.push((tr!("SITUAÇÃO"), 130.0, false));
        cols.push(("", if g.compact { 40.0 } else { 170.0 }, false));
        sort_head(p, g, f, head, &cols);
        if rows.is_empty() {
            label(p, f, tr!("Ninguém com esse filtro."));
        }
        for (i, pl) in rows.iter().enumerate() {
            table_row(p, g, c, f, pl, i, year);
        }
        ui::showing(p, f, rows.len(), total);
    });
}

/// Os quatro números do topo (tela 06).
fn kpis(p: P, c: &crate::career::Career, f: &Fonts, pros: &[SquadPlayerDto], year: i32) {
    let n = pros.len().max(1);
    let avg = |v: &dyn Fn(&SquadPlayerDto) -> u32| pros.iter().map(v).sum::<u32>() / n as u32;
    let forca = avg(&|p| u32::from(p.overall));
    let cond = avg(&|p| u32::from(p.condition));
    let low = pros.iter().filter(|p| p.condition < 85).count();
    // a folha e o teto vêm da meta salarial da diretoria (a mesma do Início);
    // sem meta, a soma dos salários do elenco
    let home = c.home();
    let folha = home.wage_goal.map_or_else(
        || pros.iter().filter_map(|p| p.salary.map(|s| s.0)).sum(),
        |w| w.current.0,
    );
    let teto = home.wage_goal.map(|w| w.cap.0);
    let acabam = pros
        .iter()
        .filter(|p| contract_year(p) == Some(year))
        .count();
    let titulares = c
        .tactics()
        .shown()
        .and_then(|t| t.panel.map(|p| p.strength.overall));
    let folha_cor = match home.wage_goal.map(|w| w.state) {
        Some(GoalStateDto::Failed) => ui::DANGER(),
        Some(GoalStateDto::AtRisk) => ui::WARN(),
        _ => ui::TEXT(),
    };
    let blocos = [
        (
            tr!("Força média"),
            forca.to_string(),
            titulares.map_or_else(String::new, |t| trf!("titulares {}", t)),
            ui::TEXT(),
        ),
        (
            tr!("Folha"),
            ui::money(folha),
            teto.map_or_else(String::new, |t| trf!("teto {}", ui::money(t))),
            folha_cor,
        ),
        (
            tr!("Condição"),
            format!("{cond}%"),
            trf!("{} abaixo de 85%", low),
            condition_tone(u8::try_from(cond).unwrap_or(100)),
        ),
        (
            tr!("Contratos"),
            trf!("{} acabam", acabam),
            trf!("em {}", year),
            if acabam > 0 { ui::WARN() } else { ui::TEXT() },
        ),
    ];
    p.spawn(Node {
        width: Val::Percent(100.0),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(12),
        ..row(12)
    })
    .with_children(|p| {
        for (k, v, s, cor) in blocos {
            sized_card(
                p,
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(180),
                    ..card_node()
                },
            )
            .with_children(|p| {
                txt(p, &f.bold, 12.0, ui::MUTED(), k.to_uppercase());
                txt(p, &f.bold, 26.0, cor, v);
                txt(p, &f.regular, 13.0, ui::MUTED(), s);
            });
        }
    });
}

/// Profissionais · Sub-21, os setores, o filtro e "Comparar (N) X".
fn filters(p: P, g: &Game, f: &Fonts, v: &uaifoot_engine::SquadView) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(8),
        ..row(10)
    })
    .with_children(|p| {
        if !g.compact {
            let pro = trf!("Profissionais {}", v.professionals.len());
            let base = trf!("Sub-21 {}", v.youth.len());
            ui::segmented(
                p,
                f,
                &[
                    (&pro, Action::SquadYouth(false), !g.squad_youth),
                    (&base, Action::SquadYouth(true), g.squad_youth),
                ],
            );
        }
        let names = [tr!("Todas"), tr!("GOL"), tr!("DEF"), tr!("MEI"), tr!("ATA")];
        let items: Vec<_> = (0u8..)
            .zip(names)
            .map(|(i, n)| (n, Action::SquadFilter(i), g.squad_filter == i))
            .collect();
        ui::segmented(p, f, &items);
        if g.compact {
            return;
        }
        filter_box(p, g, f, tr!("Filtrar por nome ou posição"));
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        let t = trf!("Comparar ({})", g.compare.len());
        if g.compare.len() >= 2 {
            button(
                p,
                f,
                Kind::Secondary,
                &t,
                Action::Um(crate::um::Acao::CompararAbrir),
                None,
            );
        } else {
            ui::button_off(
                p,
                f,
                Kind::Secondary,
                &t,
                None,
                tr!("Marque dois jogadores"),
                tr!("O + de cada linha marca para comparar."),
            );
        }
    });
}

/// Uma linha da tabela: nada quebra; a ficha abre no nome (e na linha
/// inteira no compacto, tela 52).
fn table_row(
    p: P,
    g: &Game,
    c: &crate::career::Career,
    f: &Fonts,
    pl: &SquadPlayerDto,
    i: usize,
    year: i32,
) {
    let zebra = if i % 2 == 1 {
        ui::ELEVATED().with_alpha(0.45)
    } else {
        Color::NONE
    };
    let open = g.drawer == Some(pl.id);
    let bg = if open {
        ui::ACCENT().with_alpha(0.10)
    } else {
        zebra
    };
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(10), px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            ..row(10)
        },
        BackgroundColor(bg),
        BorderColor::all(if open { ui::ACCENT() } else { Color::NONE }),
        ui::BtnStyle {
            idle: bg,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::OpenPlayer(pl.id),
    ))
    .with_children(|p| {
        p.spawn(cell(52.0)).with_children(|p| pos_pill(p, f, pl));
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(120),
            align_items: AlignItems::Center,
            overflow: Overflow::clip_x(),
            ..row(8)
        })
        .with_children(|p| {
            txt(p, &f.bold, 14.0, ui::TEXT(), pl.name.clone());
            if pl.is_captain {
                captain(p, f);
            }
        });
        p.spawn(cell(52.0))
            .with_children(|p| txt(p, &f.regular, 14.0, ui::TEXT(), pl.age.to_string()));
        p.spawn(cell(58.0))
            .with_children(|p| badge(p, f, pl.overall));
        p.spawn(Node {
            column_gap: px(8),
            ..cell(110.0)
        })
        .with_children(|p| {
            let tone_c = condition_tone(pl.condition);
            p.spawn(Node {
                width: px(56),
                ..default()
            })
            .with_children(|p| ui::meter(p, pl.condition, tone_c));
            txt(p, &f.regular, 13.0, ui::TEXT(), pl.condition.to_string());
        });
        if !g.compact {
            p.spawn(cell(60.0)).with_children(|p| {
                txt(p, &f.bold, 13.0, tone(pl.morale), format!("{}%", pl.morale));
            });
            let salario = pl.salary.map(|s| ui::money(s.0)).unwrap_or_default();
            p.spawn(cell(96.0))
                .with_children(|p| txt(p, &f.regular, 13.0, ui::TEXT(), salario));
            let ano = contract_year(pl).map(|a| a.to_string()).unwrap_or_default();
            p.spawn(cell(70.0))
                .with_children(|p| txt(p, &f.regular, 13.0, ui::TEXT(), ano));
        }
        p.spawn(cell(130.0))
            .with_children(|p| situation(p, f, pl, year));
        p.spawn(Node {
            column_gap: px(6),
            justify_content: JustifyContent::End,
            ..cell(if g.compact { 40.0 } else { 170.0 })
        })
        .with_children(|p| {
            if !g.compact {
                mercado::renovar_chip(p, c, f, pl.id);
                let on = g.compare.contains(&pl.id);
                let (k, t) = if on {
                    (Kind::ChipOn, "×")
                } else {
                    (Kind::Chip, "+")
                };
                button(p, f, k, t, Action::Compare(pl.id), None);
            }
            let on = g.expanded == Some(pl.id);
            let k = if on { Kind::ChipOn } else { Kind::Chip };
            button(p, f, k, "···", Action::Expand(pl.id), None);
        });
        // o menu de ações de mercado abre embaixo da linha
        if g.expanded == Some(pl.id) {
            p.spawn(Node {
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|p| mercado::acoes(p, c, f, pl.id, true));
        }
    });
}

/// O círculo âmbar "C" do capitão.
fn captain(p: P, f: &Fonts) {
    p.spawn((
        Node {
            width: px(18),
            height: px(18),
            border_radius: BorderRadius::all(px(9)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(ui::WARN()),
    ))
    .with_children(|p| txt(p, &f.bold, 12.0, ui::ink_on(ui::WARN()), "C"));
}

/// 62: o cartão do celular, com a força, o "···" e a linha de baixo.
fn phone_card(p: P, g: &Game, c: &crate::career::Career, f: &Fonts, pl: &SquadPlayerDto) {
    sized_card(
        p,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(12)),
            row_gap: px(6),
            ..card_node()
        },
    )
    .insert((
        ui::BtnStyle {
            idle: ui::SURFACE(),
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::OpenPlayer(pl.id),
    ))
    .with_children(|p| {
        p.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..row(8)
        })
        .with_children(|p| {
            p.spawn(Node {
                align_items: AlignItems::Center,
                min_width: px(0),
                flex_shrink: 1.0,
                ..row(8)
            })
            .with_children(|p| {
                pos_pill(p, f, pl);
                txt(p, &f.bold, 15.0, ui::TEXT(), pl.name.clone());
                if pl.is_captain {
                    captain(p, f);
                }
            });
            p.spawn(Node {
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..row(6)
            })
            .with_children(|p| {
                if !matches!(pl.status_tag, SquadStatusDto::Apto) {
                    situation(p, f, pl, 0);
                }
                badge(p, f, pl.overall);
                let k = if g.expanded == Some(pl.id) {
                    Kind::ChipOn
                } else {
                    Kind::Chip
                };
                button(p, f, k, "···", Action::Expand(pl.id), None);
            });
        });
        let sub = trf!(
            "{} anos · cond. {}% · moral {}%",
            pl.age,
            pl.condition,
            pl.morale
        );
        txt(p, &f.regular, 13.0, ui::MUTED(), sub);
        if g.expanded == Some(pl.id) {
            mercado::acoes(p, c, f, pl.id, true);
        }
    });
}

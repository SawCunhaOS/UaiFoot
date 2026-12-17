//! Frente UP (item 1 da 4.3, telas 82 e 282): a chave do mata-mata em
//! colunas, uma por rodada, com os confrontos ainda fechados ("A definir") e
//! os que ja tem um lado conhecido. No celular, uma rodada por vez, pelo
//! segmentado. Usada na ficha da competicao e na tela do campeonato.

use bevy::prelude::*;
use uaifoot_engine::ClubId;
use uaifoot_engine::views::{BracketView, TieView};

use super::{P, card_node, sized_card};
use crate::career::Career;
use crate::ui::{self, Fonts, label, row, txt};
use crate::up::Up;
use crate::{Action, Game};

/// Altura de um confronto na coluna (duas linhas de clube e o respiro).
const ALTURA: f32 = 64.0;

/// O nome da rodada pelo numero de confrontos dela.
pub fn nome_da_rodada(confrontos: usize, i: usize) -> String {
    match confrontos {
        1 => tr!("Final").into(),
        2 => tr!("Semifinal").into(),
        4 => tr!("Quartas de final").into(),
        8 => tr!("Oitavas de final").into(),
        _ => trf!("Rodada {}", i + 1),
    }
}

/// "ida 08/04 · volta 15/04", "29/05 · jogo único" (tela 82).
fn quando(d: &[uaifoot_engine::Date]) -> String {
    let dm = |x: &uaifoot_engine::Date| format!("{:02}/{:02}", x.day(), x.month());
    match d {
        [] => String::new(),
        [um] => trf!("{} · jogo único", dm(um)),
        [ida, volta, ..] => trf!("ida {} · volta {}", dm(ida), dm(volta)),
    }
}

/// Um lado de um confronto: o clube (ou "A definir"), o placar e se passou.
struct Lado {
    clube: Option<(ClubId, String)>,
    placar: Option<String>,
    passou: bool,
}

/// Os dois lados de um confronto aberto, na ordem de `clubes`.
fn lados(t: &TieView) -> [Lado; 2] {
    // agregado nos dois jogos; jogo unico pelo placar da ida (mandante = 0)
    let gols = t
        .agregado
        .filter(|_| t.volta.is_some())
        .or(t.ida.placar.map(|[a, b]| [u16::from(a), u16::from(b)]));
    [0, 1].map(|i| Lado {
        clube: Some((t.clubes[i], t.nomes[i].clone())),
        placar: gols.map(|g| match t.penaltis {
            Some(pen) => format!("{} ({})", g[i], pen[i]),
            None => g[i].to_string(),
        }),
        passou: t.vencedor == Some(t.clubes[i]),
    })
}

/// As rodadas da chave inteira: as abertas e as fechadas, com o lado ja
/// conhecido quando o confronto de origem tem vencedor.
fn rodadas(b: &BracketView) -> Vec<Vec<[Lado; 2]>> {
    let mut out: Vec<Vec<[Lado; 2]>> = b
        .rodadas
        .iter()
        .map(|r| r.iter().map(lados).collect())
        .collect();
    let total = usize::from(b.rodadas_total).max(out.len());
    while out.len() < total {
        // como o motor: a rodada k fechada tem 2^(total-1-k) confrontos, e a
        // chave afunila ate a final
        let n = 1usize << (total - 1 - out.len()).min(16);
        let anterior = out.last().map_or(&[][..], Vec::as_slice);
        // so da para herdar o vencedor quando a rodada anterior tem o dobro
        // de confrontos (numa preliminar com folgas a ordem nao fecha)
        let herda = anterior.len() == 2 * n;
        let vencedor = |i: usize| {
            anterior
                .get(i)
                .filter(|_| herda)
                .and_then(|t| t.iter().find(|l| l.passou))
                .and_then(|l| l.clube.clone())
        };
        let nova = (0..n)
            .map(|i| {
                [2 * i, 2 * i + 1].map(|k| Lado {
                    clube: vencedor(k),
                    placar: None,
                    passou: false,
                })
            })
            .collect();
        out.push(nova);
    }
    out
}

/// Um confronto: duas linhas com o escudo, o nome e o placar.
fn confronto(p: P, c: &Career, f: &Fonts, t: &[Lado; 2], me: Option<ClubId>) {
    let meu = t
        .iter()
        .any(|l| l.clube.as_ref().is_some_and(|(k, _)| Some(*k) == me));
    let borda = if meu { ui::ACCENT() } else { ui::BORDER() };
    p.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(10), px(6)),
            row_gap: px(4),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            width: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(ui::ELEVATED()),
        BorderColor::all(borda),
    ))
    .with_children(|p| {
        for l in t {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                width: Val::Percent(100.0),
                ..row(6)
            })
            .with_children(|p| {
                p.spawn(row(6)).with_children(|p| match &l.clube {
                    Some((id, nome)) => {
                        ui::crest(p, f, nome, Some(id.0), &c.club_colors(id.0), 18.0);
                        let fonte = if l.passou { &f.bold } else { &f.regular };
                        let cor = if l.passou { ui::TEXT() } else { ui::MUTED() };
                        p.spawn((
                            Node::default(),
                            ui::BtnStyle {
                                idle: Color::NONE,
                                hover: ui::SUBTLE(),
                            },
                            bevy::picking::hover::Hovered::default(),
                            Action::OpenClub(id.0),
                        ))
                        .with_children(|p| txt(p, fonte, 13.0, cor, nome.clone()));
                    }
                    None => {
                        p.spawn((
                            Node {
                                width: px(18),
                                height: px(18),
                                border_radius: BorderRadius::all(px(9)),
                                ..default()
                            },
                            BackgroundColor(ui::SUBTLE()),
                        ));
                        txt(p, &f.regular, 13.0, ui::MUTED(), tr!("A definir"));
                    }
                });
                if let Some(s) = &l.placar {
                    let cor = if l.passou { ui::ACCENT() } else { ui::TEXT() };
                    txt(p, &f.mono, 13.0, cor, s.clone());
                }
            });
        }
    });
}

/// A chave `b` (telas 82 e 282).
pub fn bracket(p: P, g: &Game, f: &Fonts, b: &BracketView) {
    let Some(c) = &g.career else { return };
    let me = c.my_club();
    let todas = rodadas(b);
    let nomes: Vec<String> = todas
        .iter()
        .enumerate()
        .map(|(i, r)| nome_da_rodada(r.len(), i))
        .collect();
    if super::phone() {
        // 282: a rodada escolhida (padrao: a ultima aberta)
        let atual =
            g.up.rodada
                .filter(|&r| r < todas.len())
                .unwrap_or(b.rodadas.len().saturating_sub(1));
        let itens: Vec<(&str, Action, bool)> = nomes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), Action::Up(Up::Rodada(i)), i == atual))
            .collect();
        ui::segmented(p, f, &itens);
        let datas = b.datas.get(atual).map(|d| quando(d)).unwrap_or_default();
        if !datas.is_empty() {
            label(p, f, datas);
        }
        for t in todas.get(atual).into_iter().flatten() {
            confronto(p, c, f, t, me);
        }
        return;
    }
    let altura = todas.first().map_or(1, Vec::len) as f32 * ALTURA;
    sized_card(p, card_node()).with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Start,
            width: Val::Percent(100.0),
            ..row(16)
        })
        .with_children(|p| {
            for (i, r) in todas.iter().enumerate() {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(150),
                    row_gap: px(8),
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|p| {
                        txt(p, &f.bold, 13.0, ui::TEXT(), nomes[i].clone());
                        let d = b.datas.get(i).map(|d| quando(d)).unwrap_or_default();
                        txt(p, &f.regular, 12.0, ui::MUTED(), d);
                    });
                    // os confrontos se espalham na altura da primeira rodada:
                    // o de uma rodada fica entre os dois que o alimentam
                    p.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceAround,
                        height: px(altura),
                        row_gap: px(8),
                        ..default()
                    })
                    .with_children(|p| {
                        for t in r {
                            confronto(p, c, f, t, me);
                        }
                    });
                });
            }
        });
        label(
            p,
            f,
            tr!("Contorno verde: o seu clube · placar agregado; (n) = pênaltis · clique no clube para a ficha"),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tie(a: u32, b: u32, vencedor: Option<u32>) -> TieView {
        let leg = uaifoot_engine::views::LegView {
            partida: uaifoot_engine::MatchId(0),
            data: uaifoot_engine::Date::new(2027, 1, 1).expect("data"),
            mandante: ClubId(a),
            visitante: ClubId(b),
            placar: vencedor.map(|v| if v == a { [2, 0] } else { [0, 2] }),
        };
        TieView {
            clubes: [ClubId(a), ClubId(b)],
            nomes: [a.to_string(), b.to_string()],
            ida: leg,
            volta: None,
            agregado: None,
            penaltis: None,
            vencedor: vencedor.map(ClubId),
        }
    }

    /// A semifinal fechada ja mostra o vencedor conhecido e "A definir" no
    /// lado do confronto que ainda nao acabou; a final, dois "A definir".
    #[test]
    fn rodadas_fechadas_herdam_os_vencedores() {
        let b = BracketView {
            fase: uaifoot_engine::FaseId {
                competicao: uaifoot_engine::CompetitionId(0),
                fase: 0,
            },
            temporada: 2027,
            entrada: uaifoot_engine::EntrySource::Fixed(0),
            sede: None,
            rodadas: vec![vec![
                tie(1, 2, Some(1)),
                tie(3, 4, None),
                tie(5, 6, Some(6)),
                tie(7, 8, Some(7)),
            ]],
            rodadas_total: 3,
            datas: Vec::new(),
        };
        let r = rodadas(&b);
        assert_eq!(r.iter().map(Vec::len).collect::<Vec<_>>(), vec![4, 2, 1]);
        let ids = |t: &[Lado; 2]| t.each_ref().map(|l| l.clube.as_ref().map(|c| c.0.0));
        assert_eq!(ids(&r[1][0]), [Some(1), None]);
        assert_eq!(ids(&r[1][1]), [Some(6), Some(7)]);
        assert_eq!(ids(&r[2][0]), [None, None]);
    }
}

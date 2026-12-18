//! Os sistemas do Bevy que ligam a entrada as telas: clique, texto, roda e
//! arraste, cabecalhos fixos, atalhos e foco por teclado, avanco e jogo ao
//! vivo por quadro, a reconstrucao da arvore de UI, as animacoes, o tema do
//! sistema e o encaixe da escala na janela.

use super::*;

pub(super) fn on_click(
    mut click: On<PointerClick>,
    actions: Query<&Action>,
    mut game: ResMut<Game>,
    drag: Res<TouchDrag>,
) {
    // o dedo que arrastou para rolar nao clica no que soltou em cima
    if drag.0 > 12.0 {
        return;
    }
    if let Ok(a) = actions.get(click.event_target()) {
        click.propagate(false);
        game.handle(a.clone());
    }
}

/// Digitacao nos campos do assistente; Enter/Esc/Tab saem do campo.
/// No navegador, as teclas do teclado virtual do celular (`web::teclas`)
/// entram aqui depois das do teclado físico.
pub(super) fn type_text(mut input: MessageReader<KeyboardInput>, mut game: ResMut<Game>) {
    let keys: Vec<Key> = input
        .read()
        .filter(|ev| ev.state.is_pressed())
        .map(|ev| ev.logical_key.clone())
        .collect();
    // lido sempre: o que chegou sem campo focado não fica para o próximo
    #[cfg(target_arch = "wasm32")]
    let keys = [keys, web::teclas()].concat();
    let Some(field) = game.wizard.focus else {
        return;
    };
    let mut commit = false;
    let mut salvar_filtro = false;
    for key in keys {
        if field == Field::Search {
            let Some(q) = &mut game.search else {
                game.wizard.focus = None;
                continue;
            };
            match &key {
                Key::Backspace => {
                    q.pop();
                }
                Key::Escape => {
                    game.search = None;
                    game.wizard.focus = None;
                }
                Key::Enter => game.handle(Action::SearchPick(0)),
                Key::Character(c) if q.chars().count() < 40 => q.push_str(c),
                Key::Space => q.push(' '),
                _ => {}
            }
            game.dirty = true;
            continue;
        }
        let g = &mut *game;
        let w = &mut g.wizard;
        let text = match field {
            Field::Name => &mut w.name,
            Field::Seed => &mut w.seed,
            Field::Filter => &mut g.filter,
            Field::EdName => &mut g.editor.text,
            Field::Bio => &mut w.bio,
            Field::BfDir => &mut g.editor.bf_dir,
            Field::BfPaises => g
                .editor
                .bf_paises
                .get_or_insert_with(|| editor::BF_PAISES_PADRAO.to_owned()),
            Field::Search => continue,
        };
        match &key {
            Key::Backspace => {
                text.pop();
            }
            Key::Enter | Key::Tab if field == Field::EdName => {
                w.focus = None;
                commit = true;
            }
            Key::Enter | Key::Escape | Key::Tab => {
                w.focus = None;
                // Story 8.1: o filtro digitado volta na proxima sessao
                if field == Field::Filter {
                    salvar_filtro = true;
                }
            }
            Key::Character(c) => {
                let ok = match field {
                    Field::Name | Field::Filter => text.chars().count() < 28,
                    Field::EdName => text.chars().count() < 40,
                    Field::Bio => text.chars().count() < 140,
                    Field::BfDir => text.chars().count() < 200,
                    // códigos de 3 letras e vírgulas; o resto o importador recusa
                    Field::BfPaises => {
                        text.chars().count() < 120
                            && c.chars().all(|x| x.is_ascii_alphabetic() || x == ',')
                    }
                    Field::Seed => c.chars().all(|x| x.is_ascii_digit()) && text.len() < 18,
                    Field::Search => false,
                };
                if ok {
                    text.push_str(c);
                }
            }
            Key::Space
                if matches!(
                    field,
                    Field::Name
                        | Field::Filter
                        | Field::EdName
                        | Field::Bio
                        | Field::BfDir
                        | Field::BfPaises
                ) =>
            {
                text.push(' ');
            }
            _ => {}
        }
        game.dirty = true;
    }
    if commit {
        game.handle(Action::Ed(editor::Ed::CommitName));
    }
    if salvar_filtro {
        game.guardar_ao_sair();
    }
}

/// Quanto o dedo andou desde que tocou a tela (px logicos).
#[derive(Resource, Default)]
pub struct TouchDrag(f32);

/// Roda do mouse, ou dedo arrastado na tela, rola so a area `Scrollable` sob
/// o ponteiro (S2 da revisao de UI): a mais interna que contem o no
/// apontado. Fora de uma area rolavel (topo, barra lateral, fundo de um
/// modal) nada rola. So a area da tela (fora de modal) guarda a posicao em
/// `game.scroll`, que volta depois de remontar a tela; a de um modal fica na
/// propria `ScrollPosition`.
pub(super) fn wheel(
    mut ev: MessageReader<MouseWheel>,
    (touches, scale, hover): (
        Res<Touches>,
        Res<UiScale>,
        Res<bevy::picking::hover::HoverMap>,
    ),
    (parents, modals, side): (
        Query<&ChildOf>,
        Query<(), With<screens::Modal>>,
        Query<(), With<screens::SideScroll>>,
    ),
    mut drag: ResMut<TouchDrag>,
    mut game: ResMut<Game>,
    (mut q, mut faixas, keys): (
        Query<(&mut ScrollPosition, &ComputedNode), With<screens::Scrollable>>,
        Query<
            (Entity, &mut ScrollPosition, &ComputedNode),
            (With<screens::ScrollX>, Without<screens::Scrollable>),
        >,
        Res<ButtonInput<KeyCode>>,
    ),
) {
    if touches.any_just_pressed() {
        drag.0 = 0.0;
    }
    let finger: f32 = touches.iter().map(|t| t.delta().y).sum::<f32>() / scale.0;
    let finger_x: f32 = touches.iter().map(|t| t.delta().x).sum::<f32>() / scale.0;
    drag.0 += touches.iter().map(|t| t.delta().length()).sum::<f32>() / scale.0;
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let (mut dx, mut dy) = (finger_x, finger);
    for e in ev.read() {
        let k = match e.unit {
            MouseScrollUnit::Line => 40.0,
            MouseScrollUnit::Pixel => 1.0,
        };
        // Shift+roda vira rolagem de lado, como nos navegadores
        if shift {
            dx += e.y * k;
        } else {
            dy += e.y * k;
        }
        dx += e.x * k;
    }
    // FU3: a faixa [`screens::ScrollX`] sob o ponteiro rola para o lado
    if dx != 0.0
        && let Some((_, mut pos, node)) = hover
            .values()
            .flat_map(|hits| hits.keys().copied())
            .find_map(|e| faixa_de(e, &parents, &faixas))
            .and_then(|e| faixas.get_mut(e).ok())
    {
        let max = (node.content_size().x - node.size().x).max(0.0) * node.inverse_scale_factor();
        pos.x = (pos.x - dx).clamp(0.0, max);
        game.live.ext.postura_x = pos.x;
        return;
    }
    if dy == 0.0 {
        return;
    }
    let Some(target) = hover
        .values()
        .flat_map(|hits| hits.keys().copied())
        .find_map(|e| scroll_area_of(e, &parents, &q))
    else {
        return;
    };
    let Ok((mut pos, node)) = q.get_mut(target) else {
        return;
    };
    let max = (node.content_size().y - node.size().y).max(0.0) * node.inverse_scale_factor();
    pos.y = (pos.y - dy).clamp(0.0, max);
    if !in_modal(target, &parents, &modals) && !side.contains(target) {
        game.scroll = pos.y;
    }
}

/// Prende o titulo das tabelas ([`screens::FixedHead`]) no alto da area
/// que rola: o no desce o quanto a area passou do inicio dele, sem passar
/// do fim da propria tabela (o pai). Em px fisicos ate o `top`, que e
/// logico. So escreve quando muda, para nao remontar o layout a toa.
pub(super) fn fixed_heads(
    mut heads: Query<
        (
            Entity,
            &mut Node,
            &ComputedNode,
            &bevy::ui::UiGlobalTransform,
        ),
        With<screens::FixedHead>,
    >,
    parents: Query<&ChildOf>,
    areas: Query<(), With<screens::Scrollable>>,
    boxes: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform), Without<screens::FixedHead>>,
) {
    for (e, mut node, cn, gt) in &mut heads {
        let mut cur = parents.get(e).ok().map(ChildOf::parent);
        let table = cur;
        let area = loop {
            let Some(x) = cur else { break None };
            if areas.contains(x) {
                break Some(x);
            }
            cur = parents.get(x).ok().map(ChildOf::parent);
        };
        let (Some(area), Some(table)) = (area, table) else {
            continue;
        };
        let (Ok((an, at)), Ok((tn, tt))) = (boxes.get(area), boxes.get(table)) else {
            continue;
        };
        let inv = cn.inverse_scale_factor();
        let now = match node.top {
            Val::Px(v) => v / inv,
            _ => 0.0,
        };
        let natural = gt.translation.y - cn.size().y / 2.0 - now;
        let area_top = at.translation.y - an.size().y / 2.0;
        let table_end = tt.translation.y + tn.size().y / 2.0;
        let room = (table_end - natural - cn.size().y).max(0.0);
        let want = ((area_top - natural).clamp(0.0, room) * inv).round();
        if node.top != Val::Px(want) && !(want == 0.0 && node.top == Val::Auto) {
            node.top = Val::Px(want);
        }
    }
}

/// 14B: nas areas [`screens::LinhasInteiras`], a linha que sai (mesmo em
/// parte) da area visivel fica escondida, em vez de cortada pela borda. So
/// escreve quando muda; a linha escondida segue ocupando o lugar, entao a
/// rolagem nao pula.
pub fn linhas_inteiras(
    areas: Query<
        (&ComputedNode, &bevy::ui::UiGlobalTransform, &Children),
        With<screens::LinhasInteiras>,
    >,
    mut linhas: Query<
        (&ComputedNode, &bevy::ui::UiGlobalTransform, &mut Visibility),
        (Without<ui::ScrollBar>, Without<ui::ScrollFade>),
    >,
) {
    for (an, at, kids) in &areas {
        let topo = at.translation.y - an.size().y / 2.0;
        let fim = at.translation.y + an.size().y / 2.0;
        for &k in kids {
            let Ok((n, t, mut vis)) = linhas.get_mut(k) else {
                continue;
            };
            // meio px de folga: o arredondamento do layout nao esconde a linha
            let dentro = t.translation.y - n.size().y / 2.0 >= topo - 0.5
                && t.translation.y + n.size().y / 2.0 <= fim + 0.5;
            let quer = if dentro {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *vis != quer {
                *vis = quer;
            }
        }
    }
}

/// A faixa [`screens::ScrollX`] que contem `e` (ele mesmo ou um pai).
fn faixa_de(
    e: Entity,
    parents: &Query<&ChildOf>,
    faixas: &Query<
        (Entity, &mut ScrollPosition, &ComputedNode),
        (With<screens::ScrollX>, Without<screens::Scrollable>),
    >,
) -> Option<Entity> {
    let mut cur = Some(e);
    while let Some(x) = cur {
        if faixas.contains(x) {
            return Some(x);
        }
        cur = parents.get(x).ok().map(ChildOf::parent);
    }
    None
}

/// A area `Scrollable` mais interna que contem `e` (ele mesmo ou um pai).
fn scroll_area_of(
    e: Entity,
    parents: &Query<&ChildOf>,
    areas: &Query<(&mut ScrollPosition, &ComputedNode), With<screens::Scrollable>>,
) -> Option<Entity> {
    let mut cur = Some(e);
    while let Some(x) = cur {
        if areas.contains(x) {
            return Some(x);
        }
        cur = parents.get(x).ok().map(ChildOf::parent);
    }
    None
}

/// As camadas [`screens::Modal`] abertas, com a ordem de desenho de cada uma.
type Modais<'w, 's> = Query<'w, 's, (Entity, Option<&'static GlobalZIndex>), With<screens::Modal>>;

/// A camada modal de cima (a de maior `GlobalZIndex`; no empate, a ultima):
/// so ela recebe o foco e os atalhos (14B: o dialogo sobre a gaveta do
/// jogador nao deixa o foco voltar a ela).
fn modal_do_topo(modais: &Modais) -> Option<Entity> {
    modais
        .iter()
        .max_by_key(|(e, z)| (z.map_or(0, |z| z.0), *e))
        .map(|(e, _)| e)
}

/// `e` esta dentro de `topo` (ele mesmo ou um pai).
fn dentro_de(e: Entity, topo: Entity, parents: &Query<&ChildOf>) -> bool {
    let mut cur = Some(e);
    while let Some(x) = cur {
        if x == topo {
            return true;
        }
        cur = parents.get(x).ok().map(ChildOf::parent);
    }
    false
}

/// `e` esta dentro de uma camada [`screens::Modal`].
fn in_modal(
    e: Entity,
    parents: &Query<&ChildOf>,
    modals: &Query<(), With<screens::Modal>>,
) -> bool {
    let mut cur = Some(e);
    while let Some(x) = cur {
        if modals.contains(x) {
            return true;
        }
        cur = parents.get(x).ok().map(ChildOf::parent);
    }
    false
}

/// Tela 83 (14B): com um atalho esperando a tecla nova, a tecla apertada
/// vai para ele e nenhum outro atalho (nem o foco) a usa neste quadro.
pub(super) fn capturar_tecla(keys: Res<ButtonInput<KeyCode>>, mut game: ResMut<Game>) {
    if game.atalhos.captura.is_none() {
        return;
    }
    // modificadores sozinhos nao contam: o Buscar e Ctrl+letra
    if let Some(&k) = keys.get_just_pressed().find(|k| {
        !matches!(
            k,
            KeyCode::ControlLeft
                | KeyCode::ControlRight
                | KeyCode::ShiftLeft
                | KeyCode::ShiftRight
                | KeyCode::AltLeft
                | KeyCode::AltRight
        )
    }) {
        game.key_eaten = true;
        game.atalho_tecla(k);
    }
}

pub(super) fn hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Query<(Entity, &Hotkey, &Action)>,
    parents: Query<&ChildOf>,
    modals: Modais,
    mut game: ResMut<Game>,
) {
    if std::mem::take(&mut game.key_eaten) {
        return;
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if ctrl && keys.just_pressed(crate::atalhos::tecla("buscar")) && game.career.is_some() {
        game.handle(Action::Search);
        return;
    }
    // C2: "Sair ao título · Ctrl+Q" (salva antes, como o antigo "Salvar e sair")
    if ctrl && keys.just_pressed(KeyCode::KeyQ) && game.career.is_some() {
        game.handle(Action::AskExit);
        return;
    }
    if ctrl {
        // Ctrl+letra nunca dispara o atalho da letra sozinha
        return;
    }
    if game.wizard.focus.is_some() {
        return;
    }
    // um atalho por quadro: a tela muda com a acao. C12: com uma camada
    // modal aberta, so os atalhos dela valem (e o "?", que abre a ajuda)
    let topo = modal_do_topo(&modals);
    if let Some((.., a)) = buttons.iter().find(|(e, h, a)| {
        keys.just_pressed(h.0)
            && (topo.is_none_or(|t| dentro_de(*e, t, &parents)) || matches!(a, Action::Help))
    }) {
        game.handle(a.clone());
    }
}

/// Navegacao so pelo teclado (NFR-5): Tab e Shift+Tab (ou as setas para cima
/// e para baixo) andam pelos botoes e linhas clicaveis em ordem de leitura,
/// Enter aciona o do foco e Esc solta o foco. O foco ganha um contorno.
// Com uma camada modal aberta o foco fica preso na de cima (C12, 14B), e a
// area que rola leva o item com o foco para dentro da vista (14B).
// sistema do Bevy: cada parametro e um acesso declarado
#[expect(
    clippy::too_many_arguments,
    reason = "sistema do Bevy: cada parametro e um acesso declarado"
)]
pub(super) fn focus_nav(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut areas: Query<
        (
            &mut ScrollPosition,
            &ComputedNode,
            &bevy::ui::UiGlobalTransform,
        ),
        (With<screens::Scrollable>, Without<Action>),
    >,
    side: Query<(), With<screens::SideScroll>>,
    nodes: Query<(
        Entity,
        &Action,
        &ComputedNode,
        &bevy::ui::UiGlobalTransform,
        &InheritedVisibility,
        Option<&Hotkey>,
        Has<ui::Disabled>,
    )>,
    // so o anel do foco: o contorno do goleiro (B5) nao tem `Action`
    outlined: Query<Entity, (With<Outline>, With<Action>)>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    parents: Query<&ChildOf>,
    modals: Modais,
) {
    if game.wizard.focus.is_some() || game.atalhos.captura.is_some() {
        return;
    }
    let topo = modal_do_topo(&modals);
    // 14B: abrir ou fechar um dialogo solta o foco, que nao pula para um
    // item qualquer da camada nova; o proximo Tab comeca pelo primeiro dela
    let com_modal = topo.is_some();
    if game.foco_modal != com_modal {
        game.foco_modal = com_modal;
        game.focus = None;
    }
    let Ok(win) = windows.single() else { return };
    let full = Vec2::new(win.physical_width() as f32, win.physical_height() as f32);
    let mut list: Vec<_> = nodes
        .iter()
        .filter(|(_, a, n, _, v, _, off)| {
            let s = n.size();
            v.get()
                && s.x > 1.0
                && s.y > 1.0
                // o desabilitado recebe o foco para mostrar o motivo (D3)
                && (*off || !matches!(a, Action::Noop))
                // fundos de dialogo ocupam a tela toda: nao sao alvo
                && (s.x < full.x * 0.8 || s.y < full.y * 0.8)
        })
        .filter(|(e, ..)| topo.is_none_or(|t| dentro_de(*e, t, &parents)))
        .map(|(e, a, n, t, ..)| {
            let top_left = t.translation - n.size() / 2.0;
            (
                (top_left.y / 8.0).round() as i32,
                top_left.x as i32,
                e,
                a.clone(),
            )
        })
        .collect();
    list.sort_by_key(|(y, x, _, _)| (*y, *x));
    let tab_bound = nodes
        .iter()
        .any(|(.., h, _)| h.is_some_and(|h| h.0 == KeyCode::Tab));
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let tab = keys.just_pressed(KeyCode::Tab) && !tab_bound;
    let next = (tab && !shift) || keys.just_pressed(KeyCode::ArrowDown);
    let prev = (tab && shift) || keys.just_pressed(KeyCode::ArrowUp);
    let n = list.len();
    let andou = n > 0 && (next || prev);
    if andou {
        game.focus = Some(match game.focus {
            None if next => 0,
            None => n - 1,
            Some(i) if next => (i + 1) % n,
            Some(i) => (i + n - 1) % n,
        });
        game.key_eaten = true;
    }
    let focused = game
        .focus
        .and_then(|i| list.get(i.min(n.saturating_sub(1))));
    if let Some((_, _, _, a)) = focused {
        if keys.just_pressed(KeyCode::Enter) {
            game.key_eaten = true;
            game.handle(a.clone());
        } else if keys.just_pressed(KeyCode::Escape) {
            game.key_eaten = true;
            game.focus = None;
        }
    }
    let target = game.focus.and(focused.map(|f| f.2));
    // 14B: a lista rola ate o item que ganhou o foco
    if andou
        && let Some(e) = target
        && let Ok((_, _, n, t, ..)) = nodes.get(e)
    {
        let (topo_item, fim_item) = (
            t.translation.y - n.size().y / 2.0,
            t.translation.y + n.size().y / 2.0,
        );
        let mut cur = parents.get(e).ok().map(ChildOf::parent);
        while let Some(x) = cur {
            if let Ok((mut pos, an, at)) = areas.get_mut(x) {
                let inv = an.inverse_scale_factor();
                let (topo_area, fim_area) = (
                    at.translation.y - an.size().y / 2.0,
                    at.translation.y + an.size().y / 2.0,
                );
                // px fisicos da tela; a `ScrollPosition` e logica
                let delta = if topo_item < topo_area {
                    topo_item - topo_area
                } else if fim_item > fim_area {
                    (fim_item - fim_area).min(topo_item - topo_area)
                } else {
                    0.0
                };
                if delta != 0.0 {
                    let max = (an.content_size().y - an.size().y).max(0.0) * inv;
                    pos.y = (pos.y + delta * inv).clamp(0.0, max);
                    // como na roda: so a area da tela volta pelo `game.scroll`
                    if topo.is_none() && !side.contains(x) {
                        game.scroll = pos.y;
                    }
                }
                break;
            }
            cur = parents.get(x).ok().map(ChildOf::parent);
        }
    }
    for e in &outlined {
        if Some(e) != target {
            commands.entity(e).remove::<Outline>();
        }
    }
    if let Some(e) = target {
        commands
            .entity(e)
            // D3: anel `ACCENT` de 2 px com 2 px de afastamento
            .insert(Outline::new(px(2), px(2), ui::ACCENT()));
    }
}

/// Avanca dias enquanto o automatico esta ligado, ate ~12 ms por quadro.
pub(super) fn advance_days(time: Res<Time>, mut game: ResMut<Game>) {
    // tela 85b: o save que está abrindo anda uma etapa por quadro
    if game.abrindo.is_some() {
        game.abrir_passo();
    }
    advance_frame(&mut game, time.delta_secs(), Duration::from_millis(12));
}

/// Um quadro do avanco automatico (E8): no ritmo das Configuracoes, um dia
/// quando a espera do anterior acaba; no Instantaneo (ou depois de "Ir para o
/// jogo"), dias ate parar ou gastar `budget`. `dt` e o tempo do quadro.
pub(super) fn advance_frame(game: &mut Game, dt: f32, budget: Duration) {
    // frente J: o dia anterior ainda roda na thread
    if game.trabalho.is_some()
        || !game.auto
        || !matches!(game.screen, Screen::Hub | Screen::Table | Screen::Offers)
    {
        return;
    }
    // o avanco que outra tela ligou (novo jogo, posse) tambem mostra o modal
    let pct = game.prefs.ritmo.pct();
    let a = game.advancing.get_or_insert_with(|| Advancing {
        system: true,
        ..default()
    });
    let paced = pct > 0 && !a.rush;
    if paced {
        a.wait -= dt;
        if a.wait > 0.0 {
            return;
        }
    }
    game.dirty = true;
    // frente J: um dia por vez na thread; o resto (resumo, parada, espera do
    // ritmo) vem no `carreira_poll` quando ele volta
    if game.em_thread {
        return game.dia_na_thread(true);
    }
    let start = Instant::now();
    // `fail` (autosave que falhou) desliga o automatico no meio do quadro
    while game.auto && (paced || start.elapsed() < budget) {
        let r = game.step_day();
        if !game.apos_dia_auto(r, paced) {
            break;
        }
    }
}

pub(super) fn play_live(time: Res<Time>, mut game: ResMut<Game>) {
    if game.screen != Screen::Live {
        return;
    }
    let g = &mut *game;
    // a faixa de avisos e a pausa curta do penalti correm mesmo com o jogo parado
    if ao_vivo::tick(g, time.delta_secs()) {
        ao_vivo::kick(g);
        return;
    }
    let l = &mut g.live;
    // a comemoracao do gol segura o relogio (FR-49)
    if l.paused || l.halftime || l.injury.is_some() || l.goal_flash > 0.0 || l.ext.holds() {
        return;
    }
    l.acc += time.delta_secs();
    if l.acc < l.minute_secs() {
        return;
    }
    l.acc = 0.0;
    live_minute(g);
}

/// Um minuto da partida ao vivo e o que ele pede a tela.
pub(super) fn live_minute(g: &mut Game) {
    // o passo decide o penalti pendente (com o batedor da ordem, se ninguem
    // escolheu outro): o modal da pausa curta sai junto
    g.live.ext.penalty = None;
    let Some(c) = g.career.as_mut() else { return };
    let result = c.play_minute();
    match result {
        Ok((live, transition)) => {
            match live {
                Live::Played => {}
                // a disputa espera o "Cobrar" (ou a contagem) da tela 74
                Live::Shootout => {
                    // a disputa toma a tela: a gaveta de trocas fecha (nao ha
                    // troca nos penaltis) e o modal fica por cima de tudo
                    g.live.subs = None;
                    g.live.ext.shootout = Some(ao_vivo::Disputa::default());
                }
                Live::HalfTime => g.live.halftime = true,
                Live::Injury { player } => g.live.injury = Some(player),
                Live::Penalty { player } => {
                    g.live.ext.penalty = Some(ao_vivo::Penalty {
                        pick: player,
                        left: ao_vivo::PENALTY_SECS,
                        hold: false,
                    });
                }
                // a ultima cobranca fechou o dia: o resultado fica no modal
                // da disputa ate "Ver pos-jogo"
                Live::Finished if g.live.ext.shootout.is_some() => {
                    if let Some(d) = &mut g.live.ext.shootout {
                        d.done = Some(transition);
                        d.auto = false;
                    }
                }
                Live::Finished => {
                    g.live.transition = transition;
                    g.note_match_day_trophies();
                    g.go(Screen::PostMatch);
                    return;
                }
            }
            screens::follow_ball(g);
            g.dirty = true;
        }
        Err(e) => g.fail(e),
    }
}

/// Quanto um botao apertado segura o redesenho: um aperto preso (o soltar
/// que caiu fora da janela) nao congela a tela.
const PRESS_HOLD_MAX: f32 = 1.0;

/// Refaz a arvore da UI quando `Game::dirty`; espera enquanto um botao do
/// mouse ou um dedo esta apertado (ate [`PRESS_HOLD_MAX`]).
// sistema do Bevy: cada parametro e um acesso declarado
#[expect(
    clippy::too_many_arguments,
    reason = "sistema do Bevy: cada parametro e um acesso declarado"
)]
pub(super) fn rebuild(
    mut commands: Commands,
    mut game: ResMut<Game>,
    roots: Query<Entity, With<Root>>,
    fonts: Option<ResMut<Fonts>>,
    mut images: ResMut<Assets<Image>>,
    mut clear: ResMut<ClearColor>,
    pointers: Query<&bevy::picking::pointer::PointerPressState>,
    time: Res<Time>,
    mut held: Local<f32>,
) {
    // frente J: sem a carreira (na thread) a tela de agora fica ate ela voltar
    if !game.dirty || game.trabalho.is_some() {
        return;
    }
    // bug 2 de 16/12: o `PointerClick` so sai se a entidade apertada ainda
    // existe ao soltar. Redesenhar entre o apertar e o soltar (um dia do
    // avanco, um minuto ao vivo, o PNG que chegou) trocava o botao por outro
    // igual e o clique sumia. O redesenho espera o soltar.
    let pressed = pointers.iter().any(|p| p.is_any_pressed());
    *held = if pressed {
        *held + time.delta_secs()
    } else {
        0.0
    };
    if pressed && *held < PRESS_HOLD_MAX {
        return;
    }
    let Some(mut fonts) = fonts else { return };
    fonts.imagens.preparar(game.career.as_ref());
    game.dirty = false;
    clear.0 = ui::BG();
    for e in &roots {
        commands.entity(e).despawn();
    }
    commands
        .spawn((
            Root,
            Node {
                // viewport, nao %: a raiz nunca cresce alem da janela
                width: Val::Vw(100.0),
                height: Val::Vh(100.0),
                overflow: Overflow::clip(),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(ui::BG()),
        ))
        .with_children(|p| match &game.career {
            // home_view e o resumo do dia uma vez por redesenho, nao por painel
            Some(c) => c.redesenho(|| screens::build(p, &game, &fonts)),
            None => screens::build(p, &game, &fonts),
        });
    // os PNGs que a tela pediu chegam no proximo redesenho
    if fonts.imagens.carregar(&mut images, game.screen) {
        game.dirty = true;
    }
}

/// Decodifica um PNG do pack (entrada nao confiavel: `None` se estragado).
pub(super) fn decode_png(bytes: &[u8]) -> Option<Image> {
    use bevy::asset::RenderAssetUsages;
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    )
    .ok()
}

// um sistema Bevy: cada parametro e uma consulta disjunta do mundo
#[expect(
    clippy::too_many_arguments,
    reason = "sistema do Bevy: cada parametro e uma consulta disjunta do mundo"
)]
pub(super) fn animate(
    time: Res<Time>,
    real: Res<Time<Real>>,
    mut mexeu: MessageReader<bevy::window::CursorMoved>,
    mut armado: Local<bool>,
    mut game: ResMut<Game>,
    mut ball: Query<&mut Node, (With<Ball>, Without<GoalFlash>)>,
    mut flash: Query<(&mut Node, &mut BackgroundColor), (With<GoalFlash>, Without<Ball>)>,
    mut toast: Query<
        (&mut Node, &bevy::picking::hover::Hovered),
        (With<Toast>, Without<Ball>, Without<GoalFlash>),
    >,
    mut discs: Query<(&Disc, &mut Node), (Without<Toast>, Without<Ball>, Without<GoalFlash>)>,
    mut confetti: Query<
        (&Confetti, &mut Node),
        (
            Without<Disc>,
            Without<Toast>,
            Without<Ball>,
            Without<GoalFlash>,
        ),
    >,
    field: Query<&ComputedNode, With<LiveField>>,
) {
    let dt = time.delta_secs();
    let g = &mut *game;
    // em pe no celular (`64-m-ao-vivo`): os eixos do modelo giram
    let vertical = g.phone;
    let l = &mut g.live;
    let t = time.elapsed_secs();
    let running = !l.paused && !l.halftime && l.injury.is_none();
    if let Some((conceded, left)) = &mut l.kickoff {
        *left -= dt;
        if *left <= 0.0 {
            let c = *conceded;
            l.kickoff = None;
            if let Some(p) = &mut l.pitch {
                p.kickoff(c);
            }
        }
    }
    let pass_every = l.minute_secs() * 0.55;
    if let Some(p) = &mut l.pitch {
        // a folga entre discos e medida no campo desenhado, nos eixos do modelo
        if let Some(n) = field.iter().next() {
            let s = n.size() * n.inverse_scale_factor();
            p.set_view(if vertical { Vec2::new(s.y, s.x) } else { s });
        }
        if running {
            p.tick(dt, t, pass_every.max(0.12));
        }
        for mut n in &mut ball {
            let b = pitch::on_screen(p.ball, vertical);
            n.left = Val::Percent(b.x.clamp(0.5, 99.5));
            n.top = Val::Percent(b.y.clamp(1.0, 99.0));
        }
        for (d, mut n) in &mut discs {
            n.display = if p.gone.contains(&(d.side, d.idx)) {
                Display::None
            } else {
                Display::Flex
            };
            if let Some(v) = p.pos[d.side].get(d.idx) {
                let v = pitch::on_screen(*v, vertical);
                n.left = Val::Percent(v.x);
                n.top = Val::Percent(v.y);
            }
        }
    }
    if l.goal_flash > 0.0 {
        let before = l.goal_flash.ceil();
        l.goal_flash = (l.goal_flash - dt).max(0.0);
        // o modal do gol conta os segundos e some no fim (tela 33)
        if l.goal_flash.ceil() != before {
            g.dirty = true;
        }
    }
    // confete: cada papel cai do topo numa coluna propria, balancando
    let since = screens::GOAL_PAUSE - l.goal_flash;
    for (c, mut n) in &mut confetti {
        let k = c.0 as f32;
        let x = (k * 37.0) % 100.0 + (since * 3.0 + k).sin() * 3.0;
        let y = -8.0 + since * (30.0 + (k * 13.0) % 25.0) - (k * 7.0) % 30.0;
        n.left = Val::Percent(x);
        n.top = Val::Percent(y);
    }
    let reduce = g.prefs.reduce_motion;
    let l = &mut g.live;
    for (mut n, mut bg) in &mut flash {
        // menos movimento: o aviso aparece e some sem esmaecer
        let a = if reduce {
            f32::from(u8::from(l.goal_flash > 0.0))
        } else {
            (l.goal_flash / 0.5).clamp(0.0, 1.0)
        };
        n.display = if a > 0.0 {
            Display::Flex
        } else {
            Display::None
        };
        bg.0 = bg.0.with_alpha(a * 0.85);
    }
    // o toast nao some enquanto o mouse estiver em cima (prancha 40), mas so
    // depois de o mouse se mexer: o ponteiro parado onde o toast nasce (o
    // botao que o disparou fica ali embaixo) prendia o aviso para sempre
    let moveu = mexeu.read().count() > 0;
    *armado = g.toast.is_some() && (*armado || moveu);
    let held = *armado && toast.iter().any(|(_, h)| h.get());
    if let Some((_, left)) = &mut g.toast
        && !held
    {
        // o relogio real: o virtual corta o quadro longo (o avanco de dias
        // trava quadros) em 0,25 s e o aviso durava mais que os 2 s
        *left -= real.delta_secs();
        if *left <= 0.0 {
            g.toast = None;
            g.toast_action = None;
            for (mut n, _) in &mut toast {
                n.display = Display::None;
            }
        }
    }
}

/// Tema "Sistema" (G9, decisao 5): o claro ou o escuro do sistema. O tema do
/// sistema chega no `Window::window_theme` quando a janela nasce (no
/// navegador, o `prefers-color-scheme`) e depois em `WindowThemeChanged`;
/// `os` guarda o ultimo visto, para valer tambem quando o usuario escolhe
/// "Sistema" depois. Sem resposta do sistema, fica o escuro (o padrao).
pub(super) fn follow_system_theme(
    mut ev: MessageReader<bevy::window::WindowThemeChanged>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut os: Local<Option<bevy::window::WindowTheme>>,
    mut game: ResMut<Game>,
) {
    if let Some(t) = ev.read().last() {
        *os = Some(t.theme);
    } else if os.is_none() {
        *os = windows.single().ok().and_then(|w| w.window_theme);
    }
    if !game.prefs.system_theme {
        return;
    }
    let light = *os == Some(bevy::window::WindowTheme::Light);
    if game.prefs.light != light {
        game.prefs.light = light;
        ui::set_light(light);
        game.dirty = true;
    }
}

/// Tamanho de referencia do layout (o do prototipo).
const DESIGN: Vec2 = Vec2::new(1366.0, 800.0);

/// Teto da escala da UI (decisao 2 da secao 5.2, medida em 16/12/2026 com
/// capturas em 1900x1000, 2560x1080 e 1000x620): acima dele a janela maior
/// vira conteudo, nao letra maior.
pub const MAX_SCALE: f32 = 1.10;

/// Largura logica a partir da qual entra o arranjo largo (3 colunas no
/// Inicio, ficha ao lado no Elenco).
pub const WIDE_FROM: f32 = 1600.0;

/// O arranjo da janela: a escala e as faixas de largura logica
/// (celular < 720, compacto < 1240, normal, largo >= 1600).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arranjo {
    pub scale: f32,
    pub phone: bool,
    pub compact: bool,
    pub wide: bool,
}

/// O arranjo de uma janela de `w` x `h` px logicos do sistema. A escala segue
/// o lado que aperta primeiro, nunca abaixo de `MIN_FONT` virar 11 px nem
/// acima de [`MAX_SCALE`]; o resto da largura decide o arranjo.
pub fn arranjo(w: f32, h: f32) -> Arranjo {
    let scale = (w / DESIGN.x)
        .min(h / DESIGN.y)
        .clamp(11.0 / ui::MIN_FONT, MAX_SCALE);
    let logical = w / scale;
    Arranjo {
        scale,
        phone: logical < 720.0,
        compact: logical < 1240.0,
        wide: logical >= WIDE_FROM,
    }
}

/// Aplica o [`arranjo`] da janela: escala da UI e faixas; uma faixa nova
/// remonta a tela.
pub(super) fn fit_ui(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
    mut game: ResMut<Game>,
) {
    let Ok(w) = windows.single() else { return };
    let a = arranjo(w.width(), w.height());
    if (scale.0 - a.scale).abs() > 0.01 {
        scale.0 = a.scale;
        debug!(
            "janela {}x{} (fator {}), escala da UI {:.2}",
            w.width(),
            w.height(),
            w.scale_factor(),
            a.scale
        );
    }
    let wide = screens::wide();
    if game.compact != a.compact || game.phone != a.phone || wide != a.wide {
        game.compact = a.compact;
        game.phone = a.phone;
        game.menu &= a.phone || a.compact;
        screens::PHONE.store(a.phone, std::sync::atomic::Ordering::Relaxed);
        screens::WIDE.store(a.wide, std::sync::atomic::Ordering::Relaxed);
        game.dirty = true;
    }
}

/// No navegador: os saves chegam do IndexedDB depois do primeiro quadro e os
/// arquivos importados chegam depois do seletor.
#[cfg(target_arch = "wasm32")]
pub(super) fn host_plugin(app: &mut App) {
    web::open();
    // teclado virtual do celular (main.js): o apertar arma, o foco abre e fecha
    app.add_observer(
        |press: On<bevy::picking::events::PointerPress>, actions: Query<&Action>| {
            if let Some(campo) = actions
                .get(press.event_target())
                .ok()
                .and_then(teclado::campo_do_toque)
            {
                web::armar_teclado(teclado::modo(campo));
            }
        },
    );
    app.add_systems(Update, sincronizar_teclado.after(type_text));
    app.add_systems(Update, |mut game: ResMut<Game>| {
        let errors = web::take_errors();
        if !errors.is_empty() {
            game.fail(errors.join("; "));
        }
        // a versao nova so entra com o clique no aviso (AD-13)
        if web::take_nova_versao() {
            game.fail(tr!("Versão nova do UaiFoot pronta.").to_owned());
            game.toast_action = Some((tr!("Recarregar"), Action::Recarregar));
        }
        if web::take_ready() {
            game.has_save = career::has_save();
            game.dirty = true;
        }
        let (pngs, picked): (Vec<_>, Vec<_>) = web::take_picked()
            .into_iter()
            .partition(|(n, _)| n.to_lowercase().ends_with(".png"));
        // story 17.1: o PNG vai à imagem que o editor pediu
        for (_, png) in pngs {
            if let Some((clube, tipo)) = game.editor.png_alvo.take() {
                game.png_chegou(clube, tipo, png);
            }
        }
        let (taticas, files) = career::separar_taticas(picked);
        if !taticas.is_empty() {
            game.importar_taticas(taticas);
        }
        if !files.is_empty() {
            let (ok, bad) = career::import_files(files);
            game.imported(ok, bad);
        }
    });
}

/// Abre e fecha o teclado virtual quando o campo focado do jogo muda. Ao
/// soltar o dedo, um toque armado que não focou campo (arrastou para rolar)
/// fecha o teclado que o `touchend` abriu.
#[cfg(target_arch = "wasm32")]
fn sincronizar_teclado(
    game: Res<Game>,
    pointers: Query<&bevy::picking::pointer::PointerPressState>,
    mut antes: Local<Option<Option<Field>>>,
) {
    let campo = game.wizard.focus;
    let solto = !pointers.iter().any(|p| p.is_any_pressed());
    let desarmou = solto && web::desarmar_teclado();
    if *antes != Some(campo) || desarmou {
        *antes = Some(campo);
        web::teclado(campo.map(teclado::modo));
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn host_plugin(_: &mut App) {}

/// Frente J: fora do Ao vivo a janela so atualiza com evento
/// (`WinitSettings::desktop_app`, economia de quadros); no Ao vivo, continua
/// (`game`, o padrao). Enquanto ha o que andar sozinho (avanco, tarefa,
/// aviso com prazo, tela a redesenhar, PNG chegando) pede o proximo quadro.
/// So no desktop e fora do roteiro de playtest, que espera por tempo.
pub(super) fn quadros(
    game: Res<Game>,
    winit: Option<ResMut<bevy::winit::WinitSettings>>,
    mut redraw: MessageWriter<bevy::window::RequestRedraw>,
    roteiro: Local<std::sync::OnceLock<bool>>,
) {
    use bevy::winit::WinitSettings;
    let Some(mut winit) = winit else { return };
    if cfg!(target_arch = "wasm32") || *roteiro.get_or_init(playtest::ativo) {
        return;
    }
    let want = if game.screen == Screen::Live {
        WinitSettings::game()
    } else {
        WinitSettings::desktop_app()
    };
    if winit.focused_mode != want.focused_mode {
        *winit = want;
    }
    let andando = game.dirty
        || game.auto
        || game.ocupado()
        || game.editor.bf_job.is_some()
        || game.toast.is_some();
    // o diálogo nativo (N11) volta numa thread: sem quadro pedido, a escolha
    // só apareceria no próximo evento da janela
    #[cfg(not(target_arch = "wasm32"))]
    let andando = andando || game.dialogo.is_some();
    if andando {
        redraw.write(bevy::window::RequestRedraw);
    }
}

pub(super) fn quit(game: Res<Game>, mut exit: MessageWriter<AppExit>) {
    if game.quit {
        exit.write(AppExit::Success);
    }
}

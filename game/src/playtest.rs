//! Roteiro de playtest: `UAIFOOT_SCRIPT="w:1 k:Enter w:2 s:titulo q"` aperta os
//! mesmos atalhos dos botoes e grava screenshots em `target/shots/`.
//! `k:<tecla>` aperta, `w:<seg>` espera, `s:<nome>` fotografa, `q` sai.
//! `u:<tecla>:<seg>` aperta a tecla a cada 0,3 s ate `seg` segundos.
//! `f` abre a ficha do primeiro jogador do elenco; `x` abre o extrato de uma nota.
//! `r:<L>x<A>` redimensiona a janela no meio do jogo; `b:<texto>` busca (Ctrl+K).
//! `p:<n>` clica no n-esimo jogador da Tatica (titulares primeiro, depois reservas).
//! `o:<col>` clica no titulo da coluna da tabela; `t:<texto>` filtra por nome.
//! `C` abre a ficha do 1o tecnico do ranking; `M:<n>` a da n-esima competicao do clube.
//! `L` liga o modo livre no assistente; `K` assume o 1o clube do modo livre.
//! `F:<n>` poe o foco do teclado no n-esimo botao.
//! `m:<n>` marca o n-esimo do elenco para comparar.
//! `U:<n>` inscreve no n-esimo curso da Carreira; `H` abre a proposta mais barata;
//! `R` abre a confirmação de pedir demissão; `Q:<centavos>` a do empréstimo.
//! `O:<n>` escolhe o n-esimo titular para sair na troca ao vivo.
//! `T:<n>` abre a aba `n` de Contratações; `E:<n>` abre o menu de mercado do
//! n-esimo do elenco.
//! No navegador o roteiro vem do endereco (`index.html#script=w:1+k:Enter`) e
//! `s:` baixa o PNG pelo navegador.
//! `S:<px>` rola a tela ate a altura dada.
//! `menu` abre ou fecha o "Mais" (trilho do compacto e barra do celular).
//! `Y` avanca ate uma competicao do clube acabar e abre o cartao dela.
//! `Z` avanca ate a virada e abre o fim de temporada (frente UP).
//! `A:<salvar|sair|falha|estraga>` salva, sai ao título, simula o autosave
//! que falhou ou estraga o save e tenta abrir (telas 84, 85 e 85b).
//! `V:<Variante>` clica no botão que abre a confirmação dessa variante.
//! `X:<n>` abre ou fecha o painel expansível `n` da tela.
//! `G:<tela>` abre uma tela da UP: `premios`, `rankings`, `salaclube`,
//! `salatecnico`, `chave` (a 1a competicao com mata-mata aberto) ou `campeonato`.
//! `D:<semente>` cria a carreira da semente e vai ao pre-jogo do 1o mata-mata
//! que decide (a 12 vai aos penaltis, `career::semente_da_disputa`); `J`
//! joga a partida aberta ate a disputa (`J:<min>` ate o minuto).
//! `jogo:<semente>` cria a carreira da semente (1a proposta, escalação do
//! auxiliar) e para no 1o pré-jogo; `ate:<lance>` começa a partida e joga até
//! o lance do usuário: `golContraMarcado` (a semente 1 tem) ou `vermelho` (a
//! expulsão, semente 7, que abre a gaveta na aba Substituições); `vaga` leva
//! o titular escolhido na gaveta para a 1a vaga vazia. Frente 14A.
//! `bf:<caminho>[;<países>[;sem]]` importa do Brasfoot pelo Editor (frente VI).
//! `X:<passo>` abre um estado da frente FU3: `colunas` (escolha de colunas),
//! `estaduais` e `outras` (abas de Competições), `pais` (o 1o país das
//! outras) e `mais` (o "⋯" do placar).
//! `I:<semente>` cria a carreira e vai ao pre-jogo do 1o jogo de liga;
//! `aba:<n>` abre a aba `n` do painel do ao vivo compacto e `tabela` a
//! classificacao ao vivo inteira; `G:atalhos` abre a tela 83,
//! `atalho:<id>` aperta o "Trocar" do atalho e `tecla:<K>` a tecla nova.
//! `png:<arquivo>` poe o PNG como escudo e camisa 1 do clube aberto no editor.
//! `grupo` abre o 1o grupo do Feed; `importar`, `pack:<n>`, `comecar` e
//! `virada` levam um pack escolhido no navegador até a virada (frente PQ).

use crate::career::Shown;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::ui::Hotkey;
use crate::{Action, Game};

#[derive(Resource)]
pub struct Script {
    steps: Vec<String>,
    wait: f32,
    repeat: Option<(KeyCode, f32, f32)>,
}

#[cfg(not(target_arch = "wasm32"))]
fn source() -> Option<String> {
    std::env::var("UAIFOOT_SCRIPT").ok()
}

#[cfg(target_arch = "wasm32")]
fn source() -> Option<String> {
    let hash = web_sys::window()?.location().hash().ok()?;
    let s = hash.strip_prefix("#script=")?.replace('+', " ");
    js_sys::decode_uri_component(&s).ok().map(String::from)
}

/// Ha roteiro de playtest nesta execucao.
pub fn ativo() -> bool {
    source().is_some()
}

pub fn plugin(app: &mut App) {
    if let Some(s) = source() {
        app.insert_resource(Script {
            steps: s.split_whitespace().rev().map(str::to_owned).collect(),
            wait: 1.0,
            repeat: None,
        })
        .add_systems(Update, run);
    }
}

fn key(name: &str) -> Option<KeyCode> {
    Some(match name {
        "Enter" => KeyCode::Enter,
        "Space" => KeyCode::Space,
        "Esc" => KeyCode::Escape,
        "Bksp" => KeyCode::Backspace,
        "Tab" => KeyCode::Tab,
        "?" => KeyCode::Slash,
        "1" => KeyCode::Digit1,
        "2" => KeyCode::Digit2,
        "3" => KeyCode::Digit3,
        s if s.len() == 1 => match s.chars().next()? {
            c @ 'A'..='Z' => {
                const K: [KeyCode; 26] = [
                    KeyCode::KeyA,
                    KeyCode::KeyB,
                    KeyCode::KeyC,
                    KeyCode::KeyD,
                    KeyCode::KeyE,
                    KeyCode::KeyF,
                    KeyCode::KeyG,
                    KeyCode::KeyH,
                    KeyCode::KeyI,
                    KeyCode::KeyJ,
                    KeyCode::KeyK,
                    KeyCode::KeyL,
                    KeyCode::KeyM,
                    KeyCode::KeyN,
                    KeyCode::KeyO,
                    KeyCode::KeyP,
                    KeyCode::KeyQ,
                    KeyCode::KeyR,
                    KeyCode::KeyS,
                    KeyCode::KeyT,
                    KeyCode::KeyU,
                    KeyCode::KeyV,
                    KeyCode::KeyW,
                    KeyCode::KeyX,
                    KeyCode::KeyY,
                    KeyCode::KeyZ,
                ];
                K[(c as u8 - b'A') as usize]
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// O teclado de verdade: com uma camada [`crate::screens::Modal`] aberta, so
/// os atalhos dentro dela valem (como `hotkeys`).
fn press(
    code: KeyCode,
    (buttons, parents, modals): (
        &Query<(Entity, &Hotkey, &Action)>,
        &Query<&ChildOf>,
        &Query<(), With<crate::screens::Modal>>,
    ),
    game: &mut Game,
) -> bool {
    let inside = |mut e: Entity| loop {
        if modals.contains(e) {
            return true;
        }
        match parents.get(e) {
            Ok(p) => e = p.parent(),
            Err(_) => return false,
        }
    };
    let open = !modals.is_empty();
    match buttons
        .iter()
        .find(|(e, h, _)| h.0 == code && (!open || inside(*e)))
    {
        Some((_, _, a)) => {
            game.handle(a.clone());
            true
        }
        None => false,
    }
}

fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut script: ResMut<Script>,
    // os botoes com atalho e as camadas modais, para o `press`
    (buttons, parents, modals): (
        Query<(Entity, &Hotkey, &Action)>,
        Query<&ChildOf>,
        Query<(), With<crate::screens::Modal>>,
    ),
    // todos os botões da tela, para o `V`
    todos: Query<&Action>,
    mut game: ResMut<Game>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    let dt = time.delta_secs();
    if let Some((code, left, tick)) = &mut script.repeat {
        *left -= dt;
        *tick -= dt;
        if *tick <= 0.0 {
            *tick = 0.3;
            press(*code, (&buttons, &parents, &modals), &mut game);
        }
        if *left > 0.0 {
            return;
        }
        script.repeat = None;
    }
    script.wait -= dt;
    if script.wait > 0.0 {
        return;
    }
    let Some(step) = script.steps.pop() else {
        return;
    };
    info!("playtest: {step} (tela {:?})", game.screen);
    let (cmd, arg) = step.split_once(':').unwrap_or((step.as_str(), ""));
    match cmd {
        "k" => match key(arg) {
            Some(code) if press(code, (&buttons, &parents, &modals), &mut game) => {}
            _ => warn!(
                "playtest: nenhum botao com a tecla {arg} na tela {:?}",
                game.screen
            ),
        },
        "w" => script.wait = arg.parse().unwrap_or(1.0),
        "menu" => game.handle(Action::Menu),
        "s" => {
            let path = format!("{}/target/shots/{arg}.png", env!("CARGO_MANIFEST_DIR"));
            let _ = std::fs::create_dir_all(format!("{}/target/shots", env!("CARGO_MANIFEST_DIR")));
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            script.wait = 0.4;
        }
        "u" => {
            let (k, secs) = arg.split_once(':').unwrap_or((arg, "5"));
            if let Some(code) = key(k) {
                script.repeat = Some((code, secs.parse().unwrap_or(5.0), 0.0));
            }
        }
        // `f`: abre a ficha do primeiro jogador do elenco (o clique que o roteiro nao faz)
        "f" => {
            let first = game
                .career
                .as_ref()
                .and_then(|c| c.squad().shown())
                .and_then(|v| v.professionals.first().map(|p| p.id));
            if let Some(id) = first {
                game.handle(Action::OpenPlayer(id));
            }
        }
        // `x`: abre o extrato da nota do primeiro jogador que jogou a ultima partida
        "x" => {
            let first = game.career.as_ref().and_then(|c| {
                let r = c.ratings(game.last_match?).shown()?;
                let mine = c.squad().shown()?;
                r.notas
                    .iter()
                    .find(|n| {
                        n.half_stars.is_some()
                            && mine.professionals.iter().any(|p| p.id == n.player_id.0)
                    })
                    .map(|n| n.player_id.0)
            });
            if let Some(id) = first {
                game.handle(Action::Expand(id));
            }
        }
        // `p:<n>`: o clique num jogador da Tatica (escolher ou trocar)
        "p" => {
            let id = game.career.as_ref().and_then(|c| {
                let t = c.tactics().shown()?;
                t.players.get(arg.parse::<usize>().ok()?).map(|p| p.id)
            });
            match id {
                Some(id) => game.handle(Action::TacticPick(id)),
                None => warn!("playtest: jogador {arg} fora da Tatica"),
            }
        }
        "o" => game.handle(Action::Sort(arg.parse().unwrap_or(0))),
        // `L`: liga o modo livre no assistente
        "L" => game.handle(Action::WizLivre(true)),
        // `N`: abre o Novo jogo (o Enter do título muda com packs instalados)
        "N" => game.handle(Action::NewGame),
        // `P:<i>`: escolhe o i-esimo pack instalado no assistente (0 = exemplo)
        "P" => game.handle(Action::WizPack(arg.parse().unwrap_or(0))),
        // `W:<n>`: paises em lote no assistente (0 todos, 1 limpar, 2 o meu)
        "W" => game.handle(Action::WizPaises(arg.parse().unwrap_or(0))),
        // `K:<id>`: modo livre, assume o primeiro clube da lista
        "K" => {
            let id = game
                .career
                .as_ref()
                .and_then(|c| c.offers().free_clubs.first().map(|x| x.club.id));
            if let Some(id) = id {
                game.handle(Action::ChooseClub(id));
            }
        }
        // `F:<n>`: poe o foco do teclado no n-esimo botao (o Tab do roteiro)
        "F" => game.focus = arg.parse().ok(),
        // `R`: abre a confirmação 71 (pedir demissão)
        "R" => game.handle(Action::Confirmar(Some(crate::screens::Confirmar::Demissao))),
        // `Q:<centavos>`: abre a confirmação 72 (empréstimo desse valor)
        "Q" => game.handle(Action::Confirmar(Some(
            crate::screens::Confirmar::Emprestimo {
                valor: arg.parse().unwrap_or(10_000_000),
            },
        ))),
        // `H`: abre a proposta (G11) do atleta de outro clube com o menor
        // pedido acima de zero, para a captura da tela 41
        "H" => {
            let id = game.career.as_ref().and_then(|c| {
                use uaifoot_core::mercado::ofertas::pedido_do_clube;
                let w = &c.session.sim_state().world;
                let meu = c.my_club()?;
                w.mercado
                    .contratos
                    .iter()
                    .filter(|(_, k)| k.clube != meu && k.emprestimo.is_none())
                    .map(|(&j, _)| (pedido_do_clube(w, j), j))
                    .filter(|(v, _)| v.0 > 0)
                    .min()
                    .map(|(_, j)| j.0)
            });
            if let Some(id) = id {
                game.handle(Action::Um(crate::um::Acao::PropostaAbrir(id)));
            }
        }
        // `U:<n>`: inscreve no n-esimo curso da Carreira (frente UM)
        "U" => {
            let curso = game.career.as_ref().and_then(|c| {
                c.cursos()
                    .cursos
                    .get(arg.parse::<usize>().ok()?)
                    .map(|k| k.curso)
            });
            if let Some(k) = curso {
                game.handle(Action::Um(crate::um::Acao::Curso(k)));
            }
        }
        // `m:<n>`: marca o n-esimo profissional do elenco para comparar
        "m" => {
            let id = game.career.as_ref().and_then(|c| {
                let v = c.squad().shown()?;
                v.professionals
                    .get(arg.parse::<usize>().ok()?)
                    .map(|p| p.id)
            });
            if let Some(id) = id {
                game.handle(Action::Compare(id));
            }
        }
        // `O:<n>`: na troca ao vivo, escolhe o n-esimo titular para sair
        "O" => {
            let id = game.career.as_ref().and_then(|c| {
                let t = c.live().shown().flatten()?.user_team?;
                let on: Vec<u32> = t
                    .players
                    .iter()
                    .filter(|p| p.player.slot.is_some())
                    .map(|p| p.player.id)
                    .collect();
                on.get(arg.parse::<usize>().ok()?).copied()
            });
            if let Some(id) = id {
                game.handle(Action::PickOut(id));
            }
        }
        "C" => {
            let id = game
                .career
                .as_ref()
                .and_then(|c| c.coaches().first().map(|r| r.id));
            if let Some(id) = id {
                game.handle(Action::OpenCoach(id));
            }
        }
        "M" => {
            let id = game.career.as_ref().and_then(|c| {
                let t = c.my_tables();
                c.competition_id(&t.get(arg.parse::<usize>().unwrap_or(0))?.0)
            });
            if let Some(id) = id {
                game.handle(Action::OpenCompetition(id));
            }
        }
        // `Y`: avanca (fechando as partidas sem assistir) ate uma competicao do
        // clube acabar e abre o cartao dela (frente C1)
        "Y" => {
            let mut achou = Vec::new();
            if let Some(c) = game.career.as_mut() {
                for _ in 0..400 {
                    let day = c.today();
                    match c.advance_day() {
                        Ok(crate::career::Stop::PreMatch) => {
                            let _ = c.finish_match();
                        }
                        Ok(crate::career::Stop::Blocked) => {
                            for i in c.blocking() {
                                if let Some(a) = i.actions.iter().find(|a| a.is_default) {
                                    let _ = c.respond(i.item_id, a.action_id);
                                }
                            }
                        }
                        Ok(crate::career::Stop::SeasonEnd) | Err(_) => break,
                        Ok(_) => {}
                    }
                    if c.today() != day {
                        achou = c.competition_ends(day);
                        achou.retain(|e| e.mine);
                        if !achou.is_empty() {
                            break;
                        }
                    }
                }
            }
            game.trophies = achou;
            game.dirty = true;
        }
        // `Z`: como o `Y`, mas ate a virada; abre o fim de temporada
        "Z" => {
            if let Some(c) = game.career.as_mut() {
                for _ in 0..800 {
                    match c.advance_day() {
                        Ok(crate::career::Stop::PreMatch) => {
                            let _ = c.finish_match();
                        }
                        Ok(crate::career::Stop::Blocked) => {
                            for i in c.blocking() {
                                if let Some(a) = i.actions.iter().find(|a| a.is_default) {
                                    let _ = c.respond(i.item_id, a.action_id);
                                }
                            }
                        }
                        Ok(crate::career::Stop::SeasonEnd) | Err(_) => break,
                        Ok(_) => {}
                    }
                }
            }
            game.advancing = None;
            game.handle(Action::Go(crate::Screen::SeasonEnd));
        }
        // `X:<n>`: abre ou fecha o `Game::expanded` `n` (ex.: 3101, o seletor
        // de competição dos Prêmios); com texto, cai no `X:` da FU3 abaixo
        "X" if arg.bytes().all(|b| b.is_ascii_digit()) => {
            if let Ok(n) = arg.parse() {
                game.handle(Action::Expand(n));
            }
        }
        // `A:<o quê>` (frente FU2): `salvar`, `sair` (ao título), `falha` (o
        // aviso de autosave que falhou, tela 85), `estraga` (salva duas vezes,
        // estraga o principal e tenta abrir: telas 85b e 84)
        // frente FE: o PNG `arg` como escudo e camisa 1 do clube aberto no
        // editor (o pack de exemplo não traz imagens)
        "png" => {
            use uaifoot_engine::ImagemPack;
            let id = game.editor.ed.as_ref().and_then(|ed| {
                game.editor
                    .sel
                    .clone()
                    .or_else(|| ed.clubes("", 0, 1).itens.first().map(|c| c.id.clone()))
            });
            match (id, std::fs::read(arg)) {
                (Some(id), Ok(png)) => {
                    game.png_chegou(id.clone(), ImagemPack::Escudo, png.clone());
                    game.png_chegou(id, ImagemPack::Camisa(1), png);
                }
                _ => warn!("playtest: sem editor aberto ou sem o PNG {arg}"),
            }
            game.dirty = true;
        }
        // `bf:<caminho>[;<países>[;sem]]` (frente VI): "Importar do Brasfoot"
        // no Editor com a base ou o `.uaipack` do caminho; países vazios =
        // todos, `sem` = sem escudos e camisas
        #[cfg(not(target_arch = "wasm32"))]
        "bf" => {
            use crate::editor::Ed;
            let mut partes = arg.split(';');
            game.handle(Action::Ed(Ed::Start));
            game.editor.bf_dir = partes.next().unwrap_or_default().to_owned();
            if let Some(p) = partes.next() {
                game.editor.bf_paises = Some(p.to_owned());
            }
            game.editor.bf_sem_imagens = partes.next() == Some("sem");
            game.handle(Action::Ed(Ed::BfImport));
        }
        "A" => {
            match arg {
                "salvar" => game.handle(Action::Save),
                "sair" => game.handle(Action::AskExit),
                "falha" => {
                    game.autosave_falhou = Some("No space left on device (os error 28)".into())
                }
                "estraga" => {
                    // direto na carreira: o `handle` ignora tudo enquanto
                    // a carreira está na thread (frente J)
                    let Some(c) = game.career.as_mut() else {
                        warn!("playtest: sem carreira para estragar");
                        return;
                    };
                    // duas gravações: a segunda deixa a primeira na `.bak`
                    let ok = c.save().and_then(|()| c.save());
                    let slot = c.slot.clone();
                    if let Err(e) = ok {
                        warn!("playtest: não salvou: {e}");
                    }
                    let _ = crate::career::gravar_arquivo(&format!("{slot}.uaifoot"), b"lixo");
                    game.career = None;
                    game.handle(Action::LoadSave(slot));
                }
                _ => {}
            }
            game.dirty = true;
        }
        // `V:<Variante>`: clica no 1o botão da tela que abre a confirmação
        // `Confirmar::<Variante>` (ex.: `V:Renovar`, `V:Obra`), frente FU2
        "V" => {
            let alvo = format!("Confirmar(Some({arg}");
            let achado = todos
                .iter()
                .find(|a| format!("{a:?}").starts_with(&alvo))
                .cloned();
            match achado {
                Some(a) => game.handle(a),
                None => warn!("playtest: nenhum botão {alvo} na tela {:?}", game.screen),
            }
        }
        // frente PQ, medida da web com pack real: `importar` abre o seletor
        // de saves e packs (o navegador automatizado escolhe o arquivo);
        // `pack:<n>` abre o Novo jogo com o n-esimo pack instalado;
        // `comecar` cria a carreira com o que o assistente tem; `virada`
        // aceita a 1a proposta e simula ate o fim da temporada
        "importar" => game.handle(Action::ImportSaves),
        "pack" => {
            if game.screen != crate::Screen::NewGame {
                game.handle(Action::NewGame);
            }
            game.handle(Action::WizPack(arg.parse().unwrap_or(1)));
        }
        "comecar" => {
            game.wizard.name = "Medida web".into();
            game.wizard.seed = "5".into();
            let w = &game.wizard;
            info!("playtest: pack escolhido {:?}", w.packs.get(w.pack_idx));
            game.handle(Action::StartCareer);
        }
        "virada" => {
            if let Some(c) = game.career.as_mut() {
                for _ in 0..800 {
                    match c.advance_day() {
                        Ok(crate::career::Stop::Offers) => {
                            if let Some(o) = c.offers().offers.first() {
                                let _ = c.accept_offer(o.item_id);
                            }
                        }
                        Ok(crate::career::Stop::PreMatch) => {
                            let _ = c.finish_match();
                        }
                        Ok(crate::career::Stop::Blocked) => {
                            for i in c.blocking() {
                                if let Some(a) = i.actions.iter().find(|a| a.is_default) {
                                    let _ = c.respond(i.item_id, a.action_id);
                                }
                            }
                        }
                        Ok(crate::career::Stop::SeasonEnd) => break,
                        Err(e) => {
                            warn!("playtest: virada parou: {e}");
                            break;
                        }
                        Ok(_) => {}
                    }
                }
                let clube = c.home().club.map(|k| k.name).unwrap_or_default();
                info!("playtest: virada em {} com {clube}", c.date());
            }
            game.go(crate::Screen::SeasonEnd);
        }
        // `grupo`: abre o 1o grupo do Feed (frente PQ)
        "grupo" => match todos.iter().find(|a| matches!(a, Action::FeedGrupo(..))) {
            Some(a) => game.handle(a.clone()),
            None => warn!("playtest: nenhum grupo no Feed"),
        },
        "G" => {
            use crate::Screen as S;
            game.advancing = None;
            let c = game.career.as_ref();
            let clube = c.and_then(|c| c.my_club()).map(|k| k.0);
            let tecnico = c.and_then(|c| c.my_coach());
            let chave = c.and_then(|c| {
                let w = &c.session.sim_state().world;
                w.chaves.keys().next().map(|f| f.competicao.0)
            });
            match arg {
                "premios" => game.handle(Action::Up(crate::up::Up::AbrirPremios(None))),
                "rankings" => game.handle(Action::Go(S::Rankings)),
                // tela 83 (14B)
                "atalhos" => game.handle(Action::Go(S::Atalhos)),
                "campeonato" => game.handle(Action::Go(S::Table)),
                "salaclube" => {
                    if let Some(id) = clube {
                        game.handle(Action::OpenClub(id));
                        game.handle(Action::Go(S::ClubTrophies));
                    }
                }
                "salatecnico" => {
                    if let Some(id) = tecnico {
                        game.handle(Action::OpenCoach(id));
                        game.handle(Action::Go(S::CoachTrophies));
                    }
                }
                "chave" => {
                    if let Some(id) = chave {
                        game.handle(Action::OpenCompetition(id));
                    }
                }
                _ => {}
            }
        }
        "T" => game.handle(Action::MktTab(arg.parse().unwrap_or(0))),
        "E" => {
            let id = game.career.as_ref().and_then(|c| {
                let v = c.squad().shown()?;
                v.professionals
                    .get(arg.parse::<usize>().ok()?)
                    .map(|p| p.id)
            });
            if let Some(id) = id {
                game.handle(Action::Expand(id));
            }
        }
        "t" => {
            game.filter = arg.replace('_', " ");
            game.dirty = true;
        }
        // `b:<texto>`: abre a busca global (Ctrl+K) ja com o texto
        "b" => {
            game.handle(Action::Search);
            game.search = Some(arg.replace('_', " "));
        }
        // `B`: abre o primeiro resultado da busca (o Enter do campo)
        "B" => game.handle(Action::SearchPick(0)),
        // `r:LxA`: redimensiona a janela no meio do jogo (adaptacao em tempo real)
        "r" => {
            let size = arg
                .split_once('x')
                .and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?)));
            match (size, windows.single_mut()) {
                (Some((w, h)), Ok(mut win)) => win.resolution.set(w, h),
                _ => warn!("playtest: tamanho invalido {arg}"),
            }
            script.wait = 0.5;
        }
        // `S:<px>`: rola a tela (a roda do mouse que o roteiro nao gira)
        "S" => {
            game.scroll = arg.parse().unwrap_or(0.0);
            game.dirty = true;
        }
        // `D:<semente>`: carreira nova pela semente (a 1a proposta) e avanco
        // ate o pre-jogo de um mata-mata que decide (a semente 12 vai aos
        // penaltis, `career::sonda_disputa`)
        "D" => {
            let seed = arg.parse().unwrap_or(12);
            match crate::career::Career::new(seed, "Roteiro G") {
                Ok(mut c) => {
                    if !c.ate_o_mata_mata().unwrap_or(false) {
                        warn!("playtest: sem mata-mata na temporada");
                    }
                    game.career = Some(c);
                    game.go(crate::Screen::PreMatch);
                }
                Err(e) => warn!("playtest: {e}"),
            }
        }
        // `I:<semente>`: carreira nova pela semente (a 1a proposta) e avanco
        // ate o pre-jogo do 1o jogo de liga (com classificacao ao vivo)
        "I" => {
            let seed = arg.parse().unwrap_or(7);
            match crate::career::Career::new(seed, "Roteiro N") {
                Ok(mut c) => {
                    ate_jogo_de_liga(&mut c);
                    game.career = Some(c);
                    game.go(crate::Screen::PreMatch);
                }
                Err(e) => warn!("playtest: {e}"),
            }
        }
        // `aba:<n>`: abre a aba `n` do painel do ao vivo compacto (0 lances,
        // 1 jogos agora, 2 classificacao, 3 estatisticas)
        "aba" => {
            if let Ok(n) = arg.parse() {
                game.handle(Action::Ao(crate::ao_vivo::Edit::Panel(n)));
            }
        }
        // `atalho:<id>`: "Trocar" do atalho na tela 83; `tecla:<K>` aperta
        // a tecla que a captura espera (14B)
        "atalho" => {
            if let Some(d) = crate::atalhos::def_de(arg) {
                game.handle(Action::Atalho(crate::atalhos::Acao::Trocar(d.id)));
            }
        }
        "tecla" => match key(arg) {
            Some(k) => game.atalho_tecla(k),
            None => warn!("playtest: tecla {arg} desconhecida"),
        },
        // `tabela`: abre ou fecha a classificacao ao vivo inteira (14B)
        "tabela" => game.handle(Action::Ao(crate::ao_vivo::Edit::Tabela)),
        // `J`: joga a partida aberta minuto a minuto, sem esperar o relogio,
        // ate a disputa de penaltis (ou o fim): prelecao "Elogiar" no
        // intervalo, como a sonda `career::sonda_disputa`
        "J" => {
            let g = &mut *game;
            // `J:<min>` para no minuto dado
            let ate: Option<u8> = arg.parse().ok();
            g.live.paused = false;
            for _ in 0..400 {
                if g.screen != crate::Screen::Live || g.live.ext.shootout.is_some() {
                    break;
                }
                let minuto = g
                    .career
                    .as_ref()
                    .and_then(|c| c.live().shown().flatten())
                    .map(|m| m.user_match.minute);
                if ate.is_some() && minuto >= ate {
                    g.live.paused = true;
                    break;
                }
                if g.live.halftime {
                    if let Some(c) = g.career.as_mut() {
                        let _ = c.team_talk(uaifoot_engine::Prelecao::Elogiar);
                    }
                    g.live.halftime = false;
                }
                g.live.goal_flash = 0.0;
                g.live.ext.red = None;
                if g.live.ext.penalty.is_some() {
                    crate::ao_vivo::kick(g);
                } else {
                    crate::live_minute(g);
                }
            }
            g.dirty = true;
        }
        "X" => {
            use crate::fu3::Acao;
            match arg {
                "colunas" => game.handle(Action::Fu3(Acao::Colunas)),
                "estaduais" => game.handle(Action::CompTab(usize::MAX - 1)),
                "outras" => game.handle(Action::CompTab(usize::MAX)),
                "pais" => {
                    let pais = game.career.as_ref().and_then(|c| {
                        let mut v: Vec<_> = c
                            .world_competitions()
                            .into_iter()
                            .filter(|x| !x.continental)
                            .filter_map(|x| x.pais)
                            .collect();
                        v.sort();
                        v.into_iter().next()
                    });
                    if let Some(p) = pais {
                        game.handle(Action::Fu3(Acao::Pais(p)));
                    }
                }
                "mais" => game.handle(Action::Ao(crate::ao_vivo::Edit::Mais)),
                _ => warn!("playtest: X:{arg} desconhecido"),
            }
        }
        "jogo" => match carreira_ate_o_jogo(arg.parse().unwrap_or(1)) {
            Ok(c) => {
                game.career = Some(c);
                game.go(crate::Screen::PreMatch);
            }
            Err(e) => warn!("playtest: {e}"),
        },
        "ate" => {
            if !jogar_ate(&mut game, arg) {
                warn!("playtest: a partida acabou sem {arg}");
            }
            if arg == "vermelho" {
                game.handle(Action::Ao(crate::ao_vivo::Edit::OpenTactic));
                game.handle(Action::Ao(crate::ao_vivo::Edit::Tab(0)));
            }
            game.dirty = true;
        }
        // `vaga`: o titular escolhido na gaveta vai para a 1a vaga vazia
        "vaga" => {
            let out = game.live.subs.flatten();
            let cell = game.career.as_ref().and_then(|c| {
                c.live()
                    .shown()
                    .flatten()?
                    .user_team?
                    .empty_cells
                    .first()
                    .copied()
            });
            if let (Some(o), Some(c)) = (out, cell) {
                game.handle(Action::Ao(crate::ao_vivo::Edit::OcuparVaga(
                    o, c.col, c.row,
                )));
            }
        }
        "q" => game.quit = true,
        _ => warn!("playtest: passo desconhecido {step}"),
    }
}

/// Frente 14A, passo `jogo:<semente>`: carreira nova (a 1a proposta, a
/// escalação do auxiliar) parada no 1o pré-jogo.
pub(crate) fn carreira_ate_o_jogo(seed: u64) -> crate::career::Res<crate::career::Career> {
    use crate::career::Stop;
    let mut c = crate::career::Career::new(seed, "Roteiro 14A")?;
    for _ in 0..200 {
        match c.advance_day()? {
            Stop::Offers => {
                let id = c.offers().offers[0].item_id;
                c.accept_offer(id)?;
            }
            Stop::PreMatch => {
                c.command(uaifoot_engine::dto::UserCommandDto::AplicarEscalacaoAutomatica)?;
                return Ok(c);
            }
            Stop::Blocked => {
                for i in c.blocking() {
                    c.respond(i.item_id, 0)?;
                }
            }
            _ => {}
        }
    }
    Err("sem jogo em 200 dias".into())
}

/// Frente 14A, passo `ate:<lance>`: começa a partida do pré-jogo e joga minuto
/// a minuto até o lance na partida do usuário: `golContraMarcado` ou
/// `vermelho` (a expulsão do usuário, com o modal aberto). `false` se a
/// partida acabou antes.
pub(crate) fn jogar_ate(g: &mut Game, lance: &str) -> bool {
    if g.screen == crate::Screen::PreMatch {
        g.handle(Action::StartMatch);
    }
    g.live.paused = false;
    for _ in 0..400 {
        if g.screen != crate::Screen::Live {
            return false;
        }
        let achou = if lance == "vermelho" {
            g.live.ext.red.is_some()
        } else {
            g.career
                .as_ref()
                .and_then(|c| c.live().shown().flatten())
                .is_some_and(|m| m.events.iter().any(|e| e.kind == lance))
        };
        if achou {
            g.live.paused = true;
            return true;
        }
        if g.live.halftime {
            if let Some(c) = g.career.as_mut() {
                let _ = c.team_talk(uaifoot_engine::Prelecao::Elogiar);
            }
            g.live.halftime = false;
        }
        g.live.goal_flash = 0.0;
        g.live.injury = None;
        if g.live.ext.penalty.is_some() {
            crate::ao_vivo::kick(g);
        } else {
            crate::live_minute(g);
        }
    }
    false
}

/// Passo `I`: avanca a carreira ate o pre-jogo de um jogo de liga (sem
/// mata-mata), simulando os de copa e respondendo as pendencias no padrao.
fn ate_jogo_de_liga(c: &mut crate::career::Career) {
    use crate::career::Stop;
    for _ in 0..500 {
        match c.advance_day() {
            Ok(Stop::Offers) => {
                let id = c.offers().offers[0].item_id;
                let _ = c.accept_offer(id);
            }
            Ok(Stop::PreMatch) => {
                let copa = c.live().shown().flatten().and_then(|m| m.knockout);
                if copa.is_none() {
                    return;
                }
                let _ = c.finish_match();
            }
            Ok(Stop::Blocked) => {
                for i in c.blocking() {
                    let _ = c.respond(i.item_id, 0);
                }
            }
            Ok(Stop::SeasonEnd | Stop::Dismissal) | Err(_) => return,
            Ok(_) => {}
        }
    }
}

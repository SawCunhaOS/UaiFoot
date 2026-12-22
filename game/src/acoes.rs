//! As acoes do jogador sobre o [`Game`]: o `impl Game` com o tratamento de
//! cada [`Action`] (navegar entre telas, assistente, avancar, partida ao
//! vivo, mercado, saves) e o estado que cada tela le ao ser reconstruida.

use super::*;

impl Game {
    /// O jogo na tela de titulo, com as preferencias do aparelho.
    pub(crate) fn new() -> Self {
        // Story 8.1: as escolhas das tabelas da sessao passada
        let tabelas = career::Tabelas::load();
        // tela 83: as teclas trocadas pelo jogador valem desde o titulo
        atalhos::carregar();
        Self {
            career: None,
            screen: Screen::Title,
            dirty: true,
            auto: false,
            live: LiveState::new(1),
            toast: None,
            sfx: Vec::new(),
            toast_erro: false,
            quit: false,
            has_save: career::has_save(),
            wizard: Wizard::new(),
            cal_offset: 0,
            scroll: 0.0,
            squad_filter: 0,
            squad_youth: false,
            mkt_tab: 0,
            mkt: tabelas.mercado.clone(),
            tabelas,
            fu3: Default::default(),
            atalhos: Default::default(),
            editor: Default::default(),
            up: Default::default(),
            trophies: Vec::new(),
            trabalho: None,
            #[cfg(not(target_arch = "wasm32"))]
            dialogo: None,
            em_thread: cfg!(not(target_arch = "wasm32")),
            last_match: None,
            confirm: None,
            compact: false,
            phone: false,
            menu: false,
            // G13: a Caixa abre em "Pendentes" (tela 04)
            inbox_tab: 1,
            inbox_sel: None,
            confirmar: None,
            bak: None,
            autosave_falhou: None,
            abrindo: None,
            drawer: None,
            help: false,
            cal_day: 0,
            comp_tab: 0,
            expanded: None,
            confirm_delete: None,
            callup: None,
            feed: FeedFiltro::default(),
            feed_abertos: Default::default(),
            club: None,
            club_division: Some(1),
            saves_filtro: 0,
            escolha_pick: None,
            escolha_limite: ESCOLHA_PAGINA,
            club_country: None,
            search: None,
            tactic_pick: None,
            tactic_menu: false,
            tactic_tab: 0,
            sort: None,
            filter: String::new(),
            coach: None,
            competition: None,
            history: Vec::new(),
            advancing: None,
            toast_action: None,
            compare: Vec::new(),
            compare_open: false,
            pontos: [0; 7],
            um: um::Estado::default(),
            peneira: Vec::new(),
            focus: None,
            key_eaten: false,
            foco_modal: false,
            prefs: {
                let p = career::Prefs::load();
                ui::set_light(p.light);
                ui::set_font_pct(p.font_pct);
                i18n::set_lang(p.lang);
                p
            },
        }
    }

    /// Vai para a tela `s`: fecha gaveta, menu e foco; numa tela nova a
    /// rolagem, a ordenacao e o filtro voltam ao comeco.
    pub fn go(&mut self, s: Screen) {
        self.drawer = None;
        self.focus = None;
        self.menu = false;
        if self.screen != s {
            self.tactic_pick = None;
            // Story 8.1: a ordem e o filtro ficam guardados por tela e voltam
            // quando ela abre de novo, nesta sessao e na proxima
            self.guardar_ao_sair();
            let t = if fu3::guarda(s) {
                self.tabelas.de(&fu3::chave(s))
            } else {
                Default::default()
            };
            self.sort = t.sort;
            self.filter = t.filtro;
            self.fu3.colunas = false;
            if self.wizard.focus == Some(Field::Filter) {
                self.wizard.focus = None;
            }
            self.scroll = 0.0;
            self.cal_offset = 0;
            self.cal_day = 0;
            self.escolha_limite = ESCOLHA_PAGINA;
        }
        self.screen = s;
        self.dirty = true;
    }

    /// Erro: fica [`TOAST_ERRO_SECS`] na tela, ou ate a proxima acao do
    /// jogador, o que vier antes.
    pub(crate) fn fail(&mut self, e: String) {
        self.som(audio::Sfx::Erro);
        self.toast_action = None;
        self.auto = false;
        self.advancing = None;
        self.toast = Some((e, crate::TOAST_ERRO_SECS));
        self.toast_erro = true;
        self.dirty = true;
    }

    /// Ha um erro no canto da tela.
    pub(crate) fn erro_na_tela(&self) -> bool {
        self.toast.is_some() && self.toast_erro
    }

    /// Ha um aviso de sucesso no canto da tela (a acao deu certo).
    pub(crate) fn sucesso_na_tela(&self) -> bool {
        self.toast.is_some() && !self.toast_erro
    }

    pub(crate) fn imported(&mut self, ok: Vec<String>, bad: Vec<String>) {
        match (ok.is_empty(), bad.is_empty()) {
            (true, true) => {
                self.ok(tr!("Nada para importar."));
            }
            (_, true) => self.ok(trf!("Importado(s): {}", ok.join(", "))),
            _ => self.fail(trf!(
                "Importado(s): {}. Recusado(s): {}",
                if ok.is_empty() {
                    "nenhum".into()
                } else {
                    ok.join(", ")
                },
                bad.join("; ")
            )),
        }
        self.has_save = career::has_save();
        self.editor.packs = career::installed_packs();
        self.wizard.packs = career::installed_packs();
        self.dirty = true;
    }

    /// Para onde ir quando nada pede atencao.
    /// Começa a abrir o save do `slot` (tela 85b): o modal aparece neste
    /// quadro e [`Self::abrir_passo`] faz uma etapa por quadro.
    fn abrir_save(&mut self, slot: String) {
        let info = career::list_saves()
            .into_iter()
            .find(|s| s.slot == slot)
            .unwrap_or_default();
        self.abrindo = Some(crate::Abrindo {
            slot,
            etapa: 0,
            bytes: None,
            info,
        });
    }

    /// Uma etapa da abertura do save (tela 85b): lê os bytes, depois monta o
    /// mundo. Estragado, lê a cópia `.bak` e pergunta na tela 85 em vez de
    /// abrir a cópia calado (FR-20).
    pub fn abrir_passo(&mut self) {
        let Some(ab) = &mut self.abrindo else {
            return;
        };
        self.dirty = true;
        let r = match ab.etapa {
            // o quadro do modal parado, antes do trabalho pesado
            0 => {
                ab.etapa = 1;
                return;
            }
            1 => match career::ler_save(&ab.slot) {
                Ok(b) => {
                    ab.bytes = Some(b);
                    ab.etapa = 2;
                    return;
                }
                Err(e) => Err(e),
            },
            _ => Career::de_bytes(&ab.slot, ab.bytes.as_deref().unwrap_or_default()),
        };
        let Some(ab) = self.abrindo.take() else {
            return;
        };
        match r {
            Ok(c) => {
                self.career = Some(c);
                self.auto = false;
                let s = self.rest_screen();
                self.go(s);
            }
            Err(motivo) => match Career::load_bak(&ab.slot) {
                Ok(b) => {
                    self.bak = Some(Box::new(b));
                    self.confirmar = Some(screens::Confirmar::AbrirBak {
                        slot: ab.slot,
                        motivo,
                    });
                }
                Err(_) => self.fail(trf!("Não deu para abrir o save: {}", motivo)),
            },
        }
    }

    fn rest_screen(&self) -> Screen {
        match &self.career {
            Some(c) if c.my_club().is_none() => Screen::Offers,
            Some(_) => Screen::Hub,
            None => Screen::Title,
        }
    }

    /// Aviso curto de que a acao deu certo.
    /// Frente E9b: roda `f` (ler o pack, criar a carreira: ~2 s com os packs
    /// full) numa thread, com o aviso `msg` enquanto espera; a tela segue
    /// viva. Uma tarefa por vez: o clique durante outra e ignorado. No wasm
    /// roda aqui mesmo (sem threads, AD-10).
    fn wiz_start(
        &mut self,
        msg: &str,
        f: impl FnOnce() -> Result<WizFeito, String> + Send + 'static,
    ) {
        if self.wizard.job.is_some() {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.wizard.job = Some(std::thread::spawn(f));
            self.ok(msg);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = msg;
            self.wiz_done(f());
        }
    }

    /// Confere a tarefa do assistente a cada quadro e aplica o resultado.
    pub fn wiz_poll(&mut self) {
        if !self.wizard.job.as_ref().is_some_and(|j| j.is_finished()) {
            return;
        }
        let Some(job) = self.wizard.job.take() else {
            return;
        };
        let r = job
            .join()
            .unwrap_or_else(|_| Err(tr!("a tarefa parou sem resposta").to_owned()));
        self.wiz_done(r);
    }

    fn wiz_done(&mut self, r: Result<WizFeito, String>) {
        match r {
            Ok(WizFeito::Pack(i, name, info, pack)) => {
                self.wizard.pack_idx = i;
                self.wizard.apply_pack(name, info, pack);
                // o "Carregando…" sai assim que o pack chega
                self.toast = None;
                self.dirty = true;
                // o "Novo jogo" do titulo abre o assistente com o pack lido
                if self.screen == Screen::Title {
                    self.go(Screen::NewGame);
                }
            }
            Ok(WizFeito::Carreira(mut c)) => {
                let livre = self.wizard.livre;
                // a carreira segue mesmo se o save da criacao falhar: a tela
                // 84 avisa, como no autosave dos dias
                self.autosave_falhou = c.autosave_err.take();
                self.career = Some(*c);
                self.wizard.focus = None;
                // o assistente seguinte (NewGame) le o pack de novo
                self.wizard.pack = None;
                self.wizard.validado = None;
                self.toast = None;
                // as propostas chegam com o primeiro dia; no livre,
                // a escolha e no dia zero
                self.auto = !livre;
                self.go(Screen::Offers);
            }
            Err(e) => self.fail(e),
        }
    }

    /// Frente J: roda `f` com a carreira numa thread (um dia de avanco com o
    /// autosave, o save: centenas de ms com o pack full); a janela segue
    /// viva e o resultado chega pelo [`Self::carreira_poll`]. Uma por vez.
    /// Sem `em_thread` (wasm, testes) roda aqui mesmo.
    fn carreira_start(&mut self, f: impl FnOnce(&mut Career) -> Feito + Send + 'static) {
        if self.trabalho.is_some() {
            return;
        }
        let Some(mut c) = self.career.take() else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        if self.em_thread {
            self.trabalho = Some(std::thread::spawn(move || {
                let feito = f(&mut c);
                (Box::new(c), feito)
            }));
            return;
        }
        let feito = f(&mut c);
        self.career = Some(c);
        self.carreira_done(feito);
    }

    /// N11 da 14D: abre o diálogo nativo (`f`) numa thread; o `rfd` síncrono
    /// no thread principal segurava o quadro e, no Linux com o portal XDG, a
    /// janela ficava "sem resposta". Sem `em_thread` (testes) roda aqui.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn abrir_dialogo(&mut self, f: impl FnOnce() -> career::Escolha + Send + 'static) {
        // um diálogo por vez: o segundo clique enquanto o primeiro está
        // aberto não abre outro
        if self.dialogo.is_some() {
            return;
        }
        if self.em_thread {
            self.dialogo = Some(std::thread::spawn(f));
        } else {
            self.escolhido(f());
        }
    }

    /// Confere o diálogo nativo a cada quadro e segue o fluxo com a escolha.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn dialogo_poll(&mut self) {
        if !self.dialogo.as_ref().is_some_and(|j| j.is_finished()) {
            return;
        }
        let Some(job) = self.dialogo.take() else {
            return;
        };
        self.dirty = true;
        match job.join() {
            Ok(e) => self.escolhido(e),
            Err(_) => self.fail(tr!("o diálogo de arquivos fechou sem resposta").to_owned()),
        }
    }

    /// O que vem depois do diálogo: copiar o save ou importar os arquivos.
    /// O erro de disco oferece "Tentar de novo" (D4), como antes.
    #[cfg(not(target_arch = "wasm32"))]
    fn escolhido(&mut self, e: career::Escolha) {
        let (r, retry) = match e {
            career::Escolha::Exportar(slot, destino) => (
                career::exportar_para(&slot, destino).map(Some),
                Action::ExportSave(slot),
            ),
            career::Escolha::Importar(arquivos) => match career::importar_de(arquivos) {
                Ok(Some((ok, bad))) => {
                    self.imported(ok, bad);
                    return;
                }
                r => (r.map(|_| None), Action::ImportSaves),
            },
            career::Escolha::Tatica(path) => {
                let Some(c) = self.career.as_mut() else {
                    return;
                };
                match c.import_tactic(path) {
                    Ok(Some(name)) => self.ok(trf!(
                        "Tática importada de {}; quem não está no elenco virou escolha automática.",
                        name
                    )),
                    Ok(None) => {}
                    Err(e) => self.fail(e),
                }
                return;
            }
            career::Escolha::Png(clube, tipo, png) => {
                match png {
                    None => {}
                    Some(Ok(png)) => self.png_chegou(clube, tipo, png),
                    Some(Err(e)) => self.fail(e),
                }
                return;
            }
        };
        match r {
            Ok(Some(msg)) => self.ok(msg),
            Ok(None) => {}
            Err(e) => {
                self.fail(e);
                self.toast_action = Some((tr!("Tentar de novo"), retry));
            }
        }
    }

    /// Ha tarefa numa thread (carreira ou assistente): o cursor mostra a
    /// espera e a janela segue pedindo quadros ate ela voltar.
    pub fn ocupado(&self) -> bool {
        self.trabalho.is_some() || self.wizard.job.is_some()
    }

    /// Um dia de avanco pelo [`Self::carreira_start`].
    pub(crate) fn dia_na_thread(&mut self, auto: bool) {
        self.carreira_start(move |c| Feito::Dia {
            antes: c.today(),
            stop: c.advance_day(),
            auto,
        });
    }

    /// Confere a tarefa da carreira a cada quadro e aplica o resultado.
    pub fn carreira_poll(&mut self) {
        if !self.trabalho.as_ref().is_some_and(|j| j.is_finished()) {
            return;
        }
        let Some(job) = self.trabalho.take() else {
            return;
        };
        self.dirty = true;
        match job.join() {
            Ok((c, feito)) => {
                self.career = Some(*c);
                self.carreira_done(feito);
            }
            // a carreira foi junto com a thread (o panico ja esta no
            // relatorio): sem ela, volta ao titulo
            Err(_) => {
                self.auto = false;
                self.advancing = None;
                self.has_save = career::has_save();
                self.go(Screen::Title);
                self.fail(tr!("a tarefa parou sem resposta").to_owned());
            }
        }
    }

    fn carreira_done(&mut self, feito: Feito) {
        self.dirty = true;
        match feito {
            Feito::Dia { antes, stop, auto } => {
                let r = self.dia_feito(antes, stop);
                if auto {
                    let paced = self.prefs.ritmo.pct() > 0
                        && self.advancing.as_ref().is_some_and(|a| !a.rush);
                    self.apos_dia_auto(r, paced);
                } else {
                    match r {
                        Ok(stop) => self.route(stop),
                        Err(e) => self.fail(e),
                    }
                }
            }
            Feito::Salvo(r) => {
                self.done(r, tr!("Carreira salva."));
                // D4: o erro de disco oferece "Tentar de novo"
                if self.erro_na_tela() {
                    self.toast_action = Some((tr!("Tentar de novo"), Action::Save));
                }
            }
        }
    }

    /// O que o avanco automatico faz depois de um dia; `false` para o laco
    /// do quadro.
    pub(crate) fn apos_dia_auto(&mut self, r: Result<Stop, String>, paced: bool) -> bool {
        match r {
            Ok(Stop::None) => {
                // a posse saiu: apresenta o clube
                let hired = self.career.as_ref().is_some_and(|c| c.my_club().is_some());
                if self.screen == Screen::Offers && hired {
                    self.auto = false;
                    self.go(Screen::Hub);
                    // o clube novo e a noticia: o modal sai da frente
                    self.advancing = None;
                    return false;
                }
            }
            Ok(stop) => {
                self.route(stop);
                return false;
            }
            Err(e) => {
                self.fail(e);
                return false;
            }
        }
        if paced {
            if let Some(a) = &mut self.advancing {
                let secs = a.days.last().map_or(0.25, DayLog::secs);
                a.wait = secs * self.prefs.ritmo.pct() as f32 / 100.0;
            }
            return false;
        }
        true
    }

    /// Pede o som `s` (fase 6): toca no fim do quadro, no volume das
    /// Configuracoes ([`audio::tocar_fila`]).
    pub(crate) fn som(&mut self, s: audio::Sfx) {
        self.sfx.push(s);
    }

    pub(crate) fn ok(&mut self, msg: impl Into<String>) {
        self.som(audio::Sfx::Toast);
        self.toast_action = None;
        self.toast = Some((msg.into(), TOAST_SECS));
        self.toast_erro = false;
        self.dirty = true;
    }

    /// O mecanismo unico de retorno: toda acao executada termina aqui, com o
    /// aviso de sucesso ou o erro com o motivo (a tela ja reconstroi).
    pub(crate) fn done(&mut self, r: Result<(), String>, ok: impl Into<String>) {
        match r {
            Ok(()) => self.ok(ok),
            Err(e) => self.fail(e),
        }
    }

    fn cmd(&mut self, cmd: UserCommandDto, ok: &str) {
        if let Some(c) = &mut self.career {
            let r = c.command(cmd);
            self.done(r, ok);
        }
    }

    fn route(&mut self, stop: Stop) {
        let next = match stop {
            Stop::None => return,
            // item que interrompe: para e mostra o resumo antes de fechar
            Stop::Interrupt => {
                self.auto = false;
                return self.advance_stopped();
            }
            Stop::PreMatch => {
                self.live = LiveState::new(self.prefs.speed);
                // E8: o avanco chegou no dia do jogo e espera o "Ir para o jogo".
                // Sem dia nenhum no resumo (jogo no dia seguinte ao anterior,
                // bug 30 de 16/12) o modal so mostraria "Simulando o dia…"
                // parado: vai direto ao pre-jogo
                if let Some(a) = &mut self.advancing
                    && !a.rush
                    && !a.system
                    && !a.days.is_empty()
                {
                    self.auto = false;
                    a.stopped = true;
                    a.arrived = true;
                    return;
                }
                Screen::PreMatch
            }
            Stop::Offers => Screen::Offers,
            Stop::Blocked => Screen::Inbox,
            Stop::SeasonEnd => Screen::SeasonEnd,
            Stop::Dismissal => Screen::Dismissal,
        };
        self.auto = false;
        // tela de fluxo: o modal fecha na hora e da lugar a ela
        self.advancing = None;
        self.go(next);
    }

    /// Abre o modal "Avançando…" (ou o mantem, se ja aberto) e vai ao Início.
    fn open_advance(&mut self) {
        match &mut self.advancing {
            Some(a) => {
                a.stopped = false;
                a.arrived = false;
                a.system = false;
            }
            None => self.advancing = Some(Advancing::default()),
        }
        if self.screen.browsable() {
            let s = self.rest_screen();
            self.go(s);
        }
    }

    /// O avanco parou: o modal fica com o resumo ate o jogador fechar (E8).
    fn advance_stopped(&mut self) {
        match &mut self.advancing {
            // sem dia no resumo nao ha o que mostrar: o modal parado com
            // "Simulando o dia…" pareceria travado; o aviso fica no Inicio
            Some(a) if a.system || a.days.is_empty() => self.advancing = None,
            Some(a) => {
                a.stopped = true;
                self.som(audio::Sfx::Avanco);
            }
            None => {}
        }
    }

    /// Frente C1: os cartoes das competicoes do usuario que acabaram em
    /// `day`; com algum, o avanco para ate o usuario ver.
    fn note_trophies(&mut self, day: uaifoot_engine::Date) {
        let Some(c) = &self.career else { return };
        let novos: Vec<_> = c
            .competition_ends(day)
            .into_iter()
            .filter(|v| v.mine)
            .collect();
        if novos.is_empty() {
            return;
        }
        if novos.iter().any(|v| v.user_champion) {
            self.som(audio::Sfx::Conquista);
        }
        self.trophies.extend(novos);
        self.auto = false;
        self.advance_stopped();
    }

    /// O dia da partida ao vivo fechou: os cartoes do dia dela.
    pub(crate) fn note_match_day_trophies(&mut self) {
        let dia = self.career.as_ref().map(|c| c.today().add_days(-1));
        if let Some(Ok(dia)) = dia {
            self.note_trophies(dia);
        }
    }

    /// Um dia de avanco; com o modal aberto, anota o resumo do dia.
    pub(crate) fn step_day(&mut self) -> Result<Stop, String> {
        let Some(c) = &mut self.career else {
            return Ok(Stop::None);
        };
        let day = c.today();
        let stop = c.advance_day();
        self.dia_feito(day, stop)
    }

    /// O resto de [`Self::step_day`] depois do dia `day` avancado (aqui ou na
    /// thread): os cartoes, o resumo do modal e o aviso do autosave.
    fn dia_feito(
        &mut self,
        day: uaifoot_engine::Date,
        stop: Result<Stop, String>,
    ) -> Result<Stop, String> {
        let stop = stop?;
        let Some(c) = &mut self.career else {
            return Ok(stop);
        };
        let autosave = c.autosave_err.take();
        if c.today() != day {
            self.note_trophies(day);
        }
        let Some(c) = &mut self.career else {
            return Ok(stop);
        };
        // dia de jogo ou proposta pendente: o dia nao fechou
        if c.today() != day
            && let Some(a) = &mut self.advancing
        {
            let log = screens::day_log(c, day);
            let caixa = [tr!("Caixa"), tr!("Proposta")];
            let mensagem = log.lines.iter().any(|(t, _)| caixa.contains(t));
            a.days.push(log);
            if a.days.len() > ADV_DAYS {
                a.days.remove(0);
            }
            if mensagem {
                self.som(audio::Sfx::Mensagem);
            }
        }
        // o dia fechou; o aviso para o automatico e fica ate a proxima acao
        if let Some(e) = autosave {
            // tela 84: o aviso fica no canto até salvar ou fechar
            self.autosave_falhou = Some(e);
        }
        Ok(stop)
    }

    /// Abre o resultado `i` da busca: ficha do jogador ou do clube, ranking
    /// do tecnico, tabela da competicao.
    fn search_pick(&mut self, i: usize) {
        use uaifoot_engine::views::SearchHit as H;
        let (Some(c), Some(q)) = (&self.career, &self.search) else {
            return;
        };
        let Some(hit) = c.search(q).into_iter().nth(i) else {
            return;
        };
        self.search = None;
        self.wizard.focus = None;
        match hit {
            H::Player { id, .. } => self.drawer = Some(id.0),
            H::Club { id, .. } => self.act(Action::OpenClub(id.0)),
            H::Coach { id, .. } => self.act(Action::OpenCoach(id.0)),
            H::Competition { id, .. } => self.act(Action::OpenCompetition(id.0)),
        }
    }

    /// Troca dois jogadores da Tatica: titular com titular permuta as
    /// celulas; reserva toma a vaga do titular. Dois reservas: fica o segundo.
    fn swap_lineup(&mut self, a: u32, b: u32, moved: Option<u32>) {
        let Some(t) = self.career.as_ref().and_then(|c| c.tactics().shown()) else {
            return;
        };
        let cell = |id: u32| {
            let p = t.players.iter().find(|p| p.id == id)?;
            p.slot.as_ref().map(|s| s.cell)
        };
        let (player_id, cell) = match (cell(a), cell(b)) {
            (_, Some(c)) => (a, c),
            (Some(c), None) => (b, c),
            (None, None) => {
                self.tactic_pick = Some(b);
                return;
            }
        };
        let Some(c) = &mut self.career else { return };
        let mut r = c.command(UserCommandDto::DefinirEscalacao { player_id, cell });
        // remanejamento: quem entrou na vaga troca de lugar com o titular que
        // desce para ela (a ordem nunca deixa a escalacao travada no meio)
        if let Some(m) = moved
            && r.is_ok()
        {
            r = c.command(UserCommandDto::DefinirEscalacao { player_id: m, cell });
        }
        self.done(r, tr!("Escalação alterada."));
    }

    fn place(&self) -> Place {
        Place {
            screen: self.screen,
            club: self.club,
            coach: self.coach,
            competition: self.competition,
        }
    }

    pub(crate) fn handle(&mut self, a: Action) {
        // Frente J: com a carreira na thread, so o que nao mexe nela
        // (fechar o modal, apressar o avanco, sair); o resto e ignorado
        if self.trabalho.is_some()
            && !matches!(
                a,
                Action::Dismiss | Action::AdvanceGo | Action::Quit | Action::Noop
            )
        {
            return;
        }
        let before = self.place();
        let back = matches!(a, Action::Back);
        // D4: erro de disco oferece "Tentar de novo" com a mesma acao
        let retry = matches!(
            a,
            Action::Save
                | Action::SaveAndExit
                | Action::ExportSave(_)
                | Action::LoadSave(_)
                | Action::Continue
                | Action::ImportSaves
        )
        .then(|| a.clone());
        // fase 6: toda acao soa; a que nao pediu som proprio (erro, aviso,
        // apito) ganha o clique, o cancelar ou o confirmar do dialogo aberto
        let sons_antes = self.sfx.len();
        let som = match &a {
            Action::Noop => None,
            Action::Back | Action::Confirmar(None) | Action::CancelarAbrir => {
                Some(audio::Sfx::Cancelar)
            }
            _ if self.confirmar.is_some() => Some(audio::Sfx::Confirmar),
            _ => Some(audio::Sfx::Clique),
        };
        self.act(a);
        if let Some(s) = som
            && self.sfx.len() == sons_antes
        {
            self.som(s);
        }
        if let Some(r) = retry
            && self.erro_na_tela()
        {
            self.toast_action = Some((tr!("Tentar de novo"), r));
        }
        let now = self.place();
        if back || now == before {
            return;
        }
        if !now.screen.browsable() || self.career.is_none() {
            self.history.clear();
        } else if before.screen.browsable() {
            self.history.push(before);
            // ponytail: historico curto; o mais antigo sai
            if self.history.len() > 30 {
                self.history.remove(0);
            }
        }
    }

    fn act(&mut self, a: Action) {
        self.dirty = true;
        self.toast_action = None;
        if self.erro_na_tela() {
            self.toast = None;
        }
        // E26: escolher um item (ou Esc) fecha o menu "···" da Tatica
        if !matches!(a, Action::TacticMenu) {
            self.tactic_menu = false;
        }
        // G13: a cota respondida na Caixa fica aberta, com "Na fila"
        if let Action::Clube(uaifoot_core::PedidoClube::ResponderPatrocinio { cota, .. }) = &a
            && self.screen == Screen::Inbox
        {
            self.inbox_sel = Some(screens::cota_sel(*cota));
        }
        // 70 a 73b: qualquer clique fora do proprio dialogo fecha a confirmacao
        if !matches!(
            a,
            Action::Confirmar(Some(_)) | Action::Noop | Action::AbrirBak | Action::OpenSavesFolder
        ) {
            self.confirmar = None;
            // 85: fechar sem abrir descarta a cópia lida
            self.bak = None;
        }
        match a {
            Action::NewGame
            | Action::StartCareer
            | Action::WizStep(..)
            | Action::WizAge(..)
            | Action::WizNation(..)
            | Action::WizUf(..)
            | Action::WizLicense(..)
            | Action::WizStyle(..)
            | Action::WizCaos(..)
            | Action::WizAutosave(..)
            | Action::WizDificuldade(..)
            | Action::WizPack(..)
            | Action::WizLivre(..)
            | Action::WizPais(..)
            | Action::WizContinente(..)
            | Action::WizAbrir(..)
            | Action::WizPaises(..)
            | Action::WizGrupo(..)
            | Action::WizAttr(..)
            | Action::WizPast(..)
            | Action::WizPastPos(..)
            | Action::WizFormation(..)
            | Action::WizSalario(..)
            | Action::WizDivMin(..)
            | Action::WizAlvo(..)
            | Action::WizFocus(..)
            | Action::WizSeed => self.act_wizard(a),
            Action::Save
            | Action::LoadSave(..)
            | Action::AskDelete(..)
            | Action::DeleteSave(..)
            | Action::ExportSave(..)
            | Action::ImportSaves
            | Action::SavesFiltro(..)
            | Action::OpenSavesFolder
            | Action::Continue
            | Action::Quit
            | Action::SaveAndExit
            | Action::AskExit
            | Action::ExitNoSave
            | Action::AbrirBak
            | Action::CancelarAbrir
            | Action::FecharAutosave => self.act_saves(a),
            Action::ChooseClub(..)
            | Action::Accept(..)
            | Action::Negotiate(..)
            | Action::NegotiateNoExclusivity(..)
            | Action::AskExclusivityRelease
            | Action::AskRaise(..)
            | Action::Resign
            | Action::Refuse(..)
            | Action::Respond(..)
            | Action::CallupToggle(..)
            | Action::CallupReset
            | Action::CallupSend
            | Action::ChooseMatch(..)
            | Action::ApplyVacancy(..) => self.act_career(a),
            Action::TacticPick(..)
            | Action::Tactic(..)
            | Action::AutoLineup
            | Action::Rotation
            | Action::ExportTactic
            | Action::ImportTactic
            | Action::SwapLineup(..)
            | Action::Shirt(..)
            | Action::Clube(..)
            | Action::Mercado(..)
            | Action::PeneiraMarcar(..) => self.act_club(a),
            Action::StartMatch
            | Action::Speed(..)
            | Action::TogglePause
            | Action::Talk(..)
            | Action::Posture(..)
            | Action::Sub(..)
            | Action::PlayHurt(..)
            | Action::SkipMatch
            | Action::AfterMatch
            | Action::OpenSubs
            | Action::PickOut(..)
            | Action::LiveFormation(..)
            | Action::LiveTab(..)
            | Action::SkipGoal
            | Action::HoldGoal => self.act_live(a),
            Action::Recarregar => {
                #[cfg(target_arch = "wasm32")]
                web::recarregar();
            }
            Action::Ao(e) => ao_vivo::act(self, e),
            Action::Um(a) => um::act(self, a),
            Action::Fu3(a) => fu3::act(self, a),
            Action::Atalho(a) => self.atalho_act(a),
            Action::Dismiss => {
                if self.advancing.take().is_some() {
                    self.auto = false;
                }
                self.compare_open = false;
                self.um.proposta = None;
                self.confirm = None;
                self.confirm_delete = None;
                self.drawer = None;
                self.help = false;
            }
            Action::Help => self.help = !self.help,
            Action::TacticMenu => self.tactic_menu = !self.tactic_menu,
            Action::TacticTab(t) => self.tactic_tab = t,
            // 5.2 decisao 3: o "+1 dia" vira o dia sem o modal (o resumo e do Inicio)
            Action::StepDay => {
                if self.career.is_none() {
                    return;
                }
                self.auto = false;
                self.advancing = None;
                if self.em_thread {
                    return self.dia_na_thread(false);
                }
                match self.step_day() {
                    Ok(stop) => self.route(stop),
                    Err(e) => self.fail(e),
                }
            }
            // E8: "Ir para o jogo": ja no dia, abre o pre-jogo; no meio do
            // avanco, os dias que faltam correm sem ritmo
            Action::MoreFormations => self.live.more_formations = !self.live.more_formations,
            Action::AdvanceGo => {
                if self.advancing.as_ref().is_some_and(|a| a.arrived) {
                    self.advancing = None;
                    self.go(Screen::PreMatch);
                } else if let Some(a) = &mut self.advancing {
                    a.rush = true;
                    a.wait = 0.0;
                    self.auto = true;
                }
            }
            // a ficha que nao monta nao abre a gaveta vazia: o erro diz o motivo
            Action::OpenPlayer(id) => match self.career.as_ref().map(|c| c.player(id)) {
                Some(Err(e)) => self.fail(e),
                _ => self.drawer = Some(id),
            },
            Action::InboxTab(t) => {
                self.inbox_tab = t;
                self.inbox_sel = None;
            }
            Action::InboxPick(s) => self.inbox_sel = s,
            Action::Confirmar(k) => self.confirmar = k,
            Action::AskAccept(id) => self.confirm = Some(id),
            Action::CalMonth(d) => {
                self.cal_offset += d;
                self.cal_day = 0;
            }
            Action::CalDay(d) => self.cal_day = d,
            Action::CompTab(t) => self.comp_tab = t,
            Action::Opt(opts) => {
                let Some(c) = &mut self.career else { return };
                let r = opts.into_iter().try_for_each(|o| c.set_option(o));
                self.done(r, tr!("Configuração salva."));
            }
            Action::Sort(col) => {
                self.sort = match self.sort {
                    Some((c, desc)) if c == col => Some((c, !desc)),
                    _ => Some((col, false)),
                };
                // Story 8.1: a ordem escolhida volta na proxima sessao
                self.guardar_ao_sair();
            }
            Action::SquadFilter(f) => self.squad_filter = f,
            Action::SquadYouth(y) => self.squad_youth = y,
            Action::Expand(id) => {
                self.expanded = (self.expanded != Some(id)).then_some(id);
            }
            Action::OpenClub(id) => {
                self.search = None;
                self.wizard.focus = None;
                self.club = Some(id);
                self.go(Screen::Club);
            }
            Action::OpenCoach(id) => {
                self.search = None;
                self.wizard.focus = None;
                self.coach = Some(id);
                self.go(Screen::Coach);
            }
            Action::TrophySeen => {
                if !self.trophies.is_empty() {
                    self.trophies.remove(0);
                }
            }
            Action::TrophyOpen(id) => {
                self.trophies.clear();
                self.handle(Action::OpenCompetition(id));
            }
            Action::OpenCompetition(id) => {
                self.search = None;
                self.wizard.focus = None;
                self.competition = Some(id);
                self.up.rodada = None;
                self.go(Screen::Competition);
            }
            Action::Back => {
                if let Some(p) = self.history.pop() {
                    self.club = p.club;
                    self.coach = p.coach;
                    self.competition = p.competition;
                    self.go(p.screen);
                }
            }
            Action::Noop => {}
            Action::Ed(e) => self.editor_act(e),
            Action::Up(u) => self.up_act(u),
            Action::Prefs(p) => {
                // a amostra confirma o volume novo, no lugar do som do aviso
                let amostra = if p.volume != self.prefs.volume {
                    Some(audio::Sfx::Apito)
                } else if p.ui_volume != self.prefs.ui_volume {
                    Some(audio::Sfx::Clique)
                } else {
                    None
                };
                self.prefs = p;
                ui::set_light(p.light);
                ui::set_font_pct(p.font_pct);
                i18n::set_lang(p.lang);
                self.done(p.save(), tr!("Preferência salva."));
                if let Some(s) = amostra {
                    self.sfx.retain(|&x| x != audio::Sfx::Toast);
                    self.som(s);
                }
            }
            Action::Compare(id) => {
                // tela 80: até 3; o quarto tira o mais antigo
                if let Some(i) = self.compare.iter().position(|&x| x == id) {
                    self.compare.remove(i);
                } else {
                    if self.compare.len() == um::MAX_COMPARAR {
                        self.compare.remove(0);
                    }
                    self.compare.push(id);
                }
                self.compare_open = self.compare.len() >= 2;
                if self.compare_open {
                    self.drawer = None;
                } else if self.compare.len() == 1 {
                    self.ok(tr!("Marcado. Escolha o segundo jogador para comparar."));
                }
            }
            Action::ClubDivision(d) => {
                self.club_division = d;
                self.escolha_limite = ESCOLHA_PAGINA;
            }
            Action::ClubCountry(p) => {
                self.club_country = p;
                self.escolha_limite = ESCOLHA_PAGINA;
            }
            Action::EscolhaPick(id) => self.escolha_pick = Some(id),
            Action::EscolhaMais => self.escolha_limite += ESCOLHA_PAGINA,
            Action::Search => {
                if self.search.take().is_none() {
                    self.search = Some(String::new());
                    self.wizard.focus = Some(Field::Search);
                } else {
                    self.wizard.focus = None;
                }
            }
            Action::SearchPick(i) => self.search_pick(i),
            Action::Feed(filtro) => {
                self.feed = filtro;
                self.scroll = 0.0;
            }
            Action::FeedGrupo(data, tipo) => {
                let k = (data, tipo);
                if !self.feed_abertos.remove(&k) {
                    self.feed_abertos.insert(k);
                }
            }
            Action::ToggleAdvance => {
                self.auto = !self.auto;
                if self.auto {
                    self.open_advance();
                } else {
                    self.advancing = None;
                }
            }
            Action::Go(s) => self.go(s),
            // o "Mais" abre por cima do conteudo, que fica onde estava
            Action::Menu => self.menu = !self.menu,
            Action::CloseToast => {
                self.toast = None;
                self.toast_action = None;
            }
            Action::MktTab(t) => {
                self.mkt_tab = t;
                self.sort = None;
                self.scroll = 0.0;
            }
            Action::MktFiltro(f) => {
                // Story 8.1: os filtros da busca voltam na proxima sessao
                if self.tabelas.mercado != f {
                    self.tabelas.mercado = f.clone();
                    if let Err(e) = self.tabelas.save() {
                        self.fail(e);
                    }
                }
                self.mkt = f;
            }
            Action::AfterSeason => {
                let s = self.rest_screen();
                self.go(s);
                // sem clube: as propostas chegam com os dias
                self.auto = s == Screen::Offers;
            }
        }
    }

    /// Assistente de novo jogo: os campos e o inicio da carreira.
    /// So recebe as acoes deste grupo (o `act` filtra); o resto e ignorado.
    fn act_wizard(&mut self, a: Action) {
        match a {
            Action::NewGame => {
                // frente J: o pack (~2 s no full) e lido na thread; a tela do
                // assistente abre quando ele chega ([`Self::wiz_done`])
                if self.wizard.job.is_some() {
                    return;
                }
                self.wizard = Wizard::new();
                let (i, name) = (self.wizard.pack_idx, self.wizard.pack_name());
                self.wiz_start(tr!("Carregando o pack…"), move || {
                    ler_pack_do_assistente(&name)
                        .map(|(info, pack)| WizFeito::Pack(i, name, info, pack))
                });
            }
            Action::StartCareer => {
                if self.wizard.job.is_some() {
                    return;
                }
                let Some(pack) = self.wizard.tomar_pack() else {
                    return;
                };
                let w = &self.wizard;
                let seed = w
                    .seed
                    .trim()
                    .parse::<u64>()
                    .unwrap_or_else(|_| random_seed());
                let opts = [
                    uaifoot_engine::OpcaoAjustavel::NivelCaos(w.caos),
                    uaifoot_engine::OpcaoAjustavel::AutosaveDias(w.autosave),
                ];
                let (ficha, dificuldade, livre) = (w.ficha(), w.dificuldade, w.livre);
                let recorte = w.recorte();
                self.wiz_start(tr!("Criando o jogo…"), move || {
                    let mut c = Career::new_with(
                        pack()?,
                        seed,
                        ficha,
                        dificuldade,
                        livre,
                        &opts,
                        &recorte,
                    )?;
                    c.salvar_criacao();
                    Ok(WizFeito::Carreira(Box::new(c)))
                });
            }
            // sem país marcado, o mundo não sai do primeiro passo
            Action::WizStep(s) if s > 0 && self.wizard.ativos.is_empty() => {}
            Action::WizStep(s) => {
                self.wizard.focus = None;
                self.wizard.step = s;
                self.scroll = 0.0;
                self.filter.clear();
            }
            Action::WizAge(d) => {
                let a = i16::from(self.wizard.age) + i16::from(d);
                self.wizard.age = a.clamp(25, 75) as u8;
            }
            // tela 77: escolher fecha a lista do seletor
            Action::WizNation(i) => {
                self.wizard.nation = i;
                self.expanded = None;
            }
            Action::WizUf(i) => self.wizard.uf = i,
            Action::WizLicense(l) => self.wizard.license = l,
            Action::WizStyle(st) => self.wizard.style = st,
            Action::WizCaos(v) => self.wizard.caos = v,
            Action::WizAutosave(v) => self.wizard.autosave = v,
            Action::WizDificuldade(d) => self.wizard.dificuldade = d,
            Action::WizPack(i) => {
                // o assistente fica com o pack de antes ate o novo chegar; se
                // ele for recusado, nada muda
                let name = self.wizard.packs.get(i).cloned().unwrap_or_default();
                self.wiz_start(tr!("Carregando o pack…"), move || {
                    ler_pack_do_assistente(&name)
                        .map(|(info, pack)| WizFeito::Pack(i, name, info, pack))
                });
            }
            Action::WizLivre(v) => self.wizard.livre = v,
            Action::WizPais(id) => {
                // pode ficar sem nenhum: o "Próximo" pede ao menos um
                let a = &mut self.wizard.ativos;
                match a.iter().position(|&x| x == id) {
                    Some(i) => {
                        a.remove(i);
                    }
                    None => a.push(id),
                }
            }
            Action::WizContinente(conf) => {
                let w = &mut self.wizard;
                let ids: Vec<NationId> = w
                    .paises
                    .iter()
                    .filter(|p| p.confederacao == conf)
                    .map(|p| p.id)
                    .collect();
                let todos = ids.iter().all(|id| w.ativos.contains(id));
                w.ativos.retain(|id| !ids.contains(id));
                if !todos {
                    w.ativos.extend(ids);
                }
            }
            Action::WizAbrir(conf) => {
                let a = &mut self.wizard.abertos;
                match a.iter().position(|&x| x == conf) {
                    Some(i) => {
                        a.remove(i);
                    }
                    None => a.push(conf),
                }
            }
            Action::WizPaises(modo) => {
                let w = &mut self.wizard;
                w.ativos = match modo {
                    0 => w.paises.iter().map(|p| p.id).collect(),
                    1 => Vec::new(),
                    _ => w.meu_pais().into_iter().collect(),
                };
            }
            Action::WizGrupo(g) => {
                let d = &mut self.wizard.desligados;
                match d.iter().position(|&x| x == g) {
                    Some(i) => {
                        d.remove(i);
                    }
                    None => d.push(g),
                }
            }
            Action::WizAttr(i, d) => {
                let w = &mut self.wizard;
                let v = i32::from(w.attrs[i]) + i32::from(d);
                if (1..=20).contains(&v) && (d < 0 || w.points_left() > 0) {
                    w.attrs[i] = v as u8;
                }
            }
            Action::WizPast(p) => self.wizard.past = p,
            Action::WizPastPos(p) => self.wizard.past_pos = p,
            Action::WizFormation(fm) => {
                self.wizard.formation = fm;
                self.expanded = None;
            }
            Action::WizSalario(v) => self.wizard.salario = v,
            Action::WizDivMin(d) => self.wizard.div_min = d,
            Action::WizAlvo(a) => self.wizard.alvo = a,
            Action::WizFocus(f) => self.wizard.focus = Some(f),
            Action::WizSeed => self.wizard.seed = random_seed().to_string(),
            _ => {}
        }
    }

    /// Saves: gravar, abrir, excluir, exportar, importar e sair.
    /// So recebe as acoes deste grupo (o `act` filtra); o resto e ignorado.
    fn act_saves(&mut self, a: Action) {
        match a {
            Action::Save if self.em_thread => self.carreira_start(|c| Feito::Salvo(c.save())),
            Action::Save => {
                if let Some(c) = &mut self.career {
                    let r = c.save();
                    if r.is_ok() {
                        self.autosave_falhou = None;
                    }
                    self.done(r, tr!("Carreira salva."));
                }
            }
            Action::LoadSave(slot) => {
                // a carreira aberta grava antes de dar lugar a outra
                if let Some(c) = &mut self.career
                    && let Err(e) = c.save()
                {
                    return self.fail(trf!("Salve a carreira atual primeiro: {}", e));
                }
                self.abrir_save(slot);
            }
            Action::FecharAutosave => self.autosave_falhou = None,
            Action::CancelarAbrir => self.abrindo = None,
            Action::AbrirBak => {
                self.confirmar = None;
                if let Some(c) = self.bak.take() {
                    let quando = c.date();
                    self.career = Some(*c);
                    self.auto = false;
                    let s = self.rest_screen();
                    self.go(s);
                    self.ok(trf!("Aberta a cópia .bak de {}.", quando));
                }
            }
            Action::AskDelete(slot) => self.confirm_delete = Some(slot),
            Action::DeleteSave(slot) => {
                self.confirm_delete = None;
                if self.career.as_ref().is_some_and(|c| c.slot == slot) {
                    return self.fail(tr!("Esse é o save da carreira aberta.").into());
                }
                self.done(career::delete_save(&slot), tr!("Save excluído."));
                self.has_save = career::has_save();
            }
            #[cfg(not(target_arch = "wasm32"))]
            Action::ExportSave(slot) => self.abrir_dialogo(move || {
                let destino = career::onde_exportar(&career::save_name(&slot));
                career::Escolha::Exportar(slot, destino)
            }),
            #[cfg(target_arch = "wasm32")]
            Action::ExportSave(slot) => match career::export_save(&slot) {
                Ok(msg) => self.ok(msg),
                Err(e) => self.fail(e),
            },
            #[cfg(not(target_arch = "wasm32"))]
            Action::OpenSavesFolder => {
                if let Err(e) = career::open_saves_folder() {
                    self.fail(e);
                }
            }
            #[cfg(target_arch = "wasm32")]
            Action::OpenSavesFolder => {}
            #[cfg(not(target_arch = "wasm32"))]
            Action::ImportSaves => {
                self.abrir_dialogo(|| career::Escolha::Importar(career::escolher_para_importar()))
            }
            #[cfg(target_arch = "wasm32")]
            Action::ImportSaves => match career::import_saves() {
                Ok(Some((ok, bad))) => self.imported(ok, bad),
                Ok(None) => {}
                Err(e) => self.fail(e),
            },
            Action::SavesFiltro(n) => self.saves_filtro = n,
            Action::Continue => match career::continuar(&career::list_saves()) {
                Some(s) => self.abrir_save(s.slot.clone()),
                None => self.fail(trf!("Não deu para abrir o save: {}", tr!("nenhum save"))),
            },
            Action::Quit => self.quit = true,
            Action::AskExit if self.career.as_ref().is_some_and(Career::unsaved) => {
                self.confirmar = Some(screens::Confirmar::SairSemSalvar);
            }
            Action::AskExit => self.act_saves(Action::SaveAndExit),
            Action::ExitNoSave => {
                self.career = None;
                self.auto = false;
                self.has_save = career::has_save();
                self.go(Screen::Title);
            }
            Action::SaveAndExit => {
                if let Some(c) = &mut self.career
                    && let Err(e) = c.save()
                {
                    return self.fail(e);
                }
                self.career = None;
                self.auto = false;
                self.has_save = career::has_save();
                self.go(Screen::Title);
            }
            _ => {}
        }
    }

    /// Carreira do tecnico: propostas, contrato, Caixa, selecao e cursos.
    /// So recebe as acoes deste grupo (o `act` filtra); o resto e ignorado.
    fn act_career(&mut self, a: Action) {
        match a {
            Action::ChooseClub(club_id) => {
                self.cmd(
                    UserCommandDto::EscolherClube { club_id },
                    tr!("Clube escolhido: a posse sai no próximo dia."),
                );
                // a posse sai quando o dia virar
                self.auto = self.sucesso_na_tela();
            }
            Action::ApplyVacancy(clube) => {
                if let Some(r) = self.career.as_mut().map(|c| c.apply_vacancy(clube)) {
                    self.done(
                        r,
                        tr!("Candidatura enviada: a resposta chega na Caixa de entrada."),
                    );
                }
            }
            Action::Accept(id) => {
                self.confirm = None;
                let Some(c) = &mut self.career else { return };
                let r = c.accept_offer(id);
                // a posse sai quando o dia rodar
                self.auto = r.is_ok();
                self.done(r, tr!("Proposta aceita: a posse sai no próximo dia."));
            }
            Action::Negotiate(item_id) | Action::NegotiateNoExclusivity(item_id) => {
                let Some(c) = &mut self.career else { return };
                let Some(o) = c.offers().offers.into_iter().find(|o| o.item_id == item_id) else {
                    return;
                };
                let salario = o.salary.0.saturating_add(o.salary.0 * 15 / 100);
                let orcamento = o.transfer_budget.0.saturating_add(o.transfer_budget.0 / 4);
                let r = if matches!(a, Action::NegotiateNoExclusivity(_)) {
                    let negociacao = uaifoot_engine::Negociacao {
                        salario: Money(salario),
                        duracao_anos: o.duration_years,
                        orcamento: Money(orcamento),
                        sem_exclusividade: true,
                    };
                    c.session
                        .send(uaifoot_engine::UserCommand::Responder {
                            id: uaifoot_engine::InboxItemId(item_id),
                            opcao: uaifoot_engine::OPCAO_NEGOCIAR,
                            negociacao: Some(negociacao),
                        })
                        .map(drop)
                        .map_err(|e| e.to_string())
                } else {
                    c.command(UserCommandDto::NegociarProposta {
                        item_id,
                        salario: MoneyCents(salario),
                        duracao_anos: o.duration_years,
                        orcamento: MoneyCents(orcamento),
                    })
                };
                // desempregado, a resposta da diretoria sai quando o dia
                // rodar; com clube, o jogador fica onde estava e avanca quando
                // quiser (o automatico na tela de propostas o levaria ao Início)
                self.auto = r.is_ok() && c.my_club().is_none();
                self.done(
                    r,
                    tr!("Pedido de salário +15% e verba +25% enviado: a diretoria responde no próximo dia."),
                );
            }
            Action::AskExclusivityRelease => {
                let Some(c) = &mut self.career else { return };
                let r = c
                    .session
                    .send(uaifoot_engine::UserCommand::PedirFimExclusividade)
                    .map(drop)
                    .map_err(|e| e.to_string());
                self.done(
                    r,
                    tr!("Pedido enviado: a diretoria responde amanhã na Caixa de entrada."),
                );
            }
            Action::AskRaise(pct) => {
                let Some(c) = &mut self.career else { return };
                let Some(k) = c.career_view().contrato else {
                    return self.fail(tr!("Sem contrato de clube para renovar.").into());
                };
                let salario = Money(k.salary.0.saturating_add(k.salary.0 * i64::from(pct) / 100));
                let r = c
                    .session
                    .send(uaifoot_engine::UserCommand::PedirRenovacaoOuAumento { salario })
                    .map(drop)
                    .map_err(|e| e.to_string());
                self.done(
                    r,
                    trf!(
                        "Pedido de {} por ano enviado: a diretoria responde na Caixa de entrada.",
                        ui::money(salario.0)
                    ),
                );
            }
            Action::CallupToggle(id) => {
                let Some(c) = &self.career else { return };
                let list = self.callup.get_or_insert_with(|| c.callup_suggestion());
                match list.iter().position(|&x| x == id) {
                    Some(i) => {
                        list.remove(i);
                    }
                    None => list.push(id),
                }
            }
            Action::CallupReset => self.callup = None,
            Action::CallupSend => {
                let Some(c) = &mut self.career else { return };
                let list = self.callup.clone().unwrap_or_else(|| c.callup_suggestion());
                let n = list.len();
                let r = c
                    .session
                    .send(uaifoot_engine::UserCommand::Convocar(
                        list.into_iter().map(uaifoot_engine::PlayerId).collect(),
                    ))
                    .map(drop)
                    .map_err(|e| trf!("Convocação recusada: {}", e));
                if r.is_ok() {
                    self.callup = None;
                }
                self.done(r, trf!("Convocação confirmada: {} atletas na lista.", n));
            }
            Action::ChooseMatch(id) => {
                let Some(c) = &mut self.career else { return };
                let r = c
                    .session
                    .send(uaifoot_engine::UserCommand::EscolherPartida(
                        uaifoot_engine::MatchId(id),
                    ))
                    .map(drop)
                    .map_err(|e| e.to_string());
                self.done(
                    r,
                    tr!("Escolha anotada: o auxiliar dirige a outra partida."),
                );
            }
            Action::Resign => {
                self.confirmar = None;
                let Some(c) = &mut self.career else { return };
                let r = c
                    .session
                    .send(uaifoot_engine::UserCommand::PedirDemissao { confirmado: true })
                    .map(drop)
                    .map_err(|e| match e {
                        uaifoot_engine::EngineError::Core(
                            uaifoot_engine::CoreError::SaldoInsuficiente { falta },
                        ) => trf!(
                            "Patrimônio insuficiente para a multa: faltam {}.",
                            ui::money(falta.0)
                        ),
                        e => e.to_string(),
                    });
                self.done(r, tr!("Demissão pedida: o contrato acaba no próximo dia."));
            }
            Action::Refuse(item_id) => self.cmd(
                UserCommandDto::RecusarProposta { item_id },
                tr!("Proposta recusada."),
            ),
            Action::Respond(item, opt) => {
                // prancha 04: o jogador fica onde respondeu (Caixa,
                // Contratações); o item mostra a resposta na fila e o foco
                // posicional cai no item seguinte
                let Some(c) = &mut self.career else { return };
                let aviso = screens::resposta_enviada(c, item, opt);
                let r = c.respond(item, opt);
                self.done(r, aviso);
            }
            _ => {}
        }
    }

    /// Clube: tatica, camisas, pedidos ao clube e ao mercado, peneira.
    /// So recebe as acoes deste grupo (o `act` filtra); o resto e ignorado.
    fn act_club(&mut self, a: Action) {
        match a {
            Action::TacticPick(id) => match self.tactic_pick.take() {
                None => self.tactic_pick = Some(id),
                Some(a) if a == id => {}
                Some(a) => self.swap_lineup(a, id, None),
            },
            Action::Tactic(change) => {
                self.cmd(
                    UserCommandDto::DefinirTatica { change },
                    tr!("Tática atualizada."),
                );
            }
            Action::AutoLineup => self.cmd(
                UserCommandDto::AplicarEscalacaoAutomatica,
                tr!("Escalação automática aplicada."),
            ),
            Action::Rotation => self.cmd(
                UserCommandDto::AplicarRodizio,
                tr!("Rodízio aplicado: os mais cansados descansam."),
            ),
            Action::ExportTactic => {
                if let Some(r) = self.career.as_ref().map(Career::export_tactic) {
                    match r {
                        Ok(name) => self.ok(trf!("Tática exportada: {}", name)),
                        Err(e) => self.fail(e),
                    }
                }
            }
            // FU3: no navegador, o seletor de arquivos; a tatica chega pelo
            // `web::take_picked` e vai ao `Game::importar_taticas`
            #[cfg(target_arch = "wasm32")]
            Action::ImportTactic => {
                if let Err(e) = crate::web::pick(crate::career::TACTIC_EXT, false) {
                    self.fail(e);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            Action::ImportTactic => {
                self.abrir_dialogo(|| career::Escolha::Tatica(career::escolher_tatica()))
            }
            Action::SwapLineup(a, b, moved) => self.swap_lineup(a, b, moved),
            Action::Shirt(player_id, numero) => self.cmd(
                UserCommandDto::DefinirNumero { player_id, numero },
                &trf!("Camisa {} anotada: vale a partir do próximo dia.", numero),
            ),
            Action::Clube(pedido) => {
                use uaifoot_core::PedidoClube as Pc;
                let ok = match &pedido {
                    Pc::DefinirTreino { .. } => {
                        tr!("Plano de treino anotado: vale a partir do próximo dia.")
                    }
                    Pc::DelegarTreino { delegar: true, .. } => {
                        tr!(
                            "Treino entregue ao auxiliar: ele planeja a semana a partir do próximo dia."
                        )
                    }
                    Pc::DelegarTreino { .. } => tr!("Treino de volta com você: vale o seu plano."),
                    Pc::PromoverJunior { .. } => {
                        tr!("Promoção anotada: o júnior sobe no próximo dia.")
                    }
                    Pc::MarcarAmistoso { .. } => {
                        tr!("Amistoso pedido: entra no calendário no próximo dia.")
                    }
                    Pc::CancelarAmistoso { .. } => {
                        tr!("Cancelamento pedido: o amistoso sai no próximo dia.")
                    }
                    Pc::PedirEmprestimo { .. } => {
                        tr!("Empréstimo pedido: o dinheiro entra no próximo dia.")
                    }
                    Pc::QuitarEmprestimo { .. } => {
                        tr!("Quitação pedida: o saldo sai do caixa no próximo dia.")
                    }
                    Pc::AlternarObservado { .. } => tr!("Lista de observados atualizada."),
                    Pc::DefinirEstadio { .. } => tr!("Preços do estádio atualizados."),
                    Pc::IniciarObra { .. } => tr!("Obra pedida: começa no mesmo dia."),
                    Pc::ResponderPatrocinio { .. } => tr!("Resposta ao patrocinador enviada."),
                    Pc::RescindirPatrocinio { .. } => tr!("Rescisão pedida: a multa sai do caixa."),
                    Pc::CriarTorneio { .. } => {
                        tr!(
                            "Torneio criado: os convidados aceitaram e os jogos entram no calendário."
                        )
                    }
                    Pc::ResponderConvite { .. } => tr!("Resposta ao convite enviada."),
                };
                // marcar ou desmarcar o observado se desfaz com o mesmo pedido
                let undo = matches!(pedido, Pc::AlternarObservado { .. })
                    .then(|| Action::Clube(pedido.clone()));
                if let Some(c) = &mut self.career {
                    let r = c
                        .session
                        .send(uaifoot_engine::UserCommand::Clube(pedido))
                        .map_err(|e| e.to_string());
                    let ok_now = r.is_ok();
                    self.done(r, ok);
                    if ok_now && let Some(u) = undo {
                        self.toast_action = Some((tr!("Desfazer"), u));
                    }
                }
            }
            Action::Mercado(pedido) => {
                use uaifoot_core::mercado::{Listagem, PedidoMercado as Pm};
                let ok = match &pedido {
                    Pm::Observar { .. } => tr!("Lista de observados atualizada."),
                    Pm::Propor { .. } | Pm::ProporComTermos { .. } => {
                        tr!("Proposta enviada: a resposta chega nos próximos dias.")
                    }
                    Pm::OferecerContrato { .. } => {
                        tr!("Contrato oferecido: o atleta responde nos próximos dias.")
                    }
                    Pm::Renovar { .. } => tr!("Renovação oferecida: o atleta responde em breve."),
                    Pm::Listar {
                        listagem: Some(Listagem::AVenda),
                        ..
                    } => tr!("Atleta posto à venda."),
                    Pm::Listar {
                        listagem: Some(Listagem::Emprestimo),
                        ..
                    } => tr!("Atleta oferecido para empréstimo."),
                    Pm::Listar { .. } => tr!("Atleta retirado do mercado."),
                    Pm::VenderAgora { .. } => tr!("Venda fechada: o atleta sai no próximo dia."),
                    Pm::Desistir { .. } => tr!("Negociação encerrada."),
                    Pm::ExercerOpcao { .. } => {
                        tr!("Opção de compra exercida: vale no próximo dia.")
                    }
                    Pm::RenovacaoAutomatica { teto: Some(_) } => {
                        tr!("Renovação automática ligada: vale a partir do próximo dia.")
                    }
                    Pm::RenovacaoAutomatica { teto: None } => {
                        tr!("Renovação automática desligada.")
                    }
                    Pm::Multar { .. } => {
                        tr!("Multa aplicada: o valor entra no caixa no próximo dia.")
                    }
                    Pm::Aposentar { .. } => {
                        tr!("Aposentadoria anunciada: o atleta se despede no próximo dia.")
                    }
                    Pm::Lance { .. } => tr!("Lance enviado: o maior lance no prazo leva o atleta."),
                    Pm::Peneira { .. } => {
                        tr!("Peneira decidida: os aprovados entram nos juniores no próximo dia.")
                    }
                };
                if matches!(pedido, Pm::Peneira { .. }) {
                    self.peneira.clear();
                }
                if let Some(c) = &mut self.career {
                    let r = c
                        .session
                        .send(uaifoot_engine::UserCommand::Mercado(pedido))
                        .map_err(|e| e.to_string());
                    self.done(r, ok);
                }
            }
            Action::PeneiraMarcar(i) => {
                if let Some(k) = self.peneira.iter().position(|&x| x == i) {
                    self.peneira.remove(k);
                } else {
                    self.peneira.push(i);
                }
            }
            _ => {}
        }
    }

    /// Partida: pre-jogo, ao vivo (substituicoes, intervalo, prelecao) e pos-jogo.
    /// So recebe as acoes deste grupo (o `act` filtra); o resto e ignorado.
    fn act_live(&mut self, a: Action) {
        match a {
            Action::LiveTab(all) => self.live.all_games = all,
            Action::LiveFormation(formation_id) => {
                let ok = trf!("Formação {} em campo.", formation_id);
                let command = uaifoot_engine::dto::LiveCommandDto::Formacao { formation_id };
                self.cmd(UserCommandDto::AoVivo { command }, &ok);
            }
            Action::OpenSubs => {
                // abre ou fecha a tela de substituicao; o jogo espera nela
                self.live.subs = if self.live.subs.is_some() {
                    None
                } else {
                    Some(None)
                };
                // a gaveta abre nas trocas; o rascunho de tatica nao aplicado se perde
                self.live.ext.tab = 0;
                self.live.ext.draft = None;
                // "Substituir" do modal do gol: o modal da lugar a troca
                self.live.goal_flash = 0.0;
                if !self.live.halftime {
                    self.live.paused = self.live.subs.is_some();
                }
            }
            Action::PickOut(id) => self.live.subs = Some(Some(id)),
            Action::SkipGoal => self.live.goal_flash = 0.0,
            Action::HoldGoal => {
                self.live.goal_flash = 0.0;
                self.live.paused = true;
            }
            Action::StartMatch => {
                self.live = LiveState::new(self.prefs.speed);
                // FU3 (desvio da UA decidido em 17/12/2026): o "Apito
                // inicial" ja solta a bola; um Espaco so do pre-jogo ao jogo
                self.live.paused = false;
                self.live.pitch = self
                    .career
                    .as_ref()
                    .and_then(|c| c.pre_match().shown().flatten())
                    .map(|m| {
                        let side = |s: &uaifoot_engine::dto::PreMatchClubDto| {
                            s.lineup.iter().map(|p| pitch::member(&p.player)).collect()
                        };
                        let rows = u8::try_from(m.grid.len()).unwrap_or(u8::MAX);
                        let cols = m
                            .grid
                            .first()
                            .map_or(0, |r| u8::try_from(r.len()).unwrap_or(u8::MAX));
                        pitch::Pitch::new([side(&m.home), side(&m.away)], (rows, cols))
                    });
                self.last_match = self
                    .career
                    .as_ref()
                    .and_then(|c| c.pre_match().shown().flatten())
                    .map(|m| m.match_id);
                self.go(Screen::Live);
            }
            Action::Speed(s) => {
                self.live.speed = s;
                self.live.paused = false;
            }
            Action::TogglePause => {
                // a lesao so sai com uma decisao (trocar ou seguir)
                if self.live.injury.is_some() {
                    return;
                }
                if self.live.halftime {
                    // o 2o tempo so comeca depois da prelecao
                    if !self.live.talked {
                        return;
                    }
                    self.live.halftime = false;
                    self.live.paused = false;
                    self.live.subs = None;
                } else {
                    self.live.paused = !self.live.paused;
                }
            }
            Action::Talk(t) => {
                let Some(c) = &mut self.career else { return };
                let r = c.team_talk(t);
                self.live.talked |= r.is_ok();
                self.done(r, tr!("Preleção feita: o time ouviu."));
            }
            Action::Posture(p) => {
                let Some(c) = &mut self.career else { return };
                let r = c.posture(p);
                self.done(r, tr!("Postura alterada."));
            }
            Action::Sub(sai, entra) => {
                let Some(c) = &mut self.career else { return };
                // F9 de 16/12: o aviso nomeia quem saiu e quem entrou
                let nome = |t: &uaifoot_engine::dto::LiveTeamDto, id: u32| {
                    t.players
                        .iter()
                        .find(|x| x.player.id == id)
                        .map(|x| x.player.name.clone())
                };
                let aviso = match c.live().ok().flatten().and_then(|m| m.user_team) {
                    Some(t) => match (nome(&t, sai), nome(&t, entra)) {
                        (Some(s), Some(e)) => trf!("Saiu {}, entrou {}.", s, e),
                        _ => tr!("Substituição feita.").into(),
                    },
                    None => tr!("Substituição feita.").into(),
                };
                let r = c.substitute(sai, entra);
                if r.is_ok() {
                    // na lesao a troca resolve e o jogo segue; senao a tela
                    // fica aberta para a proxima troca
                    if self.live.injury.take().is_some() {
                        self.live.subs = None;
                        self.live.paused = false;
                    } else {
                        self.live.subs = Some(None);
                    }
                }
                self.done(r, aviso);
            }
            Action::PlayHurt(p) => {
                let Some(c) = &mut self.career else { return };
                let r = c.play_hurt(p);
                if r.is_ok() {
                    self.live.injury = None;
                    self.live.subs = None;
                }
                self.done(r, tr!("Ele segue em campo, no sacrifício."));
            }
            Action::SkipMatch => {
                let Some(c) = &mut self.career else { return };
                if let Some(m) = c.pre_match().shown().flatten().map(|m| m.match_id).or(c
                    .live()
                    .shown()
                    .flatten()
                    .map(|m| m.match_id))
                {
                    self.last_match = Some(m);
                }
                match c.finish_match() {
                    Ok(t) => {
                        self.live.transition = t;
                        self.note_match_day_trophies();
                        self.go(Screen::PostMatch);
                    }
                    Err(e) => self.fail(e),
                }
            }
            Action::AfterMatch => {
                if let Some(Err(e)) = self.career.as_mut().map(Career::save) {
                    self.autosave_falhou = Some(e);
                }
                match self.live.transition.take() {
                    Some(AdvanceTransitionDto::SeasonEnd) => self.go(Screen::SeasonEnd),
                    Some(AdvanceTransitionDto::Dismissal) => self.go(Screen::Dismissal),
                    None => {
                        let s = self.rest_screen();
                        self.go(s);
                    }
                }
            }
            _ => {}
        }
    }
}

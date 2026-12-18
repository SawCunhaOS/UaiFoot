//! Editor de packs (épico 15): o estado da tela e as ações. Busca, edição e
//! validação são do motor ([`PackEditor`]); aqui só se escolhe o que pedir.

use uaifoot_engine::{
    EntrySource, Familiarity, ImagemPack, PackEdit, PackEditor, Position, StageDef, TraitId,
    Turnos, Uniforme,
};

use crate::{Field, Game, Screen, career};

/// Linhas por página nas listas.
pub const PAGE: usize = 40;

#[derive(Default)]
pub struct EditorState {
    pub ed: Option<PackEditor>,
    /// Os packs de [`career::installed_packs`]; vazio = o de exemplo.
    pub packs: Vec<String>,
    /// Índice em `packs` do pack aberto.
    pub open: Option<usize>,
    /// 0 clubes, 1 jogadores, 2 competições.
    pub tab: u8,
    /// `id` do registro aberto no detalhe.
    pub sel: Option<String>,
    pub page: usize,
    /// Nome sendo digitado e o `id` de quem ele renomeia.
    pub text: String,
    pub renaming: Option<String>,
    /// Clube a acrescentar numa competição, índice na lista de clubes.
    pub cand: usize,
    /// Story 17.3: pasta da base do Brasfoot (vazio = a padrão), os países
    /// a trazer (códigos separados por vírgula, vazio = todos; `None` = o
    /// padrão, [`BF_PAISES_PADRAO`]) e se o pack leva os escudos e camisas.
    pub bf_dir: String,
    pub bf_paises: Option<String>,
    pub bf_sem_imagens: bool,
    /// A importação rodando: o resultado chega por aqui.
    pub bf_job: Option<BfJob>,
    /// E24: edições aceitas desde que o pack abriu ou foi exportado.
    pub changes: usize,
    /// Story 17.1 (web): a imagem que o seletor de arquivos vai trocar.
    pub png_alvo: Option<(String, ImagemPack)>,
}

/// Story 17.3: a importação do Brasfoot numa thread e quando começou.
pub struct BfJob {
    pub job: std::thread::JoinHandle<Result<String, String>>,
    pub start: web_time::Instant,
    /// Segundos já mostrados na tela.
    pub shown: u64,
    /// A etapa em andamento e o pedido de cancelar.
    pub prog: std::sync::Arc<career::ProgressoBrasfoot>,
}

/// Story 17.3: os países que a importação traz sem o jogador escolher: o
/// pack do Brasil tem ~25 MB; o de todos, ~230 MB.
pub const BF_PAISES_PADRAO: &str = "BRA";

impl EditorState {
    /// Os países a importar, como o campo os mostra.
    pub fn bf_paises(&self) -> &str {
        self.bf_paises.as_deref().unwrap_or(BF_PAISES_PADRAO)
    }
}

/// A pasta padrão da base do Brasfoot: `~/Downloads/Brasfoot`.
pub fn bf_default_dir() -> String {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| {
            std::path::Path::new(&h)
                .join("Downloads")
                .join("Brasfoot")
                .display()
                .to_string()
        })
        .unwrap_or_default()
}

#[derive(Clone, Debug)]
pub enum Ed {
    /// Abre a tela e relista os packs.
    Start,
    Open(usize),
    Tab(u8),
    /// Abre o registro `id` na aba.
    Pick(u8, String),
    /// Página anterior (`-1`) ou seguinte (`1`).
    Page(i8),
    /// Começa a digitar o nome do registro `id`.
    Rename(String, String),
    /// Aplica o nome digitado.
    CommitName,
    NewClub,
    Edit(String, Op),
    /// Outro clube candidato a participante.
    Cand(i8),
    /// Grava o `.uaipack` com `pack_id` novo entre os instalados.
    Export,
    /// Story 17.3: digitar a pasta e os países do Brasfoot, com ou sem as
    /// imagens, importar.
    BfFocus,
    BfPaisesFocus,
    BfImagens,
    BfImport,
    /// Para a importação em andamento (nada se instala).
    BfCancel,
    /// Story 17.1: troca (`true`, pelo seletor de arquivo) ou tira o PNG do
    /// clube.
    Imagem(String, ImagemPack, bool),
}

impl Game {
    /// Story 17.3: começa a importação numa thread (a tela segue viva).
    #[cfg(not(target_arch = "wasm32"))]
    fn bf_start(&mut self) {
        let st = &mut self.editor;
        if st.bf_job.is_some() {
            return;
        }
        if st.bf_dir.trim().is_empty() {
            st.bf_dir = bf_default_dir();
        }
        let dir = std::path::PathBuf::from(st.bf_dir.trim());
        let args = career::args_brasfoot(st.bf_paises(), !st.bf_sem_imagens);
        let prog = std::sync::Arc::new(career::ProgressoBrasfoot::default());
        let p = std::sync::Arc::clone(&prog);
        let job = std::thread::spawn(move || career::import_brasfoot(&dir, &args, &p));
        st.bf_job = Some(BfJob {
            job,
            start: web_time::Instant::now(),
            shown: 0,
            prog,
        });
        self.ok(tr!("Importando a base do Brasfoot…"));
    }

    #[cfg(target_arch = "wasm32")]
    fn bf_start(&mut self) {
        self.fail(tr!("No navegador, importe o .uaipack gerado no PC.").to_owned());
    }

    /// Story 17.3: confere a importação a cada quadro; no fim, relista os
    /// packs e avisa. A cada segundo redesenha o tempo decorrido.
    pub fn bf_poll(&mut self) {
        let Some(job) = &mut self.editor.bf_job else {
            return;
        };
        if !job.job.is_finished() {
            let s = job.start.elapsed().as_secs();
            if s != job.shown {
                job.shown = s;
                self.dirty = true;
            }
            return;
        }
        let Some(job) = self.editor.bf_job.take() else {
            return;
        };
        if job.prog.cancelar.load(std::sync::atomic::Ordering::Relaxed) {
            return self.ok(tr!("Importação cancelada: nada foi instalado."));
        }
        let r = job
            .job
            .join()
            .unwrap_or_else(|_| Err(tr!("a importação parou sem resposta").to_owned()));
        match r {
            Ok(msg) => {
                self.editor.packs = career::installed_packs();
                self.wizard.packs.clone_from(&self.editor.packs);
                self.ok(trf!("{} Já aparece no Novo jogo.", msg));
            }
            Err(e) => self.fail(trf!("Importação recusada: {}", e)),
        }
    }

    /// Story 17.1: pede o PNG no diálogo nativo, numa thread (frente PQ); a
    /// escolha volta pelo `dialogo_poll` e vai ao [`Game::png_chegou`].
    #[cfg(not(target_arch = "wasm32"))]
    fn png_pedir(&mut self, clube: String, tipo: ImagemPack) {
        self.abrir_dialogo(move || career::Escolha::Png(clube, tipo, career::escolher_png()));
    }

    /// Story 17.1 (web): o seletor de arquivos; o PNG chega pelo
    /// `web::take_picked` e vai ao [`Game::png_chegou`].
    #[cfg(target_arch = "wasm32")]
    fn png_pedir(&mut self, clube: String, tipo: ImagemPack) {
        self.editor.png_alvo = Some((clube, tipo));
        if let Err(e) = crate::web::pick(".png", false) {
            self.fail(e);
        }
    }

    /// Story 17.1: o PNG escolhido vai ao motor, que o valida (só PNG, até
    /// 1 MB) antes de mudar o pack; a prévia muda no redesenho seguinte.
    pub fn png_chegou(&mut self, clube: String, tipo: ImagemPack, png: Vec<u8>) {
        let e = PackEdit::Imagem {
            clube,
            tipo,
            png: Some(png),
        };
        if self.apply_edit(e).is_some() {
            self.ok(tr!(
                "Imagem trocada. Exporte o pack para valer nos jogos novos."
            ));
        }
    }

    /// Manda a edição ao motor; o erro do pack aparece na tela, a recusa no aviso.
    fn apply_edit(&mut self, e: PackEdit) -> Option<String> {
        let ed = self.editor.ed.as_mut()?;
        match ed.edit(e) {
            Ok(id) => {
                self.editor.changes += 1;
                self.dirty = true;
                Some(id)
            }
            Err(e) => {
                self.fail(trf!("Edição recusada: {}", e));
                None
            }
        }
    }

    pub(crate) fn editor_act(&mut self, a: Ed) {
        let st = &mut self.editor;
        match a {
            Ed::Start => {
                st.packs = career::installed_packs();
                let first = st.ed.is_none();
                self.go(Screen::PackEditor);
                // um clique a menos: abre o de exemplo
                if first {
                    self.editor_act(Ed::Open(0));
                }
            }
            Ed::Open(i) => {
                let Some(name) = st.packs.get(i) else { return };
                let opened = career::read_pack(name)
                    .and_then(|b| PackEditor::open(&b).map_err(|e| e.to_string()));
                match opened {
                    Ok(ed) => {
                        *st = EditorState {
                            ed: Some(ed),
                            packs: std::mem::take(&mut st.packs),
                            open: Some(i),
                            ..EditorState::default()
                        };
                        self.ok(tr!("Pack aberto."));
                    }
                    // o pack aberto antes continua como estava
                    Err(e) => self.fail(trf!("Pack recusado: {}", e)),
                }
            }
            Ed::Tab(t) => {
                st.tab = t;
                st.sel = None;
                st.page = 0;
                self.filter.clear();
            }
            Ed::Pick(t, id) => {
                st.tab = t;
                st.sel = Some(id);
            }
            Ed::Page(d) => {
                st.page = st.page.saturating_add_signed(isize::from(d)).min(10_000);
            }
            Ed::Rename(id, atual) => {
                st.renaming = Some(id);
                st.text = atual;
                self.wizard.focus = Some(Field::EdName);
            }
            Ed::CommitName => {
                let (Some(ed), Some(id)) = (&st.ed, st.renaming.take()) else {
                    return;
                };
                let nome = st.text.trim().to_owned();
                let edit = match st.tab {
                    0 => ed.clube(&id).cloned().map(|mut c| {
                        c.nome = nome;
                        PackEdit::Clube(c)
                    }),
                    1 => ed.jogador(&id).map(|(c, j, junior)| {
                        let mut jogador = j.clone();
                        jogador.nome = nome;
                        PackEdit::Jogador {
                            clube: c.id.clone(),
                            junior,
                            jogador,
                        }
                    }),
                    _ => ed.competicao(&id).cloned().map(|mut c| {
                        c.nome = nome;
                        PackEdit::Competicao(c)
                    }),
                };
                if let Some(e) = edit {
                    self.apply_edit(e);
                }
            }
            Ed::Export => {
                let Some(ed) = &st.ed else { return };
                // o motor recusa enquanto houver erro de validacao
                let r = ed
                    .exportar()
                    .map_err(|e| trf!("Exportação recusada: {}", e))
                    .and_then(|(bytes, id)| career::install_pack(&bytes).map(|_| id));
                match r {
                    Ok(id) => {
                        st.changes = 0;
                        st.packs = career::installed_packs();
                        self.wizard.packs.clone_from(&st.packs);
                        self.ok(trf!("Exportado {}. Já aparece no Novo jogo.", id));
                    }
                    Err(e) => self.fail(e),
                }
            }
            Ed::BfFocus => {
                if st.bf_dir.is_empty() {
                    st.bf_dir = bf_default_dir();
                }
                self.wizard.focus = Some(Field::BfDir);
            }
            Ed::BfPaisesFocus => self.wizard.focus = Some(Field::BfPaises),
            Ed::BfImagens => st.bf_sem_imagens = !st.bf_sem_imagens,
            Ed::BfImport => self.bf_start(),
            Ed::BfCancel => {
                if let Some(job) = &st.bf_job {
                    job.prog
                        .cancelar
                        .store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            Ed::Cand(d) => st.cand = st.cand.wrapping_add_signed(isize::from(d)),
            Ed::Imagem(clube, tipo, true) => self.png_pedir(clube, tipo),
            Ed::Imagem(clube, tipo, false) => {
                self.apply_edit(PackEdit::Imagem {
                    clube,
                    tipo,
                    png: None,
                });
            }
            Ed::NewClub => {
                if let Some(id) = self.apply_edit(PackEdit::NovoClube {
                    nome: tr!("Novo clube").into(),
                }) {
                    self.editor_act(Ed::Pick(0, id.clone()));
                    self.editor_act(Ed::Rename(id, tr!("Novo clube").into()));
                }
            }
            Ed::Edit(id, op) => {
                let novo = matches!(op, Op::NovoJogador(_));
                let removido = matches!(op, Op::Remover);
                let edit = st.ed.as_ref().and_then(|ed| montar(ed, st.tab, &id, op));
                let Some(id) = edit.and_then(|e| self.apply_edit(e)) else {
                    return;
                };
                if novo {
                    // o jogador novo abre na aba de jogadores, pronto para o nome
                    self.editor_act(Ed::Pick(1, id.clone()));
                    self.editor_act(Ed::Rename(id, tr!("Novo jogador").into()));
                } else if removido {
                    self.editor.sel = None;
                }
            }
        }
    }
}

/// Uma mudança num registro do pack, montada aqui e validada no motor.
#[derive(Clone, Debug)]
pub enum Op {
    Uf(i8),
    /// Cor primária (`true`) ou secundária, um passo na paleta.
    Cor(bool, i8),
    Estadio(i8),
    NovoJogador(Position),
    Idade(i8),
    Clube(i8),
    Junior,
    /// Próxima familiaridade na posição (nenhuma, natural, adaptado, improvisado).
    Posicao(Position),
    /// Grupo e campo de `atributos`, e o passo.
    Atributo(String, String, i8),
    Potencial(i8),
    Caracteristica(String),
    Remover,
    /// Competição: tira o participante.
    SemParticipante(String),
    /// Competição: põe o clube nos participantes.
    Participante(String),
    /// Fase: turno único ou turno e returno.
    Turnos(usize),
    /// Fase e posição do desempate que sobe uma posição.
    Desempate(usize, usize),
    /// Fase, zona, início (`true`) ou fim, e o passo.
    Zona(usize, usize, bool, i8),
    /// Fase de entrada fixa: um clube a mais ou a menos.
    Vagas(usize, i8),
}

/// Paleta das cores de clube.
pub const PALETA: [&str; 12] = crate::ui::CLUB_PALETTE;

fn ciclo<T: PartialEq + Clone>(lista: &[T], atual: &T, passo: i8) -> Option<T> {
    let n = lista.len() as isize;
    if n == 0 {
        return None;
    }
    let i = lista
        .iter()
        .position(|x| x == atual)
        .map_or(-1, |i| i as isize);
    let j = (i + isize::from(passo)).rem_euclid(n);
    lista.get(j as usize).cloned()
}

/// A edição que `op` pede sobre o registro `id`; `None` se não se aplica.
fn montar(ed: &PackEditor, tab: u8, id: &str, op: Op) -> Option<PackEdit> {
    if tab == 0 {
        let c = ed.clube(id)?;
        let mut c = c.clone();
        match op {
            Op::Uf(d) => {
                let ufs: Vec<String> = crate::UFS.iter().map(|u| (*u).to_owned()).collect();
                c.estado = ciclo(&ufs, &c.estado.clone().unwrap_or_default(), d);
            }
            Op::Cor(primaria, d) => {
                let paleta: Vec<String> = PALETA.iter().map(|c| (*c).to_owned()).collect();
                let cor = if primaria {
                    &mut c.cores.primaria
                } else {
                    &mut c.cores.secundaria
                };
                *cor = ciclo(&paleta, cor, d)?;
                // uniformes seguem as cores: titular e reserva
                let (a, b) = (c.cores.primaria.clone(), c.cores.secundaria.clone());
                c.uniformes = vec![
                    Uniforme {
                        camisa: a.clone(),
                        calcao: b.clone(),
                        meiao: a.clone(),
                    },
                    Uniforme {
                        camisa: b.clone(),
                        calcao: a,
                        meiao: b,
                    },
                ];
            }
            Op::Estadio(d) => {
                let ids: Vec<String> = ed.estadios().into_iter().map(|e| e.0).collect();
                c.estadio = ciclo(&ids, &c.estadio, d)?;
            }
            Op::NovoJogador(posicao) => {
                return Some(PackEdit::NovoJogador {
                    clube: c.id,
                    nome: tr!("Novo jogador").into(),
                    posicao,
                });
            }
            _ => return None,
        }
        return Some(PackEdit::Clube(c));
    }
    if tab == 2 {
        return montar_competicao(ed, id, op);
    }
    let (c, j, junior) = ed.jogador(id)?;
    let (mut clube, mut j, mut junior) = (c.id.clone(), j.clone(), junior);
    match op {
        Op::Remover => return Some(PackEdit::RemoverJogador { id: j.id }),
        Op::Idade(d) => {
            let ano: i32 = j.nascimento.get(..4)?.parse().ok()?;
            let resto = j.nascimento.get(4..)?.replace("-02-29", "-02-28");
            j.nascimento = format!("{:04}{resto}", ano - i32::from(d));
        }
        Op::Clube(d) => {
            let ids: Vec<String> = ed
                .clubes("", 0, usize::MAX)
                .itens
                .into_iter()
                .map(|c| c.id)
                .collect();
            clube = ciclo(&ids, &clube, d)?;
        }
        Op::Junior => junior = !junior,
        Op::Posicao(p) => {
            use Familiarity::*;
            match j.posicoes.get(&p) {
                None => j.posicoes.insert(p, Natural),
                Some(Natural) => j.posicoes.insert(p, Adaptado),
                Some(Adaptado) => j.posicoes.insert(p, Improvisado),
                Some(Improvisado) => j.posicoes.remove(&p),
            };
        }
        Op::Atributo(grupo, campo, d) => {
            let mut v = serde_json::to_value(j.atributos).ok()?;
            let x = v.get_mut(&grupo)?.get_mut(&campo)?;
            let novo = (x.as_i64()? + i64::from(d)).clamp(1, 99);
            *x = novo.into();
            j.atributos = serde_json::from_value(v).ok()?;
        }
        Op::Potencial(d) => {
            j.potencial = (i16::from(j.potencial) + i16::from(d)).clamp(0, 255) as u8;
        }
        Op::Caracteristica(t) => {
            let t = TraitId(t);
            if let Some(i) = j.caracteristicas.iter().position(|x| *x == t) {
                j.caracteristicas.remove(i);
            } else {
                j.caracteristicas.push(t);
            }
        }
        _ => return None,
    }
    Some(PackEdit::Jogador {
        clube,
        junior,
        jogador: j,
    })
}

fn montar_competicao(ed: &PackEditor, id: &str, op: Op) -> Option<PackEdit> {
    let mut c = ed.competicao(id)?.clone();
    match op {
        Op::SemParticipante(clube) => c.participantes.retain(|x| *x != clube),
        Op::Participante(clube) => {
            if c.participantes.contains(&clube) {
                return None;
            }
            c.participantes.push(clube);
        }
        Op::Turnos(i) => {
            let l = liga(&mut c, i)?;
            l.turnos = match l.turnos {
                Turnos::Unico => Turnos::TurnoEReturno,
                Turnos::TurnoEReturno => Turnos::Unico,
            };
        }
        Op::Desempate(i, k) => {
            let l = liga(&mut c, i)?;
            if k == 0 || k >= l.desempates.len() {
                return None;
            }
            l.desempates.swap(k - 1, k);
        }
        Op::Zona(i, z, inicio, d) => {
            let zona = liga(&mut c, i)?.zonas.get_mut(z)?;
            let pos = if inicio {
                &mut zona.from_pos
            } else {
                &mut zona.to_pos
            };
            *pos = pos.saturating_add_signed(i16::from(d)).max(1);
        }
        Op::Vagas(i, d) => {
            let entrada = match c.fases.get_mut(i)? {
                StageDef::League(l) => &mut l.entrada,
                StageDef::Groups(g) => &mut g.liga.entrada,
                StageDef::Knockout(e) | StageDef::Playoff(e) | StageDef::Final(e) => &mut e.entrada,
            };
            let EntrySource::Fixed(n) = entrada else {
                return None;
            };
            *n = n.saturating_add_signed(i16::from(d));
        }
        _ => return None,
    }
    Some(PackEdit::Competicao(c))
}

fn liga(
    c: &mut uaifoot_engine::CompetitionDef,
    i: usize,
) -> Option<&mut uaifoot_engine::LeagueDef> {
    match c.fases.get_mut(i)? {
        StageDef::League(l) => Some(l),
        StageDef::Groups(g) => Some(&mut g.liga),
        _ => None,
    }
}

//! A carreira sem Bevy: cria, avanca, joga e grava pelo protocolo do motor.
//! Tudo aqui roda em teste headless (`cargo test`).

use std::fs;
use std::path::{Path, PathBuf};

use uaifoot_engine::dto::{
    AdvanceStopDto, AdvanceTransitionDto, MatchLiveDto, MatchStepOutcomeDto, MatchStepUntilDto,
    ModoJogoDto, NewGameRequest, PreMatchDto, UserCommandDto, advance_step, apply_user_command_dto,
    match_step,
};
use uaifoot_engine::novo_jogo::{AtributosTecnicoDto, CoachDraftDto, new_game_from_request};
use uaifoot_engine::views::career::{OffersView, SeasonEndView, offers_view, season_end_view};
use uaifoot_engine::views::competitions::{
    ScorerView, StandingView, group_tables_view, league_table_view,
};
use uaifoot_engine::views::home::{HomeView, home_view};
use uaifoot_engine::views::inbox::{InboxItemDto, InboxStatusDto, inbox_dto};
use uaifoot_engine::views::match_live::{match_live_dto, pre_match_dto};
use uaifoot_engine::{
    ClubId, ComandoAoVivo, GameSession, PackFiles, Posture, Prelecao, UserCommand, build_pack,
};
use uaifoot_engine::{FichaDto, FixedSaveOptions, ModoJogo};

pub type Res<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Por que o avanco automatico parou.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Dia normal: pode seguir.
    None,
    /// Dia de jogo do usuario.
    PreMatch,
    /// Sem clube e com propostas na mesa.
    Offers,
    /// Item urgente na caixa de entrada.
    Blocked,
    SeasonEnd,
    Dismissal,
    /// Evento que pede atencao (o dia ja fechou).
    Interrupt,
}

/// Um passo ao vivo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Live {
    Played,
    HalfTime,
    Injury { player: u32 },
    Finished,
}

struct SaveError(String);

impl From<uaifoot_engine::EngineError> for SaveError {
    fn from(e: uaifoot_engine::EngineError) -> Self {
        Self(e.to_string())
    }
}

/// Uma linha do ranking de tecnicos.
pub struct CoachRow {
    pub id: u32,
    /// `0` antes do primeiro calculo.
    pub pos: u32,
    pub var: i32,
    pub name: String,
    pub club: Option<(u32, String)>,
    pub rep: u16,
    pub salary: i64,
    pub me: bool,
}

pub struct Career {
    pub session: GameSession,
    /// Nome do arquivo do save, sem extensao (`<slot>.uaifoot`).
    pub slot: String,
}

/// Onde moram os saves: `$XDG_DATA_HOME/uaifoot`, `~/.local/share/uaifoot` ou `%APPDATA%\uaifoot`.
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("uaifoot")
}

fn save_path(slot: &str) -> PathBuf {
    data_dir().join(format!("{slot}.uaifoot"))
}

fn meta_path(slot: &str) -> PathBuf {
    data_dir().join(format!("{slot}.meta"))
}

/// Teto do arquivo lido do disco antes de decodificar (o save e comprimido).
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// Um save na pasta: o slot, o que o `.meta` conta e quando foi gravado.
#[derive(Clone, Debug, Default)]
pub struct SaveSlot {
    pub slot: String,
    pub coach: String,
    pub club: String,
    pub date: String,
    pub pack: String,
    /// Segundos desde 1970 da ultima gravacao (ordena a lista).
    pub modified: u64,
}

/// Os saves da pasta, do mais recente ao mais antigo.
pub fn list_saves() -> Vec<SaveSlot> {
    let Ok(dir) = fs::read_dir(data_dir()) else {
        return Vec::new();
    };
    let mut out: Vec<SaveSlot> = dir
        .filter_map(Result::ok)
        .filter_map(|e| {
            let path = e.path();
            if path.extension()? != "uaifoot" {
                return None;
            }
            let slot = path.file_stem()?.to_string_lossy().into_owned();
            let modified = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            // save antigo sem `.meta`: decodifica uma vez e grava o resumo
            if !meta_path(&slot).exists()
                && let Ok(c) = Career::load(&slot)
            {
                let _ = c.write_meta();
            }
            let meta: serde_json::Value = fs::read(meta_path(&slot))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            let field = |k: &str| meta[k].as_str().unwrap_or("—").to_owned();
            Some(SaveSlot {
                coach: field("coach"),
                club: field("club"),
                date: field("date"),
                pack: field("pack"),
                slot,
                modified,
            })
        })
        .collect();
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.slot.cmp(&b.slot)));
    out
}

/// Preferencias do aparelho (nao do save): tema claro, fonte em % e menos
/// movimento. Arquivo `prefs.txt` em [`data_dir`], uma `chave=valor` por linha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefs {
    pub light: bool,
    pub font_pct: u32,
    pub reduce_motion: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            light: false,
            font_pct: 100,
            reduce_motion: false,
        }
    }
}

impl Prefs {
    fn path() -> PathBuf {
        data_dir().join("prefs.txt")
    }

    pub fn parse(text: &str) -> Self {
        let mut p = Self::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            match k.trim() {
                "tema" => p.light = v.trim() == "claro",
                "fonte" => p.font_pct = v.trim().parse().unwrap_or(100),
                "movimento" => p.reduce_motion = v.trim() == "reduzido",
                _ => {}
            }
        }
        p
    }

    pub fn load() -> Self {
        fs::read_to_string(Self::path()).map_or_else(|_| Self::default(), |t| Self::parse(&t))
    }

    pub fn save(&self) -> Res<()> {
        let text = format!(
            "tema={}\nfonte={}\nmovimento={}\n",
            if self.light { "claro" } else { "escuro" },
            self.font_pct,
            if self.reduce_motion {
                "reduzido"
            } else {
                "normal"
            }
        );
        fs::create_dir_all(data_dir()).map_err(err)?;
        fs::write(Self::path(), text).map_err(err)
    }
}

pub fn has_save() -> bool {
    !list_saves().is_empty()
}

/// Um nome de arquivo livre a partir de `base` (`-2`, `-3`... se ja existe).
fn free_slot(base: &str) -> String {
    let clean = slug(base);
    let mut slot = clean.clone();
    let mut n = 2;
    while save_path(&slot).exists() {
        slot = format!("{clean}-{n}");
        n += 1;
    }
    slot
}

/// Nome de arquivo seguro: so letras e numeros, o resto vira `-`.
fn slug(base: &str) -> String {
    let clean: String = base
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_lowercase();
    if clean.is_empty() {
        "carreira".into()
    } else {
        clean
    }
}

/// Le e valida um `.uaifoot` (entrada nao confiavel: teto de tamanho, hash e versao).
fn read_save(path: &Path) -> Res<GameSession> {
    let len = fs::metadata(path).map_err(err)?.len();
    if len > MAX_FILE_BYTES {
        return Err(format!("arquivo grande demais ({len} bytes)"));
    }
    let bytes = fs::read(path).map_err(err)?;
    uaifoot_engine::load(&bytes).map_err(err)
}

pub fn delete_save(slot: &str) -> Res<()> {
    fs::remove_file(save_path(slot)).map_err(err)?;
    let _ = fs::remove_file(meta_path(slot));
    let _ = fs::remove_file(save_path(slot).with_extension("bak"));
    Ok(())
}

/// Pasta de onde `import_saves` le e para onde `export_save` copia.
pub fn exchange_dir() -> PathBuf {
    data_dir().join("troca")
}

/// Copia o save para `troca/` sem mexer no original; devolve o caminho.
pub fn export_save(slot: &str) -> Res<PathBuf> {
    let dir = exchange_dir();
    fs::create_dir_all(&dir).map_err(err)?;
    let to = dir.join(format!("{slot}.uaifoot"));
    fs::copy(save_path(slot), &to).map_err(err)?;
    Ok(to)
}

/// Importa cada `.uaifoot` de `troca/` que nao esteja na lista: valida antes de
/// copiar e renomeia se o nome colide. Devolve `(importados, recusados)`.
pub fn import_saves() -> Res<(Vec<String>, Vec<String>)> {
    let dir = exchange_dir();
    fs::create_dir_all(&dir).map_err(err)?;
    let (mut ok, mut bad) = (Vec::new(), Vec::new());
    for e in fs::read_dir(&dir).map_err(err)?.filter_map(Result::ok) {
        let path = e.path();
        if path.extension().is_none_or(|x| x != "uaifoot") {
            continue;
        }
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        match read_save(&path) {
            Ok(session) => {
                let slot = free_slot(&name);
                let mut c = Career { session, slot };
                c.save()?;
                let _ = fs::remove_file(&path);
                ok.push(c.slot);
            }
            Err(e) => bad.push(format!("{name}: {e}")),
        }
    }
    Ok((ok, bad))
}

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

/// O pack ficticio nacional, montado das fontes em `data/sample`.
// ponytail: le o pack do repositorio; um build distribuivel deve embutir o
// `.uaipack` pronto (o app web ja publica `sample-2027.uaipack`)
pub fn sample_pack() -> Res<(Vec<u8>, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sample");
    let mut files = PackFiles::new();
    read_dir(&dir, "", &mut files).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (pack, summary) = build_pack(&files).map_err(err)?;
    Ok((pack, summary.pack_id))
}

impl Career {
    pub fn new(seed: u64, coach: &str) -> Res<Self> {
        let (pack, pack_id) = sample_pack()?;
        let req = NewGameRequest {
            pack_id,
            seed,
            modo: ModoJogoDto::Carreira,
            coach: Some(CoachDraftDto {
                nome: coach.to_owned(),
                atributos: AtributosTecnicoDto {
                    tatica: 5,
                    leitura_de_jogo: 5,
                    motivacao: 5,
                    gestao_de_elenco: 5,
                    desenvolvimento: 5,
                    negociacao: 5,
                },
            }),
            options: None,
        };
        Ok(Self {
            session: new_game_from_request(&pack, &req).map_err(err)?,
            slot: free_slot(coach),
        })
    }

    /// Carreira com a ficha do assistente e as opcoes escolhidas nele.
    pub fn new_with(
        pack: &[u8],
        pack_id: &str,
        seed: u64,
        ficha: FichaDto,
        dificuldade: uaifoot_engine::DifficultyPreset,
        livre: bool,
        opts: &[uaifoot_engine::OpcaoAjustavel],
    ) -> Res<Self> {
        let fixas = FixedSaveOptions {
            pack_id: pack_id.to_owned(),
            seed,
            modo: if livre {
                ModoJogo::Livre
            } else {
                ModoJogo::Carreira
            },
            selecao_alvo: None,
        };
        let ficha_nome = ficha.nome.clone();
        let session = uaifoot_engine::new_game_com_dificuldade(
            pack,
            seed,
            fixas,
            "padrao",
            ficha,
            dificuldade,
        )
        .map_err(|e| {
            let s = e.to_string();
            if s.contains("pontos_invalidos") || s.contains("PontosInvalidos") {
                "Distribua exatamente 30 pontos entre os atributos.".to_owned()
            } else if s.contains("NomeVazio") || s.contains("nome") {
                format!("Ficha recusada: {s}")
            } else {
                s
            }
        })?;
        let slot = free_slot(&ficha_nome);
        let mut c = Self { session, slot };
        for o in opts {
            c.set_option(o.clone())?;
        }
        Ok(c)
    }

    /// Abre o save; se ele estiver estragado, abre a copia `.bak` do ultimo
    /// save bom (FR-20).
    pub fn load(slot: &str) -> Res<Self> {
        let path = save_path(slot);
        let session =
            read_save(&path).or_else(|e| read_save(&path.with_extension("bak")).map_err(|_| e))?;
        Ok(Self {
            session,
            slot: slot.to_owned(),
        })
    }

    /// Grava em arquivo temporario e renomeia: um save pela metade nunca
    /// substitui o anterior. Recusado com partida aberta. O `.meta` ao lado
    /// guarda o que a lista de saves mostra sem decodificar o mundo.
    pub fn save(&mut self) -> Res<()> {
        let path = save_path(&self.slot);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(err)?;
        }
        let tmp = path.with_extension("tmp");
        // o save anterior foi gravado inteiro: vira a copia de seguranca
        if path.is_file() {
            let _ = fs::copy(&path, path.with_extension("bak"));
        }
        self.session
            .autosave(|bytes: &[u8]| -> Result<(), SaveError> {
                fs::write(&tmp, bytes).map_err(|e| SaveError(e.to_string()))?;
                fs::rename(&tmp, &path).map_err(|e| SaveError(e.to_string()))
            })
            .map_err(|e| e.0)?;
        self.write_meta()
    }

    fn write_meta(&self) -> Res<()> {
        let meta = serde_json::json!({
            "coach": self.coach().map(|c| c.0).unwrap_or_default(),
            "club": self.home().club.map_or("Sem clube".into(), |c| c.name),
            "date": self.date(),
            "pack": self.session.sim_state().opcoes_fixas.pack_id,
        });
        fs::write(meta_path(&self.slot), meta.to_string()).map_err(err)
    }

    pub fn home(&self) -> HomeView {
        home_view(Some(self.session.sim_state()))
    }

    pub fn offers(&self) -> OffersView {
        offers_view(Some(self.session.sim_state())).unwrap_or(OffersView {
            mode: None,
            current_date: None,
            has_club: false,
            offers: Vec::new(),
            awaiting_next_batch: true,
            pending_response: false,
            free_clubs: Vec::new(),
            divisions: Vec::new(),
            states: Vec::new(),
        })
    }

    /// Desempregado, com proposta na mesa e nada respondido ainda.
    pub fn must_choose_offer(&self) -> bool {
        let o = self.offers();
        !o.has_club && !o.pending_response && !o.offers.is_empty()
    }

    pub fn accept_offer(&mut self, item_id: u32) -> Res<()> {
        apply_user_command_dto(
            &mut self.session,
            UserCommandDto::AceitarProposta { item_id },
        )
        .map_err(err)
    }

    pub fn my_club(&self) -> Option<ClubId> {
        self.home().club.map(|c| ClubId(c.id))
    }

    /// As tabelas abertas em que o clube do usuario joga: `(competicao, linhas)`;
    /// numa fase de grupos, so o grupo dele.
    /// As tabelas das competicoes do clube: nome, a tabela (o grupo do clube,
    /// numa fase de grupos) e a artilharia.
    pub fn my_tables(&self) -> Vec<(String, Vec<StandingView>, Vec<ScorerView>)> {
        let st = self.session.sim_state();
        let w = &st.world;
        let Some(club) = self.my_club() else {
            return Vec::new();
        };
        // as continentais aparecem mesmo sem o clube: o grupo dele ou o primeiro
        let continental = |fase: uaifoot_engine::FaseId| {
            w.competicoes
                .get(fase.competicao)
                .is_ok_and(|c| c.def.continental())
        };
        w.ligas
            .iter()
            .filter(|&(&fase, l)| l.clubes.contains(&club) || continental(fase))
            .filter_map(|(&fase, _)| {
                let nome = w.competicoes.get(fase.competicao).ok()?.def.nome.clone();
                if let Ok(t) = league_table_view(st, fase) {
                    return Some((nome, t.tabela, t.artilharia));
                }
                let g = group_tables_view(st, fase).ok()?;
                let mut grupos = g.grupos.into_iter();
                let primeiro = grupos.next()?;
                let grupo = if primeiro.iter().any(|r| r.clube == club) {
                    primeiro
                } else {
                    grupos
                        .find(|g| g.iter().any(|r| r.clube == club))
                        .unwrap_or(primeiro)
                };
                Some((nome, grupo, g.artilharia))
            })
            .collect()
    }

    pub fn squad(&self) -> Option<uaifoot_engine::SquadView> {
        uaifoot_engine::squad_dto(Some(self.session.sim_state())).ok()
    }

    /// A ficha em gaveta de qualquer atleta do mundo.
    /// Story 8-4: o atleta esta na lista de observados?
    pub fn watched(&self, id: u32) -> bool {
        let w = &self.session.sim_state().world;
        w.gestao.observados.contains(&uaifoot_engine::PlayerId(id))
    }

    /// Story 8-4: os observados, em ordem de ID: `(id, nome, clube)`.
    pub fn watchlist(&self) -> Vec<(u32, String, String)> {
        let w = &self.session.sim_state().world;
        w.gestao
            .observados
            .iter()
            .filter_map(|&id| {
                let p = w.jogadores.get(id).ok()?;
                let nome = w.nomes.get(p.nome).ok()?.to_owned();
                let clube = w
                    .clubes
                    .iter()
                    .find(|(_, c)| {
                        c.selecao.is_none()
                            && (c.profissionais.contains(&id) || c.juniores.contains(&id))
                    })
                    .and_then(|(_, c)| w.nomes.get(c.nome).ok())
                    .map_or_else(|| "Sem clube".to_owned(), str::to_owned);
                Some((id.0, nome, clube))
            })
            .collect()
    }

    pub fn player(&self, id: u32) -> Option<uaifoot_engine::dto::PlayerDrawerView> {
        uaifoot_engine::player_drawer_view(
            &self.session.sim_state().world,
            uaifoot_engine::PlayerId(id),
        )
        .ok()
    }

    pub fn inbox(&self) -> Vec<InboxItemDto> {
        inbox_dto(Some(self.session.sim_state())).items
    }

    /// O mes `offset` meses depois do atual.
    pub fn calendar(&self, offset: i32) -> Option<uaifoot_engine::CalendarView> {
        let d = self.session.sim_state().world.data;
        let m0 = d.year() * 12 + i32::from(d.month()) - 1 + offset;
        let req = uaifoot_engine::CalendarRequest {
            year: Some(m0.div_euclid(12)),
            month: u8::try_from(m0.rem_euclid(12) + 1).ok(),
            ..Default::default()
        };
        uaifoot_engine::calendar_view(Some(self.session.sim_state()), req).ok()
    }

    pub fn tactics(&self) -> Option<uaifoot_engine::dto::TacticsBoardView> {
        uaifoot_engine::views::tactics::tactics_board_dto(Some(self.session.sim_state())).ok()
    }

    pub fn command(&mut self, cmd: UserCommandDto) -> Res<()> {
        apply_user_command_dto(&mut self.session, cmd).map_err(err)
    }

    /// Notas do jogo encerrado `match_id`.
    pub fn ratings(&self, match_id: u32) -> Option<uaifoot_engine::MatchRatingsView> {
        uaifoot_engine::match_ratings_view(
            &self.session.sim_state().world,
            uaifoot_engine::MatchId(match_id),
        )
        .ok()
    }

    /// A competicao de uma partida marcada.
    pub fn competition_of(&self, match_id: u32) -> Option<u32> {
        let w = &self.session.sim_state().world;
        w.partidas
            .get(uaifoot_engine::MatchId(match_id))
            .ok()?
            .fase
            .map(|f| f.competicao.0)
    }

    /// `(nome, reputacao 0..=10_000)` do tecnico do usuario.
    pub fn coach(&self) -> Option<(String, u16)> {
        let w = &self.session.sim_state().world;
        let c = w.tecnicos.get(w.tecnico_do_usuario()?).ok()?;
        Some((w.nomes.get(c.nome).ok()?.to_owned(), c.reputacao))
    }

    pub fn clubs(&self, division: Option<u8>) -> Vec<uaifoot_engine::views::ClubRowView> {
        uaifoot_engine::views::clubs_view(&self.session.sim_state().world, division, "")
            .unwrap_or_default()
    }

    pub fn club_sheet(&self, id: u32) -> Option<uaifoot_engine::views::ClubSheetView> {
        uaifoot_engine::views::club_sheet_view(&self.session.sim_state().world, ClubId(id)).ok()
    }

    pub fn search(&self, q: &str) -> Vec<uaifoot_engine::views::SearchHit> {
        uaifoot_engine::views::search_view(&self.session.sim_state().world, q, 0, 30)
    }

    pub fn live_table(&self) -> Option<uaifoot_engine::views::LiveTableView> {
        uaifoot_engine::views::live_table_view(&self.session)
            .ok()
            .flatten()
    }

    pub fn coach_sheet(&self, id: u32) -> Option<uaifoot_engine::views::CoachSheetView> {
        let w = &self.session.sim_state().world;
        uaifoot_engine::views::coach_sheet_view(w, uaifoot_engine::CoachId(id)).ok()
    }

    pub fn competition_sheet(
        &self,
        id: u32,
    ) -> Option<uaifoot_engine::views::CompetitionSheetView> {
        uaifoot_engine::views::competition_sheet_view(
            self.session.sim_state(),
            uaifoot_engine::CompetitionId(id),
        )
        .ok()
    }

    pub fn round_team(&self, id: u32) -> Option<uaifoot_engine::views::RoundTeamView> {
        let w = &self.session.sim_state().world;
        uaifoot_engine::views::round_team_view(w, uaifoot_engine::CompetitionId(id))
            .ok()
            .flatten()
    }

    /// A edicao em andamento da competicao chamada `name` (a de fase aberta,
    /// senao a ultima): as mencoes trazem so o nome.
    pub fn competition_id(&self, name: &str) -> Option<u32> {
        let w = &self.session.sim_state().world;
        let open = |id| {
            w.ligas
                .keys()
                .chain(w.chaves.keys())
                .any(|f| f.competicao == id)
        };
        let ids: Vec<_> = w
            .competicoes
            .iter()
            .filter(|(_, c)| c.def.nome == name)
            .map(|(id, _)| id)
            .collect();
        ids.iter()
            .copied()
            .find(|&id| open(id))
            .or(ids.last().copied())
            .map(|id| id.0)
    }

    /// Ranking de tecnicos.
    pub fn coaches(&self) -> Vec<CoachRow> {
        let w = &self.session.sim_state().world;
        let req = uaifoot_engine::views::coaches::RankingTecnicosRequest {
            limit: 60,
            ..Default::default()
        };
        let me = w.tecnico_do_usuario();
        uaifoot_engine::views::coaches::ranking_tecnicos_view(w, &req)
            .linhas
            .into_iter()
            .filter_map(|l| {
                let c = w.tecnicos.get(l.coach_id).ok()?;
                let nome = w.nomes.get(c.nome).ok()?.to_owned();
                let clube = w
                    .clubes
                    .iter()
                    .find(|(_, k)| k.tecnico == l.coach_id && k.selecao.is_none())
                    .and_then(|(id, k)| Some((id.0, w.nomes.get(k.nome).ok()?.to_owned())));
                Some(CoachRow {
                    id: l.coach_id.0,
                    pos: l.posicao,
                    var: l.variacao,
                    name: nome,
                    club: clube,
                    rep: l.reputacao,
                    salary: l.salario_mercado.0,
                    me: Some(l.coach_id) == me,
                })
            })
            .collect()
    }

    pub fn national(&self) -> Result<uaifoot_engine::dto::ProgressoSelecaoDto, String> {
        uaifoot_engine::views::progresso_selecao_view(&self.session.sim_state().world).map_err(err)
    }

    /// As opcoes ja com os comandos na fila (a escolha aparece na hora).
    pub fn settings(&self) -> Option<uaifoot_engine::views::SaveOptionsView> {
        uaifoot_engine::views::settings_view(Some(self.session.sim_state())).adjustable
    }

    pub fn set_option(&mut self, o: uaifoot_engine::OpcaoAjustavel) -> Res<()> {
        self.session.send(UserCommand::DefinirOpcao(o)).map_err(err)
    }

    /// Story 14.2: inscreve no curso da proxima licenca, pago do patrimonio.
    pub fn enroll_course(&mut self) -> Res<()> {
        match self.session.send(UserCommand::InscreverCurso) {
            Err(uaifoot_engine::EngineError::Core(
                uaifoot_engine::CoreError::SaldoInsuficiente { falta },
            )) => Err(format!(
                "Patrimônio insuficiente para o curso: faltam {}.",
                crate::ui::money(falta.0)
            )),
            r => r.map(|_| ()).map_err(err),
        }
    }

    /// O historico permanente de premios (Story 14.3), do mais recente; so os
    /// do tecnico do usuario com `meus`.
    pub fn awards(&self, meus: bool) -> Vec<uaifoot_engine::views::PremioView> {
        let w = &self.session.sim_state().world;
        let quem = if meus {
            match w.tecnico_do_usuario() {
                Some(k) => Some(uaifoot_engine::Premiado::Tecnico(k)),
                None => return Vec::new(),
            }
        } else {
            None
        };
        uaifoot_engine::views::premios_view(w, quem, None)
    }

    /// O historico de carreira por decadas e os recordes (Story 14.4).
    pub fn career_history(&self) -> uaifoot_engine::views::HistoricoCarreiraView {
        uaifoot_engine::views::historico_carreira_view(&self.session.sim_state().world)
    }

    /// FR-53: os cargos vagos, `(clube, nome, selecao, desde dd/mm/aaaa)`.
    pub fn vacancies(&self) -> Vec<(u32, String, bool, String)> {
        let w = &self.session.sim_state().world;
        uaifoot_engine::vagas_abertas(w)
            .into_iter()
            .map(|v| {
                let nome = w
                    .clubes
                    .get(v.clube)
                    .ok()
                    .and_then(|c| w.nomes.get(c.nome).ok())
                    .unwrap_or("?")
                    .to_owned();
                let d = v.desde;
                (
                    v.clube.0,
                    nome,
                    matches!(v.cargo, uaifoot_engine::EmployerKind::Selecao(_)),
                    format!("{:02}/{:02}/{}", d.day(), d.month(), d.year()),
                )
            })
            .collect()
    }

    /// FR-53: candidata-se a vaga do clube (ou da selecao) `clube`.
    pub fn apply_vacancy(&mut self, clube: u32) -> Res<()> {
        let w = &self.session.sim_state().world;
        let vaga = uaifoot_engine::vagas_abertas(w)
            .into_iter()
            .find(|v| v.clube.0 == clube)
            .ok_or_else(|| "A vaga já foi preenchida.".to_owned())?;
        self.session
            .send(UserCommand::Candidatar(vaga.cargo))
            .map(|_| ())
            .map_err(|e| match e {
                uaifoot_engine::EngineError::Core(uaifoot_engine::CoreError::AcaoInvalida {
                    motivo,
                }) => format!("Candidatura não enviada: {motivo}."),
                e => err(e),
            })
    }

    /// Os seis atributos da ficha do tecnico do usuario (Story 14.1).
    pub fn coach_attrs(&self) -> Option<[(&'static str, u8); 6]> {
        let w = &self.session.sim_state().world;
        let t = w.tecnicos.get(w.tecnico_do_usuario()?).ok()?;
        Some(t.ficha.as_ref()?.atributos.lista())
    }

    /// Licenca da ficha, curso em andamento (licenca e `AAAA-MM-DD` do fim)
    /// e se a licenca esta suspensa por taxa em atraso.
    pub fn license(
        &self,
    ) -> Option<(
        uaifoot_engine::Licenca,
        Option<(uaifoot_engine::Licenca, String)>,
        bool,
    )> {
        let w = &self.session.sim_state().world;
        let l = w
            .tecnicos
            .get(w.tecnico_do_usuario()?)
            .ok()?
            .ficha
            .as_ref()?
            .licenca;
        let p = &w.patrimonio;
        let curso = p.curso.map(|c| {
            let d = c.conclusao;
            (
                c.destino,
                format!("{:02}/{:02}/{}", d.day(), d.month(), d.year()),
            )
        });
        Some((l, curso, p.taxa_pendente.is_some()))
    }

    /// Saldo e extrato por temporada do patrimonio do tecnico (FR-57).
    pub fn wealth(&self) -> uaifoot_engine::views::career::CoachWealthDto {
        uaifoot_engine::views::career::wealth_view(&self.session.sim_state().world)
    }

    pub fn career_view(&self) -> uaifoot_engine::CarreiraView {
        uaifoot_engine::carreira_view(&self.session.sim_state().world)
    }

    /// Itens urgentes que barram o avanco.
    pub fn blocking(&self) -> Vec<InboxItemDto> {
        inbox_dto(Some(self.session.sim_state()))
            .items
            .into_iter()
            .filter(|i| i.urgent && i.status == InboxStatusDto::Pending)
            .collect()
    }

    pub fn respond(&mut self, item_id: u32, opcao_id: u8) -> Res<()> {
        apply_user_command_dto(
            &mut self.session,
            UserCommandDto::ResponderInbox { item_id, opcao_id },
        )
        .map_err(err)
    }

    pub fn season_end(&self) -> SeasonEndView {
        season_end_view(Some(self.session.sim_state()))
    }

    pub fn pre_match(&self) -> Option<PreMatchDto> {
        pre_match_dto(Some(&self.session)).ok().flatten()
    }

    pub fn live(&self) -> Option<MatchLiveDto> {
        match_live_dto(Some(&self.session)).ok().flatten()
    }

    /// O que aconteceu no dia `day` (FR-19): resultados e eventos nao silenciosos.
    pub fn day_digest(
        &self,
        day: uaifoot_engine::Date,
    ) -> uaifoot_engine::views::home::DayDigestView {
        uaifoot_engine::views::home::day_digest_view(self.session.sim_state(), day)
    }

    pub fn today(&self) -> uaifoot_engine::Date {
        self.session.sim_state().world.data
    }

    pub fn date(&self) -> String {
        let d = self.session.sim_state().world.data;
        format!("{:02}/{:02}/{}", d.day(), d.month(), d.year())
    }

    /// Media dos 11 melhores `overall` do elenco profissional.
    pub fn club_strength(&self, club: u32) -> u8 {
        let Ok(v) = uaifoot_engine::squad_view(&self.session.sim_state().world, ClubId(club))
        else {
            return 0;
        };
        let mut o: Vec<u32> = v
            .professionals
            .iter()
            .map(|p| u32::from(p.overall))
            .collect();
        o.sort_unstable_by(|a, b| b.cmp(a));
        let top: Vec<u32> = o.into_iter().take(11).collect();
        u8::try_from(top.iter().sum::<u32>() / top.len().max(1) as u32).unwrap_or(0)
    }

    /// `(primaria, secundaria)` em `#rrggbb`.
    pub fn club_colors(&self, club: u32) -> (String, String) {
        self.session
            .sim_state()
            .world
            .clubes
            .get(ClubId(club))
            .map(|c| (c.cores.primaria.clone(), c.cores.secundaria.clone()))
            .unwrap_or_else(|_| ("#556b5e".into(), "#e8efea".into()))
    }

    /// Um dia. Com proposta a escolher nao avanca (a politica padrao recusaria).
    pub fn advance_day(&mut self) -> Res<Stop> {
        if self.must_choose_offer() {
            return Ok(Stop::Offers);
        }
        let step = advance_step(&mut self.session).map_err(err)?;
        if step.autosave_due {
            // ponytail: autosave sincrono no frame; mover para uma thread se pesar
            let _ = self.save();
        }
        Ok(match (step.transition, step.stop) {
            (Some(AdvanceTransitionDto::Dismissal), _) => Stop::Dismissal,
            (Some(AdvanceTransitionDto::SeasonEnd), _) => Stop::SeasonEnd,
            (_, Some(AdvanceStopDto::PreMatch)) => Stop::PreMatch,
            (_, Some(AdvanceStopDto::Blocked)) => Stop::Blocked,
            (_, Some(AdvanceStopDto::Interrupt)) => Stop::Interrupt,
            (_, None) if self.must_choose_offer() => Stop::Offers,
            (_, None) => Stop::None,
        })
    }

    fn step(&mut self, until: MatchStepUntilDto) -> Res<(Live, Option<AdvanceTransitionDto>)> {
        Ok(match match_step(&mut self.session, until).map_err(err)? {
            MatchStepOutcomeDto::Played => (Live::Played, None),
            MatchStepOutcomeDto::HalfTime => (Live::HalfTime, None),
            MatchStepOutcomeDto::Injury { player_id, .. } => {
                (Live::Injury { player: player_id }, None)
            }
            MatchStepOutcomeDto::DayClosed(d) => (Live::Finished, d.transition),
        })
    }

    /// Um minuto da partida aberta (o primeiro e o apito inicial).
    pub fn play_minute(&mut self) -> Res<(Live, Option<AdvanceTransitionDto>)> {
        self.step(MatchStepUntilDto::Minutes(1))
    }

    /// Ate o fim, com a politica padrao respondendo as pausas.
    pub fn finish_match(&mut self) -> Res<Option<AdvanceTransitionDto>> {
        Ok(self.step(MatchStepUntilDto::End)?.1)
    }

    fn ao_vivo(&mut self, c: ComandoAoVivo) -> Res<()> {
        self.session.send(UserCommand::AoVivo(c)).map_err(err)
    }

    pub fn team_talk(&mut self, talk: Prelecao) -> Res<()> {
        self.ao_vivo(ComandoAoVivo::Prelecao(talk))
    }

    pub fn posture(&mut self, p: Posture) -> Res<()> {
        self.ao_vivo(ComandoAoVivo::Postura(p))
    }

    pub fn substitute(&mut self, sai: u32, entra: u32) -> Res<()> {
        self.ao_vivo(ComandoAoVivo::Substituir {
            sai: uaifoot_engine::PlayerId(sai),
            entra: uaifoot_engine::PlayerId(entra),
        })
    }

    pub fn play_hurt(&mut self, player: u32) -> Res<()> {
        self.ao_vivo(ComandoAoVivo::SeguirNoSacrificio {
            jogador: uaifoot_engine::PlayerId(player),
        })
    }

    /// O reserva mais forte que pode entrar no lugar de `sai`, preferindo a
    /// mesma posicao.
    pub fn best_sub_for(&self, sai: u32) -> Option<u32> {
        let team = self.live()?.user_team?;
        let pos = team
            .players
            .iter()
            .find(|p| p.player.id == sai)
            .map(|p| p.player.pos.clone())?;
        team.players
            .iter()
            .filter(|p| p.player.slot.is_none() && p.player.block.is_none())
            .max_by_key(|p| (p.player.pos == pos, p.strength, p.player.condition))
            .map(|p| p.player.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferencias_leem_o_que_gravam_e_ignoram_lixo() {
        let p = Prefs::parse("tema=claro\nfonte=115\nmovimento=reduzido\nlixo\n");
        assert_eq!(
            p,
            Prefs {
                light: true,
                font_pct: 115,
                reduce_motion: true
            }
        );
        assert_eq!(Prefs::parse(""), Prefs::default());
    }

    /// Uma temporada inteira pelo caminho do jogador: aceita a primeira
    /// proposta, joga cada partida minuto a minuto (com preleção no intervalo)
    /// e chega ao fim da temporada.
    #[test]
    fn plays_a_full_season() -> Res<()> {
        let mut c = Career::new(7, "Teste")?;
        let (mut days, mut matches, mut interrupts) = (0, 0, 0);
        loop {
            days += 1;
            assert!(days < 800, "a temporada nao terminou");
            let stop = c.advance_day()?;
            match stop {
                Stop::Offers => {
                    let id = c.offers().offers[0].item_id;
                    c.accept_offer(id)?;
                }
                Stop::PreMatch => {
                    assert!(c.pre_match().is_some());
                    let mut minutes = 0;
                    loop {
                        minutes += 1;
                        assert!(minutes < 400);
                        match c.play_minute()?.0 {
                            Live::HalfTime => c.team_talk(Prelecao::CobrarIntensidade)?,
                            Live::Injury { player } => match c.best_sub_for(player) {
                                Some(entra) if c.substitute(player, entra).is_ok() => {}
                                _ => c.play_hurt(player)?,
                            },
                            Live::Finished => break,
                            Live::Played => {}
                        }
                    }
                    matches += 1;
                }
                Stop::SeasonEnd => break,
                Stop::Interrupt => interrupts += 1,
                Stop::Blocked => {
                    let items = c.blocking();
                    assert!(!items.is_empty());
                    for i in items {
                        let a = i
                            .actions
                            .iter()
                            .find(|a| a.is_default)
                            .ok_or("sem padrao")?;
                        c.respond(i.item_id, a.action_id)?;
                    }
                }
                Stop::Dismissal | Stop::None => {}
            }
        }
        assert!(matches >= 10, "{matches} jogos");
        assert!(c.season_end().has_season_end);
        assert!(!c.my_tables().is_empty());
        println!("{days} dias, {matches} jogos, {interrupts} interrupcoes");
        Ok(())
    }
}

#[cfg(test)]
mod side_tests {
    use super::*;

    /// O nome do slot nunca sai da pasta e um arquivo estragado e recusado.
    #[test]
    fn save_files_are_untrusted() -> Res<()> {
        assert_eq!(slug("../Zé da Silva!"), "zé-da-silva");
        assert_eq!(slug("///"), "carreira");
        let path =
            std::env::temp_dir().join(format!("uaifoot-ruim-{}.uaifoot", std::process::id()));
        fs::write(&path, b"isto nao e um save").map_err(err)?;
        let r = read_save(&path);
        let _ = fs::remove_file(&path);
        assert!(r.is_err());
        Ok(())
    }

    /// A classificacao ao vivo soma o placar do momento: depois de 90 minutos
    /// o usuario tem um jogo a mais que antes da rodada.
    #[test]
    fn live_table_counts_the_running_match() -> Res<()> {
        let mut c = Career::new(3, "Teste")?;
        for _ in 0..60 {
            match c.advance_day()? {
                Stop::Offers => {
                    let id = c.offers().offers[0].item_id;
                    c.accept_offer(id)?;
                }
                Stop::PreMatch => break,
                Stop::Blocked => {
                    for i in c.blocking() {
                        c.respond(i.item_id, 0)?;
                    }
                }
                _ => {}
            }
        }
        let me = c.my_club().ok_or("sem clube")?;
        for _ in 0..30 {
            c.play_minute()?;
        }
        let t = c.live_table().ok_or("sem tabela ao vivo")?;
        let jogos = |v: &[uaifoot_engine::views::StandingView]| {
            v.iter().find(|r| r.clube == me).map(|r| r.jogos)
        };
        assert_eq!(jogos(&t.agora), jogos(&t.antes).map(|j| j + 1));
        Ok(())
    }

    /// O lado do usuario no ao vivo e o mesmo do pre-jogo.
    #[test]
    fn live_user_side_matches_pre_match() -> Res<()> {
        for seed in 1..=12u64 {
            let mut c = Career::new(seed, "Teste")?;
            for _ in 0..60 {
                match c.advance_day()? {
                    Stop::Offers => {
                        let id = c.offers().offers[0].item_id;
                        c.accept_offer(id)?;
                    }
                    Stop::PreMatch => break,
                    Stop::Blocked => {
                        for i in c.blocking() {
                            c.respond(i.item_id, 0)?;
                        }
                    }
                    _ => {}
                }
            }
            let pre = c.pre_match().ok_or("sem pre-jogo")?;
            for _ in 0..200 {
                let (r, _) = c.play_minute()?;
                if r == Live::Finished {
                    break;
                }
                let live = c.live().ok_or("sem ao vivo")?;
                let u = &live.user_match;
                assert_eq!(
                    (pre.home.is_user, pre.away.is_user),
                    (u.home.is_user, u.away.is_user),
                    "seed {seed} minuto {} {:?}",
                    u.minute,
                    r
                );
            }
        }
        Ok(())
    }
}

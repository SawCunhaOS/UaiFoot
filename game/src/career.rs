//! A carreira sem Bevy: cria, avanca, joga e grava pelo protocolo do motor.
//! Tudo aqui roda em teste headless (`cargo test`).

use uaifoot_engine::dto::{
    AdvanceStopDto, AdvanceTransitionDto, MatchLiveDto, MatchStepOutcomeDto, MatchStepUntilDto,
    ModoJogoDto, NewGameRequest, PreMatchDto, UserCommandDto, advance_step, apply_user_command_dto,
    match_step,
};
use uaifoot_engine::novo_jogo::{AtributosTecnicoDto, CoachDraftDto, new_game_from_request};
#[cfg(not(target_arch = "wasm32"))]
use uaifoot_engine::storage::FileStorage;
use uaifoot_engine::storage::Storage;
use uaifoot_engine::views::career::{OffersView, SeasonEndView, offers_view, season_end_view};
use uaifoot_engine::views::competitions::{
    ScorerView, StandingView, group_tables_view, league_table_view,
};
use uaifoot_engine::views::home::{HomeView, home_view};
use uaifoot_engine::views::inbox::{InboxItemDto, InboxStatusDto, inbox_dto};
use uaifoot_engine::views::match_live::{match_live_dto, pre_match_dto};
use uaifoot_engine::{ClubId, ComandoAoVivo, GameSession, Posture, Prelecao, UserCommand};
use uaifoot_engine::{FichaDto, FixedSaveOptions, ModoJogo};

pub type Res<T> = Result<T, String>;

/// O erro na frase que o jogador le ([`crate::erros::mensagem`]); o texto
/// tecnico vai para o log.
fn err<E: std::fmt::Display + 'static>(e: E) -> String {
    crate::erros::mensagem(e)
}

/// Leva o resultado de uma view para a tela: o erro vira `None`, vai para o
/// log com o ponto que pediu a view (o bug nao some em silencio) e fica
/// anotado para o estado vazio da tela dizer o motivo
/// ([`crate::erros::view_falhou`]).
pub trait Shown<T> {
    fn shown(self) -> Option<T>;
}

impl<T> Shown<T> for Res<T> {
    #[track_caller]
    fn shown(self) -> Option<T> {
        let onde = std::panic::Location::caller();
        self.map_err(|e| {
            bevy::log::warn!("view falhou em {onde}: {e}");
            crate::erros::anotar_view(&e);
        })
        .ok()
    }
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
    Injury {
        player: u32,
    },
    /// K2: penalti a favor; nada andou e o jogo espera o batedor.
    Penalty {
        player: u32,
    },
    /// 4.3, item 6: o confronto foi aos penaltis e nenhuma cobranca saiu; a
    /// disputa so anda no proximo passo, uma cobranca por passo.
    Shootout,
    Finished,
}

struct SaveError(String);

impl From<uaifoot_engine::EngineError> for SaveError {
    fn from(e: uaifoot_engine::EngineError) -> Self {
        Self(err(e))
    }
}

/// Uma linha do ranking de tecnicos.
/// Nome, tabela, artilharia e assistencias de uma competicao do clube.
pub type MyTable = (String, Vec<StandingView>, Vec<ScorerView>, Vec<ScorerView>);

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
    /// Erro do ultimo autosave de [`Career::advance_day`], ate o host avisar
    /// o jogador (o jogo segue; so o aviso fica pendente).
    pub autosave_err: Option<String>,
    /// Aberto da copia `.bak` porque o principal nao decodificou: a proxima
    /// gravacao nao copia o principal estragado por cima do `.bak` bom.
    from_bak: bool,
    /// O dia de jogo do último save (abrir conta como salvo); `None` antes
    /// do primeiro. A 71d compara com o dia de hoje.
    pub salvo_em: Option<uaifoot_engine::Date>,
    /// As views que um redesenho pede mais de uma vez; vale so dentro de
    /// [`Career::redesenho`].
    memo: std::sync::Mutex<Memo>,
    /// Tela 78: os clubes para assumir no modo livre, calculados uma vez (o
    /// mundo do dia 0 não muda até a escolha; com o pack completo são
    /// milhares de clubes, caros demais para cada redesenho).
    escolha: std::sync::OnceLock<Vec<uaifoot_engine::novo_jogo::ClubeParaEscolha>>,
}

/// Cache de um redesenho: `home_view`, os itens que barram e os resumos do
/// dia sao calculados uma vez por quadro em vez de uma vez por painel. Fora
/// do redesenho (`ativo` falso) nada e guardado: o estado pode mudar.
#[derive(Default)]
struct Memo {
    ativo: bool,
    home: Option<HomeView>,
    blocking: Option<Vec<InboxItemDto>>,
    offers: Option<OffersView>,
    digests: std::collections::BTreeMap<
        uaifoot_engine::Date,
        uaifoot_engine::views::home::DayDigestView,
    >,
}

/// Onde moram os saves: `$XDG_DATA_HOME/uaifoot`, `~/.local/share/uaifoot` ou `%APPDATA%\uaifoot`.
#[cfg(all(not(test), not(target_arch = "wasm32")))]
pub fn data_dir() -> std::path::PathBuf {
    use std::path::PathBuf;
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("uaifoot")
}

/// Nos testes, [`data_dir`] nunca toca os saves de verdade: e uma pasta
/// temporaria por processo. Na primeira chamada apaga
/// as de rodadas anteriores: o libtest nao tem gancho de fim, e cada rodada
/// deixava a sua (eram 65 pastas, ~250 MB). So apaga a que ficou parada por
/// mais de uma hora, para nao pegar a de outra rodada em andamento (outro
/// worktree rodando os testes ao mesmo tempo).
#[cfg(all(test, not(target_arch = "wasm32")))]
pub fn data_dir() -> std::path::PathBuf {
    static LIMPA: std::sync::Once = std::sync::Once::new();
    let tmp = std::env::temp_dir();
    let mine = format!("uaifoot-testes-{}", std::process::id());
    LIMPA.call_once(|| {
        let Ok(dir) = std::fs::read_dir(&tmp) else {
            return;
        };
        for e in dir.filter_map(Result::ok) {
            let name = e.file_name().to_string_lossy().into_owned();
            let parada = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|d| d.as_secs() > 3600);
            if name.starts_with("uaifoot-testes-") && name != mine && parada {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    });
    tmp.join(mine)
}

/// Os saves: a pasta [`data_dir`] no desktop, o IndexedDB no navegador.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn store() -> &'static dyn Storage {
    static STORE: std::sync::LazyLock<FileStorage> =
        std::sync::LazyLock::new(|| FileStorage::new(data_dir()));
    &*STORE
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn store() -> &'static dyn Storage {
    &crate::web::IdbStorage
}

/// Grava um arquivo avulso ao lado dos saves (o relatorio de erro).
pub fn gravar_arquivo(name: &str, bytes: &[u8]) -> Res<()> {
    store().write(name, bytes).map_err(err)
}

pub(crate) fn save_name(slot: &str) -> String {
    format!("{slot}.uaifoot")
}

fn meta_name(slot: &str) -> String {
    format!("{slot}.meta")
}

fn bak_name(slot: &str) -> String {
    format!("{slot}.bak")
}

/// O PNG do escudo do clube do save, ao lado do `.meta`: a tela de título o
/// mostra sem abrir o save nem ler o pack (frente FU2). Fora do formato do
/// save: apagar o arquivo só volta ao escudo pelas cores.
fn escudo_name(slot: &str) -> String {
    format!("{slot}.escudo.png")
}

/// O PNG do escudo do save `slot`, se o clube tem escudo no pack.
pub fn escudo_do_save(slot: &str) -> Option<Vec<u8>> {
    store().read(&escudo_name(slot), MAX_PNG_BYTES).ok()
}

/// Teto do arquivo lido antes de decodificar (o save e comprimido).
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// Um save na pasta: o slot, o que o `.meta` conta e quando foi gravado.
#[derive(Clone, Debug, Default)]
pub struct SaveSlot {
    pub slot: String,
    pub coach: String,
    pub club: String,
    pub date: String,
    pub pack: String,
    /// Temporada do jogo (`—` num `.meta` antigo).
    pub season: String,
    /// Cores do clube para o escudo; `None` sem clube ou `.meta` antigo.
    pub colors: Option<(String, String)>,
    /// Versao do formato com que o save foi gravado (`0` = `.meta` antigo).
    pub format: u64,
    /// Gravado pelo autosave, nao por "Salvar".
    pub auto: bool,
    /// Segundos desde 1970 da ultima gravacao (ordena a lista).
    pub modified: u64,
}

impl SaveSlot {
    /// Story 16.1/16.2: abre nesta versão do jogo. O formato tem de ser o
    /// atual: até o release não há cadeia de migração (`PASSOS` vazio), e o
    /// `.meta` sem formato (`0`) é de um save que nem decodificou.
    pub fn compativel(&self) -> bool {
        self.format == u64::from(uaifoot_engine::FORMAT_VERSION)
    }
}

/// Story 16.1: o save que "Continuar" abre, o mais recente que abre nesta
/// versão; um mais novo incompatível (ou estragado) é pulado.
pub fn continuar(saves: &[SaveSlot]) -> Option<&SaveSlot> {
    saves.iter().find(|s| s.compativel())
}

/// Story 16.2: o filtro da tela Saves. `0` todos, `1` só os gravados por
/// "Salvar", `2` só os do autosave.
pub fn passa_filtro(s: &SaveSlot, filtro: u8) -> bool {
    match filtro {
        1 => !s.auto,
        2 => s.auto,
        _ => true,
    }
}

/// Os saves da pasta, do mais recente ao mais antigo.
pub fn list_saves() -> Vec<SaveSlot> {
    let store = store();
    let mut out: Vec<SaveSlot> = store
        .list()
        .into_iter()
        .filter_map(|(name, modified)| {
            let slot = name.strip_suffix(".uaifoot")?.to_owned();
            // save antigo sem `.meta`: decodifica uma vez e grava o resumo
            if !store.exists(&meta_name(&slot))
                && let Ok(c) = Career::load(&slot)
            {
                let _ = c.write_meta(false);
            }
            let meta: serde_json::Value = store
                .read(&meta_name(&slot), 1 << 16)
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            let field = |k: &str| meta[k].as_str().unwrap_or("—").to_owned();
            Some(SaveSlot {
                coach: field("coach"),
                club: field("club"),
                date: field("date"),
                pack: field("pack"),
                season: meta["season"]
                    .as_u64()
                    .map_or_else(|| "—".to_owned(), |s| s.to_string()),
                colors: meta["colors"].as_array().and_then(|c| {
                    Some((
                        c.first()?.as_str()?.to_owned(),
                        c.get(1)?.as_str()?.to_owned(),
                    ))
                }),
                format: meta["format"].as_u64().unwrap_or(0),
                auto: meta["auto"].as_bool().unwrap_or(false),
                slot,
                modified,
            })
        })
        .collect();
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.slot.cmp(&b.slot)));
    out
}

/// Preferencias do aparelho (nao do save): tema, fonte em %, menos
/// movimento, os volumes (FR-55; 0 = sem som), o idioma (FR-48) e, da tela 23
/// do prototipo (G9), o ritmo do avanco, as pausas da partida e a velocidade
/// padrao do ao vivo. Arquivo `prefs.txt` em [`data_dir`], uma `chave=valor`
/// por linha; chave desconhecida ou valor estragado fica no padrao.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefs {
    pub light: bool,
    /// Tema "Sistema": `light` segue o tema que o sistema avisar.
    pub system_theme: bool,
    pub font_pct: u32,
    pub reduce_motion: bool,
    /// Som da partida (apito, gol, cartao, troca e lesao), `0..=100`.
    pub volume: u32,
    /// Sons da interface (clique, avisos, mensagens; [`crate::audio::Sfx`]),
    /// `0..=100`.
    pub ui_volume: u32,
    pub lang: crate::i18n::Lang,
    pub ritmo: Ritmo,
    /// "Pausar a partida em": o gol segura o jogo 3 s.
    pub pause_goal: bool,
    /// "Pausar a partida em": a expulsao do seu time abre a troca e pausa.
    pub pause_red: bool,
    /// Velocidade inicial do ao vivo: 1 (1×), 2 (2×) ou 3 (4×).
    pub speed: u8,
}

/// Ritmo do avanco (5.2 decisao 3, tela 23): quanto cada dia fica no modal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ritmo {
    Lento,
    #[default]
    Normal,
    Rapido,
    /// Sem espera: os dias correm o mais rapido que o motor da.
    Instantaneo,
}

impl Ritmo {
    pub const ALL: [Ritmo; 4] = [
        Ritmo::Lento,
        Ritmo::Normal,
        Ritmo::Rapido,
        Ritmo::Instantaneo,
    ];

    /// Multiplicador do tempo de cada dia, em %: o Normal e o da decisao 3 da
    /// 5.2 (0,25 s comum, 0,6 s evento do clube, 1,0 s rodada).
    pub fn pct(self) -> u32 {
        match self {
            Ritmo::Lento => 200,
            Ritmo::Normal => 100,
            Ritmo::Rapido => 40,
            Ritmo::Instantaneo => 0,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Ritmo::Lento => "lento",
            Ritmo::Normal => "normal",
            Ritmo::Rapido => "rapido",
            Ritmo::Instantaneo => "instantaneo",
        }
    }
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            light: false,
            system_theme: false,
            font_pct: 100,
            reduce_motion: false,
            volume: 60,
            ui_volume: 60,
            lang: crate::i18n::Lang::Pt,
            ritmo: Ritmo::Normal,
            pause_goal: true,
            pause_red: true,
            speed: 1,
        }
    }
}

impl Prefs {
    const NAME: &str = "prefs.txt";

    pub fn parse(text: &str) -> Self {
        let mut p = Self::default();
        let vol = |v: &str| v.trim().parse::<u32>().unwrap_or(60).min(100);
        let on = |v: &str| v.trim() != "nao";
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            match k.trim() {
                "tema" => {
                    p.light = v.trim() == "claro";
                    p.system_theme = v.trim() == "sistema";
                }
                "fonte" => p.font_pct = v.trim().parse().unwrap_or(100),
                "movimento" => p.reduce_motion = v.trim() == "reduzido",
                "volume" => p.volume = vol(v),
                "volume_interface" => p.ui_volume = vol(v),
                "idioma" => p.lang = crate::i18n::Lang::from_code(v.trim()).unwrap_or_default(),
                "ritmo" => {
                    p.ritmo = Ritmo::ALL
                        .into_iter()
                        .find(|r| r.code() == v.trim())
                        .unwrap_or_default();
                }
                "pausar_gol" => p.pause_goal = on(v),
                "pausar_expulsao" => p.pause_red = on(v),
                "velocidade" => p.speed = v.trim().parse::<u8>().unwrap_or(1).clamp(1, 3),
                _ => {}
            }
        }
        p
    }

    pub fn load() -> Self {
        store()
            .read(Self::NAME, 1 << 12)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .map_or_else(Self::default, |t| Self::parse(&t))
    }

    pub fn save(&self) -> Res<()> {
        let yn = |b: bool| if b { "sim" } else { "nao" };
        let tema = match (self.system_theme, self.light) {
            (true, _) => "sistema",
            (false, true) => "claro",
            (false, false) => "escuro",
        };
        let text = format!(
            "tema={}\nfonte={}\nmovimento={}\nvolume={}\nvolume_interface={}\nidioma={}\n\
             ritmo={}\npausar_gol={}\npausar_expulsao={}\nvelocidade={}\n",
            tema,
            self.font_pct,
            if self.reduce_motion {
                "reduzido"
            } else {
                "normal"
            },
            self.volume,
            self.ui_volume,
            self.lang.code(),
            self.ritmo.code(),
            yn(self.pause_goal),
            yn(self.pause_red),
            self.speed,
        );
        store().write(Self::NAME, text.as_bytes()).map_err(err)
    }
}

/// Story 8.1 (frente FU3): a ordem, o filtro e as colunas escondidas de
/// uma tabela, como o jogador deixou.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tabela {
    /// A coluna ordenada e se e decrescente (o `Game::sort`).
    pub sort: Option<(u8, bool)>,
    pub filtro: String,
    /// As colunas escondidas, pela chave de ordenacao de cada tela.
    pub ocultas: Vec<u8>,
}

/// Story 8.1 (frente FU3): as escolhas das tabelas que voltam na proxima
/// sessao. Ficam no aparelho (arquivo `tabelas.txt` ao lado do `prefs.txt`),
/// nunca no save; uma linha `Tela=sort:3d;ocultas:5,6;filtro:texto` por tela
/// e `mercado=...` com os filtros da busca de Contratacoes. Linha estragada
/// fica no padrao. Nos testes nada vai ao disco: as jornadas rodam juntas no
/// mesmo processo e uma nao pode herdar a ordem da outra.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tabelas {
    pub por_tela: std::collections::BTreeMap<String, Tabela>,
    pub mercado: uaifoot_engine::views::BuscaFiltro,
}

impl Tabelas {
    const NAME: &str = "tabelas.txt";

    pub fn parse(text: &str) -> Self {
        let mut t = Self::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let k = k.trim();
            if k == "mercado" {
                t.mercado = parse_mercado(v);
            } else if !k.is_empty() {
                t.por_tela.insert(k.to_owned(), parse_tabela(v));
            }
        }
        t
    }

    pub fn texto(&self) -> String {
        let mut out = String::new();
        for (k, t) in &self.por_tela {
            let sort = t.sort.map_or(String::new(), |(c, d)| {
                format!("{c}{}", if d { "d" } else { "a" })
            });
            let ocultas: Vec<String> = t.ocultas.iter().map(u8::to_string).collect();
            // o filtro vai por ultimo: pode ter `;`
            out.push_str(&format!(
                "{k}=sort:{sort};ocultas:{};filtro:{}\n",
                ocultas.join(","),
                t.filtro.replace('\n', " ")
            ));
        }
        let m = &self.mercado;
        let opt = |v: Option<u64>| v.map_or(String::new(), |x| x.to_string());
        out.push_str(&format!(
            "mercado=setor:{};idade:{};forca:{};valor:{};livres:{}\n",
            opt(m.setor.map(u64::from)),
            opt(m.idade_max.map(u64::from)),
            m.forca_min,
            m.valor_max.map_or(String::new(), |v| v.0.to_string()),
            u8::from(m.so_livres),
        ));
        out
    }

    pub fn load() -> Self {
        if cfg!(test) {
            return Self::default();
        }
        store()
            .read(Self::NAME, 1 << 16)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .map_or_else(Self::default, |t| Self::parse(&t))
    }

    pub fn save(&self) -> Res<()> {
        if cfg!(test) {
            return Ok(());
        }
        store()
            .write(Self::NAME, self.texto().as_bytes())
            .map_err(err)
    }

    /// As escolhas da tela `tela` (o nome do `Screen`); padrao se nunca mudou.
    pub fn de(&self, tela: &str) -> Tabela {
        self.por_tela.get(tela).cloned().unwrap_or_default()
    }

    /// Guarda as escolhas de `tela`; `true` se algo mudou (e vale gravar).
    pub fn guardar(&mut self, tela: &str, t: Tabela) -> bool {
        if self.de(tela) == t {
            return false;
        }
        if t == Tabela::default() {
            self.por_tela.remove(tela);
        } else {
            self.por_tela.insert(tela.to_owned(), t);
        }
        true
    }
}

/// `sort:3d;ocultas:5,6;filtro:texto`, campos em qualquer ordem menos o
/// filtro, que vai ate o fim da linha.
fn parse_tabela(v: &str) -> Tabela {
    let mut t = Tabela::default();
    let (campos, filtro) = v.split_once("filtro:").unwrap_or((v, ""));
    t.filtro = filtro.chars().take(28).collect();
    for (k, x) in campos.split(';').filter_map(|c| c.split_once(':')) {
        match k.trim() {
            "sort" => {
                let x = x.trim();
                let desc = x.ends_with('d');
                t.sort = x
                    .trim_end_matches(['a', 'd'])
                    .parse::<u8>()
                    .ok()
                    .map(|c| (c, desc));
            }
            "ocultas" => {
                t.ocultas = x.split(',').filter_map(|n| n.trim().parse().ok()).collect();
            }
            _ => {}
        }
    }
    t
}

fn parse_mercado(v: &str) -> uaifoot_engine::views::BuscaFiltro {
    let mut m = uaifoot_engine::views::BuscaFiltro::default();
    for (k, x) in v.split(';').filter_map(|c| c.split_once(':')) {
        let x = x.trim();
        match k.trim() {
            "setor" => m.setor = x.parse::<u8>().ok().filter(|s| *s < 4),
            "idade" => m.idade_max = x.parse().ok(),
            "forca" => m.forca_min = x.parse().unwrap_or(0),
            "valor" => m.valor_max = x.parse().ok().map(uaifoot_core::Money),
            "livres" => m.so_livres = x == "1",
            _ => {}
        }
    }
    m
}

#[cfg(test)]
mod tabelas_testes {
    use super::{Tabela, Tabelas};

    #[test]
    fn tabelas_voltam_iguais_do_arquivo() {
        let mut t = Tabelas::default();
        t.guardar(
            "Squad",
            Tabela {
                sort: Some((3, true)),
                filtro: "Rub; a=b".into(),
                ocultas: vec![5, 6],
            },
        );
        t.guardar(
            "Clubs",
            Tabela {
                sort: Some((0, false)),
                ..Tabela::default()
            },
        );
        t.mercado.setor = Some(2);
        t.mercado.idade_max = Some(23);
        t.mercado.forca_min = 60;
        t.mercado.valor_max = Some(uaifoot_core::Money(5_000_000));
        t.mercado.so_livres = true;
        assert_eq!(Tabelas::parse(&t.texto()), t);
    }

    #[test]
    fn linha_estragada_fica_no_padrao() {
        let t = Tabelas::parse("Squad=sort:xx;ocultas:a,7\nlixo\nmercado=setor:9");
        assert_eq!(t.de("Squad").sort, None);
        assert_eq!(t.de("Squad").ocultas, vec![7]);
        assert_eq!(t.mercado.setor, None);
    }

    #[test]
    fn guardar_o_padrao_tira_a_tela() {
        let mut t = Tabelas::default();
        let s = Tabela {
            sort: Some((1, false)),
            ..Tabela::default()
        };
        assert!(t.guardar("Squad", s.clone()));
        assert!(!t.guardar("Squad", s));
        assert!(t.guardar("Squad", Tabela::default()));
        assert!(t.por_tela.is_empty());
    }
}

/// Há save que "Continuar" abre (story 16.1: um incompatível não conta).
pub fn has_save() -> bool {
    continuar(&list_saves()).is_some()
}

/// Um nome de arquivo livre a partir de `base` (`-2`, `-3`... se ja existe).
fn free_slot(base: &str) -> String {
    let clean = slug(base);
    let mut slot = clean.clone();
    let mut n = 2;
    while store().exists(&save_name(&slot)) {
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

/// Le e valida um save (entrada nao confiavel: teto de tamanho, hash e versao).
/// Save de formato anterior passa pela cadeia de migracao (story 15.5): o
/// original fica em `<nome>.v<N>.bak` antes de o migrado o substituir; se a
/// migracao falha, nada e gravado.
fn read_save(store: &dyn Storage, name: &str) -> Res<GameSession> {
    uaifoot_engine::load(&ler_bytes(store, name)?).map_err(err)
}

/// Os bytes do save `slot`, já migrados para o formato atual (tela 85b:
/// "Lendo o save", um quadro antes de montar o mundo).
pub fn ler_save(slot: &str) -> Res<Vec<u8>> {
    ler_bytes(store(), &save_name(slot))
}

fn ler_bytes(store: &dyn Storage, name: &str) -> Res<Vec<u8>> {
    let bytes = store.read(name, MAX_FILE_BYTES).map_err(err)?;
    let bytes = match uaifoot_engine::migrar_save(&bytes).map_err(err)? {
        None => bytes,
        Some(migrado) => {
            let versao = uaifoot_engine::versao_save(&bytes).map_err(err)?;
            store
                .write(&format!("{name}.v{versao}.bak"), &bytes)
                .map_err(|e| format!("backup do save antes da migração: {e}"))?;
            store.write(name, &migrado).map_err(err)?;
            migrado
        }
    };
    Ok(bytes)
}

pub fn delete_save(slot: &str) -> Res<()> {
    let store = store();
    store.remove(&save_name(slot)).map_err(err)?;
    let _ = store.remove(&meta_name(slot));
    let _ = store.remove(&bak_name(slot));
    let _ = store.remove(&escudo_name(slot));
    Ok(())
}

/// Grava cada arquivo que passa na validacao como um slot novo (renomeia se o
/// nome colide). Devolve `(importados, recusados)`.
pub fn import_files(files: Vec<(String, Vec<u8>)>) -> (Vec<String>, Vec<String>) {
    let (mut ok, mut bad) = (Vec::new(), Vec::new());
    for (name, bytes) in files {
        if name.ends_with(".uaipack") {
            match install_pack(&bytes) {
                Ok(pack) => ok.push(pack),
                Err(e) => bad.push(format!("{name}: {e}")),
            }
            continue;
        }
        let name = name.strip_suffix(".uaifoot").unwrap_or(&name).to_owned();
        let session = if bytes.len() as u64 > MAX_FILE_BYTES {
            Err(format!("arquivo grande demais ({} bytes)", bytes.len()))
        } else {
            // um save antigo entra ja migrado; o arquivo de fora nao muda
            uaifoot_engine::migrar_save(&bytes)
                .map_err(err)
                .and_then(|m| uaifoot_engine::load(m.as_deref().unwrap_or(&bytes)).map_err(err))
        };
        match session.and_then(|session| {
            let mut c = Career {
                session,
                slot: free_slot(&name),
                autosave_err: None,
                from_bak: false,
                salvo_em: None,
                memo: Default::default(),
                escolha: Default::default(),
            };
            c.save().map(|()| c.slot)
        }) {
            Ok(slot) => ok.push(slot),
            Err(e) => bad.push(format!("{name}: {e}")),
        }
    }
    (ok, bad)
}

/// Onde os saves moram e como entram e saem, para a tela de Saves.
#[cfg(not(target_arch = "wasm32"))]
pub fn saves_help() -> (String, String) {
    (
        data_dir().display().to_string(),
        tr!(
            "Importar abre o seletor de arquivos .uaifoot e .uaipack (cada um é validado antes \
             de entrar na lista). Exportar pergunta onde gravar o save."
        )
        .into(),
    )
}

#[cfg(target_arch = "wasm32")]
pub fn saves_help() -> (String, String) {
    (
        tr!("este navegador").into(),
        tr!(
            "Importar abre o seletor de arquivos .uaifoot e .uaipack (cada um é validado antes \
         de entrar na lista). Exportar baixa o save como arquivo."
        )
        .into(),
    )
}

/// Abre a pasta dos saves no gerenciador de arquivos do sistema (E23).
#[cfg(not(target_arch = "wasm32"))]
pub fn open_saves_folder() -> Res<()> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(err)?;
    let opener = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // spawn, nao output: o gerenciador segue aberto depois que o jogo volta
    std::process::Command::new(opener)
        .arg(&dir)
        .spawn()
        .map(drop)
        .map_err(|e| trf!("Não deu para abrir {}: {}", dir.display(), e))
}

/// Pasta de onde `import_saves` le e para onde `export_save` copia.
#[cfg(not(target_arch = "wasm32"))]
pub fn exchange_dir() -> std::path::PathBuf {
    data_dir().join("troca")
}

/// O diálogo nativo (`rfd`) de onde gravar, aberto em `troca/`; `None` se o
/// jogador cancelou. Nos testes não há janela: vai direto para `troca/`.
#[cfg(all(not(test), not(target_arch = "wasm32")))]
pub(crate) fn onde_exportar(name: &str) -> Option<std::path::PathBuf> {
    let _ = std::fs::create_dir_all(exchange_dir());
    rfd::FileDialog::new()
        .set_title(tr!("Exportar save"))
        .set_directory(exchange_dir())
        .set_file_name(name)
        .add_filter("UaiFoot", &["uaifoot"])
        .save_file()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn onde_exportar(name: &str) -> Option<std::path::PathBuf> {
    let _ = std::fs::create_dir_all(exchange_dir());
    Some(exchange_dir().join(name))
}

/// O diálogo nativo de escolher arquivos para importar, aberto em `troca/`;
/// `None` se o jogador cancelou. Nos testes, tudo o que está em `troca/`.
#[cfg(all(not(test), not(target_arch = "wasm32")))]
pub(crate) fn escolher_para_importar() -> Option<Vec<std::path::PathBuf>> {
    let _ = std::fs::create_dir_all(exchange_dir());
    rfd::FileDialog::new()
        .set_title(tr!("Importar saves e packs"))
        .set_directory(exchange_dir())
        .add_filter("UaiFoot", &["uaifoot", "uaipack"])
        .pick_files()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn escolher_para_importar() -> Option<Vec<std::path::PathBuf>> {
    let troca = FileStorage::new(exchange_dir());
    Some(
        troca
            .list()
            .into_iter()
            .map(|(n, _)| troca.dir().join(n))
            .collect(),
    )
}

/// Story 21.3: a tática escolhida no diálogo nativo, aberto em `troca/`
/// (onde o Exportar grava), entre todas as que houver; `None` se cancelou.
#[cfg(all(not(test), not(target_arch = "wasm32")))]
pub(crate) fn escolher_tatica() -> Option<std::path::PathBuf> {
    let _ = std::fs::create_dir_all(exchange_dir());
    rfd::FileDialog::new()
        .set_title(tr!("Importar tática"))
        .set_directory(exchange_dir())
        .add_filter("UaiFoot", &["json"])
        .pick_file()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
thread_local! {
    /// Nos testes não há diálogo: a tática "escolhida" vem daqui.
    pub static TATICA_ESCOLHIDA: std::cell::RefCell<Option<std::path::PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn escolher_tatica() -> Option<std::path::PathBuf> {
    TATICA_ESCOLHIDA.with(|t| t.borrow().clone())
}

/// Story 17.1: o PNG escolhido no diálogo nativo para o editor de packs;
/// `None` se o jogador cancelou. O arquivo passa do teto do motor só no
/// tamanho: a assinatura PNG quem confere é o editor.
#[cfg(all(not(test), not(target_arch = "wasm32")))]
pub fn escolher_png() -> Option<Res<Vec<u8>>> {
    let path = rfd::FileDialog::new()
        .set_title(tr!("Escolher imagem PNG"))
        .add_filter("PNG", &["png"])
        .pick_file()?;
    Some(ler_png(&path))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
thread_local! {
    /// Nos testes não há diálogo: o PNG "escolhido" vem daqui (`None` =
    /// cancelou). Por thread, como o `Ui` das jornadas.
    pub static PNG_ESCOLHIDO: std::cell::RefCell<Option<std::path::PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub fn escolher_png() -> Option<Res<Vec<u8>>> {
    let path = PNG_ESCOLHIDO.with(|p| p.borrow().clone())?;
    Some(ler_png(&path))
}

/// Lê o PNG do disco com o teto do editor (`MAX_IMAGEM_BYTES`), sem ler o
/// arquivo grande demais.
#[cfg(not(target_arch = "wasm32"))]
fn ler_png(path: &std::path::Path) -> Res<Vec<u8>> {
    let max = uaifoot_engine::MAX_IMAGEM_BYTES as u64;
    let tamanho = std::fs::metadata(path).map_err(err)?.len();
    if tamanho > max {
        return Err(trf!("{}: imagem maior que 1 MB", path.display()));
    }
    std::fs::read(path).map_err(err)
}

/// O que o diálogo nativo devolveu (N11 da 14D): ele roda numa thread
/// ([`crate::Game::dialogo`]) e o resto do fluxo segue no quadro.
#[cfg(not(target_arch = "wasm32"))]
pub enum Escolha {
    /// "Exportar": o save e o destino escolhido (`None` = cancelou).
    Exportar(String, Option<std::path::PathBuf>),
    /// "Importar": os arquivos escolhidos (`None` = cancelou).
    Importar(Option<Vec<std::path::PathBuf>>),
    /// "Importar tática" (frente PQ): o arquivo escolhido (`None` = cancelou).
    Tatica(Option<std::path::PathBuf>),
    /// Editor de packs (frente PQ): o clube, a imagem e o PNG lido (`None` =
    /// cancelou).
    Png(String, uaifoot_engine::ImagemPack, Option<Res<Vec<u8>>>),
}

/// Copia o save para `destino` (o que o diálogo nativo deu) sem mexer no
/// original; diz para onde foi.
#[cfg(not(target_arch = "wasm32"))]
pub fn exportar_para(slot: &str, destino: Option<std::path::PathBuf>) -> Res<String> {
    let Some(destino) = destino else {
        return Ok(tr!("Exportação cancelada.").into());
    };
    let bytes = store()
        .read(&save_name(slot), MAX_FILE_BYTES)
        .map_err(err)?;
    std::fs::write(&destino, &bytes).map_err(err)?;
    Ok(trf!("Exportado para {}", destino.display()))
}

/// Baixa o save como arquivo pelo navegador.
#[cfg(target_arch = "wasm32")]
pub fn export_save(slot: &str) -> Res<String> {
    let name = save_name(slot);
    let bytes = store().read(&name, MAX_FILE_BYTES).map_err(err)?;
    crate::web::download(&name, &bytes)?;
    Ok(trf!("Baixando {}", name))
}

/// Importa os `.uaifoot` e `.uaipack` escolhidos no diálogo nativo; os
/// arquivos de origem ficam onde estão. `None` quando o jogador cancela. O
/// jogo abre o diálogo numa thread e chama [`importar_de`]; este é o atalho
/// síncrono dos testes.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub fn import_saves() -> Res<Option<(Vec<String>, Vec<String>)>> {
    importar_de(escolher_para_importar())
}

/// Importa `arquivos` (o que o diálogo nativo deu; `None` = cancelou).
#[cfg(not(target_arch = "wasm32"))]
pub fn importar_de(
    arquivos: Option<Vec<std::path::PathBuf>>,
) -> Res<Option<(Vec<String>, Vec<String>)>> {
    let Some(arquivos) = arquivos else {
        return Ok(None);
    };
    let (mut ok, mut bad) = (Vec::new(), Vec::new());
    for caminho in arquivos {
        let name = caminho
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (mut o, mut b) = if name.ends_with(".uaipack") {
            // o pack (171-367 MB nos do Brasfoot) e validado e copiado por
            // streaming, sem passar inteiro pela memoria
            match install_pack_file(&caminho) {
                Ok(pack) => (vec![pack], Vec::new()),
                Err(e) => (Vec::new(), vec![format!("{name}: {e}")]),
            }
        } else if name.ends_with(".uaifoot") {
            match ler_limitado(&caminho, MAX_FILE_BYTES) {
                Ok(bytes) => import_files(vec![(name.clone(), bytes)]),
                Err(e) => (Vec::new(), vec![format!("{name}: {e}")]),
            }
        } else {
            continue;
        };
        ok.append(&mut o);
        bad.append(&mut b);
    }
    Ok(Some((ok, bad)))
}

/// Lê o arquivo de fora sem passar de `max` bytes (o save de fora não é
/// confiável).
#[cfg(not(target_arch = "wasm32"))]
fn ler_limitado(caminho: &std::path::Path, max: u64) -> Res<Vec<u8>> {
    use std::io::Read;
    let arquivo = std::fs::File::open(caminho).map_err(err)?;
    let mut bytes = Vec::new();
    arquivo.take(max + 1).read_to_end(&mut bytes).map_err(err)?;
    if bytes.len() as u64 > max {
        return Err(format!("arquivo grande demais (mais de {max} bytes)"));
    }
    Ok(bytes)
}

#[cfg(target_arch = "wasm32")]
pub fn import_saves() -> Res<Option<(Vec<String>, Vec<String>)>> {
    crate::web::pick_files()?;
    Ok(None)
}

/// Extensao das taticas exportadas (story 21.3).
pub const TACTIC_EXT: &str = ".uaitactic.json";

/// FU3: separa, dos arquivos escolhidos no seletor do navegador, as taticas
/// (`.uaitactic.json`) dos saves e packs, que seguem para o [`import_files`].
#[cfg(any(test, target_arch = "wasm32"))]
pub fn separar_taticas(
    files: Vec<(String, Vec<u8>)>,
) -> (Vec<(String, Vec<u8>)>, Vec<(String, Vec<u8>)>) {
    files
        .into_iter()
        .partition(|(n, _)| n.ends_with(TACTIC_EXT))
}

/// Onde as taticas vao e de onde voltam: `troca/` no desktop, o IndexedDB no
/// navegador.
#[cfg(not(target_arch = "wasm32"))]
fn tactic_store() -> FileStorage {
    FileStorage::new(exchange_dir())
}

#[cfg(target_arch = "wasm32")]
fn tactic_store() -> crate::web::IdbStorage {
    crate::web::IdbStorage
}

/// Packs instalados: o de exemplo (nome vazio) e os `.uaipack` exportados
/// pelo editor ou importados, na mesma pasta (ou IndexedDB) dos saves.
pub fn installed_packs() -> Vec<String> {
    let mut packs: Vec<String> = store()
        .list()
        .into_iter()
        .map(|(n, _)| n)
        .filter(|n| n.ends_with(".uaipack"))
        .collect();
    packs.sort();
    packs.insert(0, String::new());
    packs
}

/// Os bytes de um pack de [`installed_packs`].
pub fn read_pack(name: &str) -> Res<Vec<u8>> {
    if name.is_empty() {
        return sample_pack().map(|p| p.0);
    }
    store()
        .read(name, uaifoot_engine::MAX_PACK_BYTES)
        .map_err(err)
}

/// Le e valida um pack de [`installed_packs`] por streaming, sem o arquivo
/// inteiro na memoria (o `brasfoot-full-assets` tem 370 MB; o PC pode ter
/// 2 GB e a web tem teto de 2 GB). O pack volta sem os PNGs, que o jogo le
/// sob demanda ([`PackPngs`]).
pub fn open_pack(name: &str) -> Res<uaifoot_engine::Pack> {
    let pack = if name.is_empty() {
        uaifoot_engine::abrir_pack(PACK_PADRAO)
    } else {
        let leitor = uaifoot_engine::storage::StorageReader::new(store(), name).map_err(err)?;
        // 1 MB por leitura: o tar le cabecalhos de 512 bytes
        uaifoot_engine::abrir_pack(std::io::BufReader::with_capacity(1 << 20, leitor))
    };
    pack.map_err(err)
}

/// Nome do arquivo de um pack instalado, pelo `pack_id`
/// (`<nome>@<data>+<blake3 em 64 hex>`).
///
/// Frente VI: antes o slug era so cortado em 60 caracteres. Com nome longo,
/// o corte comia o hash, e dois packs editados do mesmo pack no mesmo dia
/// caiam no mesmo arquivo. Agora o nome de antes so vale quando o corte
/// guarda ao menos 16 hex do hash (64 bits; os packs ja instalados, como os
/// do Brasfoot, seguem com o mesmo nome); senao, 43 caracteres do slug e um
/// FNV-1a de 64 bits do `pack_id` inteiro.
pub(crate) fn pack_file(id: &str) -> String {
    let s = slug(id);
    let n = s.chars().count();
    let com_hash = id
        .rsplit_once('+')
        .is_some_and(|(_, h)| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    if n <= 60 || (com_hash && n <= 60 + 48) {
        return pack_file_legado(id);
    }
    let h = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!(
        "{}-{h:016x}.uaipack",
        s.chars().take(43).collect::<String>()
    )
}

/// O nome de antes da frente VI: o slug cortado em 60 caracteres.
fn pack_file_legado(id: &str) -> String {
    format!("{}.uaipack", slug(id).chars().take(60).collect::<String>())
}

/// O arquivo instalado do pack `id`: o de [`pack_file`] ou, se so ele
/// existir, o nome de antes da frente VI (pack de nome longo instalado por
/// uma versao anterior, cujos saves ainda apontam para ele).
pub(crate) fn pack_instalado(id: &str) -> String {
    let novo = pack_file(id);
    let velho = pack_file_legado(id);
    if store().len(&novo).is_err() && store().len(&velho).is_ok() {
        velho
    } else {
        novo
    }
}

/// Story 17.1: PNGs opcionais de um clube no pack (escudo e camisas 1 a 3).
#[derive(Clone, Debug, Default)]
pub struct ClubPngs {
    pub escudo: Option<Vec<u8>>,
    pub camisas: Vec<Vec<u8>>,
}

/// Teto de um PNG lido do pack (entrada nao confiavel); os do Brasfoot tem
/// de 3 a 12 KB.
const MAX_PNG_BYTES: u64 = 4 * 1024 * 1024;

/// Fase 0d: os PNGs do pack de um save, lidos um clube por vez do
/// `.uaipack` instalado (veja [`Career::pack_pngs`]).
pub struct PackPngs {
    pack: String,
    indice: uaifoot_engine::PackIndex,
    /// `ClubId` -> `origem` (o id textual dos caminhos `assets/`). Pelo id,
    /// nao pelo nome: dois clubes com o mesmo nome dividiam o PNG.
    slugs: std::collections::BTreeMap<u32, String>,
    /// Frente BF: `CompetitionId` -> caminho da taca (`assets/trofeus/`).
    trofeus: std::collections::BTreeMap<u32, String>,
}

impl PackPngs {
    /// A competicao tem taca no pack (senao, o trofeu padrao).
    pub fn tem_trofeu(&self, comp: u32) -> bool {
        self.trofeus.contains_key(&comp)
    }

    /// Le do disco so o PNG da taca da competicao.
    pub fn trofeu(&self, comp: u32) -> Option<Vec<u8>> {
        self.png(self.trofeus.get(&comp)?)
    }

    fn png(&self, path: &str) -> Option<Vec<u8>> {
        let &(pos, len) = self.indice.get(path)?;
        if len > MAX_PNG_BYTES {
            return None;
        }
        let mut buf = vec![0; usize::try_from(len).ok()?];
        store().read_at(&self.pack, pos, &mut buf).ok()?;
        Some(buf)
    }

    /// O clube tem escudo ou camisa no pack.
    pub fn tem(&self, clube: u32) -> bool {
        self.slugs.contains_key(&clube)
    }

    /// Le do disco (ou do IndexedDB) so os PNGs do clube.
    pub fn ler(&self, clube: u32) -> ClubPngs {
        let Some(s) = self.slugs.get(&clube) else {
            return ClubPngs::default();
        };
        let png = |path: String| self.png(&path);
        ClubPngs {
            escudo: png(format!("assets/escudos/{s}.png")),
            camisas: (1..=3)
                .filter_map(|n| png(format!("assets/camisas/{s}-{n}.png")))
                .collect(),
        }
    }
}

/// Instala o `.uaipack` do arquivo `origem` sem le-lo inteiro: copia por
/// streaming para um temporario na pasta de dados, valida a copia entrada por
/// entrada (entrada nao confiavel, e a copia nao muda mais) e renomeia.
/// Devolve o nome.
#[cfg(not(target_arch = "wasm32"))]
pub fn install_pack_file(origem: &std::path::Path) -> Res<String> {
    let len = std::fs::metadata(origem).map_err(err)?.len();
    if len > uaifoot_engine::MAX_PACK_BYTES {
        return Err(format!("arquivo grande demais ({len} bytes)"));
    }
    std::fs::create_dir_all(data_dir()).map_err(err)?;
    let tmp = data_dir().join("pack-instalando.uaipack.tmp");
    let validado = std::fs::copy(origem, &tmp).map_err(err).and_then(|_| {
        let f = std::fs::File::open(&tmp).map_err(err)?;
        let leitor = std::io::BufReader::with_capacity(1 << 20, f);
        let id = uaifoot_engine::abrir_pack(leitor)
            .map_err(err)?
            .manifest
            .pack_id;
        let name = pack_file(&id);
        std::fs::rename(&tmp, data_dir().join(&name)).map_err(err)?;
        Ok(name)
    });
    if validado.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    validado
}

/// Valida o `.uaipack` (entrada nao confiavel) e o guarda; devolve o nome.
/// Para um arquivo do disco, [`install_pack_file`] nao o le inteiro.
pub fn install_pack(bytes: &[u8]) -> Res<String> {
    let id = uaifoot_engine::validate_pack(bytes).map_err(err)?.pack_id;
    let name = pack_file(&id);
    store().write(&name, bytes).map_err(err)?;
    Ok(name)
}

/// Story 17.3: o `data-builder` que converte a base do Brasfoot. Ordem:
/// `UAIFOOT_DATA_BUILDER`, ao lado do executavel do jogo, o build do
/// workspace do motor (`target/release` ou `target/debug` do repositorio), no
/// `PATH`. O do repositorio vale para o jogo rodado com `cargo run`: ele mora
/// em `game/target/`, e o `data-builder` no `target/` da raiz (era o "nao
/// achei o data-builder" de 16/12/2026).
#[cfg(not(target_arch = "wasm32"))]
fn data_builder_exe() -> std::path::PathBuf {
    let name = format!("data-builder{}", std::env::consts::EXE_SUFFIX);
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target");
    std::env::var_os("UAIFOOT_DATA_BUILDER")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            let irmao = std::env::current_exe().ok()?.parent()?.join(&name);
            let candidatos = [
                irmao,
                repo.join("release").join(&name),
                repo.join("debug").join(&name),
            ];
            candidatos.into_iter().find(|c| c.is_file())
        })
        .unwrap_or_else(|| name.into())
}

/// O caminho digitado como o usuario cola: sem aspas em volta e com `~/`
/// no lugar da pasta pessoal.
#[cfg(not(target_arch = "wasm32"))]
fn caminho_digitado(dir: &std::path::Path) -> std::path::PathBuf {
    let s = dir.to_string_lossy();
    let s = s.trim().trim_matches(|c| c == '"' || c == '\'');
    match (s.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(resto), Some(home)) => std::path::Path::new(&home).join(resto),
        _ => s.into(),
    }
}

/// A pasta da base: a dada, ou a unica subpasta dela com `teams/` (o campo
/// vem com `~/Downloads/Brasfoot`, e a base costuma estar numa subpasta).
#[cfg(not(target_arch = "wasm32"))]
fn pasta_da_base(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    if dir.join("teams").is_dir() {
        return Some(dir.to_owned());
    }
    let mut achadas = std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.join("teams").is_dir());
    let unica = achadas.next()?;
    achadas.next().is_none().then_some(unica)
}

/// O andamento da importação do Brasfoot e o pedido de cancelar, entre a
/// thread da tela e a da importação.
#[derive(Debug, Default)]
pub struct ProgressoBrasfoot {
    /// `0` lendo a base, `1` montando o pack, `2` validando e instalando.
    pub etapa: std::sync::atomic::AtomicU8,
    /// O jogador pediu Cancelar: o importador é encerrado e nada se instala.
    pub cancelar: std::sync::atomic::AtomicBool,
}

/// Story 17.3: as opções do `data-builder brasfoot` para os países
/// escolhidos (códigos separados por vírgula; vazio = todos) e com ou sem os
/// escudos e camisas PNG.
#[cfg(not(target_arch = "wasm32"))]
pub fn args_brasfoot(paises: &str, imagens: bool) -> Vec<String> {
    let codigos: Vec<String> = paises
        .split(',')
        .map(|c| c.trim().to_uppercase())
        .filter(|c| !c.is_empty())
        .collect();
    let mut args = Vec::new();
    if !codigos.is_empty() {
        args.push("--countries".to_owned());
        args.push(codigos.join(","));
    }
    if !imagens {
        args.push("--no-assets".to_owned());
    }
    args
}

/// Story 17.3: converte a pasta do Brasfoot (so lida) num `.uaipack`, valida
/// e instala; devolve o resumo para o aviso. `args` sao as opcoes de
/// [`args_brasfoot`]. Lento: roda fora da thread da tela, contando as etapas
/// e atendendo o Cancelar em `prog`.
#[cfg(not(target_arch = "wasm32"))]
pub fn import_brasfoot(
    dir: &std::path::Path,
    args: &[String],
    prog: &ProgressoBrasfoot,
) -> Res<String> {
    import_brasfoot_com(&data_builder_exe(), dir, args, prog).map(|(msg, _)| msg)
}

/// [`import_brasfoot`] com o `data-builder` dado; devolve tambem o nome do
/// pack instalado.
#[cfg(not(target_arch = "wasm32"))]
fn import_brasfoot_com(
    exe: &std::path::Path,
    dir: &std::path::Path,
    args: &[String],
    prog: &ProgressoBrasfoot,
) -> Res<(String, String)> {
    use std::io::{BufRead, Read};
    use std::sync::atomic::Ordering::Relaxed;
    let dir = &caminho_digitado(dir);
    // um .uaipack ja convertido (ex.: por `data-builder brasfoot`) so e
    // validado e instalado, sem passar pelo importador
    if dir.is_file() && dir.extension().is_some_and(|e| e == "uaipack") {
        let name = install_pack_file(dir)?;
        return Ok((trf!("Importado(s): {}", &name), name));
    }
    let Some(dir) = pasta_da_base(dir) else {
        return Err(trf!(
            "{} não parece a base do Brasfoot: escolha a pasta com teams/ (e conf_ligas_nacionais/) ou um arquivo .uaipack.",
            dir.display()
        ));
    };
    let tmp = data_dir().join("brasfoot-importando.uaipack");
    std::fs::create_dir_all(data_dir()).map_err(err)?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("brasfoot")
        .arg("--input")
        .arg(&dir)
        .arg("--output")
        .arg(&tmp)
        .args(args);
    cmd.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| {
        // o pacote de release traz o data-builder ao lado do jogo: faltar e
        // instalacao incompleta, nao erro do jogador
        if e.kind() == std::io::ErrorKind::NotFound {
            trf!(
                "Não achei o importador do Brasfoot (data-builder, procurado em {}). Ele vem ao lado do executável do jogo: reinstale o UaiFoot ou indique o caminho em UAIFOOT_DATA_BUILDER.",
                exe.display()
            )
        } else {
            trf!(
                "Não deu para rodar o importador do Brasfoot ({}): {}",
                exe.display(),
                e
            )
        }
    })?;
    let (saida, erro) = (child.stdout.take(), child.stderr.take());
    // stdout e stderr lidos em threads próprias (o pipe cheio travaria o
    // importador); a linha "Base lida" marca o fim da leitura
    let (status, stdout, stderr) = std::thread::scope(|s| {
        let out = s.spawn(|| {
            let mut t = String::new();
            for l in saida
                .map(std::io::BufReader::new)
                .into_iter()
                .flat_map(BufRead::lines)
                .map_while(Result::ok)
            {
                if l.starts_with("Base lida") {
                    prog.etapa.store(1, Relaxed);
                }
                t.push_str(&l);
                t.push('\n');
            }
            t
        });
        let err = s.spawn(|| {
            let mut t = String::new();
            if let Some(mut e) = erro {
                let _ = e.read_to_string(&mut t);
            }
            t
        });
        // ponytail: espera em passos de 100 ms; o Cancelar leva até isso
        let status = loop {
            if prog.cancelar.load(Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            match child.try_wait() {
                Ok(Some(st)) => break Some(Ok(st)),
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
                Err(e) => break Some(Err(e)),
            }
        };
        (
            status,
            out.join().unwrap_or_default(),
            err.join().unwrap_or_default(),
        )
    });
    let ok = match status {
        None => {
            let _ = std::fs::remove_file(&tmp);
            return Err(tr!("cancelada").into());
        }
        Some(st) => st.map_err(err)?.success(),
    };
    if !ok {
        let _ = std::fs::remove_file(&tmp);
        return Err(stderr.trim().to_owned());
    }
    prog.etapa.store(2, Relaxed);
    let name = install_pack_file(&tmp);
    let _ = std::fs::remove_file(&tmp);
    let name = name?;
    let linha = |k: &str| {
        stdout
            .lines()
            .find_map(|l| l.trim().strip_prefix(k))
            .map_or("?", str::trim)
            .to_owned()
    };
    let msg = trf!(
        "Importado {}: {} clubes, {} competições, {} arquivo(s) ignorado(s).",
        name,
        linha("Clubes:"),
        linha("Competicoes:"),
        linha("Arquivos ignorados:")
    );
    Ok((msg, name))
}

/// O pack padrao, embutido no binario pelo `build.rs` (o de exemplo, ou o
/// da release com `UAIFOOT_PACK`): o mesmo no desktop e no wasm.
pub fn sample_pack() -> Res<(Vec<u8>, String)> {
    let id = uaifoot_engine::validate_pack(PACK_PADRAO)
        .map_err(err)?
        .pack_id;
    Ok((PACK_PADRAO.to_vec(), id))
}

/// Os bytes do pack padrao embutido (veja [`sample_pack`]).
const PACK_PADRAO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/padrao.uaipack"));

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
            autosave_err: None,
            from_bak: false,
            salvo_em: None,
            memo: Default::default(),
            escolha: Default::default(),
        })
    }

    /// Carreira com a ficha do assistente e as opcoes escolhidas nele, do
    /// pack ja lido por [`open_pack`].
    pub fn new_with(
        pack: uaifoot_engine::Pack,
        seed: u64,
        ficha: FichaDto,
        dificuldade: uaifoot_engine::DifficultyPreset,
        livre: bool,
        opts: &[uaifoot_engine::OpcaoAjustavel],
        recorte: &uaifoot_engine::Recorte,
    ) -> Res<Self> {
        let fixas = FixedSaveOptions {
            pack_id: pack.manifest.pack_id.clone(),
            seed,
            modo: if livre {
                ModoJogo::Livre
            } else {
                ModoJogo::Carreira
            },
            selecao_alvo: ficha.selecao_alvo,
        };
        let ficha_nome = ficha.nome.clone();
        let session = uaifoot_engine::new_game_do_pack(
            pack,
            seed,
            fixas,
            "padrao",
            ficha,
            dificuldade,
            recorte,
        )
        .map_err(|e| {
            let s = e.to_string();
            if s.contains("pontos_invalidos") || s.contains("PontosInvalidos") {
                tr!("Distribua exatamente 30 pontos entre os atributos.").to_owned()
            } else if s.contains("NomeVazio") || s.contains("nome") {
                trf!("Ficha recusada: {}", s)
            } else {
                s
            }
        })?;
        let slot = free_slot(&ficha_nome);
        let mut c = Self {
            session,
            slot,
            autosave_err: None,
            from_bak: false,
            salvo_em: None,
            memo: Default::default(),
            escolha: Default::default(),
        };
        for o in opts {
            c.set_option(o.clone())?;
        }
        Ok(c)
    }

    /// Abre o save; se ele estiver estragado, abre a copia `.bak` do ultimo
    /// save bom (FR-20).
    pub fn load(slot: &str) -> Res<Self> {
        let store = store();
        let (session, from_bak) = match read_save(store, &save_name(slot)) {
            Ok(s) => (s, false),
            Err(e) => (read_save(store, &bak_name(slot)).map_err(|_| e)?, true),
        };
        let session_date = session.sim_state().world.data;
        Ok(Self {
            session,
            slot: slot.to_owned(),
            autosave_err: None,
            from_bak,
            salvo_em: Some(session_date),
            memo: Default::default(),
            escolha: Default::default(),
        })
    }

    /// Abre só o save principal, sem cair na cópia (tela 85: o jogador
    /// decide se abre a `.bak`).
    pub fn load_main(slot: &str) -> Res<Self> {
        Self::de_bytes(slot, &ler_save(slot)?)
    }

    /// Monta a carreira do `slot` com os bytes de [`ler_save`] (tela 85b:
    /// "Montando o mundo").
    pub fn de_bytes(slot: &str, bytes: &[u8]) -> Res<Self> {
        let session = uaifoot_engine::load(bytes).map_err(err)?;
        Ok(Self::aberta(slot, session, false))
    }

    /// Abre a cópia `.bak` do último save bom (FR-20, tela 85); a próxima
    /// gravação não a sobrescreve com o principal estragado.
    pub fn load_bak(slot: &str) -> Res<Self> {
        let session = read_save(store(), &bak_name(slot))?;
        Ok(Self::aberta(slot, session, true))
    }

    fn aberta(slot: &str, session: GameSession, from_bak: bool) -> Self {
        let session_date = session.sim_state().world.data;
        Self {
            session,
            slot: slot.to_owned(),
            autosave_err: None,
            from_bak,
            salvo_em: Some(session_date),
            memo: Default::default(),
            escolha: Default::default(),
        }
    }

    /// Grava em arquivo temporario e renomeia: um save pela metade nunca
    /// substitui o anterior. Recusado com partida aberta. O `.meta` ao lado
    /// guarda o que a lista de saves mostra sem decodificar o mundo.
    pub fn save(&mut self) -> Res<()> {
        self.write(false)
    }

    /// Grava a carreira que o assistente acabou de criar, como autosave: fechar
    /// o jogo antes do primeiro autosave (ou com ele desligado) nao perde o
    /// tecnico. Se falhar, o motivo fica em `autosave_err`.
    pub fn salvar_criacao(&mut self) {
        self.autosave_err = self.write(true).err();
    }

    /// [`Career::save`]; `auto` marca na lista de saves que veio do autosave.
    fn write(&mut self, auto: bool) -> Res<()> {
        let store = store();
        let name = save_name(&self.slot);
        // o save anterior foi gravado inteiro: vira a copia de seguranca.
        // Aberto do `.bak`, o principal esta estragado e nao entra nela.
        if !self.from_bak
            && let Ok(old) = store.read(&name, MAX_FILE_BYTES)
        {
            // a copia e de seguranca: falhar nao impede o save, mas fica no log
            if let Err(e) = store.write(&bak_name(&self.slot), &old) {
                bevy::log::warn!("a copia .bak de {} nao gravou: {e}", self.slot);
            }
        }
        self.session
            .autosave(|bytes: &[u8]| -> Result<(), SaveError> {
                store
                    .write(&name, bytes)
                    .map_err(|e| SaveError(e.to_string()))
            })
            .map_err(|e| e.0)?;
        // o principal agora e bom: volta a ser a copia da proxima gravacao
        self.from_bak = false;
        self.salvo_em = Some(self.session.sim_state().world.data);
        self.write_meta(auto)
    }

    fn write_meta(&self, auto: bool) -> Res<()> {
        let club = self.home().club;
        let colors = club.as_ref().map(|c| {
            let (a, b) = self.club_colors(c.id);
            [a, b]
        });
        let club_id = club.as_ref().map(|c| c.id);
        self.write_escudo(club_id);
        let meta = serde_json::json!({
            "coach": self.coach().map(|c| c.0).unwrap_or_default(),
            "club": club.map_or(tr!("Sem clube").into(), |c| c.name),
            "date": self.date(),
            "season": self.session.sim_state().world.season,
            "colors": colors,
            "club_id": club_id,
            "format": uaifoot_engine::FORMAT_VERSION,
            "auto": auto,
            "pack": self.session.sim_state().opcoes_fixas.pack_id,
        });
        store()
            .write(&meta_name(&self.slot), meta.to_string().as_bytes())
            .map_err(err)
    }

    /// Grava o PNG do escudo ao lado do `.meta` quando o clube muda (ou o
    /// arquivo falta): ler o índice do pack pesa (~200 ms no pack completo),
    /// então só na primeira gravação e na troca de clube. Sem escudo no pack,
    /// apaga o antigo. Falhar só deixa o escudo pelas cores.
    fn write_escudo(&self, club_id: Option<u32>) {
        let store = store();
        let nome = escudo_name(&self.slot);
        let anterior: Option<u32> = store
            .read(&meta_name(&self.slot), 1 << 16)
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .and_then(|m| m["club_id"].as_u64())
            .and_then(|v| u32::try_from(v).ok());
        if anterior == club_id && (club_id.is_none() || store.exists(&nome)) {
            return;
        }
        let png = club_id.and_then(|id| self.pack_pngs()?.ler(id).escudo);
        // ponytail: o PNG do pack como veio (até MAX_PNG_BYTES); reduzir
        // para 64 px se a pasta de saves pesar
        let _ = match png {
            Some(b) => store.write(&nome, &b),
            None => store.remove(&nome),
        };
    }

    /// Fase 0d: de onde vem os PNGs do pack do save, sem ler o pack: o
    /// indice dos cabecalhos, o clube de cada nome que tem PNG e as
    /// competicoes com taca (frente BF). `None` se o
    /// pack nao esta instalado ou nao traz PNG (o de exemplo nao traz).
    /// Frente BF: o tipo da competicao, que escolhe a cor do trofeu padrao
    /// (sem taca no pack).
    pub fn trophy_kind(&self, comp: u32) -> crate::ui::Taca {
        use crate::ui::Taca;
        let w = &self.session.sim_state().world;
        match w.competicoes.get(uaifoot_engine::CompetitionId(comp)) {
            Ok(c) if c.def.continental() => Taca::Continental,
            Ok(c) if c.def.estado.is_some() => Taca::Estadual,
            Ok(c) if c.def.divisao.is_some() => Taca::Liga,
            _ => Taca::Copa,
        }
    }

    pub fn pack_pngs(&self) -> Option<PackPngs> {
        let pack = pack_instalado(&self.session.sim_state().opcoes_fixas.pack_id);
        let store = store();
        let len = store.len(&pack).ok()?;
        // le em janelas de 64 KB: cada leitura abre o arquivo, e os cabecalhos
        // de PNGs pequenos caem varios na mesma janela (50 mil entradas no
        // pack full: ~200 ms lendo um cabecalho por vez)
        let mut janela = (0u64, Vec::new());
        let indice = uaifoot_engine::index_pack(len, |pos, bloco| {
            let dentro = |j: &(u64, Vec<u8>)| {
                let fim = pos + bloco.len() as u64;
                pos >= j.0 && fim <= j.0 + j.1.len() as u64
            };
            if !dentro(&janela) {
                let n = (len - pos).min(64 * 1024) as usize;
                janela = (pos, vec![0; n]);
                if store.read_at(&pack, pos, &mut janela.1).is_err() {
                    return false;
                }
            }
            let ini = (pos - janela.0) as usize;
            janela.1.get(ini..ini + bloco.len()).is_some_and(|s| {
                bloco.copy_from_slice(s);
                true
            })
        })
        .ok()?;
        let w = &self.session.sim_state().world;
        let mut slugs = std::collections::BTreeMap::new();
        for (id, c) in w.clubes.iter() {
            let Some(slug) = &c.origem else {
                continue;
            };
            let s = slug.as_str();
            let tem = |p: String| indice.contains_key(&p);
            if tem(format!("assets/escudos/{s}.png")) || tem(format!("assets/camisas/{s}-1.png")) {
                slugs.insert(id.0, s.to_owned());
            }
        }
        let trofeus: std::collections::BTreeMap<u32, String> = w
            .competicoes
            .iter()
            .map(|(id, c)| (id.0, format!("assets/trofeus/{}.png", c.def.id)))
            .filter(|(_, p)| indice.contains_key(p))
            .collect();
        (!slugs.is_empty() || !trofeus.is_empty()).then_some(PackPngs {
            pack,
            indice,
            slugs,
            trofeus,
        })
    }

    pub fn home(&self) -> HomeView {
        self.lembrar(
            |m| &mut m.home,
            || home_view(Some(self.session.sim_state())),
        )
    }

    /// Roda `f` (o redesenho, que so le a carreira) com as views em cache:
    /// cada uma e calculada uma vez e o cache e esvaziado no fim.
    pub fn redesenho<T>(&self, f: impl FnOnce() -> T) -> T {
        let ativar = |ativo| {
            if let Ok(mut m) = self.memo.lock() {
                *m = Memo {
                    ativo,
                    ..Memo::default()
                };
            }
        };
        ativar(true);
        let out = f();
        ativar(false);
        out
    }

    /// O `campo` do cache no redesenho, calculado na primeira vez; fora dele,
    /// so `calcular`. O `Mutex` so fica travado para ler e gravar o campo:
    /// `calcular` roda solto, entao pode chamar outro metodo com cache sem
    /// travar o jogo.
    fn lembrar<T: Clone>(
        &self,
        campo: impl Fn(&mut Memo) -> &mut Option<T>,
        calcular: impl FnOnce() -> T,
    ) -> T {
        if let Ok(mut m) = self.memo.lock() {
            if !m.ativo {
                drop(m);
                return calcular();
            }
            if let Some(v) = campo(&mut m) {
                return v.clone();
            }
        }
        let v = calcular();
        if let Ok(mut m) = self.memo.lock()
            && m.ativo
        {
            *campo(&mut m) = Some(v.clone());
        }
        v
    }

    /// Tela 78: os clubes que o modo livre deixa assumir; vazio fora da
    /// escolha aberta (ver [`OffersView::free_clubs`]).
    pub fn clubes_para_escolha(&self) -> &[uaifoot_engine::novo_jogo::ClubeParaEscolha] {
        self.escolha.get_or_init(|| {
            let w = &self.session.sim_state().world;
            let mut v = uaifoot_engine::novo_jogo::clubes_para_escolha(w)
                .map_err(|e| bevy::log::warn!("clubes para escolha: {e}"))
                .unwrap_or_default();
            // os de fora (só para as continentais) não se assumem, como em
            // `OffersView::free_clubs`
            v.retain(|c| !w.clubes_estrangeiros.contains(&c.clube));
            v
        })
    }

    /// O nome do país `id` no mundo (vazio quando não há).
    pub fn nome_do_pais(&self, id: uaifoot_engine::NationId) -> String {
        let w = &self.session.sim_state().world;
        w.selecoes
            .get(id)
            .ok()
            .and_then(|n| w.nomes.get(n.nome).ok())
            .map(str::to_owned)
            .unwrap_or_default()
    }

    pub fn offers(&self) -> OffersView {
        self.lembrar(
            |m| &mut m.offers,
            || {
                let v = offers_view(Some(self.session.sim_state()))
                    .map_err(err)
                    .shown();
                v.unwrap_or(OffersView {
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
            },
        )
    }

    /// Desempregado, com proposta na mesa e nada respondido ainda. Consulta
    /// barata: nao monta a [`OffersView`] (centenas de ms no pack full).
    pub fn must_choose_offer(&self) -> bool {
        uaifoot_engine::views::career::tem_proposta_a_escolher(&self.session.sim_state().world)
    }

    /// De quantos em quantos dias o autosave grava (`0`: desligado).
    pub fn autosave_days(&self) -> u16 {
        self.session.sim_state().world.opcoes.autosave_dias
    }

    /// 71d: há dias jogados desde o último save (ou nunca salvou)?
    pub fn unsaved(&self) -> bool {
        self.salvo_em != Some(self.session.sim_state().world.data)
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
    /// numa fase de grupos), a artilharia e as assistencias (FR-54).
    pub fn my_tables(&self) -> Vec<MyTable> {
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
                    return Some((nome, t.tabela, t.artilharia, t.assistencias));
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
                Some((nome, grupo, g.artilharia, g.assistencias))
            })
            .collect()
    }

    pub fn squad(&self) -> Res<uaifoot_engine::SquadView> {
        uaifoot_engine::squad_dto(Some(self.session.sim_state())).map_err(err)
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
                    .map_or_else(|| tr!("Sem clube").to_owned(), str::to_owned);
                Some((id.0, nome, clube))
            })
            .collect()
    }

    pub fn player(&self, id: u32) -> Res<uaifoot_engine::dto::PlayerDrawerView> {
        uaifoot_engine::player_drawer_view(
            &self.session.sim_state().world,
            uaifoot_engine::PlayerId(id),
        )
        .map_err(err)
    }

    pub fn inbox(&self) -> Vec<InboxItemDto> {
        inbox_dto(Some(self.session.sim_state())).items
    }

    /// Tela 04: as ofertas de patrocinio abertas do clube, por cota e da
    /// melhor para a pior (`InboxView::patrocinios`).
    pub fn sponsor_offers(&self) -> Vec<uaifoot_engine::views::inbox::PatrocinioPendenteView> {
        uaifoot_engine::views::inbox::inbox_view(&self.session.sim_state().world).patrocinios
    }

    /// C11: as decisoes pendentes, de uma fonte so (o selo da barra, a aba
    /// "Pendentes" da Caixa e o Inicio mostram este numero): os itens
    /// pendentes da Caixa mais uma linha por cota de patrocinio que ainda tem
    /// oferta aberta sem resposta na fila (prancha 04b: uma linha por cota).
    pub fn pending_count(&self) -> usize {
        let itens = self
            .inbox()
            .iter()
            .filter(|i| i.status == InboxStatusDto::Pending)
            .count();
        let ofertas = self.sponsor_offers();
        let cotas = uaifoot_core::gestao::patrocinio::Cota::ALL
            .into_iter()
            .filter(|&k| ofertas.iter().any(|o| o.termos.cota == k && !o.na_fila))
            .count();
        itens + cotas
    }

    /// O mes `offset` meses depois do atual.
    pub fn calendar(&self, offset: i32) -> Res<uaifoot_engine::CalendarView> {
        let d = self.session.sim_state().world.data;
        let m0 = d.year() * 12 + i32::from(d.month()) - 1 + offset;
        let req = uaifoot_engine::CalendarRequest {
            year: Some(m0.div_euclid(12)),
            month: u8::try_from(m0.rem_euclid(12) + 1).ok(),
            ..Default::default()
        };
        uaifoot_engine::calendar_view(Some(self.session.sim_state()), req).map_err(err)
    }

    /// Partidas: os jogos do clube do usuario na temporada atual, em ordem
    /// de data (no mesmo dia, na ordem do Calendario), numa consulta so.
    /// Plano perf E: antes a tela pedia 25 meses de [`Career::calendar`], e
    /// cada um recalculava a agenda. Sem clube, vazio (como o Calendario).
    pub fn season_matches(&self) -> Res<Vec<uaifoot_engine::CalendarEntryView>> {
        let Some(clube) = self.my_club() else {
            return Ok(Vec::new());
        };
        let filtro = uaifoot_engine::CalendarFilter {
            clube: Some(clube),
            ..Default::default()
        };
        let mut v = uaifoot_engine::agenda_view(self.session.sim_state(), filtro)
            .map_err(err)?
            .entradas;
        v.retain(|e| matches!(e.kind, uaifoot_engine::CalendarEntryKind::Match { .. }));
        Ok(v)
    }

    pub fn tactics(&self) -> Res<uaifoot_engine::dto::TacticsBoardView> {
        uaifoot_engine::views::tactics::tactics_board_dto(Some(self.session.sim_state()))
            .map_err(err)
    }

    /// Grava a tatica em vigor como `<clube>.uaitactic.json`; diz onde.
    pub fn export_tactic(&self) -> Res<String> {
        let bytes = uaifoot_engine::exportar_tatica(&self.session).map_err(err)?;
        let club = self.home().club.map_or_else(|| "tatica".into(), |c| c.name);
        let name = format!("{}{TACTIC_EXT}", slug(&club));
        tactic_store().write(&name, &bytes).map_err(err)?;
        #[cfg(not(target_arch = "wasm32"))]
        let name = exchange_dir().join(name).display().to_string();
        // FU3: no navegador a tatica tambem baixa como arquivo, para ir a
        // outro aparelho (antes so ficava no IndexedDB)
        #[cfg(target_arch = "wasm32")]
        crate::web::download(&name, &bytes)?;
        Ok(name)
    }

    /// FU3 (taticas na web): aplica a tatica de um arquivo escolhido no
    /// seletor do navegador (o motor recusa o grande demais); diz o nome dele.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn import_tactic_bytes(&mut self, name: &str, bytes: &[u8]) -> Res<String> {
        uaifoot_engine::importar_tatica(&mut self.session, bytes).map_err(err)?;
        Ok(name.to_owned())
    }

    /// Story 21.3: aplica a tatica do arquivo que o jogador escolheu no
    /// dialogo nativo ([`escolher_tatica`], aberto em `troca/`, onde o
    /// Exportar grava; frente PQ: numa thread, pelo [`Escolha::Tatica`]); diz
    /// o nome do arquivo, ou `None` se cancelou. O motor recusa o arquivo
    /// grande ou malformado sem mudar a tatica.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn import_tactic(&mut self, path: Option<std::path::PathBuf>) -> Res<Option<String>> {
        use std::io::Read;
        let Some(path) = path else {
            return Ok(None);
        };
        // le no maximo um byte alem do teto: o motor recusa pelo tamanho
        let max = uaifoot_engine::MAX_TATICA_BYTES as u64 + 1;
        let mut bytes = Vec::new();
        std::fs::File::open(&path)
            .and_then(|f| f.take(max).read_to_end(&mut bytes))
            .map_err(err)?;
        uaifoot_engine::importar_tatica(&mut self.session, &bytes).map_err(err)?;
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        Ok(Some(name))
    }

    pub fn command(&mut self, cmd: UserCommandDto) -> Res<()> {
        apply_user_command_dto(&mut self.session, cmd).map_err(err)
    }

    /// Notas do jogo encerrado `match_id`.
    pub fn ratings(&self, match_id: u32) -> Res<uaifoot_engine::MatchRatingsView> {
        uaifoot_engine::match_ratings_view(
            &self.session.sim_state().world,
            uaifoot_engine::MatchId(match_id),
        )
        .map_err(err)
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

    /// Todos os clubes (sem as selecoes), por divisao e nome; a tela Clubes
    /// filtra a divisao e o pais nela mesma (uma consulta por redesenho).
    pub fn clubs(&self) -> Vec<uaifoot_engine::views::ClubRowView> {
        uaifoot_engine::views::clubs_view(&self.session.sim_state().world, None, "")
            .map_err(err)
            .shown()
            .unwrap_or_default()
    }

    pub fn club_sheet(&self, id: u32) -> Res<uaifoot_engine::views::ClubSheetView> {
        uaifoot_engine::views::club_sheet_view(&self.session.sim_state().world, ClubId(id))
            .map_err(err)
    }

    pub fn search(&self, q: &str) -> Vec<uaifoot_engine::views::SearchHit> {
        uaifoot_engine::views::search_view(&self.session.sim_state().world, q, 0, 30)
    }

    /// `None` fora da partida ao vivo de liga.
    pub fn live_table(&self) -> Res<Option<uaifoot_engine::views::LiveTableView>> {
        uaifoot_engine::views::live_table_view(&self.session).map_err(err)
    }

    /// Frente C1: o tecnico do usuario.
    pub fn my_coach(&self) -> Option<u32> {
        self.session
            .sim_state()
            .world
            .tecnico_do_usuario()
            .map(|k| k.0)
    }

    /// Frente C1: as competicoes que acabaram em `day`.
    pub fn competition_ends(
        &self,
        day: uaifoot_engine::Date,
    ) -> Vec<uaifoot_engine::views::CompetitionEndView> {
        uaifoot_engine::views::competition_ends_view(&self.session.sim_state().world, day)
    }

    /// Frente C1: os titulos do tecnico `id` por clube (tela 46).
    pub fn coach_trophies(&self, id: u32) -> Option<uaifoot_engine::views::CoachTrophyRoomView> {
        let w = &self.session.sim_state().world;
        uaifoot_engine::views::coach_trophy_room_view(w, uaifoot_engine::CoachId(id)).ok()
    }

    /// Frente C1: a sala de trofeus do clube `id` (tela 45).
    pub fn club_trophies(&self, id: u32) -> uaifoot_engine::views::ClubTrophyRoomView {
        let w = &self.session.sim_state().world;
        uaifoot_engine::views::club_trophy_room_view(w, uaifoot_engine::ClubId(id))
    }

    pub fn coach_sheet(&self, id: u32) -> Res<uaifoot_engine::views::CoachSheetView> {
        let w = &self.session.sim_state().world;
        uaifoot_engine::views::coach_sheet_view(w, uaifoot_engine::CoachId(id)).map_err(err)
    }

    pub fn competition_sheet(&self, id: u32) -> Res<uaifoot_engine::views::CompetitionSheetView> {
        uaifoot_engine::views::competition_sheet_view(
            self.session.sim_state(),
            uaifoot_engine::CompetitionId(id),
        )
        .map_err(err)
    }

    /// `None` enquanto a competicao nao tem rodada fechada.
    pub fn round_team(&self, id: u32) -> Res<Option<uaifoot_engine::views::RoundTeamView>> {
        let w = &self.session.sim_state().world;
        uaifoot_engine::views::round_team_view(w, uaifoot_engine::CompetitionId(id)).map_err(err)
    }

    /// A edicao em andamento da competicao chamada `name` (a de fase aberta,
    /// senao a ultima): as mencoes trazem so o nome.
    /// Story 20.1: as continentais da temporada, `(id, nome)`.
    pub fn continental_competitions(&self) -> Vec<(u32, String)> {
        uaifoot_engine::views::competitions::continental_competitions_view(self.session.sim_state())
            .into_iter()
            .map(|(id, nome)| (id.0, nome))
            .collect()
    }

    /// Item 23 de 16/12/2026: todas as competicoes do mundo na temporada.
    pub fn world_competitions(&self) -> Vec<uaifoot_engine::views::WorldCompetitionView> {
        uaifoot_engine::views::world_competitions_view(self.session.sim_state())
    }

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

    /// Ranking de tecnicos, inteiro: a tela mostra o topo e o entorno do
    /// usuario (E20), e o filtro procura em todos (~200 linhas, so texto).
    pub fn coaches(&self) -> Vec<CoachRow> {
        let w = &self.session.sim_state().world;
        let req = uaifoot_engine::views::coaches::RankingTecnicosRequest {
            limit: usize::MAX,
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

    /// Frente UP: o clube do usuario quando ha convite de torneio de
    /// pre-temporada em aberto para ele (FR-60).
    pub fn open_invite(&self) -> Option<u32> {
        let w = &self.session.sim_state().world;
        let clube = self.my_club()?;
        uaifoot_core::gestao::torneio::convite_aberto(w, clube).map(|_| clube.0)
    }

    /// Frente UP (item 1 da 4.3): as competicoes com chave aberta em que o
    /// clube do usuario entrou, `(id, nome)`, em ordem de id.
    pub fn my_knockouts(&self) -> Vec<(u32, String)> {
        let w = &self.session.sim_state().world;
        let Some(club) = self.my_club() else {
            return Vec::new();
        };
        let mut ids: Vec<uaifoot_engine::CompetitionId> = w
            .chaves
            .iter()
            .filter(|(_, ch)| {
                ch.rodadas
                    .iter()
                    .flatten()
                    .any(|k| k.clubes.contains(&club))
            })
            .map(|(f, _)| f.competicao)
            .collect();
        ids.dedup();
        ids.into_iter()
            .filter_map(|id| Some((id.0, w.competicoes.get(id).ok()?.def.nome.clone())))
            .collect()
    }

    /// Item 19: as temporadas com premio, da mais recente.
    pub fn award_years(&self) -> Vec<u16> {
        uaifoot_engine::views::temporada::temporadas_premiadas(&self.session.sim_state().world)
    }

    /// Item 20: os paises com premio de competicao na temporada, `(id, nome)`.
    pub fn award_countries(&self, ano: u16) -> Vec<(u32, String)> {
        let w = &self.session.sim_state().world;
        uaifoot_engine::views::temporada::paises_premiados_view(w, ano)
            .into_iter()
            .map(|n| (n.0, self.nome_do_pais(n)))
            .collect()
    }

    /// Item 20: as competicoes premiadas do pais na temporada, `(id, nome)`.
    pub fn award_comps(&self, ano: u16, pais: u32) -> Vec<(u32, String)> {
        let w = &self.session.sim_state().world;
        uaifoot_engine::views::competicoes_premiadas_view(w, ano, uaifoot_engine::NationId(pais))
            .into_iter()
            .map(|(c, n)| (c.0, n))
            .collect()
    }

    /// Item 19: os premios da temporada no escopo (gerais ou de uma
    /// competicao); nunca os de todas as competicoes de uma vez (item 20).
    pub fn awards_of(
        &self,
        ano: u16,
        escopo: uaifoot_engine::views::EscopoPremios,
    ) -> Vec<uaifoot_engine::views::PremioView> {
        uaifoot_engine::views::premios_view(
            &self.session.sim_state().world,
            &uaifoot_engine::views::FiltroPremios {
                quem: None,
                temporada: Some(ano),
                escopo,
            },
        )
    }

    /// O pais do clube (para o seletor comecar nele).
    pub fn club_nation(&self, club: u32) -> Option<u32> {
        let w = &self.session.sim_state().world;
        w.clubes.get(ClubId(club)).ok().map(|c| c.pais.0)
    }

    /// Item 15: os titulos do jogador, `(temporada, competicao, clube)`.
    pub fn player_titles(&self, id: u32) -> Vec<(u16, String, String)> {
        uaifoot_engine::views::titulos_do_jogador_view(
            &self.session.sim_state().world,
            uaifoot_engine::PlayerId(id),
        )
    }

    /// Item 18: a temporada `ano` do clube (campanhas e artilheiro).
    pub fn club_season(
        &self,
        club: u32,
        ano: u16,
    ) -> Option<uaifoot_engine::views::temporada::TemporadaDoClubeView> {
        uaifoot_engine::views::temporada::temporada_do_clube_view(
            &self.session.sim_state().world,
            ClubId(club),
            ano,
        )
    }

    /// Frente UP: o Ranking CBF em vigor (vazio num pack sem ele).
    pub fn cbf_ranking(&self) -> Option<uaifoot_engine::views::CbfRankingView> {
        uaifoot_engine::views::cbf_ranking_view(self.session.sim_state()).ok()
    }

    /// Frente UP: os rankings internacionais, `(temporada, linhas)`; `ligas`
    /// escolhe o de ligas.
    pub fn world_ranking(
        &self,
        ligas: bool,
    ) -> (u16, Vec<uaifoot_engine::views::temporada::LinhaRankingView>) {
        let w = &self.session.sim_state().world;
        if ligas {
            uaifoot_engine::views::temporada::ranking_ligas_mundo(w)
        } else {
            uaifoot_engine::views::temporada::ranking_clubes_mundo(w)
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
        // os do tecnico vem filtrados por ele; sem `quem`, so os gerais (item
        // 20 da 4.3: nunca a lista de todas as competicoes de uma vez)
        let escopo = if quem.is_some() {
            uaifoot_engine::views::EscopoPremios::Todos
        } else {
            uaifoot_engine::views::EscopoPremios::Gerais
        };
        uaifoot_engine::views::premios_view(
            w,
            &uaifoot_engine::views::FiltroPremios {
                quem,
                temporada: None,
                escopo,
            },
        )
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
            .ok_or_else(|| tr!("A vaga já foi preenchida.").to_owned())?;
        self.session
            .send(UserCommand::Candidatar(vaga.cargo))
            .map(|_| ())
            .map_err(|e| match e {
                uaifoot_engine::EngineError::Core(uaifoot_engine::CoreError::AcaoInvalida {
                    motivo,
                }) => trf!("Candidatura não enviada: {}.", motivo),
                e => err(e),
            })
    }

    /// Story 11.10: `(camisa na fila, camisa que a estrela pede)` do atleta.
    pub fn shirt(&self, id: u32) -> (Option<u8>, Option<u8>) {
        let w = &self.session.sim_state().world;
        let jogador = uaifoot_engine::PlayerId(id);
        let fila = w.comandos_do_usuario.iter().rev().find_map(|c| match c {
            UserCommand::DefinirNumero {
                jogador: j, numero, ..
            } if *j == jogador => Some(*numero),
            _ => None,
        });
        let pede = uaifoot_core::mercado::satisfacao::numero_desejado(w, jogador);
        (fila, pede)
    }

    /// Story 8.7: a selecao que o tecnico do usuario dirige hoje.
    pub fn my_nation(&self) -> Option<uaifoot_engine::NationId> {
        let w = &self.session.sim_state().world;
        let me = w.tecnico_do_usuario()?;
        w.contratos.iter().find_map(|(_, k)| match k.employer {
            uaifoot_engine::EmployerKind::Selecao(n) if k.coach_id == me && k.ativo(w.data) => {
                Some(n)
            }
            _ => None,
        })
    }

    /// Story 8.7: o prazo de convocacao esta aberto na Caixa de entrada.
    pub fn callup_open(&self) -> bool {
        let w = &self.session.sim_state().world;
        w.inbox.iter().any(|(_, i)| {
            i.tipo == uaifoot_core::InboxKind::Convocacao
                && i.estado == uaifoot_core::InboxStatus::Pendente
        })
    }

    /// A lista que o auxiliar convocaria (a politica padrao).
    pub fn callup_suggestion(&self) -> Vec<u32> {
        let w = &self.session.sim_state().world;
        self.my_nation()
            .and_then(|n| uaifoot_core::melhor_lista(w, n))
            .map(|l| l.into_iter().map(|p| p.0).collect())
            .unwrap_or_default()
    }

    /// `(minimo, maximo, goleiros)` da convocacao nas regras.
    pub fn callup_limits(&self) -> (u8, u8, u8) {
        let w = &self.session.sim_state().world;
        w.regras_carreira().map_or((18, 23, 2), |r| {
            let s = &r.selecao;
            (
                s.convocacao_min,
                s.convocacao_max,
                s.convocacao_goleiros_min,
            )
        })
    }

    /// Story 8.7: os convocaveis da selecao `n`, do mais forte: `(id, nome,
    /// posicao, clube, forca, goleiro)`; lesionado alem do teto fica de fora.
    pub fn eligible(
        &self,
        n: uaifoot_engine::NationId,
    ) -> Vec<(u32, String, String, String, u16, bool)> {
        let w = &self.session.sim_state().world;
        let max_lesao = w
            .regras_carreira()
            .map_or(0, |r| r.selecao.convocacao_lesao_max_dias);
        let mut out: Vec<_> = w
            .jogadores
            .iter()
            .filter(|(_, p)| p.pais == n && !p.aposentado && p.estado.lesao <= max_lesao)
            .filter_map(|(id, p)| {
                let (&pos, _) = p
                    .posicoes
                    .iter()
                    .find(|&(_, &f)| f == uaifoot_engine::Familiarity::Natural)?;
                let forca = uaifoot_core::forca_efetiva_posicao(p, pos, &w.regras_jogadores);
                let clube = w
                    .clubes
                    .iter()
                    .find(|(_, c)| c.selecao.is_none() && c.profissionais.contains(&id))
                    .and_then(|(_, c)| w.nomes.get(c.nome).ok())
                    .unwrap_or(tr!("Sem clube"))
                    .to_owned();
                let nome = w.nomes.get(p.nome).ok()?.to_owned();
                let gol = p.setor() == Some(uaifoot_core::Setor::Goleiro);
                Some((
                    id.0,
                    nome,
                    format!("{pos:?}").to_uppercase(),
                    clube,
                    forca,
                    gol,
                ))
            })
            .collect();
        out.sort_by(|a, b| b.4.cmp(&a.4).then(a.0.cmp(&b.0)));
        out
    }

    /// Story 8.7: o choque de agenda de hoje ou de amanha: `(dia, jogo do
    /// clube, jogo da selecao, escolhido)`, cada jogo `(id, "A x B")`.
    pub fn clash(&self) -> Option<(String, (u32, String), (u32, String), Option<u32>)> {
        let w = &self.session.sim_state().world;
        let jogo = |id: uaifoot_engine::MatchId| {
            let f = w.partidas.get(id).ok()?;
            let nome = |c| {
                w.clubes
                    .get(c)
                    .ok()
                    .and_then(|k| w.nomes.get(k.nome).ok())
                    .unwrap_or("?")
            };
            Some((
                id.0,
                format!("{} x {}", nome(f.mandante), nome(f.visitante)),
            ))
        };
        [0, 1].into_iter().find_map(|n| {
            let d = w.data.add_days(n).ok()?;
            let (Some(a), Some(b)) = uaifoot_core::partidas_do_usuario(w, d) else {
                return None;
            };
            let escolha = [a, b]
                .into_iter()
                .find(|m| w.delegacoes.escolhas.contains(m))
                .map(|m| m.0);
            let dia = if n == 0 { tr!("Hoje") } else { tr!("Amanhã") };
            Some((dia.to_owned(), jogo(a)?, jogo(b)?, escolha))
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

    /// Item 19 de 16/12/2026: o efeito do classico na partida `id`:
    /// `(publico a mais em %, variacao de moral em % do normal)`.
    pub fn derby_effect(&self, id: u32) -> Option<(u16, u16)> {
        let w = &self.session.sim_state().world;
        let f = w.partidas.get(uaifoot_engine::MatchId(id)).ok()?;
        let r = w.regras_classico(f);
        Some((r.publico_extra_bps / 100, r.moral_pct))
    }

    pub fn career_view(&self) -> uaifoot_engine::CarreiraView {
        uaifoot_engine::carreira_view(&self.session.sim_state().world)
    }

    /// Itens urgentes que barram o avanco.
    pub fn blocking(&self) -> Vec<InboxItemDto> {
        self.lembrar(
            |m| &mut m.blocking,
            || {
                inbox_dto(Some(self.session.sim_state()))
                    .items
                    .into_iter()
                    .filter(|i| i.urgent && i.status == InboxStatusDto::Pending)
                    .collect()
            },
        )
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

    /// `None` fora do dia de jogo do usuario.
    pub fn pre_match(&self) -> Res<Option<PreMatchDto>> {
        pre_match_dto(Some(&self.session)).map_err(err)
    }

    /// Tela 30: a demissao pendente do tecnico do usuario.
    pub fn dismissal(&self) -> uaifoot_engine::views::career::DismissalView {
        uaifoot_engine::views::career::dismissal_view(Some(self.session.sim_state()))
    }

    /// Tela 25 (G7): forca por setor, banco e chance pelo motor do pre-jogo
    /// aberto; `None` fora dele ou se o motor falhar.
    pub fn pre_match_extras(
        &self,
    ) -> Option<uaifoot_engine::views::partida_extras::PreJogoExtrasView> {
        uaifoot_engine::views::partida_extras::pre_jogo_extras_view(Some(&self.session))
            .ok()
            .flatten()
    }

    /// Tela 28 (G10): o cartao "Efeitos" do pos-jogo; `None` fora dele.
    pub fn match_effects(
        &self,
    ) -> Option<uaifoot_engine::views::partida_extras::EfeitosPartidaView> {
        uaifoot_engine::views::partida_extras::efeitos_da_partida_view(Some(&self.session))
            .ok()
            .flatten()
    }

    /// `None` sem partida ao vivo.
    pub fn live(&self) -> Res<Option<MatchLiveDto>> {
        match_live_dto(Some(&self.session)).map_err(err)
    }

    /// O que aconteceu no dia `day` (FR-19): resultados e eventos nao silenciosos.
    pub fn day_digest(
        &self,
        day: uaifoot_engine::Date,
    ) -> uaifoot_engine::views::home::DayDigestView {
        let calcular =
            || uaifoot_engine::views::home::day_digest_view(self.session.sim_state(), day);
        let Ok(mut m) = self.memo.lock() else {
            return calcular();
        };
        if !m.ativo {
            drop(m);
            return calcular();
        }
        m.digests.entry(day).or_insert_with(calcular).clone()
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

    /// Story 18.3: o nome do país do clube.
    pub fn club_country(&self, club: u32) -> String {
        let w = &self.session.sim_state().world;
        w.clubes
            .get(ClubId(club))
            .ok()
            .and_then(|c| w.selecoes.get(c.pais).ok())
            .and_then(|n| w.nomes.get(n.nome).ok())
            .map(str::to_owned)
            .unwrap_or_default()
    }

    /// `(primaria, secundaria)` em `#rrggbb`.
    pub fn club_colors(&self, club: u32) -> (String, String) {
        self.session
            .sim_state()
            .world
            .clubes
            .get(ClubId(club))
            .map(|c| (c.cores.primaria.clone(), c.cores.secundaria.clone()))
            .unwrap_or_else(|_| {
                let (a, b) = crate::ui::CLUB_FALLBACK;
                (a.into(), b.into())
            })
    }

    /// As cores que o clube pode vestir no gramado, na ordem de preferencia:
    /// `first` (a camisa da partida; sem ela, a cor primaria), a secundaria e
    /// as camisas do pack. Para [`crate::ui::shirt_on_grass`].
    pub fn shirt_options(&self, club: u32, first: Option<&str>) -> Vec<String> {
        let (primaria, secundaria) = self.club_colors(club);
        let mut v = vec![first.map_or(primaria, str::to_owned), secundaria];
        if let Ok(c) = self.session.sim_state().world.clubes.get(ClubId(club)) {
            v.extend(c.uniformes.iter().map(|u| u.camisa.clone()));
        }
        v
    }

    /// A cor (`#rrggbb`) da camisa `numero` do clube, a mesma regra do motor
    /// (`cor_da_camisa`): o seletor do pré-jogo (tela 25).
    pub fn kit_color(&self, club: u32, numero: u8) -> String {
        self.session
            .sim_state()
            .world
            .clubes
            .get(ClubId(club))
            .map(|c| uaifoot_core::cor_da_camisa(c, numero).to_owned())
            .unwrap_or_default()
    }

    /// A camisa do clube no campo da Tatica e da substituicao: a primaria, ou
    /// a alternativa quando ela se perde no gramado.
    pub fn shirt_on_grass(&self, club: u32) -> bevy::color::Color {
        crate::ui::shirt_on_grass(&self.shirt_options(club, None), None)
    }

    /// Um dia. Com proposta a escolher nao avanca (a politica padrao recusaria).
    /// Autosave que falha nao para o dia: o erro fica em
    /// [`Career::autosave_err`] para o host avisar.
    pub fn advance_day(&mut self) -> Res<Stop> {
        if self.must_choose_offer() {
            return Ok(Stop::Offers);
        }
        let step = advance_step(&mut self.session).map_err(err)?;
        if step.autosave_due {
            // ponytail: autosave sincrono no frame; mover para uma thread se pesar
            if let Err(e) = self.write(true) {
                self.autosave_err = Some(e);
            }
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
            MatchStepOutcomeDto::Penalty { player_id } => {
                (Live::Penalty { player: player_id }, None)
            }
            MatchStepOutcomeDto::Shootout => (Live::Shootout, None),
        })
    }

    /// Um minuto da partida aberta (o primeiro e o apito inicial). Na
    /// disputa de penaltis, uma cobranca.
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

    /// 4.3, item 5: a ordem dos cobradores do usuario na disputa, antes da
    /// 1a cobranca dele; quem nao vier segue depois, na ordem de antes.
    pub fn shootout_order(&mut self, player_ids: Vec<u32>) -> Res<()> {
        self.command(UserCommandDto::AoVivo {
            command: uaifoot_engine::dto::LiveCommandDto::OrdemDosBatedores { player_ids },
        })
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

    /// Avanca, aceitando a 1a proposta, respondendo a Caixa pelo padrao e
    /// fechando as outras partidas sem assistir, ate o pre-jogo de um
    /// mata-mata que decide o confronto. `false` se a temporada acabou antes.
    /// Para a sonda da disputa e o passo `G` do roteiro de capturas.
    pub fn ate_o_mata_mata(&mut self) -> Res<bool> {
        for _ in 0..500 {
            match self.advance_day()? {
                Stop::Offers => {
                    let id = self.offers().offers[0].item_id;
                    self.accept_offer(id)?;
                }
                Stop::PreMatch => {
                    let ko = self.live()?.and_then(|m| m.knockout);
                    if ko.is_some_and(|k| k.decisive) {
                        return Ok(true);
                    }
                    self.finish_match()?;
                }
                Stop::Blocked => {
                    for i in self.blocking() {
                        self.respond(i.item_id, 0)?;
                    }
                }
                Stop::SeasonEnd | Stop::Dismissal => return Ok(false),
                _ => {}
            }
        }
        Ok(false)
    }

    /// O reserva mais forte que pode entrar no lugar de `sai`, preferindo a
    /// mesma posicao.
    pub fn best_sub_for(&self, sai: u32) -> Option<u32> {
        let team = self.live().shown()??.user_team?;
        let pos = team
            .players
            .iter()
            .find(|p| p.player.id == sai)
            .map(|p| p.player.pos.clone())?;
        team.players
            .iter()
            .filter(|p| p.player.slot.is_none() && p.player.block.is_none() && p.left.is_none())
            .max_by_key(|p| (p.player.pos == pos, p.strength, p.player.condition))
            .map(|p| p.player.id)
    }
}

/// A primeira semente (1 a 40) em que o 1o mata-mata que decide do usuario
/// vai aos penaltis, jogando so esse jogo minuto a minuto com a prelecao
/// "Elogiar" no intervalo, como a jornada e o passo `J` do roteiro. Achada a
/// cada rodada porque qualquer mudanca do motor muda a semente (a fixa
/// quebrou duas vezes em 17/12/2026, depois da TC e da SB).
#[cfg(test)]
pub(crate) fn semente_da_disputa() -> Option<u64> {
    (1..=40u64).find(|&seed| {
        let Ok(mut c) = Career::new(seed, "semente_da_disputa") else {
            return false;
        };
        if !c.ate_o_mata_mata().unwrap_or(false) {
            return false;
        }
        loop {
            match c.play_minute().map(|r| r.0) {
                Ok(Live::Shootout) => return true,
                Ok(Live::Finished | Live::Injury { .. }) | Err(_) => return false,
                Ok(Live::HalfTime) => {
                    if c.team_talk(Prelecao::Elogiar).is_err() {
                        return false;
                    }
                }
                Ok(_) => {}
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frente VI: dois packs de nome longo editados no mesmo dia vao para
    /// arquivos diferentes; o de nome comum (o Brasfoot) segue com o nome de
    /// antes, que os packs ja instalados usam.
    #[test]
    fn pack_file_separa_nomes_longos_e_mantem_os_instalados() {
        let hash = |c: char| c.to_string().repeat(64);
        let longo = "Meu pack editado do Brasfoot com um nome bem comprido";
        let a = pack_file(&format!("{longo}@2026-12-17+{}", hash('a')));
        let b = pack_file(&format!("{longo}@2026-12-17+{}", hash('b')));
        assert_ne!(a, b);
        assert!(a.chars().count() <= 60 + ".uaipack".len(), "{a}");
        let real = format!("brasfoot-full-assets@2026-01-01+{}", hash('c'));
        assert_eq!(pack_file(&real), pack_file_legado(&real));
        // sem o hash no fim, o corte em 60 nao separa: o FNV separa
        let sem = |s: &str| pack_file(&format!("{}{s}", "x".repeat(70)));
        assert_ne!(sem("1"), sem("2"));
    }

    /// Frente VI: o save de um pack de nome longo instalado antes acha o
    /// arquivo pelo nome antigo.
    #[test]
    fn pack_instalado_acha_o_nome_antigo() {
        let id = format!("{}@2026-12-17+{}", "y".repeat(55), "d".repeat(64));
        let velho = pack_file_legado(&id);
        assert_ne!(pack_file(&id), velho);
        store().write(&velho, b"x").expect("grava");
        assert_eq!(pack_instalado(&id), velho);
        let _ = store().remove(&velho);
        assert_eq!(pack_instalado(&id), pack_file(&id));
    }

    fn slot(nome: &str, format: u32, auto: bool) -> SaveSlot {
        SaveSlot {
            slot: nome.into(),
            format: u64::from(format),
            auto,
            ..SaveSlot::default()
        }
    }

    /// Story 16.1: Continuar abre o mais recente que abre nesta versão; um
    /// mais novo de outro formato (ou estragado, formato 0) é pulado.
    #[test]
    fn continuar_pula_o_save_incompativel() {
        let atual = uaifoot_engine::FORMAT_VERSION;
        let lista = [
            slot("novo-estragado", 0, false),
            slot("de-outra-versao", atual - 1, true),
            slot("bom", atual, false),
            slot("bom-antigo", atual, false),
        ];
        assert_eq!(continuar(&lista).map(|s| s.slot.as_str()), Some("bom"));
        assert!(continuar(&lista[..2]).is_none());
        assert!(continuar(&[]).is_none());
    }

    /// Story 17.3: os países digitados (com espaço, minúscula, vírgula
    /// sobrando) e o "sem imagens" viram as opções do `data-builder`.
    #[test]
    fn opcoes_do_importador_do_brasfoot() {
        assert_eq!(args_brasfoot("BRA", true), ["--countries", "BRA"]);
        assert_eq!(
            args_brasfoot(" bra, arg,,", false),
            ["--countries", "BRA,ARG", "--no-assets"]
        );
        assert!(
            args_brasfoot("", true).is_empty(),
            "vazio = todos os países"
        );
    }

    /// Story 16.2: o filtro da tela Saves separa manuais e autosaves.
    #[test]
    fn filtro_dos_saves_separa_manuais_e_autosaves() {
        let atual = uaifoot_engine::FORMAT_VERSION;
        let lista = [slot("a", atual, false), slot("b", atual, true)];
        let nomes = |f: u8| -> Vec<&str> {
            lista
                .iter()
                .filter(|s| passa_filtro(s, f))
                .map(|s| s.slot.as_str())
                .collect()
        };
        assert_eq!(nomes(0), ["a", "b"]);
        assert_eq!(nomes(1), ["a"]);
        assert_eq!(nomes(2), ["b"]);
    }

    #[test]
    fn preferencias_leem_o_que_gravam_e_ignoram_lixo() {
        let p =
            Prefs::parse("tema=claro\nfonte=115\nmovimento=reduzido\nvolume=0\nidioma=es\nlixo\n");
        assert_eq!(
            p,
            Prefs {
                light: true,
                font_pct: 115,
                reduce_motion: true,
                volume: 0,
                lang: crate::i18n::Lang::Es,
                ..Prefs::default()
            }
        );
        assert_eq!(Prefs::parse("volume=300").volume, 100);
        assert_eq!(Prefs::parse(""), Prefs::default());
        // os campos da tela 23 (G9) voltam do texto que `save` grava
        let g9 = Prefs {
            system_theme: true,
            ui_volume: 30,
            ritmo: Ritmo::Rapido,
            pause_goal: false,
            pause_red: false,
            speed: 3,
            ..Prefs::default()
        };
        let text = "tema=sistema\nvolume_interface=30\nritmo=rapido\npausar_gol=nao\n\
                    pausar_expulsao=nao\nvelocidade=3\n";
        assert_eq!(Prefs::parse(text), g9);
        assert_eq!(Prefs::parse("velocidade=9").speed, 3);
    }

    /// Uma temporada inteira pelo caminho do jogador: aceita a primeira
    /// proposta, joga cada partida minuto a minuto (com preleção no intervalo)
    /// e chega ao fim da temporada.
    #[test]
    fn plays_a_full_season() -> Res<()> {
        let mut c = Career::new(7, "plays_a_full_season")?;
        let (mut days, mut matches, mut interrupts) = (0, 0, 0);
        // C1: os cartoes de competicao encerrada que o jogo mostraria
        let mut ends = Vec::new();
        loop {
            days += 1;
            assert!(days < 800, "a temporada nao terminou");
            let day = c.today();
            let stop = c.advance_day()?;
            if c.today() != day {
                ends.extend(c.competition_ends(day));
            }
            match stop {
                Stop::Offers => {
                    let id = c.offers().offers[0].item_id;
                    c.accept_offer(id)?;
                }
                Stop::PreMatch => {
                    assert!(c.pre_match()?.is_some());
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
                            Live::Penalty { .. } | Live::Shootout | Live::Played => {}
                        }
                    }
                    ends.extend(c.competition_ends(day));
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
        assert!(
            ends.iter().any(|e| e.mine),
            "nenhuma competicao do clube acabou: {ends:?}"
        );
        assert!(c.season_end().has_season_end);
        assert!(!c.my_tables().is_empty());
        println!("{days} dias, {matches} jogos, {interrupts} interrupcoes");
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod side_tests {
    use super::*;

    /// Pico de RSS do processo em MB desde o ultimo [`zera_pico`] (Linux).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn pico_mb() -> u64 {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find_map(|l| l.strip_prefix("VmHWM:"))
                    .and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<u64>().ok())
            })
            .map_or(0, |kb| kb / 1024)
    }

    /// Zera o pico de RSS (`clear_refs` = 5), para medir cada etapa.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn zera_pico() {
        let _ = std::fs::write("/proc/self/clear_refs", "5");
    }

    /// Roda `f`, imprime o tempo e o pico de RSS da etapa.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn etapa<T>(nome: &str, f: impl FnOnce() -> T) -> T {
        zera_pico();
        let t = std::time::Instant::now();
        let r = f();
        eprintln!(
            "[medida] {nome}: {} ms, pico {} MB",
            t.elapsed().as_millis(),
            pico_mb()
        );
        r
    }

    /// O que uma tela cheia pede: o indice e os PNGs decodificados de 40
    /// clubes (a tela le so os clubes que aparecem, `imagens.rs`). Devolve quantas
    /// imagens decodificou.
    #[cfg(not(target_arch = "wasm32"))]
    fn pngs_de_uma_tela(c: &Career) -> usize {
        let Some(pngs) = c.pack_pngs() else { return 0 };
        let w = &c.session.sim_state().world;
        w.clubes
            .iter()
            .map(|(id, _)| id.0)
            .filter(|&id| pngs.tem(id))
            .take(40)
            .map(|id| pngs.ler(id))
            .flat_map(|p| p.escudo.into_iter().chain(p.camisas))
            .filter_map(|b| crate::decode_png(&b))
            .count()
    }

    /// Abrir um save de pack real num processo novo (fase 0d): copia o pack
    /// e o save de `UAIFOOT_SAVE_REAL` para a pasta de saves do teste, abre o
    /// save e le os PNGs de uma tela, como o `imagens.rs`. Mede tempo e o pico do
    /// processo inteiro.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "packs reais fora do repo"]
    fn abrir_save_real() -> Res<()> {
        let dir = std::env::var_os("UAIFOOT_SAVE_REAL").ok_or("defina UAIFOOT_SAVE_REAL")?;
        let (mut slot, mut copiados) = (None, Vec::new());
        std::fs::create_dir_all(data_dir()).map_err(err)?;
        for e in std::fs::read_dir(dir).map_err(err)?.filter_map(Result::ok) {
            let nome = e.file_name().to_string_lossy().into_owned();
            if let Some(s) = nome.strip_suffix(".uaifoot") {
                slot = Some(s.to_owned());
            }
            if e.path().is_file() {
                std::fs::copy(e.path(), data_dir().join(&nome)).map_err(err)?;
                copiados.push(nome);
            }
        }
        let antes = pico_mb();
        let t = std::time::Instant::now();
        let c = Career::load(&slot.ok_or("sem .uaifoot")?)?;
        let n = pngs_de_uma_tela(&c);
        eprintln!(
            "[medida] abrir o save + PNGs: {} ms, {n} imagens, pico {} MB (antes {antes} MB)",
            t.elapsed().as_millis(),
            pico_mb()
        );
        // o /tmp costuma ser tmpfs (RAM): as copias nao ficam para tras
        for nome in copiados {
            let _ = std::fs::remove_file(data_dir().join(nome));
        }
        Ok(())
    }

    /// Validacao das importacoes com os packs reais (`Docs/pendencias.md`,
    /// secao 3), pelo mesmo caminho do jogo: "Importar do Brasfoot" com o
    /// `.uaipack`, "Importar .uaipack" por `troca/`, o assistente (lista,
    /// `load_pack`, reputacao), `new_with`, salvar, abrir o save, os PNGs e
    /// alguns dias. `UAIFOOT_PACK_REAL` escolhe o pack; com `UAIFOOT_BASE_AP`
    /// (pasta da base) e `UAIFOOT_DATA_BUILDER`, converte a base antes.
    /// Rodar com `--test-threads=1` para o pico ser so desta etapa.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "packs reais fora do repo"]
    fn importacao_real_vira_jogo() -> Res<()> {
        use std::path::PathBuf;
        let exe = data_builder_exe();
        let pack = match std::env::var_os("UAIFOOT_BASE_AP") {
            Some(base) => {
                let todos = std::env::var_os("UAIFOOT_BASE_TODOS").is_some();
                let (msg, nome) = etapa("data-builder da base AP", || {
                    import_brasfoot_com(
                        &exe,
                        std::path::Path::new(&base),
                        &args_brasfoot(if todos { "" } else { "BRA" }, true),
                        &ProgressoBrasfoot::default(),
                    )
                })?;
                assert!(msg.contains("Importado"), "{msg}");
                data_dir().join(nome)
            }
            None => PathBuf::from(
                std::env::var_os("UAIFOOT_PACK_REAL").ok_or("defina UAIFOOT_PACK_REAL")?,
            ),
        };
        // rota 1: "Importar do Brasfoot" com o .uaipack
        let (_, nome) = etapa("importar do Brasfoot (.uaipack)", || {
            import_brasfoot_com(
                &exe,
                &pack,
                &args_brasfoot("BRA", true),
                &ProgressoBrasfoot::default(),
            )
        })?;
        // rota 2: "Importar .uaipack" (Saves), lendo de troca/
        std::fs::create_dir_all(exchange_dir()).map_err(err)?;
        std::fs::copy(&pack, exchange_dir().join("real.uaipack")).map_err(err)?;
        let (ok, bad) = etapa("importar .uaipack (troca/)", import_saves)?.ok_or("sem retorno")?;
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(ok, std::slice::from_ref(&nome));

        // o assistente: lista, escolhe o pack e monta a ficha
        let mut w = crate::Wizard::new();
        w.pack_idx = w
            .packs
            .iter()
            .position(|p| *p == nome)
            .ok_or("pack fora da lista")?;
        etapa("assistente: load_pack", || w.load_pack())?;
        w.name = "importacao_real_vira_jogo".into();
        w.attrs = [5; 6];
        assert!(w.reputation().is_some(), "reputacao sem previa");
        // o pack validado no load_pack, sem ler o `.uaipack` de novo
        let pack = w.tomar_pack().ok_or("sem pack")?;
        let mut c = etapa("novo jogo (new_with)", || {
            Career::new_with(
                pack()?,
                5,
                w.ficha(),
                uaifoot_engine::DifficultyPreset::Classico,
                false,
                &[],
                &w.recorte(),
            )
        })?;
        etapa("salvar", || c.save())?;
        let slot = c.slot.clone();
        drop(c);
        let mut c = etapa("abrir o save", || Career::load(&slot))?;
        etapa("PNGs do pack (indice + 40 clubes)", || pngs_de_uma_tela(&c));
        etapa("5 dias", || -> Res<()> {
            for _ in 0..5 {
                match c.advance_day()? {
                    Stop::Offers => {
                        let oferta = c.offers().offers[0].item_id;
                        c.accept_offer(oferta)?;
                    }
                    Stop::Blocked => {
                        for i in c.blocking() {
                            let a = i.actions.iter().find(|a| a.is_default).ok_or("padrão")?;
                            c.respond(i.item_id, a.action_id)?;
                        }
                    }
                    Stop::PreMatch => while c.play_minute()?.0 != Live::Finished {},
                    _ => {}
                }
            }
            Ok(())
        })?;
        c.save()?;
        // o /tmp costuma ser tmpfs (RAM): o pack real nao fica para tras
        let _ = std::fs::remove_file(data_dir().join(&nome));
        Ok(())
    }

    /// Épico 9: sem o `data-builder`, o erro diz o que falta e onde procurar.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn data_builder_ausente_da_erro_claro() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/brasfoot-mini");
        let exe = std::path::Path::new("/nao/existe/data-builder");
        let e = import_brasfoot_com(
            exe,
            &base,
            &args_brasfoot("BRA", true),
            &ProgressoBrasfoot::default(),
        )
        .err()
        .unwrap_or_default();
        assert!(e.contains("Não achei o importador do Brasfoot"), "{e}");
    }

    /// Story 17.5: a base sintética do Brasfoot (`tests/fixtures/brasfoot-mini`,
    /// a mesma que `write_base` de `crates/data-builder/tests/brasfoot_fixtures.rs`
    /// gera) vira pack pelo `data-builder`, é editada no editor, exportada e
    /// jogada: novo jogo, PNGs do pack, proposta aceita, um mês e o save
    /// carregado de volta.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn brasfoot_importado_e_editado_vira_jogo() -> Res<()> {
        use std::path::Path;
        use uaifoot_engine::{PackEdit, PackEditor};
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("sem raiz")?;
        // o importador e um binario do workspace do motor
        let ok = std::process::Command::new(env!("CARGO"))
            .args([
                "build",
                "-q",
                "--locked",
                "-p",
                "data-builder",
                "--manifest-path",
            ])
            .arg(root.join("Cargo.toml"))
            .status()
            .map_err(err)?
            .success();
        assert!(ok, "cargo build -p data-builder falhou");
        let exe = root
            .join("target/debug")
            .join(format!("data-builder{}", std::env::consts::EXE_SUFFIX));
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/brasfoot-mini");
        let antes = std::fs::read_dir(base.join("teams")).map_err(err)?.count();

        // pasta errada: recusa antes de rodar
        assert!(
            matches!(import_brasfoot_com(&exe, root, &args_brasfoot("BRA", true), &ProgressoBrasfoot::default()), Err(e) if e.contains("não parece a base do Brasfoot"))
        );
        // a pasta de cima (o campo vem com ~/Downloads/Brasfoot) acha a base
        // na subpasta; aspas e `~/` de um caminho colado saem
        let fixtures = base.parent().ok_or("sem pasta de cima")?;
        assert_eq!(
            pasta_da_base(fixtures),
            Some(fixtures.join("brasfoot-mini"))
        );
        let colado = format!("'{}'", base.display());
        assert_eq!(caminho_digitado(Path::new(&colado)), base);
        // Cancelar antes do fim: o importador para e nada se instala
        let parar = ProgressoBrasfoot::default();
        parar
            .cancelar
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let packs = installed_packs().len();
        assert!(
            matches!(import_brasfoot_com(&exe, &base, &args_brasfoot("BRA", true), &parar), Err(e) if e == "cancelada")
        );
        assert_eq!(installed_packs().len(), packs);
        let prog = ProgressoBrasfoot::default();
        let (msg, nome) = import_brasfoot_com(&exe, &base, &args_brasfoot("BRA", true), &prog)?;
        assert_eq!(prog.etapa.load(std::sync::atomic::Ordering::Relaxed), 2);
        assert!(msg.contains("5 arquivo(s) ignorado(s)"), "{msg}");
        assert!(installed_packs().contains(&nome));
        // story 17.3: os países escolhidos e sem as imagens (San Marino
        // tem 2 clubes na base; o Brasil, 8)
        let (_, smr) = import_brasfoot_com(&exe, &base, &args_brasfoot("smr", false), &prog)?;
        let arquivos = uaifoot_engine::unpack_pack(&read_pack(&smr)?).map_err(err)?;
        let clubes = arquivos.keys().filter(|k| k.starts_with("clubes/")).count();
        assert_eq!(clubes, 2, "{:?}", arquivos.keys().collect::<Vec<_>>());
        assert!(!arquivos.keys().any(|k| k.starts_with("assets/")));
        let _ = std::fs::remove_file(data_dir().join(&smr));
        // a base e so lida
        let depois = std::fs::read_dir(base.join("teams")).map_err(err)?.count();
        assert_eq!(antes, depois);
        // o .uaipack ja convertido entra pela mesma tela, sem o importador
        let solto = data_dir().join("solto.uaipack");
        std::fs::write(&solto, read_pack(&nome)?).map_err(err)?;
        assert_eq!(
            import_brasfoot_com(
                &exe,
                &solto,
                &args_brasfoot("BRA", true),
                &ProgressoBrasfoot::default()
            )?
            .1,
            nome
        );

        // editado: renomeia um clube e exporta como pack novo
        let mut ed = PackEditor::open(&read_pack(&nome)?).map_err(err)?;
        let mut clube = ed.clube("bra1").cloned().ok_or("bra1")?;
        clube.nome = "Editado FC".into();
        ed.edit(PackEdit::Clube(clube)).map_err(err)?;
        let (bytes, _) = ed.exportar().map_err(err)?;
        let nome = install_pack(&bytes)?;

        let mut w = crate::Wizard::new();
        // nome unico: os testes rodam juntos na mesma pasta de saves
        w.name = "brasfoot_importado_e_editado_vira_jogo".into();
        w.attrs = [5; 6];
        let mut c = Career::new_with(
            open_pack(&nome)?,
            3,
            w.ficha(),
            uaifoot_engine::DifficultyPreset::Classico,
            false,
            &[],
            &uaifoot_engine::Recorte::default(),
        )?;
        let pngs = c.pack_pngs().ok_or("sem PNGs no pack")?;
        let w = &c.session.sim_state().world;
        let id = w
            .clubes
            .iter()
            .find(|(_, k)| k.origem.as_ref().is_some_and(|o| o.as_str() == "bra1"))
            .map(|(id, _)| id.0)
            .ok_or("sem bra1")?;
        assert!(pngs.tem(id));
        let editado = pngs.ler(id);
        // sem PNG na base, o importador gera o escudo e as camisas 1 e 2
        assert!(editado.escudo.is_some() && editado.camisas.len() == 2);
        // fase 0d: a tela pede, o PNG chega no redesenho seguinte e sai ao
        // trocar para uma tela sem ele
        let mut imgs = crate::imagens::Imagens::default();
        let mut assets = bevy::asset::Assets::<bevy::image::Image>::default();
        imgs.preparar(Some(&c));
        assert!(imgs.escudo(id).is_none());
        assert!(imgs.carregar(&mut assets, crate::Screen::Hub));
        assert!(imgs.escudo(id).is_some());
        assert_eq!(imgs.camisas(id).len(), 2);
        assert!(!imgs.carregar(&mut assets, crate::Screen::Hub));
        assert!(!imgs.carregar(&mut assets, crate::Screen::Squad));
        assert!(imgs.escudo(id).is_none());
        // aceita a primeira proposta e joga a primeira partida inteira
        let mut jogou = false;
        for _ in 0..120 {
            match c.advance_day()? {
                Stop::Offers => {
                    let oferta = c.offers().offers[0].item_id;
                    c.accept_offer(oferta)?;
                }
                Stop::PreMatch => {
                    while c.play_minute()?.0 != Live::Finished {}
                    jogou = true;
                    break;
                }
                Stop::Blocked => {
                    for i in c.blocking() {
                        let a = i.actions.iter().find(|a| a.is_default).ok_or("padrão")?;
                        c.respond(i.item_id, a.action_id)?;
                    }
                }
                _ => {}
            }
        }
        assert!(jogou, "nenhuma partida do usuário no pack importado");
        c.save()?;
        let lido = Career::load(&c.slot)?;
        assert_eq!(lido.date(), c.date());
        assert!(lido.home().club.is_some());
        // frente FU2: o escudo do clube fica ao lado do `.meta`, e a tela de
        // título o lê sem o pack
        assert!(
            escudo_do_save(&c.slot).is_some(),
            "o save sem o PNG do escudo"
        );
        let mut imgs = crate::imagens::Imagens::default();
        imgs.preparar(None);
        assert!(imgs.escudo_do_save(&c.slot).is_none());
        assert!(imgs.carregar(&mut assets, crate::Screen::Title));
        assert!(imgs.escudo_do_save(&c.slot).is_some());
        Ok(())
    }

    /// O nome do slot nunca sai da pasta e um arquivo estragado e recusado.
    #[test]
    fn save_files_are_untrusted() -> Res<()> {
        assert_eq!(slug("../Zé da Silva!"), "zé-da-silva");
        assert_eq!(slug("///"), "carreira");
        let dir = std::env::temp_dir().join(format!("uaifoot-ruim-{}", std::process::id()));
        let s = FileStorage::new(&dir);
        s.write("x.uaifoot", b"isto nao e um save").map_err(err)?;
        let r = read_save(&s, "x.uaifoot");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(r, Err(e) if e.contains("nao e um save .uaifoot")));
        let (ok, bad) = import_files(vec![("x.uaifoot".into(), b"lixo".to_vec())]);
        assert!(ok.is_empty() && bad.len() == 1);
        Ok(())
    }

    /// Aberto do `.bak` (principal estragado), a gravacao seguinte nao copia o
    /// principal estragado para o `.bak`; depois dela, volta a copiar.
    #[test]
    fn bak_so_recebe_save_bom() -> Res<()> {
        let mut c = Career::new(5, "bak_so_recebe_save_bom")?;
        c.save()?;
        c.save()?; // o primeiro save vira o `.bak`
        store()
            .write(&save_name(&c.slot), b"estragado")
            .map_err(err)?;
        let mut c = Career::load(&c.slot)?;
        assert!(c.from_bak);
        c.save()?;
        assert!(!c.from_bak);
        read_save(store(), &bak_name(&c.slot))?;
        // a proxima gravacao copia o principal bom
        c.save()?;
        read_save(store(), &bak_name(&c.slot))?;
        delete_save(&c.slot)
    }

    /// A classificacao ao vivo soma o placar do momento: depois de 90 minutos
    /// o usuario tem um jogo a mais que antes da rodada.
    #[test]
    fn live_table_counts_the_running_match() -> Res<()> {
        let mut c = Career::new(3, "live_table_counts_the_running_match")?;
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
        let t = c.live_table()?.ok_or("sem tabela ao vivo")?;
        let jogos = |v: &[uaifoot_engine::views::StandingView]| {
            v.iter().find(|r| r.clube == me).map(|r| r.jogos)
        };
        assert_eq!(jogos(&t.agora), jogos(&t.antes).map(|j| j + 1));
        Ok(())
    }

    /// Story 8.9: o filtro de tipo traz só aquele tipo; o de clube, um recorte.
    #[test]
    fn feed_filtra_por_tipo_e_clube() -> Res<()> {
        use uaifoot_engine::views::{FeedRequest, feed_page};
        let mut c = Career::new(2, "feed_filtra_por_tipo_e_clube")?;
        for _ in 0..50 {
            match c.advance_day()? {
                Stop::Offers => {
                    let id = c.offers().offers[0].item_id;
                    c.accept_offer(id)?;
                }
                Stop::PreMatch => {
                    c.finish_match()?;
                }
                Stop::Blocked => {
                    for i in c.blocking() {
                        c.respond(i.item_id, 0)?;
                    }
                }
                _ => {}
            }
        }
        let w = &c.session.sim_state().world;
        let todos = FeedRequest {
            limit: 1000,
            ..Default::default()
        };
        let mercado = FeedRequest {
            filtro_tipo: Some(uaifoot_engine::EventKind::Mercado),
            ..todos
        };
        let (itens, total) = feed_page(w, &mercado);
        assert!(total > 0 && itens.iter().all(|e| e.kind == "mercado"));
        let meus = FeedRequest {
            filtro_clube: c.my_club(),
            ..mercado
        };
        assert!(feed_page(w, &meus).1 <= total);
        let pagina = FeedRequest {
            offset: 1,
            limit: 2,
            ..mercado
        };
        assert_eq!(feed_page(w, &pagina).0, itens[1..3].to_vec());
        Ok(())
    }

    /// FR-56: delegado, o treino segue o plano do auxiliar (recuperação no dia
    /// seguinte a um jogo); mexer no plano o retoma.
    #[test]
    fn treino_delegado_ao_auxiliar() -> Res<()> {
        use uaifoot_core::{Atividade, PedidoClube};
        let mut c = Career::new(8, "treino_delegado_ao_auxiliar")?;
        for _ in 0..30 {
            if c.advance_day()? == Stop::Offers {
                let id = c.offers().offers[0].item_id;
                c.accept_offer(id)?;
            }
            if c.my_club().is_some() {
                break;
            }
        }
        let clube = c.my_club().ok_or("sem clube")?;
        let pedido = |delegar| UserCommand::Clube(PedidoClube::DelegarTreino { clube, delegar });
        c.session.send(pedido(true)).map_err(err)?;
        let w = &c.session.sim_state().world;
        let v = uaifoot_engine::views::treino_view(w).ok_or("sem treino")?;
        assert!(v.delegado && !v.padrao);
        for (d, a, _) in &v.semana {
            let ontem = d.add_days(-1).map_err(err)?;
            let jogou = w
                .partidas
                .iter()
                .any(|(_, f)| f.data == ontem && (f.mandante == clube || f.visitante == clube));
            if jogou {
                assert_eq!(*a, Atividade::Recuperacao, "{d:?}");
            }
        }
        // num dia de jogo o dia so fecha depois da partida
        if c.advance_day()? == Stop::PreMatch {
            c.finish_match()?;
        }
        let w = &c.session.sim_state().world;
        assert!(w.gestao.treino_delegado.contains(&clube));
        c.session
            .send(UserCommand::Clube(PedidoClube::DefinirTreino {
                clube,
                plano: None,
            }))
            .map_err(err)?;
        let v =
            uaifoot_engine::views::treino_view(&c.session.sim_state().world).ok_or("sem treino")?;
        assert!(!v.delegado);
        Ok(())
    }

    /// Story 21.3: a tatica vai para `troca/` e volta, noutro save tambem.
    #[test]
    fn tatica_exporta_e_importa() -> Res<()> {
        let mut c = Career::new(6, "tatica_exporta_e_importa")?;
        for _ in 0..30 {
            if c.advance_day()? == Stop::Offers {
                let id = c.offers().offers[0].item_id;
                c.accept_offer(id)?;
            }
            if c.my_club().is_some() {
                break;
            }
        }
        let caminho = c.export_tactic()?;
        assert!(caminho.ends_with(TACTIC_EXT), "{caminho}");
        // story 21.3: com várias táticas na pasta, vale a escolhida, não a
        // mais recente; a malformada é recusada sem mudar a escalação, e
        // cancelar não muda nada
        let estragada = exchange_dir().join(format!("estragada{TACTIC_EXT}"));
        std::fs::write(&estragada, b"{\"versao\": 1}").map_err(err)?;
        let escolhe = |p: Option<&str>| {
            TATICA_ESCOLHIDA.with(|t| *t.borrow_mut() = p.map(std::path::PathBuf::from));
        };
        let antes = c.session.content_hash().map_err(err)?;
        escolhe(estragada.to_str());
        assert!(c.import_tactic(escolher_tatica()).is_err());
        assert_eq!(c.session.content_hash().map_err(err)?, antes);
        escolhe(None);
        assert_eq!(c.import_tactic(escolher_tatica())?, None);
        escolhe(Some(&caminho));
        let nome = c.import_tactic(escolher_tatica())?.ok_or("cancelou")?;
        assert!(caminho.ends_with(&nome), "{caminho} x {nome}");
        escolhe(None);
        let _ = std::fs::remove_file(caminho);
        let _ = std::fs::remove_file(estragada);
        Ok(())
    }

    /// Story 11.10: a camisa pedida entra no dia seguinte e o dono dela troca.
    #[test]
    fn trocar_camisa_permuta() -> Res<()> {
        let mut c = Career::new(1, "trocar_camisa_permuta")?;
        for _ in 0..30 {
            if c.advance_day()? == Stop::Offers {
                let id = c.offers().offers[0].item_id;
                c.accept_offer(id)?;
            }
            if c.my_club().is_some() {
                break;
            }
        }
        let elenco = c.squad()?.professionals;
        let (a, b) = (elenco[0].id, elenco[1].id);
        let num = |c: &Career, id| c.player(id).ok().and_then(|p| p.shirt_number);
        let (na, nb) = (
            num(&c, a).ok_or("sem camisa")?,
            num(&c, b).ok_or("sem camisa")?,
        );
        c.command(UserCommandDto::DefinirNumero {
            player_id: a,
            numero: nb,
        })?;
        assert_eq!(c.shirt(a).0, Some(nb));
        // num dia de jogo o dia so fecha depois da partida
        if c.advance_day()? == Stop::PreMatch {
            c.finish_match()?;
        }
        assert_eq!((num(&c, a), num(&c, b)), (Some(nb), Some(na)));
        Ok(())
    }

    /// Story 8.6: o diálogo de demissão mostra a multa que o motor cobra.
    #[test]
    fn pedir_demissao_mostra_a_multa() -> Res<()> {
        let mut c = Career::new(4, "pedir_demissao_mostra_a_multa")?;
        for _ in 0..60 {
            match c.advance_day()? {
                Stop::Offers => {
                    let id = c.offers().offers[0].item_id;
                    c.accept_offer(id)?;
                }
                Stop::PreMatch => {
                    c.finish_match()?;
                }
                Stop::Blocked => {
                    for i in c.blocking() {
                        c.respond(i.item_id, 0)?;
                    }
                }
                _ => {}
            }
            if c.my_club().is_some() {
                break;
            }
        }
        let v = c.career_view();
        assert!(v.pode_pedir_demissao && v.pode_pedir_renovacao);
        // sem confirmar, o motor devolve a mesma multa que o dialogo mostra
        let r = c
            .session
            .send(UserCommand::PedirDemissao { confirmado: false });
        match r {
            Err(uaifoot_engine::EngineError::Core(
                uaifoot_engine::CoreError::ConfirmacaoNecessaria { multa },
            )) => assert_eq!(Some(multa), v.multa_saida),
            r => return Err(format!("esperava a confirmação: {r:?}")),
        }
        Ok(())
    }

    /// Story 8.7: técnico de seleção, a convocação parte da sugestão do
    /// auxiliar, só com elegíveis, e a lista montada na tela é aceita.
    #[test]
    fn convocacao_propria() -> Res<()> {
        use uaifoot_core::{Command, InboxKind, InboxStatus, VacancyReason};
        let mut c = Career::new(9, "convocacao_propria")?;
        for _ in 0..30 {
            if c.advance_day()? == Stop::Offers {
                let id = c.offers().offers[0].item_id;
                c.accept_offer(id)?;
            }
            if c.my_club().is_some() {
                break;
            }
        }
        // a reputacao sobe e uma selecao fraca abre vaga (como na UJ-4); o
        // curso de selecoes ja feito (item 10 da 4.3)
        let mut st = c.session.sim_state().clone();
        st.world
            .patrimonio
            .cursos
            .concluidos
            .push(uaifoot_core::CursoTecnico::Selecoes);
        let me = st.world.tecnico_do_usuario().ok_or("sem tecnico")?;
        let fraca = st
            .world
            .selecoes
            .iter()
            .min_by_key(|(_, n)| n.forca)
            .map(|(id, _)| id)
            .ok_or("sem selecoes")?;
        for cmd in [
            Command::DeltaReputacaoTecnico {
                coach: me,
                delta: 2_000,
            },
            Command::AbrirVagaSelecao {
                nacao: fraca,
                motivo: VacancyReason::FimDeCiclo,
            },
        ] {
            uaifoot_core::apply(&mut st.world, cmd).map_err(err)?;
        }
        c.session = GameSession::from_sim_state(st);
        let pendente = |c: &Career, k: InboxKind| {
            c.session
                .sim_state()
                .world
                .inbox
                .iter()
                .find(|(_, i)| i.tipo == k && i.estado == InboxStatus::Pendente)
                .map(|(id, _)| id.0)
        };
        let mut dias = 0;
        while c.my_nation().is_none() || !c.callup_open() {
            dias += 1;
            assert!(dias < 200, "sem selecao ou sem prazo de convocacao");
            if let Some(id) = pendente(&c, InboxKind::ConviteSelecao) {
                c.respond(id, 0)?;
            }
            match c.advance_day()? {
                Stop::PreMatch => {
                    c.finish_match()?;
                }
                Stop::Blocked => {
                    for i in c.blocking() {
                        if i.kind != uaifoot_engine::views::inbox::InboxKindDto::Convocacao {
                            c.respond(i.item_id, 0)?;
                        }
                    }
                }
                _ => {}
            }
        }
        let nacao = c.my_nation().ok_or("sem selecao")?;
        let sugestao = c.callup_suggestion();
        let elegiveis: Vec<u32> = c.eligible(nacao).iter().map(|e| e.0).collect();
        let (min, max, _) = c.callup_limits();
        assert!((usize::from(min)..=usize::from(max)).contains(&sugestao.len()));
        assert!(sugestao.iter().all(|id| elegiveis.contains(id)));
        // tira o ultimo da sugestao: a lista montada ainda vale
        let lista: Vec<_> = sugestao[..sugestao.len() - 1]
            .iter()
            .map(|&id| uaifoot_engine::PlayerId(id))
            .collect();
        c.session.send(UserCommand::Convocar(lista)).map_err(err)?;
        Ok(())
    }

    /// FR-3: negociar troca a proposta por uma contraproposta do mesmo clube
    /// no dia seguinte; recusar a tira da mesa.
    #[test]
    fn negociar_e_recusar_proposta() -> Res<()> {
        let mut c = Career::new(11, "negociar_e_recusar_proposta")?;
        for _ in 0..30 {
            if c.advance_day()? == Stop::Offers {
                break;
            }
        }
        let ofertas = c.offers().offers;
        assert!(ofertas.len() >= 2, "{} proposta(s)", ofertas.len());
        let (a, b) = (&ofertas[0], &ofertas[1]);
        assert!(a.negotiable);
        c.command(UserCommandDto::RecusarProposta { item_id: b.item_id })?;
        c.command(UserCommandDto::NegociarProposta {
            item_id: a.item_id,
            salario: uaifoot_engine::dto::MoneyCents(a.salary.0 * 115 / 100),
            duracao_anos: a.duration_years,
            orcamento: a.transfer_budget,
        })?;
        assert!(c.offers().pending_response);
        assert!(!c.offers().offers.iter().any(|o| o.item_id == b.item_id));
        c.advance_day()?;
        let contra = c
            .offers()
            .offers
            .into_iter()
            .find(|o| o.club.id == a.club.id && o.round == 1)
            .ok_or("sem contraproposta")?;
        assert!(contra.salary.0 > a.salary.0);
        Ok(())
    }

    /// A ficha do assistente chega inteira ao motor: com a seleção-alvo, a
    /// tela Seleção tem o caminho (UJ-4).
    #[test]
    fn ficha_do_assistente_chega_inteira() -> Res<()> {
        let mut w = crate::Wizard::new();
        // nome unico: os testes rodam juntos na mesma pasta de saves
        w.name = "ficha_do_assistente_chega_inteira".into();
        w.packs = vec![String::new()];
        w.load_pack()?;
        w.attrs = [5; 6];
        w.past = Some(uaifoot_engine::NivelPassado::Profissional);
        w.past_pos = uaifoot_engine::Position::Ca;
        w.formation = w.formations.last().cloned().ok_or("sem formacoes")?;
        w.salario = 30_000_000;
        w.div_min = 2;
        w.bio = "  Um técnico mineiro.  ".into();
        let alvo = w
            .nations
            .iter()
            .find(|n| n.1 != "Brasil")
            .ok_or("uma selecao")?
            .0;
        w.alvo = Some(alvo);
        let pack = w.tomar_pack().ok_or("sem pack")?;
        let c = Career::new_with(
            pack()?,
            5,
            w.ficha(),
            uaifoot_engine::DifficultyPreset::Classico,
            false,
            &[],
            &uaifoot_engine::Recorte::default(),
        )?;
        let st = c.session.sim_state();
        let me = st.world.tecnico_do_usuario().ok_or("sem tecnico")?;
        let ficha = st
            .world
            .tecnicos
            .get(me)
            .map_err(err)?
            .ficha
            .clone()
            .ok_or("sem ficha")?;
        assert_eq!(ficha.selecao_alvo, Some(alvo));
        assert_eq!(ficha.formacao_preferida.0, w.formation);
        assert_eq!(ficha.pretensoes.divisao_minima, 2);
        assert_eq!(ficha.apresentacao, "Um técnico mineiro.");
        assert_eq!(
            ficha.passado.map(|p| p.posicao),
            Some(uaifoot_engine::Position::Ca)
        );
        assert_eq!(st.opcoes_fixas.selecao_alvo, Some(alvo));
        assert_eq!(c.national().map(|n| n.alvo.id), Ok(alvo.0));
        Ok(())
    }

    /// Sonda (fora do CI): imprime a semente de [`semente_da_disputa`], a das
    /// capturas (`D:<semente>` do roteiro).
    #[test]
    #[ignore = "sonda: cargo test sonda_disputa -- --ignored --nocapture"]
    fn sonda_disputa() -> Res<()> {
        let seed = semente_da_disputa().ok_or("nenhuma disputa")?;
        println!("disputa: semente {seed}");
        Ok(())
    }

    #[test]
    fn live_user_side_matches_pre_match() -> Res<()> {
        for seed in 1..=12u64 {
            let mut c = Career::new(seed, "live_user_side_matches_pre_match")?;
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
            let pre = c.pre_match()?.ok_or("sem pre-jogo")?;
            for _ in 0..200 {
                let (r, _) = c.play_minute()?;
                if r == Live::Finished {
                    break;
                }
                let live = c.live()?.ok_or("sem ao vivo")?;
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

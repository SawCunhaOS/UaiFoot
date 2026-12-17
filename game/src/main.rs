//! UaiFoot em Bevy: o motor (`uaifoot-engine`) simula; este host desenha as
//! telas, le mouse e teclado e marca o ritmo da partida ao vivo.

// no Windows o build de release abre so a janela do jogo, sem console; o
// debug mantem o console para ver logs e panics
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

// os macros `tr!`, `trf!` e `k!` valem para os modulos abaixo
#[macro_use]
mod i18n;
mod ao_vivo;
mod audio;
mod career;
#[cfg(test)]
mod casca_testes;
mod editor;
mod erros;
mod imagens;
#[cfg(test)]
mod jornadas;
mod pitch;
mod playtest;
mod relatorio;
mod screens;
mod ui;
mod up;
mod um;
#[cfg(target_arch = "wasm32")]
mod web;

use crate::career::Shown;
use std::time::Duration;

// `std::time` entra em panico no wasm; `web_time` e o `std` fora do navegador
use web_time::{Instant, SystemTime, UNIX_EPOCH};

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::window::WindowResolution;
use uaifoot_engine::dto::{AdvanceTransitionDto, MoneyCents, TacticChangeDto, UserCommandDto};
use uaifoot_engine::{
    AtributosTecnico, FichaDto, FormationId, Licenca, Money, NationId, NivelPassado, PassadoAtleta,
    PlayStyle, Position, Posture, Prelecao, Pretensoes,
};

use career::{Career, Live, Stop};
use ui::{Fonts, Hotkey};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    NewGame,
    Offers,
    Squad,
    Calendar,
    Tactics,
    Career,
    Matches,
    Coaches,
    National,
    Settings,
    Hub,
    Table,
    Inbox,
    PreMatch,
    Live,
    PostMatch,
    SeasonEnd,
    Dismissal,
    Saves,
    Clubs,
    /// A ficha do clube em `Game::club`.
    Club,
    /// A ficha do tecnico em `Game::coach`.
    Coach,
    /// A ficha da competicao em `Game::competition`.
    Competition,
    /// Épico 10: Treinos & Base.
    Training,
    /// Story 10.7: Finanças.
    Finance,
    /// Story 12.5: Meu clube (estádio, obras, patrocínio, diretoria).
    MeuClube,
    /// Story 11.6: Contratações (busca, observados, propostas e contratos).
    Contratacoes,
    /// Épico 15: editor de packs.
    PackEditor,
    /// Story 8.9: o feed do mundo com filtros.
    Feed,
    /// Frente UP (item 19 da 4.3): os premios por temporada.
    Premios,
    /// Frente UP: Ranking CBF e os rankings internacionais de clubes e ligas.
    Rankings,
    /// Frente UP (tela 45): a sala de trofeus do clube em `Game::club`.
    ClubTrophies,
    /// Frente UP (tela 46): a sala de trofeus do tecnico em `Game::coach`.
    CoachTrophies,
}

#[derive(Component, Clone, Debug)]
pub enum Action {
    NewGame,
    Continue,
    Quit,
    SaveAndExit,
    Accept(u32),
    /// Abre o dialogo que confirma a proposta.
    AskAccept(u32),
    /// FR-3: pede à diretoria o teto que ela costuma ceder (salário +15%,
    /// verba +25%, mesma duração); a resposta chega no próximo dia.
    Negotiate(u32),
    /// Item 6 de 16/12/2026: o mesmo pedido de [`Action::Negotiate`], sem a
    /// exclusividade (o salario cai se a diretoria aceitar).
    NegotiateNoExclusivity(u32),
    /// Item 6: pede a diretoria a retirada da exclusividade do contrato.
    AskExclusivityRelease,
    /// FR-3: recusa a proposta.
    Refuse(u32),
    /// Story 8.6: pede renovação ou aumento de `pct`% sobre o salário atual.
    AskRaise(u8),
    /// Story 8.6: abre (ou fecha) a confirmação do pedido de demissão.
    AskResign(bool),
    /// Story 8.6: pede demissão já confirmada (a multa sai do patrimônio).
    Resign,
    /// Story 8.7: põe ou tira o atleta da convocação em montagem.
    CallupToggle(u32),
    /// Story 8.7: volta a lista em montagem à sugestão do auxiliar.
    CallupReset,
    /// Story 8.7: confirma a convocação (a montada ou a do auxiliar).
    CallupSend,
    /// Story 8.7: no choque de agenda, a partida que o técnico dirige ao vivo.
    ChooseMatch(u32),
    /// Story 11.10: dá a camisa ao atleta do clube (o dono dela troca com ele).
    Shirt(u32, u8),
    /// Story 8.9: novos filtros (e página) do feed.
    Feed(FeedFiltro),
    /// Fecha dialogo ou aviso de erro.
    Dismiss,
    /// Fecha so o toast (F6): sem fechar dialogo nem parar o avanco.
    CloseToast,
    /// Web (AD-13): ativa a versao nova do site e recarrega a pagina.
    Recarregar,
    /// Aba da Caixa: 0 todas, 1 pendentes, 2 urgentes.
    InboxTab(u8),
    /// G13: o item (ou a cota) aberto no detalhe da Caixa; `None` volta à
    /// lista (celular).
    InboxPick(Option<screens::InboxSel>),
    /// Telas 70 a 73b: abre (ou fecha, `None`) uma confirmação.
    Confirmar(Option<screens::Confirmar>),
    /// Abre a ficha do jogador em gaveta.
    OpenPlayer(u32),
    /// Avanca um dia so.
    StepDay,
    /// Liga/desliga a lista de atalhos.
    Help,
    /// Dia escolhido na grade do calendario.
    CalDay(u8),
    /// Aba de Competicoes.
    CompTab(usize),
    ToggleAdvance,
    Go(Screen),
    Respond(u32, u8),
    StartMatch,
    Speed(u8),
    TogglePause,
    Talk(Prelecao),
    Posture(Posture),
    Sub(u32, u32),
    PlayHurt(u32),
    SkipMatch,
    AfterMatch,
    AfterSeason,
    LiveTab(bool),
    /// Uma opcao ajustavel do save (FR-36).
    Opt(Vec<uaifoot_engine::OpcaoAjustavel>),
    LiveFormation(String),
    OpenSubs,
    PickOut(u32),
    /// G2/G3: fila de trocas, gaveta, faixa de avisos e pausas do ao vivo.
    Ao(ao_vivo::Edit),
    WizAttr(usize, i8),
    WizPast(Option<NivelPassado>),
    /// Assistente: posição do passado, formação, pretensões e seleção-alvo.
    WizPastPos(Position),
    WizFormation(String),
    WizSalario(i64),
    WizDivMin(u8),
    WizAlvo(Option<NationId>),
    WizFocus(Field),
    WizSeed,
    WizStep(u8),
    WizAge(i8),
    WizNation(usize),
    WizUf(usize),
    WizLicense(Licenca),
    WizStyle(PlayStyle),
    WizCaos(u8),
    WizAutosave(u16),
    /// Preset de dificuldade (FR-43); o personalizado leva os multiplicadores.
    WizDificuldade(uaifoot_engine::DifficultyPreset),
    /// Assistente: o pack de `Wizard::packs`.
    WizPack(usize),
    StartCareer,
    CalMonth(i32),
    Tactic(TacticChangeDto),
    AutoLineup,
    Rotation,
    /// E26: abre ou fecha o menu "···" da Tatica.
    TacticMenu,
    /// Tela 53: aba do painel da Tatica no compacto (0 titulares, 1
    /// reservas, 2 funcoes).
    TacticTab(u8),
    ExportTactic,
    ImportTactic,
    SquadFilter(u8),
    SquadYouth(bool),
    Save,
    /// Para o clique dentro de um painel (nao fecha o fundo).
    Noop,
    /// Frente C1: fecha o cartao da competicao encerrada (o proximo, se ha).
    TrophySeen,
    /// Frente C1: fecha o cartao e abre a ficha da competicao.
    TrophyOpen(u32),
    OpenClub(u32),
    ClubDivision(Option<u8>),
    /// Story 18.3: filtro por país da lista de clubes.
    ClubCountry(Option<String>),
    /// Abre (ou fecha) a busca global, Ctrl+K.
    Search,
    /// Abre o resultado `i` da busca.
    SearchPick(usize),
    LoadSave(String),
    /// Pede confirmacao para excluir o save.
    AskDelete(String),
    DeleteSave(String),
    ExportSave(String),
    ImportSaves,
    /// Abre ou fecha o detalhe de uma linha (o extrato da nota).
    Expand(u32),
    /// Tatica: escolhe um jogador; o segundo clique troca os dois (FR-16).
    TacticPick(u32),
    /// Ordena a tabela da tela pela coluna; de novo, inverte.
    Sort(u8),
    OpenCoach(u32),
    OpenCompetition(u32),
    /// Volta a tela anterior do historico de navegacao.
    Back,
    /// FR-53: candidata-se a vaga aberta do clube (ou da selecao) `id`.
    ApplyVacancy(u32),
    /// Épico 10: pedido à gestão do clube.
    Clube(uaifoot_core::PedidoClube),
    /// Pula a comemoracao do gol e o jogo segue.
    SkipGoal,
    /// Saves (E23): abre a pasta no gerenciador de arquivos (so no desktop).
    OpenSavesFolder,
    /// Modal do gol (tela 33): "Esperar" fecha o modal e deixa o jogo pausado.
    HoldGoal,
    /// Uma troca da escalacao indicada pelo auxiliar (sai, entra e, no
    /// remanejamento, o titular que desce para a vaga de quem sai).
    SwapLineup(u32, u32, Option<u32>),
    /// Marca (ou desmarca) o jogador para comparar.
    Compare(u32),
    /// Novas preferencias do aparelho.
    Prefs(career::Prefs),
    /// Assistente: modo livre ligado ou nao.
    WizLivre(bool),
    /// Assistente: o pack (`None` = o de exemplo).
    /// Assistente: liga ou desliga o pais ativo.
    WizPais(NationId),
    /// Assistente: liga ou desliga o grupo de competicoes (FR-51).
    WizGrupo(uaifoot_engine::GrupoCompeticao),
    /// Modo livre: assume o clube.
    ChooseClub(u32),
    /// Tela 78: o clube escolhido na tabela, com o detalhe ao lado.
    EscolhaPick(u32),
    /// Telas 78 e Clubes: mostra mais uma página da tabela de clubes.
    EscolhaMais,
    /// Novo jogo: marca (ou desmarca) todos os países de um continente.
    WizContinente(Option<uaifoot_engine::Confederation>),
    /// Novo jogo: abre ou fecha a lista de países de um continente.
    WizAbrir(Option<uaifoot_engine::Confederation>),
    /// Novo jogo: 0 marca todos os países, 1 limpa, 2 só o país do técnico.
    WizPaises(u8),
    /// Celular: abre ou fecha o menu completo (a barra de baixo so tem 5 telas).
    Menu,
    /// Modal de avanco (E8): "Ir para o jogo".
    AdvanceGo,
    /// Ao vivo (B7): mostra ou esconde as outras formacoes.
    MoreFormations,
    /// Épico 11: pedido ao mercado.
    Mercado(uaifoot_core::mercado::PedidoMercado),
    /// Story 19.2: marca ou desmarca um candidato da peneira.
    PeneiraMarcar(u8),
    /// FR-62: abre (ou fecha, `None`) a escolha do sucessor de quem se aposenta.
    AskRetire(Option<u32>),
    /// Aba de Contratações: 0 busca, 1 observados, 2 propostas, 3 contratos.
    MktTab(u8),
    /// Novos filtros da busca de Contratações.
    MktFiltro(uaifoot_engine::views::BuscaFiltro),
    /// Épico 15: ação do editor de packs.
    Ed(editor::Ed),
    /// Frente UP: premios, rankings, chaves e salas de trofeus.
    Up(up::Up),
    /// Frente UM: cursos, auxiliar, pontos do técnico e Comparar.
    Um(um::Acao),
}

/// Story 8.9: os filtros do feed (todos valem juntos) e a página.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeedFiltro {
    /// Só os eventos do clube do usuário.
    pub meu_clube: bool,
    pub competicao: Option<u32>,
    pub tipo: Option<uaifoot_engine::EventKind>,
    pub pagina: usize,
}

/// Campo de texto do assistente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name,
    Seed,
    Search,
    /// O filtro por nome das tabelas.
    Filter,
    /// Nome no editor de packs.
    EdName,
    /// Apresentação do técnico no assistente.
    Bio,
    /// Pasta da base do Brasfoot no editor (story 17.3).
    BfDir,
}

/// As 27 UFs: o estado natal do tecnico pesa nas propostas.
pub const UFS: [&str; 27] = [
    "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB", "PR",
    "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
];

/// O assistente de novo jogo, em etapas (FR-1): 0 mundo, 1 ficha, 2 opcoes, 3 resumo.
pub struct Wizard {
    pub step: u8,
    pub name: String,
    pub seed: String,
    /// Tatica, Leitura, Motivacao, Gestao, Desenvolvimento, Negociacao.
    pub attrs: [u8; 6],
    pub past: Option<NivelPassado>,
    pub focus: Option<Field>,
    pub age: u8,
    pub license: Licenca,
    pub style: PlayStyle,
    /// Indice em `nations`.
    pub nation: usize,
    /// Indice em [`UFS`].
    pub uf: usize,
    pub caos: u8,
    pub autosave: u16,
    pub dificuldade: uaifoot_engine::DifficultyPreset,
    /// Modo livre: escolhe qualquer clube, sem propostas.
    pub livre: bool,
    /// Frente E9b: escolher o pack ou criar a carreira rodando numa thread
    /// (so no nativo); o resultado chega pelo [`Game::wiz_poll`].
    pub job: Option<std::thread::JoinHandle<Result<WizFeito, String>>>,
    /// O pack escolhido: o nome em [`career::installed_packs`] (vazio = o
    /// padrao) e o `pack_id`. So o nome: o pack e lido de novo, por
    /// streaming, ao comecar a carreira (RAM do PC de 2 GB).
    pub pack: Option<(String, String)>,
    /// O que o assistente leu do pack (a previa da reputacao vem dele, sem
    /// ler o pack a cada redesenho).
    pub info: Option<uaifoot_engine::novo_jogo::PackDoAssistente>,
    /// O pack de `pack`, ja validado e sem os PNGs (perf item I): o "Comecar"
    /// o repassa ao motor em vez de ler e validar o `.uaipack` de novo (~5 s
    /// com o pack full). Sai daqui ao criar o jogo; sem ele, le de novo.
    pub validado: Option<uaifoot_engine::Pack>,
    pub nations: Vec<(NationId, String)>,
    /// Os packs instalados (story 15.4) e o escolhido.
    pub packs: Vec<String>,
    pub pack_idx: usize,
    /// Os paises com clubes no pack, do maior ao menor, e os ativos.
    pub paises: Vec<uaifoot_engine::novo_jogo::PaisDoPack>,
    pub ativos: Vec<NationId>,
    /// Os continentes abertos na lista agrupada de países (`None` = os
    /// países sem confederação no pack).
    pub abertos: Vec<Option<uaifoot_engine::Confederation>>,
    /// FR-51: os grupos de competicoes do pack e os desligados.
    pub grupos: Vec<(uaifoot_engine::GrupoCompeticao, Vec<String>)>,
    pub desligados: Vec<uaifoot_engine::GrupoCompeticao>,
    /// Posição do passado como atleta (vale com algum passado).
    pub past_pos: Position,
    /// A formação preferida, entre as do pack.
    pub formation: String,
    pub formations: Vec<String>,
    /// Pretensões: salário anual mínimo (centavos) e a divisão mais baixa aceita.
    pub salario: i64,
    pub div_min: u8,
    pub bio: String,
    /// A seleção que o técnico quer dirigir um dia (UJ-4).
    pub alvo: Option<NationId>,
}

/// Frente E9b: o que a tarefa do assistente devolve (veja [`Game::wiz_start`]).
pub enum WizFeito {
    /// O pack de indice `.0` em `packs`, com o nome, o que o assistente le
    /// dele e o pack validado (em caixa: atravessa a thread).
    Pack(
        usize,
        String,
        uaifoot_engine::novo_jogo::PackDoAssistente,
        Box<uaifoot_engine::Pack>,
    ),
    /// A carreira nova (em caixa: o resultado atravessa a thread).
    Carreira(Box<Career>),
}

/// Le e valida o pack `name` por streaming (uma leitura so: ~5 s com os packs
/// full) e tira dele o que o assistente mostra; devolve tambem o pack
/// validado, que o "Comecar" repassa ao motor. Nao toca o assistente: roda
/// fora da thread da tela.
fn ler_pack_do_assistente(
    name: &str,
) -> Result<
    (
        uaifoot_engine::novo_jogo::PackDoAssistente,
        Box<uaifoot_engine::Pack>,
    ),
    String,
> {
    let pack = career::open_pack(name).map_err(|e| trf!("Pack recusado: {}", e))?;
    let info = uaifoot_engine::novo_jogo::pack_do_assistente_de(&pack)
        .map_err(|e| trf!("Pack recusado: {}", e))?;
    Ok((info, Box::new(pack)))
}

impl Wizard {
    fn new() -> Self {
        Self {
            step: 0,
            name: tr!("Técnico").into(),
            seed: random_seed().to_string(),
            attrs: [5; 6],
            past: None,
            focus: None,
            age: 40,
            license: Licenca::C,
            style: PlayStyle::ToqueCurto,
            nation: 0,
            uf: 12,
            caos: 50,
            autosave: 7,
            dificuldade: uaifoot_engine::DifficultyPreset::Classico,
            livre: false,
            pack: None,
            info: None,
            validado: None,
            nations: Vec::new(),
            packs: career::installed_packs(),
            pack_idx: 0,
            paises: Vec::new(),
            ativos: Vec::new(),
            abertos: Vec::new(),
            grupos: Vec::new(),
            desligados: Vec::new(),
            past_pos: Position::Mc,
            formation: "4-3-3".into(),
            formations: Vec::new(),
            salario: 0,
            div_min: 4,
            bio: String::new(),
            alvo: None,
            job: None,
        }
    }

    /// O nome do pack escolhido (vazio = o padrao).
    fn pack_name(&self) -> String {
        self.packs.get(self.pack_idx).cloned().unwrap_or_default()
    }

    /// Monta o pack aqui mesmo (o jogo le na thread pelo `wiz_start`; os
    /// testes de carreira, direto).
    #[cfg(test)]
    fn load_pack(&mut self) -> Result<(), String> {
        if self.pack.is_some() {
            return Ok(());
        }
        let name = self.pack_name();
        let (info, pack) = ler_pack_do_assistente(&name)?;
        self.apply_pack(name, info, pack);
        Ok(())
    }

    /// O pack escolhido para criar o jogo: o validado ao escolher (sai do
    /// assistente) ou, se ja foi usado, lido e validado de novo.
    pub fn tomar_pack(
        &mut self,
    ) -> Option<impl FnOnce() -> Result<uaifoot_engine::Pack, String> + Send + 'static> {
        let (name, _) = self.pack.clone()?;
        let validado = self.validado.take();
        Some(move || validado.map_or_else(|| career::open_pack(&name), Ok))
    }

    /// Guarda o que [`ler_pack_do_assistente`] leu do pack `name`.
    fn apply_pack(
        &mut self,
        name: String,
        info: uaifoot_engine::novo_jogo::PackDoAssistente,
        validado: Box<uaifoot_engine::Pack>,
    ) {
        self.validado = Some(*validado);
        let pack = (name, info.pack_id.clone());
        self.nations.clone_from(&info.nations);
        self.paises.clone_from(&info.countries);
        self.ativos = self.paises.first().map(|p| p.id).into_iter().collect();
        // o continente do maior país começa aberto
        self.abertos = self
            .paises
            .first()
            .map(|p| p.confederacao)
            .into_iter()
            .collect();
        self.grupos.clone_from(&info.groups);
        self.desligados.clear();
        self.formations.clone_from(&info.formations);
        self.info = Some(info);
        if !self.formations.contains(&self.formation) {
            self.formation = self.formations.first().cloned().unwrap_or_default();
        }
        self.alvo = self.alvo.filter(|a| self.nations.iter().any(|n| n.0 == *a));
        self.nation = self
            .nations
            .iter()
            .position(|(_, n)| n == "Brasil")
            .unwrap_or(0);
        self.pack = Some(pack);
    }

    /// "Só o meu país": o país principal do pack (o de mais clubes, o padrão
    /// do Novo jogo). A nacionalidade do técnico só se escolhe no passo
    /// seguinte, e o padrão dela (a primeira da lista) não diz nada.
    pub fn meu_pais(&self) -> Option<NationId> {
        self.paises.first().map(|p| p.id)
    }

    /// O recorte do Novo jogo; com todos os paises ativos, a lista vai vazia.
    pub fn recorte(&self) -> uaifoot_engine::Recorte {
        let todos = self.paises.iter().all(|p| self.ativos.contains(&p.id));
        let mut paises_ativos = if todos {
            Vec::new()
        } else {
            self.ativos.clone()
        };
        paises_ativos.sort();
        uaifoot_engine::Recorte {
            paises_ativos,
            grupos_desligados: self.desligados.clone(),
        }
    }

    /// Acima disto o desempenho cai (FR-37): 8 paises no PC, 4 na web.
    pub fn limite_paises() -> usize {
        if cfg!(target_arch = "wasm32") {
            uaifoot_engine::novo_jogo::PAISES_ATIVOS_WEB
        } else {
            uaifoot_engine::novo_jogo::PAISES_ATIVOS_PC
        }
    }

    pub fn points_left(&self) -> i32 {
        30 - self.attrs.iter().map(|&a| i32::from(a)).sum::<i32>()
    }

    /// A ficha que o motor recebe.
    pub fn ficha(&self) -> FichaDto {
        let a = self.attrs;
        FichaDto {
            nome: self.name.trim().to_owned(),
            idade: self.age,
            nacionalidade: self.nations.get(self.nation).map_or(NationId(0), |n| n.0),
            estado_natal: UFS[self.uf].to_owned(),
            passado: self.past.map(|nivel| PassadoAtleta {
                posicao: self.past_pos,
                nivel,
            }),
            licenca: self.license,
            estilo: self.style,
            formacao_preferida: FormationId(self.formation.clone()),
            pretensoes: Pretensoes {
                salario: Money(self.salario),
                divisao_minima: self.div_min,
            },
            apresentacao: self.bio.trim().to_owned(),
            selecao_alvo: self.alvo,
            atributos: AtributosTecnico {
                tatica: a[0],
                leitura_de_jogo: a[1],
                motivacao: a[2],
                gestao_de_elenco: a[3],
                desenvolvimento: a[4],
                negociacao: a[5],
                lideranca: uaifoot_engine::LIDERANCA_INICIAL,
            },
        }
    }

    /// Reputacao inicial prevista pelo motor (`None` com a ficha invalida).
    pub fn reputation(&self) -> Option<u16> {
        self.info.as_ref()?.reputacao(&self.ficha()).ok()
    }
}

fn random_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(7, |d| d.as_nanos() as u64 % 1_000_000_000)
}

/// Estado da partida ao vivo que so o host conhece (ritmo e animacao).
#[derive(Default)]
pub struct LiveState {
    pub paused: bool,
    /// 1, 2 ou 4 minutos de jogo por segundo... escalado em `minute_secs`.
    pub speed: u8,
    pub acc: f32,
    pub halftime: bool,
    pub talked: bool,
    pub injury: Option<u32>,
    /// Os 22 discos e a bola; nasce no apito inicial.
    pub pitch: Option<pitch::Pitch>,
    /// Recomeco pendente depois de um gol: `(quem sofreu, segundos)`.
    pub kickoff: Option<(usize, f32)>,
    pub last_seq: Option<u32>,
    /// Aba "todas as partidas".
    pub all_games: bool,
    /// Painel de troca: `Some(None)` escolhendo quem sai, `Some(Some(id))` quem entra.
    pub subs: Option<Option<u32>>,
    /// Segundos restantes do "GOL!" na tela e o lado que marcou (0 casa, 1 fora).
    pub goal_flash: f32,
    pub goal_side: usize,
    /// Quem marcou o ultimo gol, o minuto e se foi contra (modal da tela 33).
    pub goal_by: Option<(String, Option<u8>, bool)>,
    pub transition: Option<AdvanceTransitionDto>,
    /// B7: as formacoes alem das tres a vista estao abertas.
    pub more_formations: bool,
    /// FR-55: a ultima fase vista da partida, para os apitos.
    pub phase: Option<uaifoot_engine::dto::MatchPhaseDto>,
    /// G2/G3: gaveta, faixa de avisos e as pausas de penalti e expulsao.
    pub ext: ao_vivo::Estado,
}

impl LiveState {
    /// A partida nasce na velocidade padrao das Configuracoes (G9).
    fn new(speed: u8) -> Self {
        Self {
            speed: speed.clamp(1, 3),
            ..default()
        }
    }

    /// Segundos reais por minuto de jogo.
    pub fn minute_secs(&self) -> f32 {
        match self.speed {
            1 => 0.55,
            2 => 0.25,
            _ => 0.08,
        }
    }
}

/// Um dia no modal "Avançando…": `(etiqueta, texto)` do que aconteceu.
pub struct DayLog {
    /// "dd/mm" e o dia da semana curto ("Sex").
    pub date: String,
    pub weekday: &'static str,
    pub lines: Vec<(&'static str, String)>,
}

impl DayLog {
    /// Quanto o dia fica no modal no ritmo Normal (5.2, decisao 3): 1,0 s com
    /// resultados (rodada), 0,6 s com outro evento do clube, 0,25 s se nada.
    fn secs(&self) -> f32 {
        let round = [tr!("Seu jogo"), tr!("Resultado")];
        if self.lines.iter().any(|(t, _)| round.contains(t)) {
            1.0
        } else if self.lines.is_empty() {
            0.25
        } else {
            0.6
        }
    }
}

/// O modal "Avançando…" (FR-19, E8): um dia por vez no ritmo das
/// Configuracoes; so fecha quando o jogador confirma.
#[derive(Default)]
pub struct Advancing {
    /// Do mais antigo ao mais novo; so os ultimos [`ADV_DAYS`].
    pub days: Vec<DayLog>,
    /// O avanco parou (pedido, evento que interrompe ou dia de jogo): o modal
    /// espera "Fechar" ou "Ir para o jogo".
    pub stopped: bool,
    /// Parou porque chegou o dia do jogo.
    pub arrived: bool,
    /// "Ir para o jogo" no meio do avanco: os dias que faltam correm sem ritmo.
    pub rush: bool,
    /// Segundos ate o proximo dia.
    pub wait: f32,
    /// O jogo ligou o avanco sozinho (novo jogo, posse): ao parar, o modal
    /// sai sem pedir "Fechar".
    pub system: bool,
}

const ADV_DAYS: usize = 30;
/// Quanto o toast de sucesso fica na tela: 2 s (pedido de 16/12; a prancha
/// 40 dizia 5 s). Fica enquanto o mouse estiver em cima.
pub const TOAST_SECS: f32 = 2.0;
/// O aviso que o jogador precisa ler para agir (a pasta do arquivo
/// exportado, onde por os arquivos para importar): 6 s. O erro nao tem prazo:
/// fica ate a proxima acao ou o clique nele ([`Game::fail`]).
const TOAST_INFO_SECS: f32 = 6.0;
/// Linhas por página nas tabelas de clubes (tela 78 do modo livre e Clubes).
pub const ESCOLHA_PAGINA: usize = 50;

#[derive(Resource)]
pub struct Game {
    pub career: Option<Career>,
    pub screen: Screen,
    pub dirty: bool,
    /// Avanco automatico de dias ligado.
    pub auto: bool,
    pub live: LiveState,
    pub toast: Option<(String, f32)>,
    /// A acao do toast (D4): "Desfazer" depois de um sucesso que tem volta,
    /// "Tentar de novo" depois de um erro de disco, "Recarregar" na versao
    /// nova do site. Some com o toast.
    pub toast_action: Option<(&'static str, Action)>,
    pub quit: bool,
    pub has_save: bool,
    pub wizard: Wizard,
    pub cal_offset: i32,
    pub scroll: f32,
    pub squad_filter: u8,
    pub squad_youth: bool,
    /// A ultima partida do usuario, para as notas do pos-jogo.
    pub last_match: Option<u32>,
    /// Proposta esperando confirmacao no dialogo.
    pub confirm: Option<u32>,
    /// Janela estreita: o menu vira um trilho de icones.
    pub compact: bool,
    /// Tela de celular (largura logica < 720): barra de baixo, tabelas em cartoes.
    pub phone: bool,
    /// Celular: o menu completo aberto por cima da tela.
    pub menu: bool,
    pub inbox_tab: u8,
    /// G13: o escolhido no detalhe da Caixa (`None`: o primeiro da lista).
    pub inbox_sel: Option<screens::InboxSel>,
    /// Telas 70 a 73b: a confirmação aberta.
    pub confirmar: Option<screens::Confirmar>,
    /// Jogador com a ficha aberta.
    pub drawer: Option<u32>,
    pub help: bool,
    /// Dia aberto no detalhe do calendario (`0` = hoje).
    pub cal_day: u8,
    pub comp_tab: usize,
    /// Linha aberta num detalhe expansivel.
    pub expanded: Option<u32>,
    /// Save esperando confirmacao de exclusao.
    pub confirm_delete: Option<String>,
    /// Story 8.9: os filtros da tela Feed.
    pub feed: FeedFiltro,
    /// Story 8.7: a convocação em montagem (`None` = a sugestão do auxiliar).
    pub callup: Option<Vec<u32>>,
    /// Pedido de demissão esperando confirmação.
    pub confirm_resign: bool,
    /// FR-62: atleta esperando a escolha do sucessor para se aposentar.
    pub retire_ask: Option<u32>,
    /// Clube da ficha aberta e o filtro de divisao da lista.
    pub club: Option<u32>,
    pub club_division: Option<u8>,
    pub club_country: Option<String>,
    /// Tela 78: o clube escolhido na tabela do modo livre. `escolha_limite`:
    /// quantas linhas as tabelas de clubes (tela 78 e Clubes) mostram, uma
    /// página por vez (o pack completo tem milhares); volta à primeira ao
    /// trocar de tela ou de filtro.
    pub escolha_pick: Option<u32>,
    pub escolha_limite: usize,
    /// Texto da busca global aberta.
    pub search: Option<String>,
    /// Jogador escolhido na Tatica, esperando o segundo clique.
    pub tactic_pick: Option<u32>,
    /// E26: o menu "···" da Tatica aberto.
    pub tactic_menu: bool,
    /// Tela 53: a aba do painel da Tatica no compacto.
    pub tactic_tab: u8,
    /// Coluna da tabela ordenada e se e decrescente (FR-18).
    pub sort: Option<(u8, bool)>,
    /// Texto do filtro das tabelas.
    pub filter: String,
    /// Tecnico e competicao das fichas abertas.
    pub coach: Option<u32>,
    pub competition: Option<u32>,
    /// Telas visitadas, para o Voltar.
    pub history: Vec<Place>,
    /// Modal "Avançando…" aberto.
    pub advancing: Option<Advancing>,
    /// Jogadores marcados para comparar (story 21-1, tela 80: até 3).
    pub compare: Vec<u32>,
    /// Tela 80: o quadro do Comparar aberto (Esc fecha e mantém os marcados).
    pub compare_open: bool,
    /// G12: o rascunho dos "+" por atributo do técnico, antes do Aplicar.
    pub pontos: [u8; 7],
    /// Frente UM: o estado dos modais (proposta de compra...).
    pub um: um::Estado,
    /// Story 19.2: os candidatos da peneira marcados para aprovar.
    pub peneira: Vec<u8>,
    /// Tema, fonte e movimento (FR-36, NFR-5).
    pub prefs: career::Prefs,
    /// Botao com o foco do teclado: a posicao na ordem de leitura (NFR-5).
    pub focus: Option<usize>,
    /// A tecla deste quadro ja foi usada pelo foco; os atalhos a ignoram.
    pub key_eaten: bool,
    /// Aba aberta de Contratações e os filtros da busca.
    pub mkt_tab: u8,
    pub mkt: uaifoot_engine::views::BuscaFiltro,
    /// O editor de packs; o pack aberto fica entre as visitas à tela.
    pub editor: editor::EditorState,
    /// Frente UP: o estado das telas de premios, rankings e chaves.
    pub up: up::Estado,
    /// Frente C1: as competicoes do clube do usuario que acabaram e ainda
    /// esperam o cartao, da mais antiga.
    pub trophies: Vec<uaifoot_engine::views::CompetitionEndView>,
    /// Frente J: a carreira numa thread (um dia de avanco, o save); enquanto
    /// ela roda, `career` fica `None`, a tela nao e redesenhada e as acoes que
    /// mexem nela sao ignoradas. Volta pelo [`Game::carreira_poll`].
    pub trabalho: Option<std::thread::JoinHandle<(Box<Career>, Feito)>>,
    /// Frente J: dia e save na thread (so no desktop; no wasm nao ha
    /// threads). Os testes de jornada desligam para seguir o caminho
    /// sincrono, que da o mesmo estado.
    pub em_thread: bool,
}

/// Frente J: o que a carreira fez na thread ([`Game::trabalho`]).
pub enum Feito {
    /// Um dia de avanco a partir de `antes`; `auto` = do avanco automatico
    /// (senao, o "+1 dia").
    Dia {
        antes: uaifoot_engine::Date,
        stop: Result<Stop, String>,
        auto: bool,
    },
    /// O "Salvar".
    Salvo(Result<(), String>),
}

/// Uma tela e a ficha que ela mostrava.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    screen: Screen,
    club: Option<u32>,
    coach: Option<u32>,
    competition: Option<u32>,
}

impl Screen {
    /// Telas de consulta: o Voltar so passeia entre elas, nunca volta a um
    /// passo do fluxo (pre-jogo, partida, pos-jogo).
    fn browsable(self) -> bool {
        !matches!(
            self,
            Screen::Title
                | Screen::NewGame
                | Screen::Offers
                | Screen::PreMatch
                | Screen::Live
                | Screen::PostMatch
                | Screen::SeasonEnd
                | Screen::Dismissal
        )
    }
}

impl Game {
    /// O jogo na tela de titulo, com as preferencias do aparelho.
    fn new() -> Self {
        Self {
            career: None,
            screen: Screen::Title,
            dirty: true,
            auto: false,
            live: LiveState::new(1),
            toast: None,
            quit: false,
            has_save: career::has_save(),
            wizard: Wizard::new(),
            cal_offset: 0,
            scroll: 0.0,
            squad_filter: 0,
            squad_youth: false,
            mkt_tab: 0,
            mkt: Default::default(),
            editor: Default::default(),
            up: Default::default(),
            trophies: Vec::new(),
            trabalho: None,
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
            drawer: None,
            help: false,
            cal_day: 0,
            comp_tab: 0,
            expanded: None,
            confirm_delete: None,
            confirm_resign: false,
            callup: None,
            feed: FeedFiltro::default(),
            retire_ask: None,
            club: None,
            club_division: Some(1),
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
            self.sort = None;
            self.filter.clear();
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

    /// Erro nao some sozinho: fica ate a proxima acao do jogador.
    fn fail(&mut self, e: String) {
        self.toast_action = None;
        self.auto = false;
        self.advancing = None;
        self.toast = Some((e, f32::INFINITY));
        self.dirty = true;
    }

    fn imported(&mut self, ok: Vec<String>, bad: Vec<String>) {
        match (ok.is_empty(), bad.is_empty()) {
            (true, true) => {
                #[cfg(not(target_arch = "wasm32"))]
                let msg = trf!(
                    "Nada para importar. Coloque arquivos .uaifoot ou .uaipack em {}",
                    career::exchange_dir().display()
                );
                #[cfg(target_arch = "wasm32")]
                let msg = tr!("Nada para importar.").to_owned();
                self.toast = Some((msg, TOAST_INFO_SECS));
            }
            (_, true) => self.toast = Some((trf!("Importado(s): {}", ok.join(", ")), TOAST_SECS)),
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
            Ok(WizFeito::Carreira(c)) => {
                let livre = self.wizard.livre;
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

    /// Ha tarefa numa thread (carreira ou assistente): o cursor mostra a
    /// espera e a janela segue pedindo quadros ate ela voltar.
    pub fn ocupado(&self) -> bool {
        self.trabalho.is_some() || self.wizard.job.is_some()
    }

    /// Um dia de avanco pelo [`Self::carreira_start`].
    fn dia_na_thread(&mut self, auto: bool) {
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
                if self.toast.as_ref().is_some_and(|t| t.1.is_infinite()) {
                    self.toast_action = Some((tr!("Tentar de novo"), Action::Save));
                }
            }
        }
    }

    /// O que o avanco automatico faz depois de um dia; `false` para o laco
    /// do quadro.
    fn apos_dia_auto(&mut self, r: Result<Stop, String>, paced: bool) -> bool {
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

    fn ok(&mut self, msg: impl Into<String>) {
        self.toast_action = None;
        self.toast = Some((msg.into(), TOAST_SECS));
        self.dirty = true;
    }

    /// O mecanismo unico de retorno: toda acao executada termina aqui, com o
    /// aviso de sucesso ou o erro com o motivo (a tela ja reconstroi).
    fn done(&mut self, r: Result<(), String>, ok: impl Into<String>) {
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
            Some(a) => a.stopped = true,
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
        self.trophies.extend(novos);
        self.auto = false;
        self.advance_stopped();
    }

    /// O dia da partida ao vivo fechou: os cartoes do dia dela.
    fn note_match_day_trophies(&mut self) {
        let dia = self.career.as_ref().map(|c| c.today().add_days(-1));
        if let Some(Ok(dia)) = dia {
            self.note_trophies(dia);
        }
    }

    /// Um dia de avanco; com o modal aberto, anota o resumo do dia.
    fn step_day(&mut self) -> Result<Stop, String> {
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
            a.days.push(screens::day_log(c, day));
            if a.days.len() > ADV_DAYS {
                a.days.remove(0);
            }
        }
        // o dia fechou; o aviso para o automatico e fica ate a proxima acao
        if let Some(e) = autosave {
            self.fail(trf!("O jogo continua, mas o autosave falhou: {}", e));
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

    fn handle(&mut self, a: Action) {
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
        self.act(a);
        if let Some(r) = retry
            && self.toast.as_ref().is_some_and(|t| t.1.is_infinite())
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
        if self.toast.as_ref().is_some_and(|t| t.1.is_infinite()) {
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
        if !matches!(a, Action::Confirmar(Some(_)) | Action::Noop) {
            self.confirmar = None;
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
            | Action::OpenSavesFolder
            | Action::Continue
            | Action::Quit
            | Action::SaveAndExit => self.act_saves(a),
            Action::ChooseClub(..)
            | Action::Accept(..)
            | Action::Negotiate(..)
            | Action::NegotiateNoExclusivity(..)
            | Action::AskExclusivityRelease
            | Action::AskRaise(..)
            | Action::AskResign(..)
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
            Action::Dismiss => {
                if self.advancing.take().is_some() {
                    self.auto = false;
                }
                self.compare_open = false;
                self.um.proposta = None;
                self.confirm = None;
                self.confirm_delete = None;
                self.confirm_resign = false;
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
                // o apito de amostra confirma o volume novo
                if p.volume != self.prefs.volume {
                    audio::tocar(audio::Sfx::Apito, p.volume);
                }
                self.prefs = p;
                ui::set_light(p.light);
                ui::set_font_pct(p.font_pct);
                i18n::set_lang(p.lang);
                self.done(p.save(), tr!("Preferência salva."));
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
            Action::AskRetire(id) => self.retire_ask = id,
            Action::Feed(filtro) => {
                self.feed = filtro;
                self.scroll = 0.0;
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
            Action::MktFiltro(f) => self.mkt = f,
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
                    Career::new_with(pack()?, seed, ficha, dificuldade, livre, &opts, &recorte)
                        .map(|c| WizFeito::Carreira(Box::new(c)))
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
            Action::WizNation(i) => self.wizard.nation = i,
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
            Action::WizFormation(fm) => self.wizard.formation = fm,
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
                match Career::load(&slot) {
                    Ok(c) => {
                        self.career = Some(c);
                        self.auto = false;
                        let s = self.rest_screen();
                        self.go(s);
                    }
                    Err(e) => self.fail(trf!("Não deu para abrir o save: {}", e)),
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
            Action::ExportSave(slot) => match career::export_save(&slot) {
                Ok(msg) => self.toast = Some((msg, TOAST_INFO_SECS)),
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
            Action::ImportSaves => match career::import_saves() {
                Ok(Some((ok, bad))) => self.imported(ok, bad),
                Ok(None) => {}
                Err(e) => self.fail(e),
            },
            Action::Continue => match career::list_saves()
                .first()
                .ok_or_else(|| tr!("nenhum save").to_owned())
                .and_then(|s| Career::load(&s.slot))
            {
                Ok(c) => {
                    self.career = Some(c);
                    let s = self.rest_screen();
                    self.go(s);
                }
                Err(e) => self.fail(trf!("Não deu para abrir o save: {}", e)),
            },
            Action::Quit => self.quit = true,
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
                self.auto = self.toast.as_ref().is_some_and(|t| t.1.is_finite());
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
            Action::AskResign(open) => self.confirm_resign = open,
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
                self.confirm_resign = false;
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
                let r = c.respond(item, opt);
                self.done(r, tr!("Resposta enviada."));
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
            Action::ImportTactic => {
                if let Some(r) = self.career.as_mut().map(Career::import_tactic) {
                    match r {
                        Ok(name) => self.ok(trf!("Tática importada de {}; quem não está no elenco virou escolha automática.", name)),
                        Err(e) => self.fail(e),
                    }
                }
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
                    Pm::Propor { .. } => {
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
                self.retire_ask = None;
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
                // 4.3, item 6: o campo abre parado no 0'; a bola so rola com
                // o "Começar" (Espaço) do ao vivo
                self.live.paused = true;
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
                self.done(r, tr!("Substituição feita."));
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
                // tela 25: a camisa escolhida vale so para esta partida
                self.up.camisa = None;
                self.up.banco = None;
                if let Some(Err(e)) = self.career.as_mut().map(Career::save) {
                    self.fail(trf!("O jogo continua, mas o autosave falhou: {}", e));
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

#[derive(Component)]
pub struct Root;

#[derive(Component)]
pub struct Ball;

/// O retangulo do campo ao vivo: `animate` le o tamanho dele para medir a
/// folga entre discos ([`pitch::Pitch::set_view`]).
#[derive(Component)]
pub struct LiveField;

/// Um dos 22 discos do campo 2D: lado (0 casa, 1 fora) e posicao na formacao.
#[derive(Component)]
pub struct Disc {
    pub side: usize,
    pub idx: usize,
}

#[derive(Component)]
pub struct GoalFlash;

/// Um papel do confete do gol; `animate` o faz cair.
#[derive(Component)]
pub struct Confetti(pub u32);

#[derive(Component)]
pub struct Toast;

/// Desktop: a pool global do rayon do motor (`parallel`) com
/// [`uaifoot_engine::threads_do_motor`] (75% das threads); o resto fica para
/// as pools do Bevy e o sistema.
#[cfg(not(target_arch = "wasm32"))]
fn limitar_threads_do_motor() {
    // so falha se a pool global ja existe: entao fica a que existe
    let _ = rayon::ThreadPoolBuilder::new()
        .num_threads(uaifoot_engine::threads_do_motor())
        .build_global();
}

/// No wasm o motor roda sem threads.
#[cfg(target_arch = "wasm32")]
fn limitar_threads_do_motor() {}

fn main() {
    limitar_threads_do_motor();
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "UaiFoot".into(),
                        resolution: window_size(),
                        canvas: Some("#uaifoot".into()),
                        fit_canvas_to_parent: true,
                        // abaixo de 960 de largura o arranjo vira o de celular
                        resize_constraints: bevy::window::WindowResizeConstraints {
                            min_width: 320.0,
                            min_height: 480.0,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                })
                .set(bevy::log::LogPlugin {
                    custom_layer: relatorio::camada,
                    ..default()
                })
                .set(AssetPlugin {
                    // no navegador, `assets/` ao lado do `index.html`; no
                    // desktop, ao lado do binario distribuido ou no repositorio
                    file_path: if cfg!(target_arch = "wasm32") {
                        "assets".into()
                    } else {
                        std::env::current_exe()
                            .ok()
                            .and_then(|e| Some(e.parent()?.join("assets")))
                            .filter(|d| d.is_dir())
                            .map_or_else(
                                || concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into(),
                                |d| d.display().to_string(),
                            )
                    },
                    ..default()
                }),
        )
        .insert_resource(ClearColor(ui::BG()))
        .insert_resource(Game::new())
        .init_resource::<TouchDrag>()
        .add_plugins(relatorio::plugin)
        .add_plugins(playtest::plugin)
        .add_plugins(host_plugin)
        .add_systems(Startup, setup)
        .add_systems(Update, follow_system_theme)
        .add_observer(on_click)
        .add_systems(
            Update,
            (
                fit_ui,
                type_text,
                focus_nav,
                hotkeys,
                wheel,
                advance_days,
                play_live,
                |mut g: ResMut<Game>| g.bf_poll(),
                |mut g: ResMut<Game>| g.wiz_poll(),
                |mut g: ResMut<Game>| g.carreira_poll(),
                rebuild,
                ui::phone_sheets,
                ui::button_states,
                ui::row_hover,
                ui::hand_cursor,
                (ui::scrollbars, fixed_heads).chain(),
                ui::show_tips,
                animate,
                quadros,
                quit,
            )
                .chain(),
        )
        .run();
}

/// `UAIFOOT_SIZE=1920x1080` abre a janela nesse tamanho (para testar formatos).
fn window_size() -> WindowResolution {
    let parsed = std::env::var("UAIFOOT_SIZE").ok().and_then(|v| {
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    });
    let (w, h) = parsed.unwrap_or((1366, 820));
    WindowResolution::new(w, h)
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(Fonts {
        regular: assets.load("fonts/Inter-Regular.ttf"),
        bold: assets.load("fonts/Inter-Bold.ttf"),
        display: assets.load("fonts/InterDisplay-ExtraBold.ttf"),
        mono: assets.load("fonts/NotoSansMono-Bold.ttf"),
        nav_icons: ui::ICONS
            .iter()
            .map(|n| (*n, assets.load(format!("icons/{n}.png"))))
            .collect(),
        shirt: assets.load("campo/camisa.png"),
        shirt_line: assets.load("campo/camisa-contorno.png"),
        ..default()
    });
}

fn on_click(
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
fn type_text(mut input: MessageReader<KeyboardInput>, mut game: ResMut<Game>) {
    let Some(field) = game.wizard.focus else {
        input.clear();
        return;
    };
    let mut commit = false;
    for ev in input.read() {
        if !ev.state.is_pressed() {
            continue;
        }
        if field == Field::Search {
            let Some(q) = &mut game.search else {
                game.wizard.focus = None;
                continue;
            };
            match &ev.logical_key {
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
            Field::Search => continue,
        };
        match &ev.logical_key {
            Key::Backspace => {
                text.pop();
            }
            Key::Enter | Key::Tab if field == Field::EdName => {
                w.focus = None;
                commit = true;
            }
            Key::Enter | Key::Escape | Key::Tab => w.focus = None,
            Key::Character(c) => {
                let ok = match field {
                    Field::Name | Field::Filter => text.chars().count() < 28,
                    Field::EdName => text.chars().count() < 40,
                    Field::Bio => text.chars().count() < 140,
                    Field::BfDir => text.chars().count() < 200,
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
                    Field::Name | Field::Filter | Field::EdName | Field::Bio | Field::BfDir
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
fn wheel(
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
    mut q: Query<(&mut ScrollPosition, &ComputedNode), With<screens::Scrollable>>,
) {
    if touches.any_just_pressed() {
        drag.0 = 0.0;
    }
    let finger: f32 = touches.iter().map(|t| t.delta().y).sum::<f32>() / scale.0;
    drag.0 += touches.iter().map(|t| t.delta().length()).sum::<f32>() / scale.0;
    let dy: f32 = ev
        .read()
        .map(|e| match e.unit {
            MouseScrollUnit::Line => e.y * 40.0,
            MouseScrollUnit::Pixel => e.y,
        })
        .sum::<f32>()
        + finger;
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
fn fixed_heads(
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

fn hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Query<(Entity, &Hotkey, &Action)>,
    parents: Query<&ChildOf>,
    modals: Query<(), With<screens::Modal>>,
    mut game: ResMut<Game>,
) {
    if std::mem::take(&mut game.key_eaten) {
        return;
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if ctrl && keys.just_pressed(KeyCode::KeyK) && game.career.is_some() {
        game.handle(Action::Search);
        return;
    }
    // C2: "Sair ao título · Ctrl+Q" (salva antes, como o antigo "Salvar e sair")
    if ctrl && keys.just_pressed(KeyCode::KeyQ) && game.career.is_some() {
        game.handle(Action::SaveAndExit);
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
    let modal = !modals.is_empty();
    if let Some((.., a)) = buttons.iter().find(|(e, h, a)| {
        keys.just_pressed(h.0)
            && (!modal || in_modal(*e, &parents, &modals) || matches!(a, Action::Help))
    }) {
        game.handle(a.clone());
    }
}

/// Navegacao so pelo teclado (NFR-5): Tab e Shift+Tab (ou as setas para cima
/// e para baixo) andam pelos botoes e linhas clicaveis em ordem de leitura,
/// Enter aciona o do foco e Esc solta o foco. O foco ganha um contorno.
// Com uma camada modal aberta o foco fica preso nela (C12).
// ponytail: o foco nao rola a lista ate o item
// sistema do Bevy: cada parametro e um acesso declarado
#[allow(clippy::too_many_arguments)]
fn focus_nav(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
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
    modals: Query<(), With<screens::Modal>>,
) {
    if game.wizard.focus.is_some() {
        return;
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
        .filter(|(e, ..)| modals.is_empty() || in_modal(*e, &parents, &modals))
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
    if n > 0 && (next || prev) {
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
fn advance_days(time: Res<Time>, mut game: ResMut<Game>) {
    advance_frame(&mut game, time.delta_secs(), Duration::from_millis(12));
}

/// Um quadro do avanco automatico (E8): no ritmo das Configuracoes, um dia
/// quando a espera do anterior acaba; no Instantaneo (ou depois de "Ir para o
/// jogo"), dias ate parar ou gastar `budget`. `dt` e o tempo do quadro.
fn advance_frame(game: &mut Game, dt: f32, budget: Duration) {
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

fn play_live(time: Res<Time>, mut game: ResMut<Game>) {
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
fn live_minute(g: &mut Game) {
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
#[allow(clippy::too_many_arguments)]
fn rebuild(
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
fn decode_png(bytes: &[u8]) -> Option<Image> {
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
#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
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
    // o toast nao some enquanto o mouse estiver em cima (prancha 40)
    let held = toast.iter().any(|(_, h)| h.get());
    if let Some((_, left)) = &mut g.toast
        && !held
    {
        *left -= dt;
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
fn follow_system_theme(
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
fn fit_ui(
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
    let wide = screens::WIDE.load(std::sync::atomic::Ordering::Relaxed);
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
fn host_plugin(app: &mut App) {
    web::open();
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
        let files = web::take_picked();
        if !files.is_empty() {
            let (ok, bad) = career::import_files(files);
            game.imported(ok, bad);
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn host_plugin(_: &mut App) {}

/// Frente J: fora do Ao vivo a janela so atualiza com evento
/// (`WinitSettings::desktop_app`, economia de quadros); no Ao vivo, continua
/// (`game`, o padrao). Enquanto ha o que andar sozinho (avanco, tarefa,
/// aviso com prazo, tela a redesenhar, PNG chegando) pede o proximo quadro.
/// So no desktop e fora do roteiro de playtest, que espera por tempo.
fn quadros(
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
        || game.toast.as_ref().is_some_and(|t| t.1.is_finite());
    if andando {
        redraw.write(bevy::window::RequestRedraw);
    }
}

fn quit(game: Res<Game>, mut exit: MessageWriter<AppExit>) {
    if game.quit {
        exit.write(AppExit::Success);
    }
}

/// Bug 2 de 16/12: o clique precisa valer mesmo com a tela redesenhando a
/// cada quadro (avanco, ao vivo). Sem janela: um backend falso diz que o
/// ponteiro esta sobre o botao da acao mirada, e o resto e o `bevy_picking`
/// de verdade com o [`rebuild`] de verdade.
#[cfg(test)]
mod cliques {
    use super::*;
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::{HitData, PointerHits};
    use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
    use bevy::picking::{InteractionPlugin, PickingPlugin, PickingSystems};

    /// A acao do botao sob o ponteiro (pelo `Debug`: `Action` nao tem `Eq`).
    #[derive(Resource, Default)]
    struct Mira(Option<String>);

    /// As acoes que receberam um `PointerClick`, em ordem.
    #[derive(Resource, Default)]
    struct Cliques(Vec<String>);

    fn chave(a: &Action) -> String {
        format!("{a:?}")
    }

    /// Backend de picking falso: acerta o botao da mira.
    fn mira(m: Res<Mira>, q: Query<(Entity, &Action)>, mut hits: MessageWriter<PointerHits>) {
        let Some(alvo) = &m.0 else { return };
        let picks = q
            .iter()
            .find(|(_, a)| chave(a) == *alvo)
            .map(|(e, _)| (e, HitData::new(Entity::PLACEHOLDER, 0.0, None, None)))
            .into_iter()
            .collect();
        hits.write(PointerHits::new(PointerId::Mouse, picks, 0.0));
    }

    /// Conta o clique como o [`on_click`]: a primeira `Action` da subida.
    fn espia(mut click: On<PointerClick>, q: Query<&Action>, mut c: ResMut<Cliques>) {
        if let Ok(a) = q.get(click.event_target()) {
            click.propagate(false);
            c.0.push(chave(a));
        }
    }

    fn ponteiro(app: &mut App, action: PointerAction) {
        let location = Location {
            target: NormalizedRenderTarget::None {
                width: 1366,
                height: 800,
            },
            position: Vec2::ZERO,
        };
        app.world_mut()
            .write_message(PointerInput::new(PointerId::Mouse, location, action));
    }

    /// Titulo redesenhado a cada quadro, como no avanco e no ao vivo.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, PickingPlugin, InteractionPlugin))
            .insert_resource(Game::new())
            .init_resource::<Fonts>()
            .init_resource::<Assets<Image>>()
            .init_resource::<ClearColor>()
            .init_resource::<Mira>()
            .init_resource::<Cliques>()
            .add_systems(PreUpdate, mira.in_set(PickingSystems::Backend))
            .add_systems(
                Update,
                ((|mut g: ResMut<Game>| g.dirty = true), rebuild).chain(),
            )
            .add_observer(espia);
        app.world_mut().spawn(PointerId::Mouse);
        app.update();
        app
    }

    /// Mira, aperta, segura um quadro (o redesenho cai nele) e solta.
    fn clicar(app: &mut App, alvo: &str) {
        app.world_mut().resource_mut::<Mira>().0 = Some(alvo.into());
        app.update();
        ponteiro(app, PointerAction::Press(PointerButton::Primary));
        app.update();
        app.update();
        ponteiro(app, PointerAction::Release(PointerButton::Primary));
        app.update();
        app.update();
    }

    #[test]
    fn cada_clique_gera_uma_acao_mesmo_com_a_tela_redesenhando() {
        let mut app = app();
        let alvos = [
            chave(&Action::NewGame),
            chave(&Action::Go(Screen::Saves)),
            chave(&Action::Ed(editor::Ed::Start)),
        ];
        let mut esperado = Vec::new();
        for _ in 0..5 {
            for a in &alvos {
                clicar(&mut app, a);
                esperado.push(a.clone());
            }
        }
        assert_eq!(app.world().resource::<Cliques>().0, esperado);
    }
}

#[cfg(test)]
mod avisos {
    use super::*;

    /// Pedido de 16/12: o toast de sucesso dura 2 s; o erro fica ate a
    /// proxima acao.
    #[test]
    fn sucesso_dura_2_s_e_erro_fica_ate_a_proxima_acao() {
        let mut g = Game::new();
        g.ok("feito");
        assert_eq!(g.toast.as_ref().map(|t| t.1), Some(2.0));
        g.fail("deu errado".into());
        assert!(g.toast.as_ref().is_some_and(|t| t.1.is_infinite()));
        g.handle(Action::Help);
        assert!(g.toast.is_none(), "o erro sai na proxima acao");
    }
}

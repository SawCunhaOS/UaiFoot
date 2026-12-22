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
mod acoes;
mod ao_vivo;
#[cfg(test)]
mod assets_testes;
mod atalhos;
mod audio;
mod career;
#[cfg(test)]
mod casca_testes;
mod editor;
mod erros;
mod fu3;
mod imagens;
#[cfg(test)]
mod jornadas;
mod pitch;
mod playtest;
mod relatorio;
mod screens;
mod sistemas;
// no desktop so os testes usam: a ponte com o teclado virtual e do navegador
#[cfg_attr(
    all(not(target_arch = "wasm32"), not(test)),
    expect(
        dead_code,
        reason = "a ponte com o teclado virtual so existe no navegador"
    )
)]
mod teclado;
mod ui;
mod um;
mod up;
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
use sistemas::*;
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
    /// Tela 83 (14B): Configurações › Atalhos do teclado.
    Atalhos,
}

#[derive(Component, Clone, Debug)]
pub enum Action {
    NewGame,
    Continue,
    Quit,
    SaveAndExit,
    /// "Sair ao título": com dias sem salvar abre a 71d; senão sai salvando.
    AskExit,
    /// 71d: sai ao título sem gravar.
    ExitNoSave,
    /// Tela 85: abre a cópia `.bak` que espera em `Game::bak`.
    AbrirBak,
    /// Tela 84: fecha o aviso do autosave que falhou.
    FecharAutosave,
    /// Tela 85b: desiste de abrir o save (Esc).
    CancelarAbrir,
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
    /// Frente PQ (F10): abre ou recolhe o grupo do feed `(data, etiqueta)`.
    FeedGrupo(String, String),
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
    /// Story 16.2: o filtro da tela Saves (veja [`career::passa_filtro`]).
    SavesFiltro(u8),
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
    /// Frente FU3: colunas e filtros salvos, Estaduais e amistosos.
    Fu3(fu3::Acao),
    /// Tela 83 (frente 14B): atalhos remapeáveis.
    Atalho(atalhos::Acao),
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
    /// Países da base do Brasfoot a importar, códigos separados por vírgula
    /// (story 17.3; vazio = todos).
    BfPaises,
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
/// Quanto todo aviso de sucesso fica na tela: 2 s (pedido de 16/12, e de
/// 17/12 para os avisos que antes ficavam 6 s; a prancha 40 dizia 5 s). Fica
/// enquanto o mouse, movido para cima dele, estiver ali.
pub const TOAST_SECS: f32 = 2.0;
/// Quanto o erro fica na tela (decisao da frente 14A, 17/12/2026): 4 s, o
/// dobro do sucesso, para dar tempo de ler o motivo e achar o "Tentar de
/// novo". Sai antes na proxima acao ou no clique nele ([`Game::fail`]).
pub const TOAST_ERRO_SECS: f32 = 4.0;
/// Linhas por página nas tabelas de clubes (tela 78 do modo livre e Clubes).
pub const ESCOLHA_PAGINA: usize = 50;

/// Tela 85b: o save que está abrindo. `etapa` 0 mostra o modal, 1 lê os
/// bytes, 2 monta o mundo; cada uma num quadro, para o modal andar.
pub struct Abrindo {
    pub slot: String,
    pub etapa: u8,
    pub bytes: Option<Vec<u8>>,
    /// O `.meta` do save (clube, data, técnico e cores).
    pub info: crate::career::SaveSlot,
}

#[derive(Resource)]
pub struct Game {
    pub career: Option<Career>,
    pub screen: Screen,
    pub dirty: bool,
    /// Avanco automatico de dias ligado.
    pub auto: bool,
    pub live: LiveState,
    /// O aviso do canto e os segundos que faltam para ele sair.
    pub toast: Option<(String, f32)>,
    /// Fase 6: os sons pedidos neste quadro ([`Game::som`]), tocados e
    /// esvaziados por [`audio::tocar_fila`].
    pub sfx: Vec<audio::Sfx>,
    /// O aviso na tela e um erro (icone "!", sai na proxima acao).
    pub toast_erro: bool,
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
    /// Tela 85: a cópia `.bak` já aberta, à espera de "Abrir a cópia .bak"
    /// (o principal estava estragado).
    // ponytail: a cópia fica na memória ao lado da carreira aberta até a
    // resposta; ler de novo no clique se a memória da web apertar
    pub bak: Option<Box<crate::career::Career>>,
    /// Tela 84: o motivo do último autosave que falhou, até salvar ou fechar.
    pub autosave_falhou: Option<String>,
    /// Tela 85b: o save sendo aberto, uma etapa por quadro.
    pub abrindo: Option<Abrindo>,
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
    /// Story 16.2: o filtro da tela Saves (`0` todos, `1` manuais, `2` autosaves).
    pub saves_filtro: u8,
    /// Story 8.9: os filtros da tela Feed.
    pub feed: FeedFiltro,
    /// Frente PQ (F10): os grupos `(data, etiqueta)` do feed abertos.
    pub feed_abertos: std::collections::BTreeSet<(String, String)>,
    /// Story 8.7: a convocação em montagem (`None` = a sugestão do auxiliar).
    pub callup: Option<Vec<u32>>,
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
    /// 14B: havia um dialogo aberto no quadro anterior; quando muda, o foco
    /// do teclado e solto (nao pula para um item da outra camada).
    pub foco_modal: bool,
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
    /// N11 da 14D: o diálogo nativo de exportar ou importar, aberto numa
    /// thread para o quadro seguir desenhando; volta pelo
    /// [`Game::dialogo_poll`]. Um por vez.
    #[cfg(not(target_arch = "wasm32"))]
    pub dialogo: Option<std::thread::JoinHandle<career::Escolha>>,
    /// Frente J: dia e save na thread (so no desktop; no wasm nao ha
    /// threads). Os testes de jornada desligam para seguir o caminho
    /// sincrono, que da o mesmo estado.
    pub em_thread: bool,
    /// Story 8.1 (FU3): ordem, filtro e colunas de cada tabela, guardados no
    /// aparelho entre as sessoes.
    pub tabelas: career::Tabelas,
    /// Frente FU3: o estado das telas dela.
    pub fu3: fu3::Estado,
    /// Tela 83 (14B): a captura da tecla nova e o conflito avisado.
    pub atalhos: atalhos::Estado,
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
                        // app_id no Wayland e WM_CLASS no X11: o mesmo nome do
                        // `uaifoot.desktop` do .deb, que da o icone da janela
                        name: Some("uaifoot".into()),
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
                    // nenhum asset tem `.meta`: na web cada um custava um pedido
                    // 404, que sem rede virava erro e o texto e os icones sumiam
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .insert_resource(ClearColor(ui::BG()))
        .insert_resource(Game::new())
        .init_resource::<TouchDrag>()
        .add_plugins(relatorio::plugin)
        .add_plugins(playtest::plugin)
        .add_plugins(host_plugin)
        .add_systems(Startup, (setup, audio::carregar))
        .add_systems(Update, follow_system_theme)
        .add_observer(on_click)
        .add_systems(
            Update,
            (
                fit_ui,
                // a tecla da captura (tela 83) antes do foco e dos atalhos
                (type_text, capturar_tecla).chain(),
                focus_nav,
                hotkeys,
                wheel,
                advance_days,
                play_live,
                |mut g: ResMut<Game>| g.bf_poll(),
                |mut g: ResMut<Game>| g.wiz_poll(),
                |mut g: ResMut<Game>| {
                    g.carreira_poll();
                    #[cfg(not(target_arch = "wasm32"))]
                    g.dialogo_poll();
                },
                rebuild,
                ui::phone_sheets,
                ui::button_states,
                ui::row_hover,
                ui::hand_cursor,
                (
                    ui::scrollbars,
                    ui::scroll_x_fades,
                    fixed_heads,
                    sistemas::linhas_inteiras,
                )
                    .chain(),
                ui::show_tips,
                animate,
                quadros,
                quit,
            )
                .chain(),
        )
        // no fim do Update: os sons pedidos em qualquer sistema do quadro
        // saem no PostUpdate do mesmo quadro (o `bevy_audio` toca ali)
        .add_systems(Update, audio::tocar_fila.after(quit))
        .add_systems(Update, icone_da_janela)
        .run();
}

/// Fase 6: o icone do jogo na janela do desktop (barra de tarefas no Windows
/// e no X11; no Wayland quem manda e o `.desktop` pelo `name` da janela).
/// O PNG vai embutido, decodificado uma vez; tenta a cada quadro ate a
/// janela existir.
#[cfg(not(target_arch = "wasm32"))]
fn icone_da_janela(
    mut feito: Local<bool>,
    janela: Query<Entity, With<bevy::window::PrimaryWindow>>,
) {
    if *feito {
        return;
    }
    let Ok(e) = janela.single() else { return };
    *feito = true;
    let Some(icone) =
        icone_rgba().and_then(|(rgba, w, h)| winit::window::Icon::from_rgba(rgba, w, h).ok())
    else {
        return;
    };
    bevy::winit::WINIT_WINDOWS.with_borrow(|ww| {
        if let Some(w) = ww.get_window(e) {
            w.set_window_icon(Some(icone));
        } else {
            // a janela do winit ainda nao nasceu: tenta no proximo quadro
            *feito = false;
        }
    });
}

#[cfg(target_arch = "wasm32")]
fn icone_da_janela() {}

/// O icone de 256 px em RGBA8, largura e altura (`None` se o PNG embutido
/// nao decodificar: a janela fica com o icone padrao).
#[cfg(not(target_arch = "wasm32"))]
fn icone_rgba() -> Option<(Vec<u8>, u32, u32)> {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let img = Image::from_buffer(
        include_bytes!("../assets/icone/uaifoot.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        bevy::asset::RenderAssetUsages::MAIN_WORLD,
    )
    .ok()?;
    // PNG RGBA de 8 bits: os bytes ja estao no formato que o winit pede
    let (w, h) = (img.width(), img.height());
    Some((img.data?, w, h))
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
        let mut app = app_parado();
        app.add_systems(
            Update,
            (|mut g: ResMut<Game>| g.dirty = true).before(rebuild),
        );
        app
    }

    /// Titulo redesenhado so quando algo muda (o caso comum fora do avanco).
    fn app_parado() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, PickingPlugin, InteractionPlugin))
            .insert_resource(Game::new())
            .init_resource::<Fonts>()
            .init_resource::<Assets<Image>>()
            .init_resource::<ClearColor>()
            .init_resource::<Mira>()
            .init_resource::<Cliques>()
            .add_systems(PreUpdate, mira.in_set(PickingSystems::Backend))
            .add_systems(Update, rebuild)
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
    /// Frente 14A, item 4: o aviso some em 2 s mesmo com o ponteiro parado
    /// em cima dele (onde estava o botao que o disparou); so o mouse que se
    /// mexe ate ele o segura. O relogio e o real, com quadros de 0,1 s.
    #[test]
    fn toast_some_em_2_s_com_o_ponteiro_parado_em_cima() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let mut app = app_parado();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .add_message::<bevy::window::CursorMoved>()
        .add_systems(Update, animate.after(rebuild));
        app.world_mut().resource_mut::<Mira>().0 = Some(chave(&Action::CloseToast));
        app.world_mut().resource_mut::<Game>().ok("Carreira salva.");
        // 2 s e um pouco: o primeiro quadro tem delta zero
        for _ in 0..22 {
            app.update();
        }
        assert!(
            app.world().resource::<Game>().toast.is_none(),
            "o aviso ficou preso sob o ponteiro parado"
        );
        // o mesmo aviso, com o mouse movido ate ele: fica enquanto estiver ali
        app.world_mut().resource_mut::<Game>().ok("Carreira salva.");
        app.update();
        app.world_mut().write_message(bevy::window::CursorMoved {
            window: Entity::PLACEHOLDER,
            position: Vec2::ZERO,
            delta: None,
        });
        for _ in 0..40 {
            app.update();
        }
        assert!(app.world().resource::<Game>().toast.is_some());
        // o erro tambem tem prazo (curto), sem o mouse em cima
        app.world_mut().resource_mut::<Mira>().0 = None;
        app.world_mut()
            .resource_mut::<Game>()
            .fail("Sem espaço no disco.".into());
        for _ in 0..42 {
            app.update();
        }
        assert!(
            app.world().resource::<Game>().toast.is_none(),
            "o erro não saiu"
        );
    }
}

#[cfg(test)]
mod avisos {
    use super::*;

    /// Pedido de 16/12: o toast de sucesso dura 2 s; o erro tem prazo curto
    /// e sai antes na proxima acao.
    #[test]
    fn sucesso_dura_2_s_e_erro_fica_ate_a_proxima_acao() {
        let mut g = Game::new();
        g.ok("feito");
        assert_eq!(g.toast.as_ref().map(|t| t.1), Some(2.0));
        g.fail("deu errado".into());
        assert!(g.erro_na_tela());
        assert_eq!(g.toast.as_ref().map(|t| t.1), Some(TOAST_ERRO_SECS));
        g.handle(Action::Help);
        assert!(g.toast.is_none(), "o erro sai na proxima acao");
    }
}

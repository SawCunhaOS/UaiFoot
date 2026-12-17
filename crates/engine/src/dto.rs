//! Tipos que o motor entrega aos hosts: copias, sem informacao oculta.

use std::collections::BTreeMap;
use std::ops::ControlFlow;

use serde::{Deserialize, Serialize};
use uaifoot_core::rules::{
    Familiarity, FormationId, Funcao, PlayStyle, Position, Posture, PotentialBand, RuleSet, TraitId,
};
use uaifoot_core::tactics::{Celula, Escalacao, Instrucao};
use uaifoot_core::{
    AjusteTatico, Attributes, ClubId, CompetitionId, CoreError, Date, EventKind, GameEventKind,
    InboxItemId, InboxOptionId, ModoJogo, Money, NationId, Negociacao, OPCAO_ACEITAR,
    OPCAO_NEGOCIAR, OPCAO_RECUSAR, OpcaoAjustavel, OpcaoFixa, PlayerId, PlayerState,
    TaticaPortavel, UserCommand, World, aplicar_rodizio, aplicar_tatica_portavel, autoescalar,
    definir_tatica, escalacao_automatica, escalacao_prevista, mover_na_grade,
};
use uaifoot_core::{
    ComandoAoVivo, MatchPause, MatchStepUntil, Prelecao, Reacao, ShootoutKickOutcome,
};

use crate::novo_jogo::{CoachDraftDto, NewGameOptionsDto};
use crate::session::{AdvanceOutcome, MatchStepOutcome, ModoAvanco, run_until};
use crate::views::calendar::CalendarRequest;
use crate::{EngineError, GameSession};

/// Ficha do tecnico enviada pela UI no `new_game` e na previsao de reputacao.
pub use uaifoot_core::Ficha as FichaDto;

/// Valor maximo seguro em centavos (`2^53 - 1`) para representacao exata em JS.
pub const MAX_SAFE_CENTS: i64 = (1_i64 << 53) - 1;

/// Valor monetario em centavos (`|v| < 2^53`), seguro como `number` em JS.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MoneyCents(pub i64);

impl Serialize for MoneyCents {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if self.0.abs() > MAX_SAFE_CENTS {
            return Err(serde::ser::Error::custom(format!(
                "MoneyCents fora da faixa segura JS (|v| <= {MAX_SAFE_CENTS}): {}",
                self.0
            )));
        }
        serializer.serialize_i64(self.0)
    }
}

impl<'de> Deserialize<'de> for MoneyCents {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = i64::deserialize(deserializer)?;
        if value.abs() > MAX_SAFE_CENTS {
            return Err(serde::de::Error::custom(format!(
                "MoneyCents fora da faixa segura JS (|v| <= {MAX_SAFE_CENTS}): {value}"
            )));
        }
        Ok(Self(value))
    }
}

mod u64_as_string {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(value: &u64, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&value.to_string())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<u64, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        raw.parse::<u64>().map_err(serde::de::Error::custom)
    }
}

mod option_u64_as_string {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(value: &Option<u64>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value {
            Some(v) => serializer.serialize_some(&v.to_string()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Option::<String>::deserialize(deserializer)?;
        match raw {
            Some(text) => text
                .parse::<u64>()
                .map(Some)
                .map_err(serde::de::Error::custom),
            None => Ok(None),
        }
    }
}

/// Plataforma em que o host do motor esta rodando.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HostPlatform {
    Desktop,
    Web,
}

/// Metadados basicos do aplicativo exibidos na rota Sobre.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub app_version: String,
    pub pack_id: Option<String>,
    pub platform: HostPlatform,
}

/// Preferencia de tema visual.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemePreference {
    #[default]
    Dark,
    Light,
}

fn default_language() -> String {
    "pt-BR".to_owned()
}

const fn default_font_scale() -> f64 {
    1.0
}

const fn default_live_speed() -> u8 {
    1
}

/// Configuracoes globais do aplicativo do host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub theme: ThemePreference,
    #[serde(default = "default_font_scale")]
    pub font_scale: f64,
    #[serde(default = "default_live_speed")]
    pub live_speed: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threads: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saves_dir: Option<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: default_language(),
            theme: ThemePreference::Dark,
            font_scale: default_font_scale(),
            live_speed: default_live_speed(),
            threads: None,
            saves_dir: None,
        }
    }
}

/// Status de integridade/compatibilidade de um slot listado.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SaveSlotStatus {
    #[default]
    Ok,
    IncompatibleVersion,
    Corrupted,
}

/// Metadados de um slot de save listado pelo host.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSlotMeta {
    pub id: String,
    pub name: String,
    pub club_name: String,
    pub game_date: String,
    pub app_version: String,
    pub pack_id: String,
    pub format_version: u32,
    pub is_autosave: bool,
    pub updated_at_iso: String,
    pub status: SaveSlotStatus,
}

/// Padrao visual de camisa/escudo gerado.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PadraoVisual {
    Lisa,
    Listras,
    Faixa,
    Diagonal,
    Meio,
}

/// Par de cores de um escudo ou uniforme.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EscudoCores {
    pub primaria: String,
    pub secundaria: String,
}

/// Representacao de escudo de clube/selecao (pack ou gerado).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum Escudo {
    #[serde(rename_all = "camelCase")]
    Pack { pack_id: String, slug: String },
    #[serde(rename_all = "camelCase")]
    Gerado {
        cores: EscudoCores,
        padrao: PadraoVisual,
    },
}

/// Modo de jogo enviado na criacao de uma nova carreira.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModoJogoDto {
    Carreira,
    Livre,
}

/// Pedido de novo jogo enviado pelo host.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGameRequest {
    pub pack_id: String,
    #[serde(with = "u64_as_string")]
    pub seed: u64,
    pub modo: ModoJogoDto,
    /// Ficha (nome e atributos); so vale no modo carreira.
    #[serde(default)]
    pub coach: Option<CoachDraftDto>,
    /// Opcoes ajustaveis do save; `None` mantem os padroes do motor.
    #[serde(default)]
    pub options: Option<NewGameOptionsDto>,
}

/// Comandos do usuario enviados pelo host ao motor.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum UserCommandDto {
    #[serde(rename_all = "camelCase")]
    ResponderInbox {
        item_id: u32,
        opcao_id: u8,
    },
    #[serde(rename_all = "camelCase")]
    DefinirOpcao {
        chave: String,
        valor: String,
    },
    /// Aceita a proposta; o contrato nasce quando o dia rodar.
    #[serde(rename_all = "camelCase")]
    AceitarProposta {
        item_id: u32,
    },
    /// Pede ajuste de salario, duracao e orcamento; a diretoria responde no dia.
    #[serde(rename_all = "camelCase")]
    NegociarProposta {
        item_id: u32,
        salario: MoneyCents,
        duracao_anos: u8,
        orcamento: MoneyCents,
    },
    #[serde(rename_all = "camelCase")]
    RecusarProposta {
        item_id: u32,
    },
    /// Modo livre, no dia 0.
    #[serde(rename_all = "camelCase")]
    EscolherClube {
        club_id: u32,
    },
    AvancarDia,
    /// Troca a camisa de um atleta do clube do usuario; em uso, os dois permutam.
    #[serde(rename_all = "camelCase")]
    DefinirNumero {
        player_id: u32,
        numero: u8,
    },
    /// Poe um atleta do clube do usuario numa celula (`None`: o gol); o motor
    /// monta a escalacao e grava via `UserCommand::DefinirEscalacao`.
    #[serde(rename_all = "camelCase")]
    DefinirEscalacao {
        player_id: u32,
        cell: Option<GridCellDto>,
    },
    /// Muda um item da tatica do clube do usuario.
    #[serde(rename_all = "camelCase")]
    DefinirTatica {
        change: TacticChangeDto,
    },
    /// O apito inicial da partida aberta no pre-jogo.
    IniciarPartida,
    /// Aplica a escalacao automatica pela condicao.
    AplicarEscalacaoAutomatica,
    /// Poupa quem esta abaixo da condicao de rodizio.
    AplicarRodizio,
    /// Intervencao na partida ao vivo, no minuto atual.
    AoVivo {
        command: LiveCommandDto,
    },
}

/// O que o tecnico faz com a bola rolando ou no intervalo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum LiveCommandDto {
    /// Troca comum ou a resposta a uma lesao pendente.
    #[serde(rename_all = "camelCase")]
    Substituir {
        out_id: u32,
        in_id: u32,
    },
    Postura {
        posture: PostureDto,
    },
    /// Redistribui quem esta em campo; os estilos ficam.
    #[serde(rename_all = "camelCase")]
    Formacao {
        formation_id: String,
    },
    /// So no intervalo, uma vez.
    Prelecao {
        talk: TeamTalkDto,
    },
    /// O lesionado fica em campo, rendendo menos.
    #[serde(rename_all = "camelCase")]
    SeguirNoSacrificio {
        player_id: u32,
    },
    /// O lesionado sai sem reposicao.
    #[serde(rename_all = "camelCase")]
    SairSemReposicao {
        player_id: u32,
    },
    /// FR-58: quem cobra o proximo penalti da disputa.
    #[serde(rename_all = "camelCase")]
    Batedor {
        player_id: u32,
    },
    /// So no pre-jogo: a camisa (`1..=3`, ver [`MatchKitDto::available`]) com
    /// que o usuario joga; o adversario troca para uma que nao se confunda.
    Camisa {
        number: u8,
    },
    /// K1: poe a troca na fila; entra na proxima bola parada
    /// ([`LiveTeamDto::queue`]). Recusada se, com a fila, quebra limite,
    /// janela ou regra de posicao.
    #[serde(rename_all = "camelCase")]
    EnfileirarTroca {
        out_id: u32,
        in_id: u32,
    },
    /// K1: tira da fila a troca de quem sai, enquanto ela nao entrou.
    #[serde(rename_all = "camelCase")]
    DesfazerTroca {
        out_id: u32,
    },
    /// Os estilos de jogo ao vivo; formacao e postura ficam.
    Estilos {
        styles: Vec<PlayStyleDto>,
    },
    /// Dois titulares de linha trocam de vaga; nao gasta troca nem janela.
    TrocarPosicoes {
        a_id: u32,
        b_id: u32,
    },
    /// 4.3, item 5: na disputa, antes da 1a cobranca do usuario, a ordem dos
    /// cobradores dele (ids de [`LiveShootoutDto::user_order`]); quem nao
    /// vier segue depois, na ordem de antes.
    #[serde(rename_all = "camelCase")]
    OrdemDosBatedores {
        player_ids: Vec<u32>,
    },
    /// Frente 14A: um titular de linha vai para a celula vazia da formacao
    /// ([`LiveTeamDto::empty_cells`]); a vaga dele fica vazia. Nao gasta troca.
    #[serde(rename_all = "camelCase")]
    OcuparVaga {
        player_id: u32,
        cell: GridCellDto,
    },
}

macro_rules! espelho {
    ($(#[$doc:meta])* $dto:ident <=> $core:ident { $($v:ident),+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub enum $dto {
            $($v),+
        }

        impl From<$dto> for $core {
            fn from(v: $dto) -> Self {
                match v {
                    $($dto::$v => Self::$v),+
                }
            }
        }

        impl From<$core> for $dto {
            fn from(v: $core) -> Self {
                match v {
                    $($core::$v => Self::$v),+
                }
            }
        }
    };
}

espelho!(
    /// A fala do intervalo.
    TeamTalkDto <=> Prelecao { Elogiar, CobrarIntensidade, PedirCalma }
);
espelho!(
    /// Como um atleta recebeu a fala.
    ReactionDto <=> Reacao { Animado, Indiferente, Abalado }
);
espelho!(
    /// Como saiu uma cobranca da disputa de penaltis: gol, defesa do goleiro
    /// ou erro (trave ou fora).
    ShootoutOutcomeDto <=> ShootoutKickOutcome { Scored, Saved, Missed }
);
espelho!(PostureDto <=> Posture { Retranca, Defensiva, Equilibrada, Ofensiva, TudoAoAtaque });
espelho!(PlayStyleDto <=> PlayStyle {
    MarcacaoAlta, MarcacaoMedia, MarcacaoBaixa, ToqueCurto, BolaLonga, ContraAtaque,
    AtacarPeloMeio, AtacarPelasLaterais
});
espelho!(
    /// Funcao de um titular.
    RoleDto <=> Funcao { Padrao, Marcador, Armador, Finalizador }
);

/// Para onde o titular se projeta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StanceDto {
    SubirAoAtaque,
    FicarNaDefesa,
}

/// Uma mudanca na tatica.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum TacticChangeDto {
    #[serde(rename_all = "camelCase")]
    Formacao {
        formation_id: String,
    },
    Postura {
        posture: PostureDto,
    },
    /// Ligar um estilo desliga o outro do mesmo grupo.
    Estilo {
        style: PlayStyleDto,
        active: bool,
    },
    #[serde(rename_all = "camelCase")]
    Capitao {
        player_id: u32,
    },
    #[serde(rename_all = "camelCase")]
    Falta {
        player_id: Option<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Escanteio {
        player_id: Option<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Penaltis {
        player_ids: Vec<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Funcao {
        player_id: u32,
        role: RoleDto,
    },
    #[serde(rename_all = "camelCase")]
    Instrucoes {
        player_id: u32,
        stance: Option<StanceDto>,
        /// O adversario marcado.
        mark_id: Option<u32>,
    },
}

impl From<TacticChangeDto> for AjusteTatico {
    fn from(change: TacticChangeDto) -> Self {
        use TacticChangeDto as D;
        match change {
            D::Formacao { formation_id } => Self::Formacao(FormationId(formation_id)),
            D::Postura { posture } => Self::Postura(posture.into()),
            D::Estilo { style, active } => Self::Estilo {
                estilo: style.into(),
                ativo: active,
            },
            D::Capitao { player_id } => Self::Capitao(PlayerId(player_id)),
            D::Falta { player_id } => Self::Falta(player_id.map(PlayerId)),
            D::Escanteio { player_id } => Self::Escanteio(player_id.map(PlayerId)),
            D::Penaltis { player_ids } => {
                Self::Penaltis(player_ids.into_iter().map(PlayerId).collect())
            }
            D::Funcao { player_id, role } => Self::Funcao {
                jogador: PlayerId(player_id),
                funcao: role.into(),
            },
            D::Instrucoes {
                player_id,
                stance,
                mark_id,
            } => {
                let postura = stance.map(|s| match s {
                    StanceDto::SubirAoAtaque => Instrucao::SubirAoAtaque,
                    StanceDto::FicarNaDefesa => Instrucao::FicarNaDefesa,
                });
                let marca = mark_id.map(|id| Instrucao::Marcar(PlayerId(id)));
                Self::Instrucoes {
                    jogador: PlayerId(player_id),
                    instrucoes: postura.into_iter().chain(marca).collect(),
                }
            }
        }
    }
}

/// Celula da grade: `col` da esquerda, `row` a partir do proprio gol.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridCellDto {
    pub col: u8,
    pub row: u8,
}

/// Quanto o atleta conhece a posicao da celula.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FamiliarityDto {
    Natural,
    Adaptado,
    Improvisado,
}

/// Por que o atleta nao pode ir a campo. A frase e montada na UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum BlockReasonDto {
    Lesionado { dias: u16 },
    Suspenso { jogos: u8 },
    Convocado,
    ForaDoClube,
}

/// O lugar de um titular.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TacticsSlotDto {
    /// `None`: o gol.
    pub cell: Option<GridCellDto>,
    /// A posicao real da celula (`GOL`, `ZAG`, ...).
    pub pos: String,
    pub familiarity: FamiliarityDto,
    /// Perda de forca pela familiaridade, em %.
    pub loss_percent: u8,
}

/// Um atleta no campo tatico.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TacticsPlayerDto {
    pub id: u32,
    pub name: String,
    pub shirt_number: Option<u8>,
    /// Codigo da primeira posicao natural.
    pub pos: String,
    pub condition: u8,
    pub block: Option<BlockReasonDto>,
    /// `None`: no banco.
    pub slot: Option<TacticsSlotDto>,
    /// Amarelos acumulados desde a ultima suspensao por amarelos.
    pub yellow_cards: u8,
    /// Mais um amarelo e fica fora do jogo seguinte (o limite vem das regras,
    /// `leis.amarelos_suspensao`).
    pub hanging: bool,
    /// Forca `0..=100` na vaga (`slot`), ja com a perda de encaixe; no banco,
    /// na posicao natural. Ao vivo, a mesma de [`LivePlayerDto::strength`].
    pub strength: u8,
}

/// O campo tatico do clube do usuario, vazio sem sessao ou sem clube.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TacticsBoardView {
    pub club_id: Option<u32>,
    /// `grid[row][col]`: a posicao real de cada celula; `row` 0 junto ao gol.
    pub grid: Vec<Vec<String>>,
    /// Os titulares e, depois, o resto do elenco.
    pub players: Vec<TacticsPlayerDto>,
    /// `None` sem clube ou sem atletas aptos.
    pub panel: Option<TacticsPanelDto>,
    /// As trocas que o auxiliar indica para a escalacao em vigor (o motor
    /// decide; a UI so desenha).
    pub suggestions: Vec<SuggestionDto>,
    /// Travas e avisos da escalacao em vigor; com trava o motor recusa o
    /// comando que a grava.
    pub problems: Vec<ProblemDto>,
}

/// Quanto um atleta serve numa posicao (`Docs/regras-posicoes-taticas.md`,
/// 3.1).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PositionClassDto {
    Natural,
    Good,
    Acceptable,
    Poor,
    Emergency,
}

/// Por que o auxiliar indica tirar o titular. A frase e montada na UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum SuggestionReasonDto {
    Unavailable,
    Tired {
        condition: u8,
    },
    OutOfPosition {
        loss_percent: u8,
    },
    /// Defensor com amarelo na partida.
    Booked,
}

/// Uma troca indicada pelo auxiliar.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionDto {
    pub out: u32,
    pub inn: u32,
    /// O titular que vai para a vaga de `out`; `inn` fica com o lugar dele.
    pub moved: Option<u32>,
    pub reason: SuggestionReasonDto,
    /// A classe de quem ocupa a vaga depois da troca.
    pub class: PositionClassDto,
}

/// Trava o comando ou so avisa.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SeverityDto {
    Block,
    Warning,
}

/// O que ha de errado na escalacao ou na troca.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum ProblemReasonDto {
    Unavailable,
    KeeperOnTheLine,
    OutfieldInGoal,
    OutOfPosition { class: PositionClassDto },
    FormationMisfit,
    NoSubstitution,
}

/// Uma trava ou um aviso, com a perda de forca em %.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemDto {
    pub severity: SeverityDto,
    pub player_id: Option<u32>,
    /// A posicao (`GOL`, `ZAG`, ...), quando se aplica.
    pub pos: Option<String>,
    pub reason: ProblemReasonDto,
    pub loss_percent: u8,
}

/// Uma troca ao vivo que o motor recusaria.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveSwapBlockDto {
    pub out: u32,
    pub inn: u32,
    pub problem: ProblemDto,
}

/// A forca com que o time iria a campo, `0..=100`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamStrengthDto {
    pub overall: u8,
    pub defense: u8,
    pub midfield: u8,
    pub attack: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TacticsStarterDto {
    pub player_id: u32,
    pub role: RoleDto,
    pub stance: Option<StanceDto>,
    pub mark_id: Option<u32>,
}

/// Um adversario que pode ser marcado.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkTargetDto {
    pub id: u32,
    pub name: String,
    pub pos: String,
}

/// Uma linha da previa de escalacao automatica ou rodizio.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineupSwapDto {
    pub out_id: u32,
    /// `None`: ninguem mais condicionado; `out_id` segue titular.
    pub in_id: Option<u32>,
    /// Quem fica com a vaga esta abaixo da condicao de rodizio.
    pub tired: bool,
}

/// Os controles da tatica em vigor (a da fila, a gravada ou a automatica).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TacticsPanelDto {
    pub formation_id: String,
    pub formations: Vec<String>,
    pub posture: PostureDto,
    pub styles: Vec<PlayStyleDto>,
    pub strength: TeamStrengthDto,
    pub captain_id: u32,
    pub free_kick_taker_id: Option<u32>,
    pub corner_taker_id: Option<u32>,
    /// Todos os titulares, na ordem em que cobram penalti.
    pub penalty_order: Vec<u32>,
    pub starters: Vec<TacticsStarterDto>,
    pub mark_targets: Vec<MarkTargetDto>,
    pub auto_preview: Vec<LineupSwapDto>,
    pub rotation_preview: Vec<LineupSwapDto>,
    pub rotation_threshold: u8,
}

/// Um atleta do XI no pre-jogo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreMatchPlayerDto {
    pub player: TacticsPlayerDto,
    /// Forca na posicao em que joga, `0..=100`.
    pub overall: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FormOutcomeDto {
    Win,
    Draw,
    Loss,
}

/// Um jogo encerrado, do ponto de vista do clube.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormResultDto {
    pub match_id: u32,
    pub date: String,
    pub opponent: String,
    pub home: bool,
    pub goals_for: u8,
    pub goals_against: u8,
    pub outcome: FormOutcomeDto,
}

/// A sequencia recente na temporada, do jogo mais novo ao mais antigo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClubFormSummaryDto {
    pub results: Vec<FormResultDto>,
}

/// A camisa de um time na partida do usuario, com as cores do pack
/// (`#rrggbb`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchKitDto {
    /// `1..=3`.
    pub number: u8,
    /// Quantas camisas o clube tem no pack: as escolhas do seletor.
    pub available: u8,
    pub shirt: String,
    /// Vazio sem esse uniforme no pack (a camisa e a cor primaria).
    pub shorts: String,
    pub socks: String,
}

/// Um lado do confronto.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreMatchClubDto {
    pub club: crate::views::home::HomeClubDto,
    pub is_user: bool,
    /// A camisa da partida.
    pub kit: MatchKitDto,
    pub formation_id: String,
    /// Media da forca do XI na posicao, `0..=100`.
    pub average_strength: u8,
    pub form: ClubFormSummaryDto,
    /// No adversario, o provavel XI.
    pub lineup: Vec<PreMatchPlayerDto>,
    /// Item 14 da 4.3: o entrosamento do clube antes do jogo, `0..=100`
    /// (`50` neutro), o mesmo que pesa na forca em campo.
    pub entrosamento: u8,
}

/// Um titular que impede o apito.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineupIssueDto {
    pub player_id: u32,
    pub reason: BlockReasonDto,
    /// O texto do motor, o mesmo do erro do apito recusado.
    pub message: String,
}

/// O confronto da partida aberta do usuario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreMatchDto {
    pub match_id: u32,
    pub date: String,
    /// Vazio em amistoso.
    pub competition_name: String,
    /// `grid[row][col]` das regras da partida.
    pub grid: Vec<Vec<String>>,
    pub home: PreMatchClubDto,
    pub away: PreMatchClubDto,
    /// A bola ja rolou.
    pub started: bool,
    /// A tela de tatica edita o time que vai a campo.
    pub can_adjust: bool,
    pub can_start: bool,
    /// `ineligibleStarter` quando a escalacao definida barra o apito.
    pub lineup_block_reason: Option<String>,
    /// Por que a escalacao definida barra o apito, um item por titular
    /// impedido; vazio quando o apito esta liberado. A mesma regra que recusa
    /// o [`UserCommandDto::IniciarPartida`].
    pub lineup_issues: Vec<LineupIssueDto>,
    /// Travas e avisos de posicao da escalacao do usuario; com trava o apito
    /// e recusado.
    pub lineup_problems: Vec<ProblemDto>,
    /// Jogo entre rivais: selo Classico (FR-44).
    pub derby: bool,
    /// Publico estimado no estadio do mandante.
    pub attendance: u32,
    /// FR-54: confrontos anteriores do ponto de vista do mandante, do mais
    /// recente.
    pub head_to_head: Vec<FormResultDto>,
}

/// A fase de uma partida ao vivo.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MatchPhaseDto {
    FirstHalf,
    HalfTime,
    SecondHalf,
    ExtraFirstHalf,
    ExtraHalfTime,
    ExtraSecondHalf,
    Penalties,
    Finished,
    NotPlayed,
}

/// Um gol ou uma expulsao no placar de um jogo da rodada.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveIncidentDto {
    pub player_id: u32,
    pub player_name: String,
    pub minute: u8,
    pub stoppage: u8,
    /// Num gol: contra.
    pub own_goal: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveSideDto {
    pub club: crate::views::home::HomeClubDto,
    pub is_user: bool,
    pub goals: u8,
    /// Gols a favor deste lado.
    pub scorers: Vec<LiveIncidentDto>,
    pub sent_off: Vec<LiveIncidentDto>,
}

/// O placar de um jogo da rodada.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveMatchSummaryDto {
    pub match_id: u32,
    /// Minuto do relogio; sem sentido fora do jogo corrido.
    pub minute: u8,
    pub stoppage: u8,
    pub phase: MatchPhaseDto,
    /// Placar da disputa de penaltis: mandante e visitante.
    pub shootout: Option<(u8, u8)>,
    pub home: LiveSideDto,
    pub away: LiveSideDto,
    /// Jogo entre rivais: selo Classico (FR-44).
    pub derby: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTeamStatsDto {
    /// `0..=100`; os dois lados somam 100.
    pub possession: u8,
    pub shots: u16,
    pub on_target: u16,
    pub corners: u16,
    pub fouls: u16,
    pub yellow_cards: u16,
    pub red_cards: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchStatsDto {
    pub home: MatchTeamStatsDto,
    pub away: MatchTeamStatsDto,
}

/// Uma marcacao do apito ou do VAR; o rotulo e da UI.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VarCallDto {
    pub code: String,
    /// O atleta do cartao.
    pub player_name: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VarReviewDto {
    pub play: String,
    pub mode: String,
    pub seconds: u16,
    pub field_call: VarCallDto,
    pub decision: VarCallDto,
}

/// Um lance da partida do usuario, so tipos, IDs, nomes proprios e numeros: a
/// frase e da UI (AD-6).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchEventDto {
    /// Posicao do lance na partida; semente estavel da narracao.
    pub seq: u32,
    /// Chave `camelCase` do `EventKind`.
    pub kind: String,
    pub minute: Option<u8>,
    pub stoppage: u8,
    pub club_name: Option<String>,
    /// Atleta do lance (na troca, quem saiu) ou o tecnico do cartao.
    pub player_id: Option<u32>,
    pub player_name: Option<String>,
    /// Quem entrou na troca.
    pub other_id: Option<u32>,
    pub other_name: Option<String>,
    pub var_review: Option<VarReviewDto>,
    /// Reacao a prelecao.
    pub reaction: Option<String>,
    /// Numa cobranca da disputa: entrou.
    pub scored: Option<bool>,
    /// Cartao da comissao: vermelho.
    pub sent_off: bool,
    /// Placar da disputa de penaltis.
    pub shootout: Option<(u8, u8)>,
    /// Numa cobranca da disputa: gol, defesa ou erro. O goleiro vai em
    /// `other_id`/`other_name` e o batedor em `player_id`/`player_name`.
    #[serde(default)]
    pub shootout_outcome: Option<ShootoutOutcomeDto>,
}

/// 4.3, item 4: qual jogo do confronto de mata-mata e este.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KnockoutLegDto {
    /// Jogo unico.
    Single,
    /// A ida de um confronto de dois jogos: o empate vale.
    First,
    /// A volta: o agregado decide.
    Second,
}

/// 4.3, item 4: a partida do usuario e de mata-mata. A fase (oitavas,
/// quartas...) sai de `rounds_total - round` na UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveKnockoutDto {
    /// `1..`: a rodada da chave deste confronto.
    pub round: u16,
    /// Rodadas da chave ate a final: `round == rounds_total` e a final.
    pub rounds_total: u16,
    pub leg: KnockoutLegDto,
    /// Na volta: o placar da ida, nos gols do mandante e do visitante desta
    /// partida.
    pub first_leg: Option<(u8, u8)>,
    /// Na volta: o agregado de agora (ida mais o placar desta), mandante e
    /// visitante desta partida.
    pub aggregate: Option<(u8, u8)>,
    /// Este jogo decide o confronto: empate no fim vai aos penaltis.
    pub decisive: bool,
}

/// 4.3, item 5: uma cobranca da disputa de penaltis. A frase (batedor,
/// goleiro, gol, defesa ou erro) e da UI.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShootoutKickDto {
    /// `1..`, contando os dois times.
    pub order: u8,
    /// O batedor e do mandante.
    pub home: bool,
    pub taker_id: u32,
    pub taker_name: String,
    pub keeper_id: u32,
    pub keeper_name: String,
    pub outcome: ShootoutOutcomeDto,
    /// O placar da disputa depois desta cobranca: mandante e visitante.
    pub score: (u8, u8),
}

/// 4.3, itens 5 e 6: a disputa de penaltis da partida do usuario, aberta ou
/// encerrada. Cada passo do motor e uma cobranca.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveShootoutDto {
    /// Mandante e visitante.
    pub score: (u8, u8),
    /// Cobrancas da serie inicial de cada time (depois, alternadas).
    pub series: u8,
    /// As cobrancas feitas, em ordem.
    pub kicks: Vec<LiveShootoutKickDto>,
    /// Quem cobra a proxima: o mandante (`Some(true)`), o visitante ou
    /// `None` antes do sorteio de quem comeca (sai na 1a cobranca) e no fim.
    pub next_home: Option<bool>,
    /// A ordem inteira dos cobradores do usuario, o 1o primeiro; `order` e
    /// o lugar na fila.
    pub user_order: Vec<LivePenaltyTakerDto>,
    /// Cabe [`LiveCommandDto::OrdemDosBatedores`]: o usuario ainda nao
    /// cobrou.
    pub can_reorder: bool,
    /// A disputa acabou: o mandante venceu (`Some(true)`) ou o visitante.
    pub winner_home: Option<bool>,
}

/// A rodada ao vivo vista da partida do usuario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchLiveDto {
    pub match_id: u32,
    pub date: String,
    /// Vazio em amistoso.
    pub competition_name: String,
    /// A bola ja rolou.
    pub started: bool,
    /// O dia ja fechou: o pos-jogo.
    pub finished: bool,
    pub user_match: LiveMatchSummaryDto,
    pub events: Vec<MatchEventDto>,
    pub stats: MatchStatsDto,
    /// Os outros jogos da data, so leitura.
    pub parallel_matches: Vec<LiveMatchSummaryDto>,
    /// O time do usuario enquanto a partida dele esta aberta, com a bola rolada.
    pub user_team: Option<LiveTeamDto>,
    /// A camisa de mandante e visitante na partida do usuario.
    pub home_kit: MatchKitDto,
    pub away_kit: MatchKitDto,
    /// V2: os avisos que nao pausam (faixa sob o placar), do mais antigo ao
    /// mais novo.
    pub alerts: Vec<LiveAlertDto>,
    /// 4.3, item 4: fase, ida ou volta e agregado; `None` fora do mata-mata.
    #[serde(default)]
    pub knockout: Option<LiveKnockoutDto>,
    /// 4.3, item 5: a disputa de penaltis, desde a entrada nela.
    #[serde(default)]
    pub shootout: Option<LiveShootoutDto>,
}

/// Um atleta do time do usuario durante a partida.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePlayerDto {
    /// Condicao de agora; com `slot`, esta na partida.
    pub player: TacticsPlayerDto,
    /// `0..=100`: em campo, a forca do motor; no banco, a da posicao natural.
    pub strength: u8,
    pub goals: u8,
    pub yellow_cards: u8,
    /// Fora do gramado em atendimento: ainda conta, mas nao pode ser trocado.
    pub in_treatment: bool,
    /// Lesionado que segue no sacrificio.
    pub playing_hurt: bool,
    /// No banco: o encaixe em cada posicao ocupada em campo.
    pub fits: Vec<TacticsSlotDto>,
    /// Em campo: o reserva que o auxiliar poria na vaga dele.
    pub best_reserve: Option<u32>,
    /// Ja saiu da partida (expulso, lesionado ou substituido): fica na lista,
    /// sem `slot`, e nao pode ser escolhido para entrar nem para sair.
    pub left: Option<LiveLeftDto>,
}

/// Por que o atleta saiu da partida. A frase e montada na UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LiveLeftDto {
    SentOff,
    Injured,
    SubbedOff,
}

/// As trocas e paradas pelas Leis desta partida, agora.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveSubstitutionsDto {
    pub used: u8,
    pub max: u8,
    pub windows_used: u8,
    pub windows_max: u8,
    /// Trocar agora nao gasta parada.
    pub free_window: bool,
    pub can_substitute: bool,
    pub extra_time_subs: u8,
    pub extra_time_windows: u8,
    pub half_time_counts_window: bool,
    pub min_players: u8,
}

/// A lesao do usuario a espera de resposta.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveInjuryDto {
    pub player_id: u32,
    pub player_name: String,
    pub days: u16,
    pub can_substitute: bool,
    /// Perda de rendimento de quem segue no sacrificio, em %.
    pub sacrifice_loss_percent: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TalkReactionDto {
    pub player_id: u32,
    pub player_name: String,
    pub reaction: ReactionDto,
    /// O quanto o rendimento mudou, em %.
    pub effect_percent: i8,
}

/// O vestiario: o que ja foi dito e como cada um recebeu.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HalfTimeDto {
    pub talk: Option<TeamTalkDto>,
    pub reactions: Vec<TalkReactionDto>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTeamDto {
    /// `grid[row][col]` das regras da partida.
    pub grid: Vec<Vec<String>>,
    pub formations: Vec<String>,
    pub formation_id: String,
    pub posture: PostureDto,
    /// Quem esta na partida e, depois, o banco por posicao.
    pub players: Vec<LivePlayerDto>,
    pub substitutions: LiveSubstitutionsDto,
    /// Cabe troca ou mudanca tatica agora.
    pub can_intervene: bool,
    pub injury: Option<LiveInjuryDto>,
    /// So no intervalo.
    pub half_time: Option<HalfTimeDto>,
    /// FR-58: na disputa de penaltis, quem ainda pode cobrar o proximo do
    /// usuario, o da ordem primeiro.
    pub shootout_takers: Vec<u32>,
    /// As trocas que o auxiliar indica agora.
    pub suggestions: Vec<SuggestionDto>,
    /// As trocas (quem sai, quem entra) que o motor recusaria agora.
    pub blocked_swaps: Vec<LiveSwapBlockDto>,
    /// K1: as trocas na fila, na ordem em que entram.
    pub queue: Vec<LiveQueuedSubDto>,
    /// A bola esta parada: a fila entra ja no proximo passo.
    pub dead_ball: bool,
    /// K2: o penalti a favor a espera de quem bate.
    pub penalty: Option<LivePenaltyDto>,
    /// K2: a ultima expulsao do usuario e como reorganizar o time.
    pub sent_off: Option<LiveSentOffDto>,
    /// Os estilos de jogo de agora.
    pub styles: Vec<PlayStyleDto>,
    /// K1: cabe mexer na fila agora (com a bola rolada, sem lesao a
    /// responder e fora da disputa); vale mesmo com o penalti ou a lesao ja
    /// respondida esperando o proximo minuto, quando `can_intervene` e falso.
    pub can_queue: bool,
    /// Item 14 da 4.3: o entrosamento do time do usuario, `0..=100` (`50`
    /// neutro); so muda depois do jogo.
    pub entrosamento: u8,
    /// Frente 14A: as celulas da formacao sem ninguem (a do expulso, ou a que
    /// sobrou depois de [`LiveCommandDto::OcuparVaga`]); um titular de linha
    /// pode ir para elas, reserva nao.
    pub empty_cells: Vec<GridCellDto>,
}

/// Por que o avanco parou depois de um passo (`None`: o dia fechou normalmente).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AdvanceStopDto {
    /// Ha item urgente pendente: nada foi simulado.
    Blocked,
    /// O dia fechou e um evento `Interrompe` pede que o avanco pare.
    Interrupt,
    /// Dia de jogo do usuario: as partidas estao abertas e o dia nao fechou.
    PreMatch,
}

/// Transicao de carreira disparada no dia fechado, quando a UI deve abrir uma rota dedicada.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AdvanceTransitionDto {
    SeasonEnd,
    Dismissal,
}

/// Resultado de um passo de avanco (um dia) devolvido ao host.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvanceStepDto {
    /// Data do mundo depois do passo, `AAAA-MM-DD`.
    pub date: String,
    /// O host deve gravar um autosave.
    pub autosave_due: bool,
    pub stop: Option<AdvanceStopDto>,
    /// Rota de transicao acionada pelo dia (`seasonEnd` ou `dismissal`).
    #[serde(default)]
    pub transition: Option<AdvanceTransitionDto>,
    /// A partida do usuario, com `stop` = `preMatch`.
    #[serde(default)]
    pub match_id: Option<u32>,
}

/// Ate onde um passo ao vivo vai.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum MatchStepUntilDto {
    /// Para antes no intervalo e numa lesao do usuario.
    Minutes(u16),
    /// Pular para o resultado: fecha o dia sem parar em pausa alguma.
    End,
}

/// Como um passo ao vivo terminou.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum MatchStepOutcomeDto {
    /// Os passos pedidos foram jogados.
    Played,
    HalfTime,
    #[serde(rename_all = "camelCase")]
    Injury {
        player_id: u32,
        days: u16,
    },
    /// Todas as partidas acabaram e o dia fechou.
    DayClosed(AdvanceStepDto),
    /// K2: penalti a favor do usuario; nada andou. `player_id` e o 1o da
    /// ordem; [`LiveCommandDto::Batedor`] troca antes da cobranca.
    #[serde(rename_all = "camelCase")]
    Penalty {
        player_id: u32,
    },
    /// 4.3, item 6: o confronto foi para os penaltis; nenhuma cobranca saiu.
    /// A disputa espera o proximo passo (o comando do usuario), cada passo
    /// uma cobranca; antes cabe [`LiveCommandDto::OrdemDosBatedores`].
    Shootout,
}

/// [`GameSession::match_step`] no protocolo do host.
pub fn match_step(
    session: &mut GameSession,
    until: MatchStepUntilDto,
) -> Result<MatchStepOutcomeDto, EngineError> {
    // o primeiro passo do host e o apito: vale o mesmo bloqueio dele
    session.exigir_escalacao()?;
    let feito = match until {
        MatchStepUntilDto::Minutes(n) => session.match_step(MatchStepUntil::Minutes(n))?,
        // as pausas ficam com a politica padrao, como em quem assiste sem intervir
        MatchStepUntilDto::End => MatchStepOutcome::Fechado(session.pular_partida()?),
    };
    Ok(match feito {
        MatchStepOutcome::Pausa { motivo, .. } => match motivo {
            MatchPause::Passos => MatchStepOutcomeDto::Played,
            MatchPause::Intervalo => MatchStepOutcomeDto::HalfTime,
            MatchPause::Lesao { jogador, dias } => MatchStepOutcomeDto::Injury {
                player_id: jogador.0,
                days: dias,
            },
            MatchPause::Penalti { batedor } => MatchStepOutcomeDto::Penalty {
                player_id: batedor.0,
            },
            MatchPause::Disputa => MatchStepOutcomeDto::Shootout,
        },
        MatchStepOutcome::Fechado(fim) => {
            MatchStepOutcomeDto::DayClosed(passo_do_dia(session, Some(fim)))
        }
    })
}

/// Roda um dia por `run_until`, deixando a data do mundo como a do passo. A
/// thread do host chama isto uma vez por dia, o que da ao usuario o ponto de
/// cancelamento entre os dias.
pub fn advance_step(session: &mut GameSession) -> Result<AdvanceStepDto, EngineError> {
    // com o dia aberto o avanco so devolve `preMatch`: a partida segue por
    // `IniciarPartida` e `match_step`
    let alvo = session.sim_state().world.data.add_days(1)?;
    // lido antes do dia: a virada troca as ligas da temporada
    let virada_do_usuario = virada_propria_do_usuario(&session.sim_state().world);
    let mut ultimo = None;
    run_until(session, ModoAvanco::AteData(alvo), |p| {
        ultimo = Some(p.resultado);
        ControlFlow::Continue(())
    })?;
    let mut passo = passo_do_dia(session, ultimo);
    // so quando o dia fechou de fato (sem parada de jogo ou bloqueio)
    if virada_do_usuario
        && passo.transition.is_none()
        && session.sim_state().world.data == alvo
        && matches!(passo.stop, None | Some(AdvanceStopDto::Interrupt))
    {
        passo.transition = Some(AdvanceTransitionDto::SeasonEnd);
        passo.stop = Some(AdvanceStopDto::Interrupt);
    }
    Ok(passo)
}

/// Item 18 da 4.3 (bug): o dia de hoje e a virada propria (Story 18.2) de uma
/// liga que o clube do usuario disputa? A virada do calendario emite
/// `ViradaDeTemporada`, mas a propria (ligas europeias, que acabam no meio do
/// ano) so arquiva as suas competicoes, sem evento: o tecnico de um clube
/// espanhol jogava a temporada inteira e a tela de fim de temporada nunca abria.
fn virada_propria_do_usuario(world: &uaifoot_core::World) -> bool {
    crate::views::home::contrato_de_clube(world)
        .is_some_and(|(clube, _)| virada_propria_do_clube(world, clube))
}

/// A virada propria de uma liga de `clube` cai hoje.
fn virada_propria_do_clube(world: &uaifoot_core::World, clube: ClubId) -> bool {
    use uaifoot_core::competitions::{virada_propria, virada_propria_hoje};
    let Some(hoje) = virada_propria_hoje(world) else {
        return false;
    };
    world.ligas.iter().any(|(fase, liga)| {
        liga.clubes.contains(&clube)
            && world
                .competicoes
                .get(fase.competicao)
                .is_ok_and(|c| virada_propria(&c.def, &world.calendario) == Some(hoje))
    })
}

/// O passo do protocolo a partir de como o dia terminou.
fn passo_do_dia(session: &GameSession, resultado: Option<AdvanceOutcome>) -> AdvanceStepDto {
    let world = &session.sim_state().world;
    let user_coach = world.tecnico_do_usuario();
    let detect_transition = |eventos: &[uaifoot_core::GameEvent]| -> Option<AdvanceTransitionDto> {
        if eventos.iter().any(|ev| {
            matches!(
                ev.kind,
                GameEventKind::TecnicoDemitido { clube, tecnico, .. }
                    if Some(tecnico) == user_coach
                        && world.clubes.get(clube).ok().is_some_and(|c| c.selecao.is_none())
            )
        }) {
            return Some(AdvanceTransitionDto::Dismissal);
        }
        if eventos
            .iter()
            .any(|ev| matches!(ev.kind, GameEventKind::ViradaDeTemporada))
        {
            return Some(AdvanceTransitionDto::SeasonEnd);
        }
        None
    };
    let mut match_id = None;
    let (autosave_due, stop, transition) = match resultado {
        Some(AdvanceOutcome::DiaFechado {
            eventos,
            autosave_devido,
        }) => {
            let tr = detect_transition(&eventos);
            let st = tr.map(|_| AdvanceStopDto::Interrupt);
            (autosave_devido, st, tr)
        }
        Some(AdvanceOutcome::Para {
            eventos,
            autosave_devido,
            ..
        }) => {
            let tr = detect_transition(&eventos);
            (autosave_devido, Some(AdvanceStopDto::Interrupt), tr)
        }
        Some(AdvanceOutcome::Bloqueado(_)) => (false, Some(AdvanceStopDto::Blocked), None),
        Some(AdvanceOutcome::PreMatch(partida)) => {
            match_id = Some(partida.0);
            (false, Some(AdvanceStopDto::PreMatch), None)
        }
        None => (false, None, None),
    };
    AdvanceStepDto {
        date: format_date(session.sim_state().world.data),
        autosave_due,
        stop,
        transition,
        match_id,
    }
}

/// Chaves de `View` suportadas por `serialize_view`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewKey {
    About,
    Home,
    Inbox,
    Calendar,
    Career,
    Offers,
    Settings,
    SeasonEnd,
    Dismissal,
    Squad,
    Tactics,
    PreMatch,
    MatchLive,
}

/// View pura de metadados do motor/sessao (identica no desktop e na web).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutView {
    pub app_version: String,
    pub pack_id: Option<String>,
    pub has_session: bool,
    pub current_date: Option<String>,
    #[serde(with = "option_u64_as_string")]
    pub seed: Option<u64>,
}

/// View resumida da Carreira.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CareerSummaryView {
    pub has_session: bool,
    pub pack_id: Option<String>,
    pub coach_name: Option<String>,
    /// Patrimonio do tecnico do usuario (FR-57); `None` sem sessao.
    pub wealth: Option<crate::views::career::CoachWealthDto>,
}

/// Opcao de VAR por competicao na tela de configuracoes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VarCompetitionOptionDto {
    pub competition_id: u32,
    pub name: String,
    pub enabled: bool,
    pub var_available: bool,
}

/// Opcoes fixas do save atual (somente leitura apos `new_game`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixedSaveOptionsDto {
    pub pack_id: String,
    #[serde(with = "u64_as_string")]
    pub seed: u64,
    pub modo: ModoJogoDto,
    pub selecao_alvo: Option<String>,
}

/// Opcoes ajustaveis do save atual (enviadas por `UserCommand::DefinirOpcao`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveOptionsDto {
    pub var_por_competicao: Vec<VarCompetitionOptionDto>,
    pub caos: u8,
    pub interrupcoes: Vec<String>,
    pub autosave_dias: u16,
}

/// View das configuracoes do save atual (fixas de leitura + ajustaveis).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub has_session: bool,
    pub fixed: Option<FixedSaveOptionsDto>,
    pub adjustable: Option<SaveOptionsDto>,
}

/// Mapa de chaves `ViewKey` para os respectivos DTOs retornados por `serialize_view`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewMap {
    pub about: AboutView,
    pub home: crate::views::home::HomeView,
    pub inbox: crate::views::inbox::InboxViewDto,
    /// O mes corrente do meu clube; outros recortes saem de [`serialize_calendar`].
    pub calendar: crate::views::calendar::CalendarView,
    pub career: CareerSummaryView,
    pub offers: crate::views::career::OffersView,
    pub settings: SettingsView,
    pub season_end: crate::views::career::SeasonEndView,
    pub dismissal: crate::views::career::DismissalView,
    pub squad: SquadView,
    pub tactics: TacticsBoardView,
    /// `null` sem partida do usuario aberta.
    pub pre_match: Option<PreMatchDto>,
    /// `null` sem dia de jogo aberto nem recem-encerrado.
    pub match_live: Option<MatchLiveDto>,
}

/// A situacao de um atleta; a mais grave vence. A frase e montada na UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum SquadStatusDto {
    Apto,
    /// A um amarelo da suspensao.
    Pendurado,
    /// Apto, mas abaixo da condicao de rodizio das regras.
    Duvida,
    Suspenso {
        jogos: u8,
    },
    Lesionado {
        dias: u16,
    },
}

/// A faixa qualitativa de potencial de um junior.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PotentialBandDto {
    Medio,
    Alto,
    MuitoAlto,
}

/// Uma linha da tela Elenco.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SquadPlayerDto {
    pub id: u32,
    /// A camisa como estara com os comandos ainda na fila.
    pub shirt_number: Option<u8>,
    /// Codigo da primeira posicao natural (`GOL`, `ZAG`, ...).
    pub pos: String,
    pub sector: crate::views::career::PlayerSectorDto,
    pub name: String,
    pub is_captain: bool,
    /// Ids do catalogo de caracteristicas (ate 2).
    pub traits: Vec<String>,
    pub age: u8,
    /// Forca na posicao `pos`, `0..=100`.
    pub overall: u8,
    /// Media da temporada em decimos de estrela; `None` = `s/n`.
    pub avg_rating_tenths: Option<u16>,
    pub condition: u8,
    /// Abaixo da condicao de rodizio das regras.
    pub tired: bool,
    pub morale: u8,
    pub status_tag: SquadStatusDto,
    /// So para juniores.
    pub potential_band: Option<PotentialBandDto>,
    /// Épico 11: salario mensal do contrato.
    pub salary: Option<MoneyCents>,
    /// Épico 11: fim do contrato, `AAAA-MM-DD`.
    pub contract_end: Option<String>,
    /// Story 11.9: satisfacao `0..=100`.
    pub satisfaction: Option<u8>,
    /// FR-63: status de estrela.
    pub star: bool,
}

/// A tela Elenco: o clube do usuario, vazia sem sessao ou sem clube.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SquadView {
    pub club_id: Option<u32>,
    pub club_name: Option<String>,
    /// Por setor, forca (maior primeiro) e id.
    pub professionals: Vec<SquadPlayerDto>,
    pub youth: Vec<SquadPlayerDto>,
    /// Item 14 da 4.3: o entrosamento do clube, `0..=100` (`50` neutro);
    /// `None` sem clube.
    pub entrosamento: Option<u8>,
}

/// O grupo de atributos da ficha.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AttributeGroupKey {
    Tecnicos,
    Fisicos,
    Mentais,
    Goleiro,
}

/// Um atributo (`1..=99`); o rotulo e da UI.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttributeDto {
    pub key: String,
    pub value: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttributeGroupDto {
    pub group: AttributeGroupKey,
    pub attributes: Vec<AttributeDto>,
}

/// O clube do atleta na ficha, com as cores do uniforme.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDrawerClubDto {
    pub id: u32,
    pub name: String,
    /// Divisao do clube na temporada; `1` = elite.
    pub division: u8,
    pub kit: EscudoCores,
    pub pattern: PadraoVisual,
}

/// A ficha em gaveta. Sem contrato, salario, valor nem satisfacao no `0.1`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDrawerView {
    pub id: u32,
    pub name: String,
    /// `None` sem clube.
    pub club: Option<PlayerDrawerClubDto>,
    pub shirt_number: Option<u8>,
    /// Slug do pais no pack, quando houver (senao o nome).
    pub nation_code: String,
    pub nation_name: String,
    /// Codigo da primeira posicao natural (`GOL`, `ZAG`, ...).
    pub pos: String,
    pub age: u8,
    /// Ids do catalogo de caracteristicas (ate 2).
    pub traits: Vec<String>,
    /// Forca na posicao `pos`, `0..=100`.
    pub overall: u8,
    /// Media da temporada em decimos de estrela; `None` = `s/n`.
    pub avg_rating_tenths: Option<u16>,
    /// Jogos avaliados na temporada.
    pub matches_played: u16,
    /// Tecnicos, fisicos, mentais e goleiro, nesta ordem.
    pub attribute_groups: Vec<AttributeGroupDto>,
    pub condition: u8,
    /// Abaixo da condicao de rodizio das regras.
    pub tired: bool,
    pub morale: u8,
    pub form: u8,
    pub status_tag: SquadStatusDto,
    /// So para juniores.
    pub potential_band: Option<PotentialBandDto>,
}

/// Data civil `camelCase` para a UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DateDto {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl From<Date> for DateDto {
    fn from(d: Date) -> Self {
        Self {
            year: d.year(),
            month: d.month(),
            day: d.day(),
        }
    }
}

/// Referencia a uma selecao pelo id.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NationRefDto {
    pub id: u32,
}

/// Quem comanda a selecao-alvo hoje.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OcupacaoCargoDto {
    pub tecnico: u32,
    /// O proprio usuario ja assumiu o cargo.
    pub usuario: bool,
}

/// Selecao que observa o tecnico: sua reputacao (com o bonus de
/// nacionalidade) alcanca a exigida.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelecaoObservadoraDto {
    pub nacao: NationRefDto,
    pub reputacao_exigida: u16,
}

/// `ViewRequest::ProgressoSelecao`: reputacao do tecnico x exigida pela
/// selecao-alvo, situacao do cargo e quem o observa.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressoSelecaoDto {
    pub alvo: NationRefDto,
    /// Reputacao do tecnico somada ao bonus de nacionalidade do alvo.
    pub reputacao_atual: u16,
    pub reputacao_exigida: u16,
    /// `reputacao_exigida - reputacao_atual`, zero ao atingir o piso.
    pub faltante: u16,
    pub cargo_ocupado: bool,
    /// `None` com o cargo vago.
    pub ocupante: Option<OcupacaoCargoDto>,
    /// Fim do contrato do ocupante.
    pub ocupado_ate: Option<DateDto>,
    /// Por `(reputacao_exigida, nacao)`.
    pub observadoras: Vec<SelecaoObservadoraDto>,
}

pub(crate) fn format_date(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

fn active_pack_id(session: Option<&GameSession>) -> Option<String> {
    session.and_then(|s| {
        let id = s.sim_state().opcoes_fixas.pack_id.as_str();
        if id.is_empty() {
            None
        } else {
            Some(id.to_owned())
        }
    })
}

/// Monta o DTO [`AppInfo`] a partir da sessao ativa e da plataforma do host.
pub fn app_info_dto(session: Option<&GameSession>, platform: HostPlatform) -> AppInfo {
    AppInfo {
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        pack_id: active_pack_id(session),
        platform,
    }
}

/// Serializa [`AppInfo`] em JSON `camelCase` canonico.
pub fn serialize_app_info(
    session: Option<&GameSession>,
    platform: HostPlatform,
) -> Result<String, serde_json::Error> {
    serde_json::to_string(&app_info_dto(session, platform))
}

/// Serializa a `View` solicitada em JSON `camelCase` identico entre desktop e web.
pub fn serialize_view(
    session: Option<&GameSession>,
    key: ViewKey,
) -> Result<String, serde_json::Error> {
    match key {
        ViewKey::About => {
            let view = AboutView {
                app_version: env!("CARGO_PKG_VERSION").to_owned(),
                pack_id: active_pack_id(session),
                has_session: session.is_some(),
                current_date: session.map(|s| format_date(s.sim_state().world.data)),
                seed: session.map(|s| s.sim_state().opcoes_fixas.seed),
            };
            serde_json::to_string(&view)
        }
        ViewKey::Home => {
            let view = crate::views::home::home_view(session.map(GameSession::sim_state));
            serde_json::to_string(&view)
        }
        ViewKey::Inbox => {
            let view = crate::views::inbox::inbox_dto(session.map(GameSession::sim_state));
            serde_json::to_string(&view)
        }
        ViewKey::Calendar => serialize_calendar(session, CalendarRequest::default()),
        ViewKey::Career => {
            let view = CareerSummaryView {
                has_session: session.is_some(),
                pack_id: active_pack_id(session),
                coach_name: None,
                wealth: session.map(|s| crate::views::career::wealth_view(&s.sim_state().world)),
            };
            serde_json::to_string(&view)
        }
        ViewKey::Offers => {
            let view = crate::views::career::offers_view(session.map(GameSession::sim_state))
                .map_err(<serde_json::Error as serde::ser::Error>::custom)?;
            serde_json::to_string(&view)
        }
        ViewKey::Settings => {
            let raw = crate::views::settings_view(session.map(GameSession::sim_state));
            let view = SettingsView {
                has_session: raw.has_session,
                fixed: raw.fixed.map(|f| FixedSaveOptionsDto {
                    pack_id: f.pack_id,
                    seed: f.seed,
                    modo: match f.modo {
                        ModoJogo::Carreira => ModoJogoDto::Carreira,
                        ModoJogo::Livre => ModoJogoDto::Livre,
                    },
                    selecao_alvo: f.selecao_alvo,
                }),
                adjustable: raw.adjustable.map(|a| SaveOptionsDto {
                    var_por_competicao: a
                        .var_por_competicao
                        .into_iter()
                        .map(|v| VarCompetitionOptionDto {
                            competition_id: v.competition_id,
                            name: v.name,
                            enabled: v.enabled,
                            var_available: v.var_available,
                        })
                        .collect(),
                    caos: a.caos,
                    interrupcoes: a.interrupcoes.into_iter().map(event_kind_to_key).collect(),
                    autosave_dias: a.autosave_dias,
                }),
            };
            serde_json::to_string(&view)
        }
        ViewKey::SeasonEnd => {
            let view = crate::views::career::season_end_view(session.map(GameSession::sim_state));
            serde_json::to_string(&view)
        }
        ViewKey::Dismissal => {
            let view = crate::views::career::dismissal_view(session.map(GameSession::sim_state));
            serde_json::to_string(&view)
        }
        ViewKey::Tactics => {
            let view =
                crate::views::tactics::tactics_board_dto(session.map(GameSession::sim_state))
                    .map_err(<serde_json::Error as serde::ser::Error>::custom)?;
            serde_json::to_string(&view)
        }
        ViewKey::PreMatch => {
            let view = crate::views::match_live::pre_match_dto(session)
                .map_err(<serde_json::Error as serde::ser::Error>::custom)?;
            serde_json::to_string(&view)
        }
        ViewKey::MatchLive => {
            let view = crate::views::match_live::match_live_dto(session)
                .map_err(<serde_json::Error as serde::ser::Error>::custom)?;
            serde_json::to_string(&view)
        }
        ViewKey::Squad => {
            let view = crate::views::squad::squad_dto(session.map(GameSession::sim_state))
                .map_err(<serde_json::Error as serde::ser::Error>::custom)?;
            serde_json::to_string(&view)
        }
    }
}

/// Serializa a [`CalendarView`](crate::views::calendar::CalendarView) do mes e
/// recorte pedidos, identica entre desktop e web.
pub fn serialize_calendar(
    session: Option<&GameSession>,
    request: CalendarRequest,
) -> Result<String, serde_json::Error> {
    let view = crate::views::calendar::calendar_view(session.map(GameSession::sim_state), request)
        .map_err(<serde_json::Error as serde::ser::Error>::custom)?;
    serde_json::to_string(&view)
}

/// Serializa a [`PlayerDrawerView`] do atleta `player_id`, identica entre
/// desktop e web.
pub fn serialize_player(
    session: Option<&GameSession>,
    player_id: u32,
) -> Result<String, serde_json::Error> {
    let view = crate::views::player::player_drawer_dto(
        session.map(GameSession::sim_state),
        PlayerId(player_id),
    )
    .map_err(<serde_json::Error as serde::ser::Error>::custom)?;
    serde_json::to_string(&view)
}

/// Converte um `EventKind` para a chave canonica usada pela UI em `SettingsView` e `DefinirOpcao`.
pub fn event_kind_to_key(kind: EventKind) -> String {
    match kind {
        EventKind::MesIniciado => "mesIniciado".to_owned(),
        EventKind::ViradaDeTemporada => "viradaDeTemporada".to_owned(),
        EventKind::JogadorLesionado => "jogadorLesionado".to_owned(),
        EventKind::ReuniaoDeAlerta => "reuniaoDeAlerta".to_owned(),
        EventKind::UltimatoDado => "ultimatoDado".to_owned(),
        EventKind::ProtestoDaTorcida => "protestoDaTorcida".to_owned(),
        EventKind::TecnicoDemitido => "tecnicoDemitido".to_owned(),
        EventKind::TecnicoContratado => "tecnicoContratado".to_owned(),
        EventKind::ConviteDeSelecao => "conviteDeSelecao".to_owned(),
        EventKind::JanelaDeConvocacao => "janelaDeConvocacao".to_owned(),
        other => serde_json::to_value(other)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| format!("{other:?}")),
    }
}

/// Converte uma chave textual de evento (camelCase ou PascalCase) em [`EventKind`].
pub fn parse_event_kind(raw: &str) -> Result<EventKind, EngineError> {
    let trimmed = raw.trim();
    match trimmed {
        "mesIniciado" | "MesIniciado" => Ok(EventKind::MesIniciado),
        "viradaDeTemporada" | "ViradaDeTemporada" => Ok(EventKind::ViradaDeTemporada),
        "jogadorLesionado" | "JogadorLesionado" => Ok(EventKind::JogadorLesionado),
        "reuniaoDeAlerta" | "ReuniaoDeAlerta" => Ok(EventKind::ReuniaoDeAlerta),
        "ultimatoDado" | "UltimatoDado" => Ok(EventKind::UltimatoDado),
        "protestoDaTorcida" | "ProtestoDaTorcida" => Ok(EventKind::ProtestoDaTorcida),
        "tecnicoDemitido" | "TecnicoDemitido" => Ok(EventKind::TecnicoDemitido),
        "tecnicoContratado" | "TecnicoContratado" => Ok(EventKind::TecnicoContratado),
        "conviteDeSelecao" | "ConviteDeSelecao" => Ok(EventKind::ConviteDeSelecao),
        "janelaDeConvocacao" | "JanelaDeConvocacao" => Ok(EventKind::JanelaDeConvocacao),
        other => serde_json::from_value(serde_json::Value::String(other.to_owned()))
            .map_err(|_| EngineError::Core(CoreError::InvalidOptionValue)),
    }
}

/// Traduz `UserCommandDto::DefinirOpcao { chave, valor }` para [`OpcaoAjustavel`],
/// mantendo a validacao de opcoes fixas e faixas no nucleo do motor.
pub fn parse_definir_opcao(chave: &str, valor: &str) -> Result<OpcaoAjustavel, EngineError> {
    match chave.trim() {
        "pack" | "packId" | "pack_id" => Ok(OpcaoAjustavel::Fixa(OpcaoFixa::PackId)),
        "seed" => Ok(OpcaoAjustavel::Fixa(OpcaoFixa::Seed)),
        "modo" => Ok(OpcaoAjustavel::Fixa(OpcaoFixa::Modo)),
        "selecaoAlvo" | "selecao_alvo" => Ok(OpcaoAjustavel::Fixa(OpcaoFixa::SelecaoAlvo)),
        "caos" | "nivelCaos" => {
            let parsed = valor
                .trim()
                .parse::<u8>()
                .map_err(|_| EngineError::Core(CoreError::InvalidOptionValue))?;
            Ok(OpcaoAjustavel::NivelCaos(parsed))
        }
        "autosave" | "autosaveDias" => {
            let parsed = valor
                .trim()
                .parse::<u16>()
                .map_err(|_| EngineError::Core(CoreError::InvalidOptionValue))?;
            Ok(OpcaoAjustavel::AutosaveDias(parsed))
        }
        "interrupcoes" => {
            let trimmed = valor.trim();
            if trimmed.is_empty() {
                return Ok(OpcaoAjustavel::Interrupcoes(Vec::new()));
            }
            let raw_items: Vec<String> = if trimmed.starts_with('[') {
                serde_json::from_str(trimmed)
                    .map_err(|_| EngineError::Core(CoreError::InvalidOptionValue))?
            } else {
                trimmed
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect()
            };
            let mut kinds = Vec::with_capacity(raw_items.len());
            for item in raw_items {
                kinds.push(parse_event_kind(&item)?);
            }
            Ok(OpcaoAjustavel::Interrupcoes(kinds))
        }
        other => {
            if let Some(id_str) = other.strip_prefix("var:") {
                let comp_id = id_str
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| EngineError::Core(CoreError::InvalidOptionValue))?;
                let ativo = match valor.trim() {
                    "true" | "1" => true,
                    "false" | "0" => false,
                    _ => return Err(EngineError::Core(CoreError::InvalidOptionValue)),
                };
                return Ok(OpcaoAjustavel::VarCompeticao {
                    comp: CompetitionId(comp_id),
                    ativo,
                });
            }
            Err(EngineError::Core(CoreError::InvalidOptionValue))
        }
    }
}

/// Aplica um [`UserCommandDto`] na sessao ativa, validando pelo motor deterministico.
pub fn apply_user_command_dto(
    session: &mut GameSession,
    cmd: UserCommandDto,
) -> Result<(), EngineError> {
    match cmd {
        UserCommandDto::DefinirOpcao { chave, valor } => {
            let opcao = parse_definir_opcao(&chave, &valor)?;
            session.send(UserCommand::DefinirOpcao(opcao))
        }
        UserCommandDto::ResponderInbox { item_id, opcao_id } => {
            session.send(UserCommand::Responder {
                id: InboxItemId(item_id),
                opcao: InboxOptionId(opcao_id),
                negociacao: None,
            })
        }
        UserCommandDto::AceitarProposta { item_id } => session.send(UserCommand::Responder {
            id: InboxItemId(item_id),
            opcao: OPCAO_ACEITAR,
            negociacao: None,
        }),
        UserCommandDto::NegociarProposta {
            item_id,
            salario,
            duracao_anos,
            orcamento,
        } => {
            if salario.0 <= 0 || orcamento.0 < 0 || duracao_anos < 1 {
                return Err(EngineError::Core(CoreError::NegociacaoInvalida {
                    motivo: "valores fora da faixa",
                }));
            }
            session.send(UserCommand::Responder {
                id: InboxItemId(item_id),
                opcao: OPCAO_NEGOCIAR,
                negociacao: Some(Negociacao {
                    salario: Money(salario.0),
                    duracao_anos,
                    orcamento: Money(orcamento.0),
                    sem_exclusividade: false,
                }),
            })
        }
        UserCommandDto::RecusarProposta { item_id } => session.send(UserCommand::Responder {
            id: InboxItemId(item_id),
            opcao: OPCAO_RECUSAR,
            negociacao: None,
        }),
        UserCommandDto::EscolherClube { club_id } => session.send(UserCommand::EscolherClube {
            clube: ClubId(club_id),
        }),
        // como `advance_step`: num dia de jogo do usuario nao fecha o dia
        UserCommandDto::AvancarDia => session.advance().map(drop),
        UserCommandDto::DefinirNumero { player_id, numero } => {
            let clube = clube_do_usuario(session)?;
            session.send(UserCommand::DefinirNumero {
                clube,
                jogador: PlayerId(player_id),
                numero,
            })
        }
        UserCommandDto::DefinirEscalacao { player_id, cell } => {
            let clube = clube_do_usuario(session)?;
            let world = &session.sim_state().world;
            let escalacao = mover_titular(world, clube, PlayerId(player_id), cell)?;
            session.send(UserCommand::DefinirEscalacao { clube, escalacao })
        }
        UserCommandDto::DefinirTatica { change } => {
            enviar_tatica(session, |world, clube, regras, atual| {
                definir_tatica(world, clube, regras, atual, change.into())
            })
        }
        UserCommandDto::IniciarPartida => session.iniciar_partida().map(drop),
        UserCommandDto::AplicarEscalacaoAutomatica => {
            enviar_tatica(session, |world, clube, regras, atual| {
                escalacao_automatica(world, clube, regras, &atual)
            })
        }
        UserCommandDto::AplicarRodizio => enviar_tatica(session, |world, clube, regras, atual| {
            Ok(aplicar_rodizio(world, clube, regras, atual)?.0)
        }),
        UserCommandDto::AoVivo { command } => {
            let comando = comando_ao_vivo(session, command)?;
            session.send(UserCommand::AoVivo(comando))
        }
    }
}

fn comando_ao_vivo(
    session: &GameSession,
    command: LiveCommandDto,
) -> Result<ComandoAoVivo, EngineError> {
    comando_no_dia(session.dia_aberto(), command)
}

/// O comando ao vivo do host no `dia` aberto (formacao e estilos completam o
/// que fica com o de agora dele).
pub(crate) fn comando_no_dia(
    dia: Option<&uaifoot_core::DiaAberto>,
    command: LiveCommandDto,
) -> Result<ComandoAoVivo, EngineError> {
    Ok(match command {
        LiveCommandDto::Substituir { out_id, in_id } => ComandoAoVivo::Substituir {
            sai: PlayerId(out_id),
            entra: PlayerId(in_id),
        },
        LiveCommandDto::Postura { posture } => ComandoAoVivo::Postura(posture.into()),
        LiveCommandDto::Formacao { formation_id } => {
            let dia = dia.ok_or(EngineError::NoOpenMatch)?;
            let lado = dia
                .do_usuario()
                .and_then(|s| s.usuario.as_ref())
                .map(|u| u.lado);
            let estilos = lado
                .and_then(|l| dia.inscritos.get(l)?.tatica.as_ref())
                .map(|e| e.styles.clone())
                .unwrap_or_default();
            ComandoAoVivo::Tatica {
                formacao: FormationId(formation_id),
                estilos,
            }
        }
        LiveCommandDto::Prelecao { talk } => ComandoAoVivo::Prelecao(talk.into()),
        LiveCommandDto::SeguirNoSacrificio { player_id } => ComandoAoVivo::SeguirNoSacrificio {
            jogador: PlayerId(player_id),
        },
        LiveCommandDto::SairSemReposicao { player_id } => ComandoAoVivo::SairSemReposicao {
            jogador: PlayerId(player_id),
        },
        LiveCommandDto::Batedor { player_id } => ComandoAoVivo::Batedor {
            jogador: PlayerId(player_id),
        },
        LiveCommandDto::Camisa { number } => ComandoAoVivo::Camisa(number),
        LiveCommandDto::EnfileirarTroca { out_id, in_id } => ComandoAoVivo::EnfileirarTroca {
            sai: PlayerId(out_id),
            entra: PlayerId(in_id),
        },
        LiveCommandDto::DesfazerTroca { out_id } => ComandoAoVivo::DesfazerTroca {
            sai: PlayerId(out_id),
        },
        LiveCommandDto::TrocarPosicoes { a_id, b_id } => ComandoAoVivo::TrocarPosicoes {
            a: PlayerId(a_id),
            b: PlayerId(b_id),
        },
        LiveCommandDto::OcuparVaga { player_id, cell } => ComandoAoVivo::OcuparVaga {
            jogador: PlayerId(player_id),
            celula: uaifoot_core::rules::Celula {
                col: cell.col,
                row: cell.row,
            },
        },
        LiveCommandDto::OrdemDosBatedores { player_ids } => {
            ComandoAoVivo::OrdemDosBatedores(player_ids.into_iter().map(PlayerId).collect())
        }
        LiveCommandDto::Estilos { styles } => {
            let dia = dia.ok_or(EngineError::NoOpenMatch)?;
            let formacao = dia
                .do_usuario()
                .and_then(|s| s.usuario.as_ref())
                .and_then(|u| dia.inscritos.get(u.lado)?.tatica.as_ref())
                .map(|e| e.formation.clone())
                .ok_or(EngineError::NoOpenMatch)?;
            ComandoAoVivo::Tatica {
                formacao,
                estilos: styles.into_iter().map(Into::into).collect(),
            }
        }
    })
}

/// Muda a escalacao em vigor do clube do usuario e a grava num unico
/// `UserCommand::DefinirEscalacao`.
fn enviar_tatica(
    session: &mut GameSession,
    mudar: impl FnOnce(&World, ClubId, &RuleSet, Escalacao) -> Result<Escalacao, CoreError>,
) -> Result<(), EngineError> {
    let clube = clube_do_usuario(session)?;
    let world = &session.sim_state().world;
    let regras = world.conjunto(crate::views::tactics::regras_da_tela(world))?;
    let atual = escalacao_em_vigor(world, clube, regras)?;
    let escalacao = mudar(world, clube, regras, atual)?;
    session.send(UserCommand::DefinirEscalacao { clube, escalacao })
}

/// Teto do `.uaitactic.json` lido: a tatica tem menos de 2 KB.
pub const MAX_TATICA_BYTES: usize = 16 * 1024;

/// A tatica em vigor do clube do usuario como `.uaitactic.json` (story 21.3).
pub fn exportar_tatica(session: &GameSession) -> Result<Vec<u8>, EngineError> {
    let clube = clube_do_usuario(session)?;
    let world = &session.sim_state().world;
    let regras = world.conjunto(crate::views::tactics::regras_da_tela(world))?;
    let tatica = TaticaPortavel::from(&escalacao_em_vigor(world, clube, regras)?);
    serde_json::to_vec_pretty(&tatica).map_err(|e| EngineError::TaticaInvalida(e.to_string()))
}

/// Valida o `.uaitactic.json` (entrada nao confiavel) e o aplica ao clube do
/// usuario num `UserCommand::DefinirEscalacao`, registrado no replay.
pub fn importar_tatica(session: &mut GameSession, bytes: &[u8]) -> Result<(), EngineError> {
    if bytes.len() > MAX_TATICA_BYTES {
        return Err(EngineError::TaticaInvalida(format!(
            "arquivo grande demais ({} bytes)",
            bytes.len()
        )));
    }
    let tatica: TaticaPortavel =
        serde_json::from_slice(bytes).map_err(|e| EngineError::TaticaInvalida(e.to_string()))?;
    enviar_tatica(session, |world, clube, regras, _| {
        aplicar_tatica_portavel(world, clube, regras, &tatica)
    })
}

/// A escalacao da fila, a gravada ou a automatica.
fn escalacao_em_vigor(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
) -> Result<Escalacao, CoreError> {
    if let Some(e) = escalacao_prevista(world, clube)? {
        return Ok(e.clone());
    }
    let automatica = autoescalar(world, clube, regras, None)?;
    Ok(automatica
        .ok_or(CoreError::InvalidLineup {
            clube: clube.0,
            motivo: "sem atletas aptos",
        })?
        .0)
}

/// O clube vem do motor: a UI nao mexe no elenco alheio.
fn clube_do_usuario(session: &GameSession) -> Result<ClubId, EngineError> {
    let (clube, _) = crate::views::home::contrato_de_clube(&session.sim_state().world).ok_or(
        CoreError::AcaoInvalida {
            motivo: "sem clube",
        },
    )?;
    Ok(clube)
}

/// A escalacao em vigor (a da fila, a gravada ou a automatica) com `jogador`
/// movido para `cell`.
pub(crate) fn mover_titular(
    world: &World,
    clube: ClubId,
    jogador: PlayerId,
    cell: Option<GridCellDto>,
) -> Result<Escalacao, EngineError> {
    let regras = world.conjunto(crate::views::tactics::regras_da_tela(world))?;
    let base = escalacao_em_vigor(world, clube, regras)?;
    let celula = cell.map(|c| Celula {
        col: c.col,
        row: c.row,
    });
    Ok(mover_na_grade(world, clube, regras, base, jogador, celula)?)
}

/// A ficha de um jogador. O potencial numerico nunca sai do motor.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerView {
    pub id: PlayerId,
    pub nome: String,
    pub pais: NationId,
    pub nascimento: Date,
    pub atributos: Attributes,
    pub caracteristicas: Vec<TraitId>,
    pub posicoes: BTreeMap<Position, Familiarity>,
    pub estado: PlayerState,
    /// So para quem esta nos juniores de um clube.
    pub faixa_potencial: Option<PotentialBand>,
    /// Jogos avaliados na temporada (exclui `"s/n"`).
    pub jogos_avaliados: u16,
    /// Media na temporada em estrelas (`0.5..=10.0`); `None` se `< 10` jogos avaliados.
    pub media_temporada: Option<f32>,
    /// Historico recente de notas em estrelas (`None` = `"s/n"`).
    pub historico_notas: Vec<Option<f32>>,
    /// Forma recente em estrelas (`0.5..=10.0`) sobre as ultimas notas validas, ignorando `"s/n"`.
    pub forma_estrelas: Option<f32>,
    /// Disponivel para jogar na data atual do mundo (sem lesao/suspensao vigente).
    pub disponivel: bool,
}

/// K1: uma troca na fila do ao vivo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveQueuedSubDto {
    pub out_id: u32,
    pub out_name: String,
    pub in_id: u32,
    pub in_name: String,
    /// A posicao natural de quem entra (`MC`, `ZAG`, ...).
    pub in_pos: String,
}

/// K2 (B3, tela 35): um candidato a bater o penalti.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePenaltyTakerDto {
    pub player_id: u32,
    pub name: String,
    pub pos: String,
    /// `1..`: o lugar na ordem de cobradores; `None` fora dela.
    pub order: Option<u8>,
}

/// K2: o penalti a favor a espera de quem bate.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePenaltyDto {
    pub minute: u8,
    /// Quem bate se ninguem escolher: o 1o de `takers`.
    pub taker_id: u32,
    /// Os tres primeiros da ordem em campo (teclas 1 2 3).
    pub takers: Vec<LivePenaltyTakerDto>,
    pub keeper_name: String,
}

/// K2 (B2, tela 36): o tipo de uma reorganizacao depois da expulsao.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReorganizeKindDto {
    /// Segue na formacao, com um a menos.
    Keep,
    /// Troca para recompor a vaga do expulso (vai para a fila).
    Recompose,
    /// Postura ofensiva.
    Attack,
}

/// K2: uma opcao de reorganizacao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReorganizeOptionDto {
    pub kind: ReorganizeKindDto,
    /// Na recomposicao: quem sai e quem entra.
    pub out_id: Option<u32>,
    pub out_name: Option<String>,
    pub out_pos: Option<String>,
    pub in_id: Option<u32>,
    pub in_name: Option<String>,
    pub in_pos: Option<String>,
    /// A sugestao do auxiliar.
    pub suggested: bool,
}

/// K2: a ultima expulsao do usuario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveSentOffDto {
    /// Posicao do lance na partida (o mesmo `seq` de [`MatchEventDto`]).
    pub seq: u32,
    pub player_id: u32,
    pub player_name: String,
    pub pos: String,
    pub minute: u8,
    pub options: Vec<ReorganizeOptionDto>,
}

/// V2 (A3): a classe de um aviso do ao vivo que nao pausa.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LiveAlertKindDto {
    /// Titular abaixo da condicao de rodizio.
    Physical,
    /// Titular com amarelo no jogo (pendurado para o vermelho).
    Booked,
    /// Atendido em campo e segue (lesao leve).
    Knock,
    /// Gol num jogo da mesma data.
    OtherGoal,
}

/// V2: um aviso do ao vivo; a frase e da UI (AD-6).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveAlertDto {
    pub kind: LiveAlertKindDto,
    /// Unica por aviso: a UI mostra cada chave uma vez.
    pub key: String,
    pub minute: u8,
    /// O atleta do usuario (fisico, amarelo, lesao leve) ou o autor do gol.
    pub player_id: Option<u32>,
    pub player_name: Option<String>,
    pub pos: Option<String>,
    /// Fisico: a condicao de agora.
    pub condition: Option<u8>,
    /// Amarelo: os acumulados, com o deste jogo.
    pub yellows: Option<u8>,
    /// Amarelo: com este, cumpre suspensao no proximo jogo.
    pub suspended_next: bool,
    /// Outro jogo: o placar de agora.
    pub home_name: Option<String>,
    pub away_name: Option<String>,
    pub home_goals: Option<u8>,
    pub away_goals: Option<u8>,
    /// Fisico, amarelo e lesao leve: o titular pode ser trocado (acao "Trocar").
    pub can_swap: bool,
}

/// V7 (B8): a forca de um setor antes e depois de uma mudanca tatica ao vivo.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrengthChangeDto {
    pub before: u8,
    pub after: u8,
}

/// V7: a previa "O que muda" de uma mudanca tatica ao vivo, pelas mesmas
/// contas do jogo (com o encaixe contra o adversario).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTacticPreviewDto {
    pub attack: StrengthChangeDto,
    pub midfield: StrengthChangeDto,
    pub defense: StrengthChangeDto,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Item 18 da 4.3: a liga do usuario com virada propria hoje abre o fim
    /// de temporada; a mesma liga com a virada do calendario, nao (essa ja
    /// vem pelo evento).
    #[test]
    fn virada_propria_da_liga_do_clube_e_detectada() -> Result<(), Box<dyn std::error::Error>> {
        let s = crate::tests::sample_game()?;
        let mut st = s.sim_state().clone();
        let w = &mut st.world;
        // uma liga aberta, de uma competicao do calendario, com um clube qualquer
        let (comp, def_id) = w
            .competicoes
            .iter()
            .next()
            .map(|(id, c)| (id, c.def.id.clone()))
            .ok_or("sem competicao")?;
        if !w.calendario.competicoes.contains(&def_id) {
            w.calendario.competicoes.push(def_id);
        }
        let clube = w
            .clubes
            .iter()
            .next()
            .map(|(id, _)| id)
            .ok_or("sem clube")?;
        let fase = uaifoot_core::FaseId {
            competicao: comp,
            fase: 0,
        };
        w.ligas.insert(
            fase,
            uaifoot_core::Liga {
                temporada: w.season,
                clubes: vec![clube],
                registro: uaifoot_core::LeagueRecord::default(),
                grupos: Vec::new(),
                herdado: Vec::new(),
            },
        );
        let hoje = uaifoot_core::rules::DiaDoAno {
            mes: w.data.month(),
            dia: w.data.day(),
        };
        assert!(!virada_propria_do_clube(w, clube));
        w.competicoes.get_mut(fase.competicao)?.def.virada = Some(hoje);
        assert_eq!(
            virada_propria_do_clube(w, clube),
            w.calendario.virada != Some(hoje)
        );
        Ok(())
    }

    #[test]
    fn u64_seed_serializes_as_string_and_none_as_null() -> Result<(), Box<dyn std::error::Error>> {
        let req = NewGameRequest {
            pack_id: "sample-2027".to_owned(),
            seed: 18_446_744_073_709_551_615,
            modo: ModoJogoDto::Carreira,
            coach: None,
            options: None,
        };
        let raw = serde_json::to_string(&req)?;
        let parsed: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(parsed["packId"], "sample-2027");
        assert_eq!(parsed["seed"], "18446744073709551615");
        assert_eq!(parsed["modo"], "carreira");
        let roundtrip: NewGameRequest = serde_json::from_str(&raw)?;
        assert_eq!(roundtrip, req);

        let about_raw = serialize_view(None, ViewKey::About)?;
        let about: serde_json::Value = serde_json::from_str(&about_raw)?;
        assert!(about["packId"].is_null());
        assert!(about["currentDate"].is_null());
        assert!(about["seed"].is_null());
        assert_eq!(about["hasSession"], false);
        Ok(())
    }

    #[test]
    fn tagged_enums_use_type_and_data() -> Result<(), Box<dyn std::error::Error>> {
        let crest = Escudo::Pack {
            pack_id: "sample".to_owned(),
            slug: "jatoba".to_owned(),
        };
        let parsed: serde_json::Value = serde_json::from_str(&serde_json::to_string(&crest)?)?;
        assert_eq!(parsed["type"], "pack");
        assert_eq!(parsed["data"]["packId"], "sample");
        assert_eq!(parsed["data"]["slug"], "jatoba");

        let cmd = UserCommandDto::ResponderInbox {
            item_id: 7,
            opcao_id: 2,
        };
        let parsed_cmd: serde_json::Value = serde_json::from_str(&serde_json::to_string(&cmd)?)?;
        assert_eq!(parsed_cmd["type"], "responderInbox");
        assert_eq!(parsed_cmd["data"]["itemId"], 7);
        assert_eq!(parsed_cmd["data"]["opcaoId"], 2);

        let cmd_opt = UserCommandDto::DefinirOpcao {
            chave: "caos".to_owned(),
            valor: "40".to_owned(),
        };
        let raw_opt = serde_json::to_string(&cmd_opt)?;
        assert_eq!(serde_json::from_str::<UserCommandDto>(&raw_opt)?, cmd_opt);

        let cmd_adv = UserCommandDto::AvancarDia;
        let raw_adv = serde_json::to_string(&cmd_adv)?;
        assert_eq!(serde_json::from_str::<UserCommandDto>(&raw_adv)?, cmd_adv);
        Ok(())
    }

    #[test]
    fn money_cents_enforces_js_safe_integer_bounds() -> Result<(), Box<dyn std::error::Error>> {
        let max = MoneyCents(MAX_SAFE_CENTS);
        let min = MoneyCents(-MAX_SAFE_CENTS);
        assert_eq!(
            serde_json::from_str::<MoneyCents>(&serde_json::to_string(&max)?)?,
            max
        );
        assert_eq!(
            serde_json::from_str::<MoneyCents>(&serde_json::to_string(&min)?)?,
            min
        );

        let over = MoneyCents(MAX_SAFE_CENTS + 1);
        assert!(
            matches!(serde_json::to_string(&over), Err(e) if e.to_string().contains("fora da faixa segura JS"))
        );
        let under = MoneyCents(-MAX_SAFE_CENTS - 1);
        assert!(
            matches!(serde_json::to_string(&under), Err(e) if e.to_string().contains("fora da faixa segura JS"))
        );
        assert!(
            matches!(serde_json::from_str::<MoneyCents>(&format!("{}", MAX_SAFE_CENTS + 1)), Err(e) if e.to_string().contains("fora da faixa segura JS"))
        );
        assert!(
            matches!(serde_json::from_str::<MoneyCents>(&format!("{}", -MAX_SAFE_CENTS - 1)), Err(e) if e.to_string().contains("fora da faixa segura JS"))
        );
        Ok(())
    }

    #[test]
    fn about_view_with_u64_max_seed_and_active_session_helpers()
    -> Result<(), Box<dyn std::error::Error>> {
        let about = AboutView {
            app_version: "0.1.0".to_owned(),
            pack_id: Some("sample-2027".to_owned()),
            has_session: true,
            current_date: Some(format_date(Date::new(2026, 11, 29)?)),
            seed: Some(u64::MAX),
        };
        let raw = serde_json::to_string(&about)?;
        let parsed: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(parsed["seed"], u64::MAX.to_string());
        assert_eq!(parsed["currentDate"], "2026-11-29");
        let roundtrip: AboutView = serde_json::from_str(&raw)?;
        assert_eq!(roundtrip, about);

        let session = crate::tests::sample_game()?;
        assert!(active_pack_id(Some(&session)).is_some());
        let session_about_raw = serialize_view(Some(&session), ViewKey::About)?;
        let session_about: AboutView = serde_json::from_str(&session_about_raw)?;
        assert!(session_about.has_session);
        assert_eq!(session_about.seed, Some(42));
        assert_eq!(session_about.current_date.as_deref(), Some("2026-11-29"));
        assert!(session_about.pack_id.is_some());

        let cal_raw = serialize_view(Some(&session), ViewKey::Calendar)?;
        let cal: crate::views::calendar::CalendarView = serde_json::from_str(&cal_raw)?;
        assert_eq!((cal.year, cal.month, cal.days.len()), (2026, 11, 30));
        assert_eq!(cal.today.as_deref(), Some("2026-11-29"));
        Ok(())
    }

    /// A prioridade escolhida aparece na view antes do proximo dia.
    #[test]
    fn settings_view_shows_queued_priority() -> Result<(), Box<dyn std::error::Error>> {
        use uaifoot_core::{EventKind, EventPriority, OpcaoAjustavel, UserCommand};
        let mut session = crate::tests::sample_game()?;
        session.send(UserCommand::DefinirOpcao(OpcaoAjustavel::Prioridade {
            tipo: EventKind::TecnicoDemitido,
            prioridade: EventPriority::Silencioso,
        }))?;
        let v = crate::views::settings_view(Some(session.sim_state()));
        let adj = v.adjustable.ok_or("adjustable ausente")?;
        assert_eq!(
            adj.prioridades,
            vec![(EventKind::TecnicoDemitido, EventPriority::Silencioso)]
        );
        Ok(())
    }

    #[test]
    fn settings_view_and_definir_opcao_validation() -> Result<(), Box<dyn std::error::Error>> {
        // Sem sessao -> hasSession false e campos nulos
        let empty_raw = serialize_view(None, ViewKey::Settings)?;
        let empty: SettingsView = serde_json::from_str(&empty_raw)?;
        assert!(!empty.has_session);
        assert!(empty.fixed.is_none());
        assert!(empty.adjustable.is_none());

        // Com sessao -> expoe fixas e ajustaveis e reflete DefinirOpcao na fila
        let mut session = crate::tests::sample_game()?;
        let initial_raw = serialize_view(Some(&session), ViewKey::Settings)?;
        let initial: SettingsView = serde_json::from_str(&initial_raw)?;
        assert!(initial.has_session);
        let fixed = initial.fixed.as_ref().ok_or("fixed ausente")?;
        assert_eq!(fixed.seed, 42);
        assert_eq!(fixed.modo, ModoJogoDto::Carreira);

        apply_user_command_dto(
            &mut session,
            UserCommandDto::DefinirOpcao {
                chave: "caos".to_owned(),
                valor: "75".to_owned(),
            },
        )?;
        apply_user_command_dto(
            &mut session,
            UserCommandDto::DefinirOpcao {
                chave: "autosaveDias".to_owned(),
                valor: "14".to_owned(),
            },
        )?;
        apply_user_command_dto(
            &mut session,
            UserCommandDto::DefinirOpcao {
                chave: "interrupcoes".to_owned(),
                valor: r#"["viradaDeTemporada","mesIniciado"]"#.to_owned(),
            },
        )?;

        let updated_raw = serialize_view(Some(&session), ViewKey::Settings)?;
        let updated: SettingsView = serde_json::from_str(&updated_raw)?;
        let adj = updated.adjustable.as_ref().ok_or("adjustable ausente")?;
        assert_eq!(adj.caos, 75);
        assert_eq!(adj.autosave_dias, 14);
        assert_eq!(
            adj.interrupcoes,
            vec!["mesIniciado".to_owned(), "viradaDeTemporada".to_owned()]
        );

        // Toda chave de interrupcao oferecida pela UI faz round-trip pela view
        for key in [
            "mesIniciado",
            "viradaDeTemporada",
            "jogadorLesionado",
            "reuniaoDeAlerta",
            "ultimatoDado",
            "protestoDaTorcida",
            "tecnicoDemitido",
            "tecnicoContratado",
            "conviteDeSelecao",
            "janelaDeConvocacao",
        ] {
            apply_user_command_dto(
                &mut session,
                UserCommandDto::DefinirOpcao {
                    chave: "interrupcoes".to_owned(),
                    valor: key.to_owned(),
                },
            )?;
            let raw = serialize_view(Some(&session), ViewKey::Settings)?;
            let view: SettingsView = serde_json::from_str(&raw)?;
            let adj = view.adjustable.ok_or("adjustable ausente")?;
            assert_eq!(adj.interrupcoes, vec![key.to_owned()]);
        }

        // Fixas sempre recusadas com ImmutableOption
        for fixed_key in ["pack", "packId", "seed", "modo", "selecaoAlvo"] {
            let err = apply_user_command_dto(
                &mut session,
                UserCommandDto::DefinirOpcao {
                    chave: fixed_key.to_owned(),
                    valor: "alterado".to_owned(),
                },
            );
            assert!(
                matches!(err, Err(EngineError::Core(CoreError::ImmutableOption))),
                "chave fixa `{fixed_key}` deveria falhar com ImmutableOption, retornou {err:?}"
            );
        }

        // Valores invalidos recusados
        for (k, v) in [
            ("caos", "101"),
            ("autosaveDias", "0"),
            ("desconhecida", "1"),
        ] {
            let err = apply_user_command_dto(
                &mut session,
                UserCommandDto::DefinirOpcao {
                    chave: k.to_owned(),
                    valor: v.to_owned(),
                },
            );
            assert!(
                matches!(err, Err(EngineError::Core(CoreError::InvalidOptionValue))),
                "({k}, {v}) deveria falhar com InvalidOptionValue, retornou {err:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn comandos_de_proposta_aceitam_o_json_que_a_ui_envia() -> Result<(), Box<dyn std::error::Error>>
    {
        let ler = |j: &str| serde_json::from_str::<UserCommandDto>(j);
        assert!(matches!(
            ler(r#"{"type":"aceitarProposta","data":{"itemId":2}}"#)?,
            UserCommandDto::AceitarProposta { item_id: 2 }
        ));
        assert!(matches!(
            ler(
                r#"{"type":"negociarProposta","data":{"itemId":1,"salario":1500050,"duracaoAnos":3,"orcamento":8000000}}"#
            )?,
            UserCommandDto::NegociarProposta {
                item_id: 1,
                salario: MoneyCents(1_500_050),
                duracao_anos: 3,
                orcamento: MoneyCents(8_000_000),
            }
        ));
        assert!(matches!(
            ler(r#"{"type":"recusarProposta","data":{"itemId":3}}"#)?,
            UserCommandDto::RecusarProposta { item_id: 3 }
        ));
        assert!(matches!(
            ler(r#"{"type":"escolherClube","data":{"clubId":7}}"#)?,
            UserCommandDto::EscolherClube { club_id: 7 }
        ));
        Ok(())
    }
}

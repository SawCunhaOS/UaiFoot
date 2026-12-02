//! Tipos que o motor entrega aos hosts: copias, sem informacao oculta.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use specta::{Type, Types};
use uaifoot_core::rules::{Familiarity, Position, PotentialBand, TraitId};
use uaifoot_core::{Attributes, Date, NationId, PlayerId, PlayerState};

use crate::GameSession;

/// Ficha do tecnico enviada pela UI no `new_game` e na previsao de reputacao.
pub use uaifoot_core::Ficha as FichaDto;

/// Valor maximo seguro em centavos (`2^53 - 1`) para representacao exata em JS.
pub const MAX_SAFE_CENTS: i64 = (1_i64 << 53) - 1;

/// Valor monetario em centavos (`|v| < 2^53`), seguro como `number` em JS.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Type)]
pub struct MoneyCents(#[specta(type = i32)] pub i64);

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
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum HostPlatform {
    Desktop,
    Web,
}

/// Metadados basicos do aplicativo exibidos na rota Sobre.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub app_version: String,
    pub pack_id: Option<String>,
    pub platform: HostPlatform,
}

/// Preferencia de tema visual.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ThemePreference {
    #[default]
    Dark,
    Light,
}

/// Configuracoes globais do aplicativo gerenciadas por `GameClient.settings`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: ThemePreference,
    pub font_scale: f64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::Dark,
            font_scale: 1.0,
        }
    }
}

/// Status de integridade/compatibilidade de um slot listado.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SaveSlotStatus {
    #[default]
    Ok,
    IncompatibleVersion,
    Corrupted,
}

/// Metadados de um slot de save listado por `GameClient.saves.list()`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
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
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PadraoVisual {
    Lisa,
    Listras,
    Faixa,
    Diagonal,
    Meio,
}

/// Par de cores de um escudo ou uniforme.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EscudoCores {
    pub primaria: String,
    pub secundaria: String,
}

/// Representacao de escudo de clube/selecao (pack ou gerado).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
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
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ModoJogoDto {
    Carreira,
    Livre,
}

/// Pedido de novo jogo enviado via `GameClient.jogo.newGame`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NewGameRequest {
    pub pack_id: String,
    #[serde(with = "u64_as_string")]
    #[specta(type = String)]
    pub seed: u64,
    pub modo: ModoJogoDto,
}

/// Comandos do usuario trafegados via `GameClient.jogo.send`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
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
    AvancarDia,
}

/// Chaves de `View` suportadas por `GameClient.jogo.view(key)`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ViewKey {
    About,
    Home,
    Inbox,
    Calendar,
    Career,
}

/// View pura de metadados do motor/sessao (identica no desktop e na web).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AboutView {
    pub app_version: String,
    pub pack_id: Option<String>,
    pub has_session: bool,
    pub current_date: Option<String>,
    #[serde(with = "option_u64_as_string")]
    #[specta(type = Option<String>)]
    pub seed: Option<u64>,
}

/// View resumida da tela Inicial.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HomeView {
    pub pack_id: Option<String>,
    pub current_date: Option<String>,
    pub club_name: Option<String>,
    pub pending_urgent_count: u32,
    pub balance_cents: MoneyCents,
    pub metadata: Vec<(String, String)>,
}

/// View resumida da Caixa de Entrada.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InboxSummaryView {
    pub unread_count: u32,
    pub urgent_count: u32,
}

/// View resumida do Calendario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CalendarSummaryView {
    pub current_date: Option<String>,
    pub upcoming_matches: u32,
}

/// View resumida da Carreira.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CareerSummaryView {
    pub has_session: bool,
    pub pack_id: Option<String>,
    pub coach_name: Option<String>,
}

/// Mapa de chaves `ViewKey` para os respectivos DTOs retornados por `GameClient.jogo.view`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ViewMap {
    pub about: AboutView,
    pub home: HomeView,
    pub inbox: InboxSummaryView,
    pub calendar: CalendarSummaryView,
    pub career: CareerSummaryView,
}

/// Data civil `camelCase` para a UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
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
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NationRefDto {
    pub id: u32,
}

/// Quem comanda a selecao-alvo hoje.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OcupacaoCargoDto {
    pub tecnico: u32,
    /// O proprio usuario ja assumiu o cargo.
    pub usuario: bool,
}

/// Selecao que observa o tecnico: sua reputacao (com o bonus de
/// nacionalidade) alcanca a exigida.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SelecaoObservadoraDto {
    pub nacao: NationRefDto,
    pub reputacao_exigida: u16,
}

/// `ViewRequest::ProgressoSelecao`: reputacao do tecnico x exigida pela
/// selecao-alvo, situacao do cargo e quem o observa.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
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

/// Registra todos os DTOs do protocolo para exportacao TypeScript via `specta`.
pub fn export_types() -> Types {
    Types::default()
        .register::<HostPlatform>()
        .register::<AppInfo>()
        .register::<ThemePreference>()
        .register::<AppSettings>()
        .register::<SaveSlotStatus>()
        .register::<SaveSlotMeta>()
        .register::<PadraoVisual>()
        .register::<EscudoCores>()
        .register::<Escudo>()
        .register::<MoneyCents>()
        .register::<ModoJogoDto>()
        .register::<NewGameRequest>()
        .register::<UserCommandDto>()
        .register::<ViewKey>()
        .register::<AboutView>()
        .register::<HomeView>()
        .register::<InboxSummaryView>()
        .register::<CalendarSummaryView>()
        .register::<CareerSummaryView>()
        .register::<ViewMap>()
        .register::<DateDto>()
        .register::<NationRefDto>()
        .register::<OcupacaoCargoDto>()
        .register::<SelecaoObservadoraDto>()
        .register::<ProgressoSelecaoDto>()
}

fn format_date(date: Date) -> String {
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
            let view = HomeView {
                pack_id: active_pack_id(session),
                current_date: session.map(|s| format_date(s.sim_state().world.data)),
                club_name: None,
                pending_urgent_count: 0,
                balance_cents: MoneyCents(0),
                metadata: Vec::new(),
            };
            serde_json::to_string(&view)
        }
        ViewKey::Inbox => {
            let view = InboxSummaryView {
                unread_count: 0,
                urgent_count: 0,
            };
            serde_json::to_string(&view)
        }
        ViewKey::Calendar => {
            let view = CalendarSummaryView {
                current_date: session.map(|s| format_date(s.sim_state().world.data)),
                upcoming_matches: session.map_or(0, |s| {
                    let count = s
                        .sim_state()
                        .world
                        .partidas
                        .iter()
                        .filter(|(_, fixture)| fixture.resultado.is_none())
                        .count();
                    u32::try_from(count).unwrap_or(u32::MAX)
                }),
            };
            serde_json::to_string(&view)
        }
        ViewKey::Career => {
            let view = CareerSummaryView {
                has_session: session.is_some(),
                pack_id: active_pack_id(session),
                coach_name: None,
            };
            serde_json::to_string(&view)
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u64_seed_serializes_as_string_and_none_as_null() -> Result<(), Box<dyn std::error::Error>> {
        let req = NewGameRequest {
            pack_id: "sample-2027".to_owned(),
            seed: 18_446_744_073_709_551_615,
            modo: ModoJogoDto::Carreira,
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
        assert!(serde_json::to_string(&over).is_err());
        let under = MoneyCents(-MAX_SAFE_CENTS - 1);
        assert!(serde_json::to_string(&under).is_err());
        assert!(serde_json::from_str::<MoneyCents>(&format!("{}", MAX_SAFE_CENTS + 1)).is_err());
        assert!(serde_json::from_str::<MoneyCents>(&format!("{}", -MAX_SAFE_CENTS - 1)).is_err());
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
        let cal: CalendarSummaryView = serde_json::from_str(&cal_raw)?;
        assert_eq!(cal.upcoming_matches, 7);
        Ok(())
    }
}

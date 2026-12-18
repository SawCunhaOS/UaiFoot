//! Entrada, estado e resultado de uma partida, e os fatores do apito inicial.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Attribute, LawsDef, Position};

use super::laws::FATOR_SACRIFICIO;
use super::shootout::{Shootout, TiebreakMode};
use super::var::{Arbitro, VarAtivo};
use super::{ACRESCIMOS, BANCO, PRE_JOGO, Usuario, stream};
use crate::{
    ClubId, CoachId, CompetitionId, CoreError, Date, Escalacao, MatchId, Player, PlayerId,
    RefereeId, Sampling, TaticaEmJogo, TipoPartida, VarEfetivo, World, forca_efetiva_posicao,
    var_efetivo,
};

/// Teto de acrescimos de um tempo, VAR incluso: o tique do minuto fica abaixo
/// de 100.
const MAX_ACRESCIMOS: u8 = 54;
/// Fator do mandante sem `Fixture` no mundo ou sem estádio; com eles vale o
/// do público (story 12.1).
const FATOR_CASA_BPS: u32 = 10_500;
/// Chance de cada goleiro estar no seu dia, e o quanto isso o melhora.
const CHANCE_DIA_DO_GOLEIRO_BPS: u16 = 800;
const BONUS_DIA_DO_GOLEIRO_BPS: u32 = 2_000;
/// Diferenca de forca media (pontos-base) que faz de um time o "pequeno".
const DIFERENCA_JOGO_DA_VIDA_BPS: u32 = 600;

/// Os inscritos de um clube: titulares, cada um na sua posicao, e o banco.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Lineup {
    pub clube: ClubId,
    pub titulares: Vec<(Position, PlayerId)>,
    pub reservas: Vec<PlayerId>,
    /// Formacao, postura, estilos, funcoes e cobradores; `None` = neutra.
    pub tatica: Option<Escalacao>,
}

/// Tudo que define uma partida, alem do mundo e da seed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchInput {
    pub partida: MatchId,
    pub data: Date,
    pub tipo: TipoPartida,
    pub mandante: Lineup,
    pub visitante: Lineup,
    /// Nivel de caos, `0..=100`.
    pub caos: u8,
    /// `id` do [`RuleSet`](uaifoot_rules::RuleSet) cujas Leis valem no jogo.
    pub regras: String,
    pub limite_trocas: LimiteTrocas,
    /// `None`: o apito e sempre a verdade do lance.
    pub arbitro: Option<RefereeId>,
    /// Define o VAR efetivo; `None` (partida avulsa) = sem VAR.
    pub competicao: Option<CompetitionId>,
    /// Como o empate se resolve; [`TiebreakMode::None`] aceita o empate.
    pub tiebreak: TiebreakMode,
    /// Gols do mandante e do visitante desta partida nos jogos anteriores do
    /// confronto. So com algum desempate.
    pub prior_aggregate: Option<(u8, u8)>,
    /// Campo neutro: anula o fator casa do mandante.
    pub campo_neutro: bool,
}

/// Qual limite de substituicoes das Leis vale na partida.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum LimiteTrocas {
    #[default]
    Oficial,
    AmistosoSelecao,
    /// Amistoso de selecao em que os dois times concordaram.
    AmistosoSelecaoComAcordo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MatchPhase {
    PrimeiroTempo,
    Intervalo,
    SegundoTempo,
    /// No minuto 0, a pausa antes da prorrogacao.
    ExtraFirstHalf,
    ExtraHalfTime,
    ExtraSecondHalf,
    PenaltyShootout,
    Encerrada,
}

impl MatchPhase {
    /// Dentro da prorrogacao, pausas inclusas.
    pub fn na_prorrogacao(self) -> bool {
        matches!(
            self,
            Self::ExtraFirstHalf | Self::ExtraHalfTime | Self::ExtraSecondHalf
        )
    }
}

/// O placar final. Os penaltis da disputa nao entram nos gols.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MatchResult {
    pub gols_mandante: u8,
    pub gols_visitante: u8,
    /// Minutos de acrescimo de cada tempo regulamentar.
    pub acrescimos: [u8; 2],
    /// Placar da disputa de penaltis, se houve.
    pub penaltis: Option<[u8; 2]>,
    /// Quem venceu o confronto na prorrogacao, nos penaltis ou por W.O. no jogo
    /// decisivo; prevalece sobre o agregado.
    pub vencedor_desempate: Option<ClubId>,
}

/// O que um atleta fez numa partida, para o pos-jogo.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Atuacao {
    pub jogador: PlayerId,
    /// Clube pelo qual atuou na partida.
    pub clube: ClubId,
    /// Comecou a partida como titular (vs entrou do banco).
    pub titular: bool,
    /// Posicao em que atuou na partida.
    pub posicao: Position,
    /// Forca efetiva na posicao (`0..=100`), usada na base da nota.
    pub forca: u8,
    pub minutos: u8,
    pub gols: u8,
    pub assistencias: u8,
    pub penaltis_sofridos: u8,
    pub finalizacoes_no_alvo: u8,
    pub desarmes: u8,
    pub cortes: u8,
    pub passes_chave: u8,
    pub cruzamentos: u8,
    pub faltas_sofridas: u8,
    pub defesas_goleiro: u8,
    /// Gols sofridos pelo time enquanto o atleta estava em campo.
    pub gols_sofridos: u8,
    pub penaltis_perdidos: u8,
    pub faltas_cometidas: u8,
    pub amarelos: u8,
    /// Expulso, direto ou pelo segundo amarelo.
    pub vermelho: bool,
    pub gols_contra: u8,
    /// Dias de lesao sofrida no jogo; `0` = nenhuma.
    pub lesao_dias: u16,
}

impl Atuacao {
    pub fn nova(jogador: PlayerId) -> Self {
        Self::em_partida(jogador, ClubId(0), Position::Mc, 72)
    }

    pub fn em_partida(jogador: PlayerId, clube: ClubId, posicao: Position, forca: u8) -> Self {
        Self {
            jogador,
            clube,
            titular: false,
            posicao,
            forca,
            minutos: 0,
            gols: 0,
            assistencias: 0,
            penaltis_sofridos: 0,
            finalizacoes_no_alvo: 0,
            desarmes: 0,
            cortes: 0,
            passes_chave: 0,
            cruzamentos: 0,
            faltas_sofridas: 0,
            defesas_goleiro: 0,
            gols_sofridos: 0,
            penaltis_perdidos: 0,
            faltas_cometidas: 0,
            amarelos: 0,
            vermelho: false,
            gols_contra: 0,
            lesao_dias: 0,
        }
    }

    /// Houve algum lance individual registrado na partida (permite nota com `< 15` min)?
    pub fn tem_lance(&self) -> bool {
        self.gols > 0
            || self.assistencias > 0
            || self.penaltis_sofridos > 0
            || self.finalizacoes_no_alvo > 0
            || self.desarmes > 0
            || self.cortes > 0
            || self.passes_chave > 0
            || self.cruzamentos > 0
            || self.faltas_sofridas > 0
            || self.defesas_goleiro > 0
            || self.penaltis_perdidos > 0
            || self.faltas_cometidas > 0
            || self.amarelos > 0
            || self.vermelho
            || self.gols_contra > 0
    }
}

/// As atuacoes de uma partida, a espera da etapa `PostMatch`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Sumula {
    pub partida: MatchId,
    pub atuacoes: Vec<Atuacao>,
}

/// Um inscrito no banco, com os fatores do dia ja sorteados.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Reserva {
    pub id: PlayerId,
    pub(super) fatores: Fatores,
}

/// Moral, condicao, mando, dia e jogo da vida, em pontos-base.
pub(super) type Fatores = [u32; 5];

/// Um jogador em campo, com as notas ja ajustadas pelos fatores da partida.
/// Todas em pontos-base de um atributo 100 (podem passar de 10_000).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EmCampo {
    pub id: PlayerId,
    pub posicao: Position,
    /// Forca na posicao: atributos x encaixe x moral x condicao x mando x dia.
    pub forca: u32,
    pub finalizacao: u32,
    pub cruzamento: u32,
    pub no_sacrificio: bool,
    pub(super) fatores: Fatores,
}

impl EmCampo {
    /// Uma nota fora das calculadas na entrada, com os mesmos fatores da
    /// partida e o sacrificio.
    pub(super) fn ajustar(&self, nota: u32) -> u32 {
        let sacrificio = if self.no_sacrificio {
            FATOR_SACRIFICIO
        } else {
            10_000
        };
        self.fatores
            .iter()
            .chain([&sacrificio])
            .fold(nota, |v, &f| (u64::from(v) * u64::from(f) / 10_000) as u32)
    }

    /// A prelecao mexe no peso da moral e refaz as notas na mesma proporcao.
    pub(super) fn animar(&mut self, bps: u32) {
        self.fatores[0] = aplicar(self.fatores[0], bps);
        for nota in [&mut self.forca, &mut self.finalizacao, &mut self.cruzamento] {
            *nota = aplicar(*nota, bps);
        }
    }

    pub(super) fn sacrificar(&mut self) {
        self.no_sacrificio = true;
        for nota in [&mut self.forca, &mut self.finalizacao, &mut self.cruzamento] {
            *nota = (u64::from(*nota) * u64::from(FATOR_SACRIFICIO) / 10_000) as u32;
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Team {
    pub clube: ClubId,
    pub tecnico: CoachId,
    pub jogadores: Vec<EmCampo>,
    /// Quem ainda pode entrar.
    pub banco: Vec<Reserva>,
    /// Esperando fora para (re)entrar, com os minutos que faltam.
    pub fora: Vec<(EmCampo, u8)>,
    pub trocas_feitas: u8,
    pub paradas_usadas: u8,
    /// Ja houve troca neste minuto: outra nao gasta parada.
    pub parada_aberta: bool,
    pub amarelos_tecnico: u8,
    /// O tecnico foi expulso.
    pub auxiliar_no_comando: bool,
    pub(super) dia_do_goleiro: u32,
    /// Os modificadores taticos, fixados no apito inicial.
    pub tatica: TaticaEmJogo,
    pub meio: u32,
    pub ataque: u32,
    pub defesa: u32,
    pub goleiro: u32,
    pub gols: u8,
}

impl Team {
    /// Quantos o time tem na partida, contando quem espera fora.
    pub fn total(&self) -> usize {
        self.jogadores.len() + self.fora.len()
    }

    /// Refaz as notas dos setores com a tatica; jogar com menos reduz as de
    /// linha na mesma proporcao.
    pub(super) fn recalcular(&mut self, em_campo_max: u8) {
        [self.meio, self.ataque, self.defesa, self.goleiro] =
            notas_dos_setores(&self.tatica, &self.jogadores, em_campo_max);
    }
}

/// `[meio, ataque, defesa, goleiro]` de quem esta em campo com a `tatica`.
pub(crate) fn notas_dos_setores(
    tatica: &TaticaEmJogo,
    jogadores: &[EmCampo],
    em_campo_max: u8,
) -> [u32; 4] {
    let presentes = jogadores.len() as u64;
    let linha = |nota: u32| {
        let reduzida = u64::from(nota) * presentes.min(u64::from(em_campo_max));
        (reduzida / u64::from(em_campo_max.max(1))) as u32
    };
    let time = tatica.do_time(jogadores.iter().map(|j| j.id));
    let jogador = |j: &EmCampo| tatica.do_jogador(j.id, j.posicao);
    let meio = setor(jogadores, peso_meio, |j| jogador(j).meio);
    let ataque = setor(jogadores, peso_ataque, |j| jogador(j).ataque);
    let defesa = setor(jogadores, peso_defesa, |j| jogador(j).defesa);
    let gol = |p| u32::from(p == Position::Gol);
    [
        linha(aplicar(meio, time.meio)),
        linha(aplicar(ataque, time.ataque)),
        linha(aplicar(defesa, time.defesa)),
        setor(jogadores, gol, |_| 10_000),
    ]
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MatchState {
    pub partida: MatchId,
    pub data: Date,
    pub fase: MatchPhase,
    /// Minutos ja jogados no tempo atual, acrescimos inclusos.
    pub minuto_do_tempo: u8,
    /// Minutos com a bola, mandante e visitante.
    pub posse: [u16; 2],
    /// Os dois tempos regulamentares e os dois da prorrogacao.
    pub acrescimos: [u8; 4],
    /// Mandante e visitante.
    pub times: [Team; 2],
    pub leis: LawsDef,
    pub limite_trocas: LimiteTrocas,
    /// Quem atuou, por ID.
    pub atuacoes: BTreeMap<PlayerId, Atuacao>,
    pub arbitro: Option<Arbitro>,
    /// `None`: VAR efetivo desligado.
    pub var: Option<VarAtivo>,
    /// Segundos de checagem do VAR em cada tempo, ja somados aos acrescimos.
    pub var_segundos: [u16; 4],
    pub tiebreak: TiebreakMode,
    pub prior_aggregate: Option<(u8, u8)>,
    /// A disputa, a partir da primeira cobranca.
    pub penaltis: Option<Shootout>,
    pub vencedor_desempate: Option<ClubId>,
    /// O lado que o usuario comanda ao vivo; `None` = politica padrao nos dois.
    pub usuario: Option<Usuario>,
    /// Story 12.3: gramado, clima e altitude do jogo.
    #[serde(default)]
    pub ambiente: crate::gestao::estadio::Ambiente,
}

impl MatchState {
    /// Confere as escalacoes e sorteia os acrescimos e os fatores do dia. Um
    /// time abaixo do minimo das Leis perde por W.O. no primeiro passo; os
    /// dois abaixo, nao ha partida.
    pub fn new(world: &World, input: &MatchInput, seed: u64) -> Result<Self, CoreError> {
        let (casa, fora) = (&input.mandante, &input.visitante);
        if casa.clube == fora.clube {
            return Err(invalida(fora.clube, "o clube nao joga contra si mesmo"));
        }
        if input.tiebreak == TiebreakMode::None && input.prior_aggregate.is_some() {
            return Err(CoreError::InvalidTiebreakConfig);
        }
        let regras = world.conjunto(&input.regras)?;
        let leis = regras.leis.clone();
        let medias = [
            media_base(world, casa, &leis, input.data)?,
            media_base(world, fora, &leis, input.data)?,
        ];
        let minimo = usize::from(leis.min_jogadores_em_campo);
        if casa.titulares.len() < minimo && fora.titulares.len() < minimo {
            return Err(invalida(casa.clube, "nenhum dos times tem o minimo"));
        }
        let vazio = |clube| -> Result<Team, CoreError> {
            Ok(Team {
                clube,
                tecnico: world.clubes.get(clube)?.tecnico,
                jogadores: Vec::new(),
                banco: Vec::new(),
                fora: Vec::new(),
                trocas_feitas: 0,
                paradas_usadas: 0,
                parada_aberta: false,
                amarelos_tecnico: 0,
                auxiliar_no_comando: false,
                dia_do_goleiro: 10_000,
                tatica: TaticaEmJogo::default(),
                meio: 0,
                ataque: 0,
                defesa: 0,
                goleiro: 0,
                gols: 0,
            })
        };
        let mut state = Self {
            partida: input.partida,
            data: input.data,
            fase: MatchPhase::PrimeiroTempo,
            minuto_do_tempo: 0,
            posse: [0; 2],
            acrescimos: [0; 4],
            times: [vazio(casa.clube)?, vazio(fora.clube)?],
            leis,
            limite_trocas: input.limite_trocas,
            atuacoes: BTreeMap::new(),
            arbitro: match input.arbitro {
                Some(id) => Some(Arbitro::from(world.arbitros.get(id)?)),
                None => None,
            },
            var: var_da_partida(world, input.competicao)?,
            var_segundos: [0; 4],
            tiebreak: input.tiebreak,
            prior_aggregate: input.prior_aggregate,
            penaltis: None,
            vencedor_desempate: None,
            usuario: None,
            ambiente: crate::gestao::estadio::Ambiente::NEUTRO,
        };
        let mut rng = stream(&state, seed, ACRESCIMOS, None);
        for acrescimo in &mut state.acrescimos {
            *acrescimo = 1 + rng.below(6)? as u8;
        }

        let mut rng = stream(&state, seed, PRE_JOGO, None);
        // o banco tem stream proprio: nao mexe nos sorteios dos titulares
        let mut rng_banco = stream(&state, seed, BANCO, None);
        let fixture = world
            .partidas
            .get(input.partida)
            .ok()
            .filter(|f| f.mandante == casa.clube);
        let fator_casa = fixture
            .and_then(|f| crate::gestao::estadio::fator_casa_bps(world, seed, f))
            .unwrap_or(FATOR_CASA_BPS);
        let ambiente = fixture.map_or(crate::gestao::estadio::Ambiente::NEUTRO, |f| {
            crate::gestao::estadio::ambiente(world, seed, f)
        });
        let (rendimento, variancia) = crate::gestao::estadio::efeito_em_campo(world, &ambiente);
        state.ambiente = ambiente;
        let amplitude = i32::from(amplitude_dia_bps(input.caos)) + i32::from(variancia);
        for (lado, lineup) in [casa, fora].into_iter().enumerate() {
            // item 14 da 4.3: o entrosamento do time entra junto do mando
            let entrosamento = crate::gestao::entrosamento::fator_bps(
                crate::gestao::entrosamento::valor(world, lineup.clube),
            );
            let mando = if lado == 0 && !input.campo_neutro {
                fator_casa
            } else {
                10_000
            } * rendimento[lado]
                / 10_000
                * entrosamento
                / 10_000;
            let pequeno = medias[1 - lado].saturating_sub(medias[lado]);
            let jogo_da_vida = if pequeno >= DIFERENCA_JOGO_DA_VIDA_BPS {
                10_000 + u32::from(bonus_jogo_da_vida_bps(input.caos, input.tipo))
            } else {
                10_000
            };
            let dia_do_goleiro = if rng.chance_bps(CHANCE_DIA_DO_GOLEIRO_BPS)? {
                10_000 + BONUS_DIA_DO_GOLEIRO_BPS
            } else {
                10_000
            };
            let fatores = |id, rng: &mut crate::ChaCha8Rng| -> Result<Fatores, CoreError> {
                let p = world.jogadores.get(id)?;
                let dia = 10_000 + rng.range_inclusive(-amplitude, amplitude)?;
                Ok([
                    fator_moral(p.estado.moral),
                    fator_condicao(p.estado.condicao),
                    mando,
                    dia.unsigned_abs(),
                    jogo_da_vida,
                ])
            };
            let mut jogadores = Vec::with_capacity(lineup.titulares.len());
            for &(posicao, id) in &lineup.titulares {
                let do_dia = fatores(id, &mut rng)?;
                let p = world.jogadores.get(id)?;
                let forca_bps = forca_efetiva_posicao(p, posicao, &world.regras_jogadores);
                let forca = ((u32::from(forca_bps) + 50) / 100).min(100) as u8;
                jogadores.push(em_campo(world, id, posicao, do_dia, dia_do_goleiro, false)?);
                state.atuar_em(id, lineup.clube, posicao, forca, true);
            }
            let mut banco = Vec::with_capacity(lineup.reservas.len());
            for &id in &lineup.reservas {
                banco.push(Reserva {
                    id,
                    fatores: fatores(id, &mut rng_banco)?,
                });
            }
            let em_campo_max = state.leis.jogadores_em_campo;
            let team = &mut state.times[lado];
            team.dia_do_goleiro = dia_do_goleiro;
            team.jogadores = jogadores;
            team.banco = banco;
            let adversario = [casa, fora][1 - lado];
            team.tatica = TaticaEmJogo::new(world, &regras.tatica, lineup, adversario);
            team.recalcular(em_campo_max);
        }
        Ok(state)
    }

    /// Soma o tempo de checagem aos acrescimos do `tempo`: cada minuto
    /// comecado de VAR vira um minuto a mais.
    pub(super) fn somar_checagem(&mut self, tempo: usize, segundos: u16) {
        let antes = self.var_segundos[tempo];
        let depois = antes.saturating_add(segundos);
        self.var_segundos[tempo] = depois;
        let extra = depois.div_ceil(60) - antes.div_ceil(60);
        let extra = u8::try_from(extra).unwrap_or(u8::MAX);
        self.acrescimos[tempo] = self.acrescimos[tempo]
            .saturating_add(extra)
            .min(MAX_ACRESCIMOS);
    }

    /// O placar ate aqui.
    pub fn resultado(&self) -> MatchResult {
        MatchResult {
            gols_mandante: self.times[0].gols,
            gols_visitante: self.times[1].gols,
            acrescimos: [self.acrescimos[0], self.acrescimos[1]],
            penaltis: self.penaltis.as_ref().map(|p| p.placar),
            vencedor_desempate: self.vencedor_desempate,
        }
    }
}

/// O VAR efetivo da competicao e as chaves que so valem com ele ligado.
fn var_da_partida(
    world: &World,
    competicao: Option<CompetitionId>,
) -> Result<Option<VarAtivo>, CoreError> {
    let Some(comp) = competicao else {
        return Ok(None);
    };
    if var_efetivo(world, comp)? == VarEfetivo::Desligado {
        return Ok(None);
    }
    let def = &world.competicoes.get(comp)?.def;
    Ok(Some(VarAtivo {
        semiautomatico: def.impedimento_semiautomatico,
        escanteio: def.var_revisa_escanteio,
    }))
}

/// Amplitude do fator do dia por jogador: 5% no caos 0, 10% no 50 e 18% no 100.
pub fn amplitude_dia_bps(caos: u8) -> u16 {
    let caos = u16::from(caos.min(100));
    if caos <= 50 {
        500 + caos * 10
    } else {
        1_000 + (caos - 50) * 16
    }
}

/// Bonus do time pequeno contra o grande: de 2% a 6% pelo caos, e metade a mais
/// em copa e classico.
pub fn bonus_jogo_da_vida_bps(caos: u8, tipo: TipoPartida) -> u16 {
    let base = 200 + u16::from(caos.min(100)) * 4;
    match tipo {
        TipoPartida::Amistoso
        | TipoPartida::AmistosoSelecao
        | TipoPartida::AmistosoSelecaoComAcordo
        | TipoPartida::Liga => base,
        TipoPartida::Copa | TipoPartida::Classico => base + base / 2,
    }
}

/// Um jogador na posicao, com a forca ajustada pelos fatores.
pub(crate) fn em_campo(
    world: &World,
    id: PlayerId,
    posicao: Position,
    fatores: Fatores,
    dia_do_goleiro: u32,
    no_sacrificio: bool,
) -> Result<EmCampo, CoreError> {
    let p = world.jogadores.get(id)?;
    let goleiro = if posicao == Position::Gol {
        dia_do_goleiro
    } else {
        10_000
    };
    let ajustar = |valor: u32| {
        fatores
            .iter()
            .chain([&goleiro])
            .fold(valor, |v, &f| (u64::from(v) * u64::from(f) / 10_000) as u32)
    };
    // a mesma perda de posicao que a forca ja leva
    let perda = crate::tactics::posicoes::perda_bps(p, posicao, &world.regras_jogadores);
    let encaixe = u32::from(10_000u16.saturating_sub(perda));
    let atributo = |a| u32::from(p.atributos.get(a)) * encaixe / 100;
    let forca = forca_efetiva_posicao(p, posicao, &world.regras_jogadores);
    let mut jogador = EmCampo {
        id,
        posicao,
        forca: ajustar(u32::from(forca)),
        finalizacao: ajustar(atributo(Attribute::Finalizacao)),
        cruzamento: ajustar(atributo(Attribute::Cruzamento)),
        no_sacrificio: false,
        fatores,
    };
    if no_sacrificio {
        jogador.sacrificar();
    }
    Ok(jogador)
}

/// Pode jogar em `data`? Lesao e suspensao valem a partir do seu `desde`.
pub fn apto(p: &Player, data: Date) -> bool {
    let vale = |desde: Option<Date>| desde.is_none_or(|d| d <= data);
    let e = &p.estado;
    (e.lesao == 0 || !vale(e.lesao_desde)) && (e.suspensao == 0 || !vale(e.suspensao_desde))
}

fn invalida(clube: ClubId, motivo: &'static str) -> CoreError {
    CoreError::InvalidLineup {
        clube: clube.0,
        motivo,
    }
}

/// Valida a escalacao e devolve a forca media dos titulares, sem os fatores do
/// dia. Menos titulares que o das Leis so quando nao ha outro profissional
/// apto.
fn media_base(
    world: &World,
    lineup: &Lineup,
    leis: &LawsDef,
    data: Date,
) -> Result<u32, CoreError> {
    let clube = world.clubes.get(lineup.clube)?;
    let erro = |motivo| Err(invalida(lineup.clube, motivo));
    let titulares = lineup.titulares.len();
    if titulares > usize::from(leis.jogadores_em_campo) {
        return erro("titulares demais");
    }
    let goleiros = lineup.titulares.iter().filter(|t| t.0 == Position::Gol);
    if goleiros.count() != usize::from(titulares > 0) {
        return erro("e exatamente um goleiro");
    }
    let mut vistos = BTreeSet::new();
    let inscritos = lineup.titulares.iter().map(|t| t.1);
    for id in inscritos.chain(lineup.reservas.iter().copied()) {
        if !vistos.insert(id) {
            return erro("jogador repetido");
        }
        if !clube.profissionais.contains(&id) && !clube.juniores.contains(&id) {
            return erro("jogador de outro clube");
        }
        if !apto(world.jogadores.get(id)?, data) {
            return erro("jogador lesionado ou suspenso");
        }
    }
    if titulares < usize::from(leis.jogadores_em_campo) {
        let escalados: BTreeSet<PlayerId> = lineup.titulares.iter().map(|t| t.1).collect();
        for &id in &clube.profissionais {
            if !escalados.contains(&id) && apto(world.jogadores.get(id)?, data) {
                return erro("faltam titulares");
            }
        }
    }
    let mut soma = 0;
    for &(posicao, id) in &lineup.titulares {
        let p = world.jogadores.get(id)?;
        soma += u32::from(forca_efetiva_posicao(p, posicao, &world.regras_jogadores));
    }
    Ok(soma / titulares.max(1) as u32)
}

/// O peso da moral: `1..=99` vai de -9,8% a +9,8%.
pub(crate) fn fator_moral(moral: u8) -> u32 {
    9_000 + u32::from(moral) * 20
}

/// O peso da condicao (`0..=100`) em pontos-base: de -30% a 0.
pub(crate) fn fator_condicao(condicao: u8) -> u32 {
    7_000 + u32::from(condicao) * 30
}

/// `nota` vezes `fator` em pontos-base.
pub(crate) fn aplicar(nota: u32, fator: u32) -> u32 {
    (u64::from(nota) * u64::from(fator) / 10_000) as u32
}

/// Media das forcas, cada uma com o seu `fator` tatico, ponderada pelo papel de
/// cada posicao no setor.
fn setor(
    jogadores: &[EmCampo],
    peso: impl Fn(Position) -> u32,
    fator: impl Fn(&EmCampo) -> u32,
) -> u32 {
    let (soma, total) = jogadores.iter().fold((0u64, 0u64), |(s, t), j| {
        let w = u64::from(peso(j.posicao));
        (s + u64::from(aplicar(j.forca, fator(j))) * w, t + w)
    });
    soma.checked_div(total).unwrap_or(0) as u32
}

/// Quanto a posicao disputa o meio-campo.
pub(super) fn peso_meio(posicao: Position) -> u32 {
    match posicao {
        Position::Gol => 0,
        Position::Zag | Position::Sa | Position::Ca => 1,
        Position::Ld | Position::Le | Position::Ala | Position::Pd | Position::Pe => 2,
        Position::Vol | Position::Mei => 4,
        Position::Mc => 5,
    }
}

/// Quanto a posicao participa do ataque.
pub(super) fn peso_ataque(posicao: Position) -> u32 {
    match posicao {
        Position::Gol => 0,
        Position::Zag | Position::Ld | Position::Le | Position::Ala | Position::Vol => 1,
        Position::Mc => 2,
        Position::Mei => 4,
        Position::Pd | Position::Pe | Position::Sa => 5,
        Position::Ca => 6,
    }
}

/// Quanto a posicao participa da defesa.
pub(super) fn peso_defesa(posicao: Position) -> u32 {
    match posicao {
        Position::Gol => 0,
        Position::Mei | Position::Pd | Position::Pe | Position::Sa | Position::Ca => 1,
        Position::Mc => 2,
        Position::Ala | Position::Vol => 4,
        Position::Ld | Position::Le => 5,
        Position::Zag => 6,
    }
}

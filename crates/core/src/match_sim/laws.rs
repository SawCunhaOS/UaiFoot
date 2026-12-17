//! Jurisdicao das Leis durante a partida: cartoes a atletas e comissao,
//! vantagem, atendimento medico, contagens de tempo, substituicoes, sacrificio
//! e W.O. Os limites vem da [`LawsDef`] da partida; aqui so ha as chances de
//! cada situacao acontecer.

use uaifoot_rules::{LawsDef, Position, ReviewablePlay};

use super::state::{LimiteTrocas, em_campo};
use super::var::{Apito, Vies};
use super::{
    CONTAGEM, DISCIPLINA, LESAO, MatchPhase, MatchState, PlayCall, PlayTruth, SAIDA_TROCA, Team,
    TiebreakMode, stream, tique_atual,
};
use crate::inbox::{
    Decisao, Motivo, Resposta, minuto_do_relogio, politica_padrao, postura_da_ia, quem_desce,
};
use crate::{
    ChaCha8Rng, CoreError, Entrada, GameEventKind, Lance, LanceComissao, PlayerId, Sampling, World,
    sortear_lesao,
};

// Pesos em pontos-base; a calibragem fina e da Story 2.10.
const AMARELO_NA_FALTA: u16 = 1_800;
/// Quem ja tem amarelo se cuida.
const SEGUNDO_AMARELO_NA_FALTA: u16 = 700;
const VERMELHO_DIRETO: u16 = 50;
/// Chance de gol com uma falta em que o arbitro da vantagem.
const VANTAGEM: u16 = 600;
/// Falta da vantagem que merece cartao se o gol nao sair.
const VANTAGEM_COM_CARTAO: u16 = 4_000;
/// Quando o arbitro erra num lance sem cartao: o erro e um vermelho.
const ERRO_COM_VERMELHO: u16 = 1_000;
/// Cartao para a comissao, por minuto.
const CARTAO_COMISSAO: u16 = 60;
const COMISSAO_VERMELHO_DIRETO: u16 = 1_000;
/// Reposicao no minuto em que o time pode fazer cera.
const CERA: u16 = 300;
/// Quanto perde quem segue no sacrificio: -40%.
pub const SACRIFICIO_PERDA_BPS: u16 = 4_000;
/// Forca de quem segue no sacrificio.
pub(super) const FATOR_SACRIFICIO: u32 = 10_000 - SACRIFICIO_PERDA_BPS as u32;
/// Gols do vencedor por W.O.
const GOLS_WO: u8 = 3;
/// Trocas por cansaco numa mesma janela.
const TROCAS_POR_JANELA: u8 = 2;
/// Minutos do relogio em que a IA avalia a troca pelo placar (3.3.3; o 75 e a
/// ultima janela).
const MINUTOS_DO_PLACAR: [u8; 5] = [60, 70, 75, 80, 85];

/// O limite de substituicoes de cada time nesta partida.
pub fn max_trocas(leis: &LawsDef, limite: LimiteTrocas) -> u8 {
    let trocas = &leis.substituicoes;
    match limite {
        LimiteTrocas::Oficial => trocas.trocas_oficiais,
        LimiteTrocas::AmistosoSelecao => trocas.trocas_amistoso_selecao,
        LimiteTrocas::AmistosoSelecaoComAcordo => trocas.trocas_amistoso_selecao_com_acordo,
    }
}

/// Ha troca e janela? Varias trocas no mesmo minuto usam uma parada so. Nos
/// penaltis nao se troca.
pub fn pode_substituir(partida: &MatchState, time: &Team) -> bool {
    !matches!(
        partida.fase,
        MatchPhase::PenaltyShootout | MatchPhase::Encerrada
    ) && time.trocas_feitas < partida.max_trocas()
        && (partida.parada_livre()
            || time.parada_aberta
            || time.paradas_usadas < partida.max_paradas())
}

/// Segundos gastos numa reposicao: ate 5, ou ate 20 quando ha cera.
fn demora(rng: &mut ChaCha8Rng, cera: u16) -> Result<u32, CoreError> {
    let teto = if rng.chance_bps(cera)? { 20 } else { 5 };
    Ok(1 + rng.below(teto)?)
}

/// A reposicao que estourou a contagem.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Reposicao {
    Lateral,
    TiroDeMeta,
    GoleiroComABola,
}

impl MatchState {
    /// O limite de trocas agora: o da partida, mais o extra na prorrogacao.
    pub fn max_trocas(&self) -> u8 {
        let extra = self.leis.substituicoes.prorrogacao_trocas_extra;
        let base = max_trocas(&self.leis, self.limite_trocas);
        base + if self.fase.na_prorrogacao() { extra } else { 0 }
    }

    /// Idem, para as paradas.
    pub fn max_paradas(&self) -> u8 {
        let trocas = &self.leis.substituicoes;
        let extra = trocas.prorrogacao_paradas_extra;
        trocas.paradas_oficiais + if self.fase.na_prorrogacao() { extra } else { 0 }
    }

    /// Trocar agora nao gasta parada: intervalo (se as Leis isentam) e as duas
    /// pausas da prorrogacao.
    pub fn parada_livre(&self) -> bool {
        match self.fase {
            MatchPhase::Intervalo => !self.leis.substituicoes.intervalo_conta_parada,
            MatchPhase::ExtraFirstHalf => self.minuto_do_tempo == 0,
            MatchPhase::ExtraHalfTime => true,
            _ => false,
        }
    }

    /// Minutos regulamentares do tempo atual.
    pub(super) fn duracao_do_tempo(&self) -> u8 {
        if self.fase.na_prorrogacao() {
            self.leis.desempate.prorrogacao_minutos
        } else {
            45
        }
    }

    /// Minutos regulamentares jogados antes do tempo atual.
    pub(super) fn minutos_antes(&self) -> u8 {
        let extra = self.leis.desempate.prorrogacao_minutos;
        match self.fase {
            MatchPhase::PrimeiroTempo => 0,
            MatchPhase::Intervalo | MatchPhase::SegundoTempo | MatchPhase::Encerrada => 45,
            MatchPhase::ExtraFirstHalf => 90,
            MatchPhase::ExtraHalfTime | MatchPhase::ExtraSecondHalf => 90 + extra,
            MatchPhase::PenaltyShootout => 90,
        }
    }

    /// O relogio `(minuto, acrescimo)`; nos intervalos, o minuto seguinte ao
    /// tempo encerrado.
    pub fn relogio(&self) -> (u8, u8) {
        match self.fase {
            MatchPhase::Intervalo => (46, 0),
            MatchPhase::ExtraHalfTime => (self.minutos_antes() + 1, 0),
            _ => {
                let (jogado, duracao) = (self.minuto_do_tempo, self.duracao_do_tempo());
                let minuto = jogado.clamp(1, duracao) + self.minutos_antes();
                (minuto, jogado.saturating_sub(duracao))
            }
        }
    }

    pub(super) fn lance(&self, lado: usize, jogador: PlayerId) -> Lance {
        let (minuto, acrescimo) = self.relogio();
        Lance {
            partida: self.partida,
            clube: self.times[lado].clube,
            jogador,
            minuto,
            acrescimo,
        }
    }

    /// A condicao do atleta agora, descontados os minutos desta partida.
    pub fn condicao_em_jogo(&self, world: &World, id: PlayerId) -> u8 {
        let minutos = self.atuacoes.get(&id).map_or(0, |a| a.minutos);
        world.jogadores.get(id).map_or(0, |p| {
            p.estado
                .condicao
                .saturating_sub(world.queda_condicao(minutos, p.atributos.fisicos.resistencia))
        })
    }

    /// Troca `sai` (em campo) por `entra` (do banco). Quem saiu ou foi expulso
    /// nao volta, e so entra quem foi inscrito (apto) para a partida. Se o
    /// substituido estoura o prazo para sair, o time fica sem o substituto pelo
    /// tempo das Leis; a saida por lesao nao tem prazo.
    pub fn substituir(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        sai: PlayerId,
        entra: PlayerId,
    ) -> Result<Vec<GameEventKind>, CoreError> {
        let erro = |motivo| CoreError::IllegalSubstitution { motivo };
        let time = self.times.get(lado).ok_or(erro("lado inexistente"))?;
        if self.fase == MatchPhase::Encerrada {
            return Err(erro("a partida acabou"));
        }
        let saida = time
            .jogadores
            .iter()
            .position(|j| j.id == sai)
            .ok_or(erro("quem sai nao esta em campo"))?;
        let banco = time
            .banco
            .iter()
            .position(|r| r.id == entra)
            .ok_or(erro("quem entra nao esta disponivel no banco"))?;
        if self.fase == MatchPhase::PenaltyShootout {
            return Err(erro("nos penaltis nao se troca"));
        }
        if !pode_substituir(self, time) {
            return Err(CoreError::SubLimitReached);
        }
        let antiga = time.jogadores[saida].posicao;
        let natural_do_gol = world.jogadores.get(entra)?.setor() == Some(crate::Setor::Goleiro);
        let sem_goleiro = !time.jogadores.iter().any(|j| j.posicao == Position::Gol);
        let posicao = if sem_goleiro && natural_do_gol {
            Position::Gol
        } else {
            antiga
        };
        let novo = em_campo(
            world,
            entra,
            posicao,
            time.banco[banco].fatores,
            time.dia_do_goleiro,
            false,
        )?;
        let lesionado = self.atuacoes.get(&sai).is_some_and(|a| a.lesao_dias > 0);
        let com_prazo = !lesionado && !self.parada_livre();
        let atraso = posicao != Position::Gol && com_prazo && {
            // o stream e do substituto, que so entra uma vez
            let tique = Some(entra.0 as u16);
            demora(&mut stream(self, seed, SAIDA_TROCA, tique), CERA)?
                > u32::from(self.leis.contagens.saida_troca_s)
        };
        let mut eventos = vec![GameEventKind::SubstituicaoFeita {
            lance: self.lance(lado, sai),
            entrou: entra,
        }];
        if atraso {
            eventos.insert(0, GameEventKind::ContagemEstourada(self.lance(lado, sai)));
        }
        let isento = self.parada_livre();
        let fora = self.leis.contagens.minutos_fora_atendimento;
        let em_campo_max = self.leis.jogadores_em_campo;
        let clube = self.times[lado].clube;
        let forca_bps = crate::forca_efetiva_posicao(
            world.jogadores.get(entra)?,
            posicao,
            &world.regras_jogadores,
        );
        let forca = ((u32::from(forca_bps) + 50) / 100).min(100) as u8;
        self.atuar_em(entra, clube, posicao, forca, false);
        let time = &mut self.times[lado];
        time.banco.remove(banco);
        time.jogadores.remove(saida);
        if atraso {
            time.fora.push((novo, fora));
        } else {
            time.jogadores.insert(saida, novo);
        }
        time.trocas_feitas += 1;
        if !isento && !time.parada_aberta {
            time.paradas_usadas += 1;
            time.parada_aberta = true;
        }
        time.recalcular(em_campo_max);
        Ok(eventos)
    }

    /// Abre a ficha do atleta na partida com clube, posicao e forca efetiva.
    pub(super) fn atuar_em(
        &mut self,
        jogador: PlayerId,
        clube: crate::ClubId,
        posicao: Position,
        forca: u8,
        titular: bool,
    ) {
        let entry = self
            .atuacoes
            .entry(jogador)
            .or_insert_with(|| super::Atuacao::em_partida(jogador, clube, posicao, forca));
        if titular {
            entry.titular = true;
        }
    }

    /// Abre a ficha do atleta na partida.
    pub(super) fn atuar(&mut self, jogador: PlayerId) {
        self.atuacoes
            .entry(jogador)
            .or_insert_with(|| super::Atuacao::nova(jogador));
    }

    /// Amarelo (o segundo expulsa) ou vermelho direto num atleta em campo.
    pub(super) fn cartao(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        id: PlayerId,
        direto: bool,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        if !self.times[lado].jogadores.iter().any(|j| j.id == id) {
            return Ok(());
        }
        let lance = self.lance(lado, id);
        self.atuar(id);
        let mut expulso = direto;
        if let Some(atuacao) = self.atuacoes.get_mut(&id) {
            if !direto {
                atuacao.amarelos += 1;
                eventos.push(GameEventKind::CartaoAmarelo(lance));
                expulso = atuacao.amarelos >= 2;
            }
            atuacao.vermelho |= expulso;
        }
        if expulso {
            eventos.push(GameEventKind::CartaoVermelho(lance));
            let vaga = self.times[lado]
                .jogadores
                .iter()
                .find(|j| j.id == id)
                .map(|j| j.posicao);
            self.retirar(world, seed, lado, id, eventos)?;
            if let Some(vaga) = vaga.filter(|&v| v != Position::Gol) {
                self.recompor(world, seed, lado, vaga, eventos)?;
            }
        }
        Ok(())
    }

    /// Cartao pela falta. `true` = a falta merecia cartao (a entrada foi dura),
    /// qualquer que seja a decisao.
    pub(super) fn punir_falta(
        &mut self,
        world: &World,
        seed: u64,
        rng: &mut ChaCha8Rng,
        apito: &mut Apito,
        (lado, faltoso): (usize, PlayerId),
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<bool, CoreError> {
        let amarelo = if self.amarelado(faltoso) {
            SEGUNDO_AMARELO_NA_FALTA
        } else {
            AMARELO_NA_FALTA
        };
        let truth = if rng.chance_bps(VERMELHO_DIRETO)? {
            PlayCall::Vermelho(faltoso)
        } else if rng.chance_bps(amarelo)? {
            PlayCall::Amarelo(faltoso)
        } else {
            PlayCall::SemCartao
        };
        self.julgar_cartao(world, seed, apito, (lado, faltoso), truth, eventos)?;
        Ok(truth != PlayCall::SemCartao)
    }

    fn amarelado(&self, id: PlayerId) -> bool {
        self.atuacoes.get(&id).is_some_and(|a| a.amarelos > 0)
    }

    /// Apito e VAR sobre o cartao merecido; so a decisao final e aplicada.
    fn julgar_cartao(
        &mut self,
        world: &World,
        seed: u64,
        apito: &mut Apito,
        (lado, faltoso): (usize, PlayerId),
        truth: PlayTruth,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let mut decisao = truth;
        // quem ja saiu (lesao, expulsao) nao leva cartao
        if apito.ativo() && self.times[lado].jogadores.iter().any(|j| j.id == faltoso) {
            let (erro, vies) = self.erro_de_cartao(apito, lado, faltoso, truth)?;
            decisao = apito.apitar(truth, erro, vies)?;
            if let Some(tipo) = self.cartao_revisavel(truth, decisao) {
                let alvo = truth.cartao_de().or(decisao.cartao_de());
                let lance = self.lance(lado, alvo.unwrap_or(faltoso));
                let marcacao = (truth, decisao);
                decisao = apito.revisar(&self.leis.var, tipo, marcacao, lance, eventos)?;
            }
        }
        match decisao {
            PlayCall::Amarelo(id) => self.cartao(world, seed, lado, id, false, eventos),
            PlayCall::Vermelho(id) => self.cartao(world, seed, lado, id, true, eventos),
            _ => Ok(()),
        }
    }

    /// O erro que o arbitro cometeria neste lance: cartao a mais, a menos ou no
    /// jogador errado.
    fn erro_de_cartao(
        &self,
        apito: &mut Apito,
        lado: usize,
        faltoso: PlayerId,
        truth: PlayTruth,
    ) -> Result<(PlayCall, Vies), CoreError> {
        let outros: Vec<PlayerId> = self.times[lado]
            .jogadores
            .iter()
            .map(|j| j.id)
            .filter(|&id| id != faltoso)
            .collect();
        let n = apito.campo.below(outros.len() as u32)?;
        let outro = outros
            .get(n as usize)
            .copied()
            .ok_or(CoreError::InvalidRange)?;
        Ok(match truth {
            PlayCall::Amarelo(_) => match apito.campo.below(3)? {
                0 => (PlayCall::Amarelo(outro), Vies::Nenhum),
                1 => (PlayCall::SemCartao, Vies::Aliviar),
                _ => (PlayCall::Vermelho(faltoso), Vies::Punir),
            },
            PlayCall::Vermelho(_) => match apito.campo.below(4)? {
                0 => (PlayCall::Vermelho(outro), Vies::Nenhum),
                1 => (PlayCall::SemCartao, Vies::Aliviar),
                _ => (PlayCall::Amarelo(faltoso), Vies::Aliviar),
            },
            _ if apito.campo.chance_bps(ERRO_COM_VERMELHO)? => {
                (PlayCall::Vermelho(faltoso), Vies::Punir)
            }
            _ => (PlayCall::Amarelo(faltoso), Vies::Punir),
        })
    }

    /// O lance do protocolo, se o VAR pode checar este cartao. Primeiro amarelo
    /// e segundo amarelo nao dado ficam de fora.
    fn cartao_revisavel(&self, truth: PlayTruth, campo: PlayCall) -> Option<ReviewablePlay> {
        let trocado =
            matches!((truth.cartao_de(), campo.cartao_de()), (Some(a), Some(b)) if a != b);
        if trocado {
            return Some(ReviewablePlay::IdentidadeErrada);
        }
        match (truth, campo) {
            (PlayCall::Vermelho(_), _) | (_, PlayCall::Vermelho(_)) => {
                Some(ReviewablePlay::VermelhoDireto)
            }
            (_, PlayCall::Amarelo(id)) if self.amarelado(id) => {
                Some(ReviewablePlay::SegundoAmareloErrado)
            }
            _ => None,
        }
    }

    /// Houve falta numa chance de gol e o arbitro deixou seguir?
    pub(super) fn sortear_vantagem(rng: &mut ChaCha8Rng) -> Result<bool, CoreError> {
        rng.chance_bps(VANTAGEM)
    }

    /// Depois da vantagem: se saiu o gol, nao ha cartao.
    #[expect(clippy::too_many_arguments)]
    pub(super) fn encerrar_vantagem(
        &mut self,
        world: &World,
        seed: u64,
        rng: &mut ChaCha8Rng,
        apito: &mut Apito,
        (lado, faltoso): (usize, PlayerId),
        gol: bool,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        if gol {
            return Ok(());
        }
        let truth = if rng.chance_bps(VANTAGEM_COM_CARTAO)? {
            PlayCall::Amarelo(faltoso)
        } else {
            PlayCall::SemCartao
        };
        self.julgar_cartao(world, seed, apito, (lado, faltoso), truth, eventos)
    }

    /// Cartao ao tecnico: no vermelho (direto ou 2 amarelos) o auxiliar assume.
    /// Depois disso a comissao nao recebe mais nada.
    pub(super) fn cartao_comissao(
        &mut self,
        lado: usize,
        direto: bool,
        eventos: &mut Vec<GameEventKind>,
    ) {
        let (minuto, acrescimo) = self.relogio();
        let partida = self.partida;
        let time = &mut self.times[lado];
        if time.auxiliar_no_comando {
            return;
        }
        let mut lance = LanceComissao {
            partida,
            clube: time.clube,
            tecnico: time.tecnico,
            minuto,
            acrescimo,
            vermelho: direto,
        };
        if !direto {
            time.amarelos_tecnico += 1;
            eventos.push(GameEventKind::CartaoComissao(lance));
            if time.amarelos_tecnico < 2 {
                return;
            }
            lance.vermelho = true;
        }
        eventos.push(GameEventKind::CartaoComissao(lance));
        time.auxiliar_no_comando = true;
        eventos.push(GameEventKind::AuxiliarNoComando {
            partida,
            clube: time.clube,
        });
    }

    pub(super) fn disciplina_da_comissao(
        &mut self,
        seed: u64,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let mut rng = stream(self, seed, DISCIPLINA, Some(tique_atual(self) + 1_000));
        if rng.chance_bps(CARTAO_COMISSAO)? {
            let lado = rng.below(2)? as usize;
            let direto = rng.chance_bps(COMISSAO_VERMELHO_DIRETO)?;
            self.cartao_comissao(lado, direto, eventos);
        }
        Ok(())
    }

    /// Sorteia a lesao de um atleta em campo e aplica as consequencias.
    #[expect(clippy::too_many_arguments)]
    pub(super) fn talvez_lesionar(
        &mut self,
        world: &World,
        seed: u64,
        rng: &mut ChaCha8Rng,
        lado: usize,
        id: PlayerId,
        entrada: Entrada,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let regras = &world.regras_jogadores.recuperacao.lesao;
        let acrescimo =
            regras.acrescimo_bps(crate::sequencia_ativa(world, id)) + self.ambiente.lesao_extra_bps;
        match sortear_lesao(rng, self.condicao_em_jogo(world, id), entrada, acrescimo)? {
            Some(lesao) => {
                let dias = world.dias_de_lesao(lesao.dias);
                self.lesionar(world, seed, lado, id, dias, eventos)
            }
            None => Ok(()),
        }
    }

    /// Lesao de quem esta em campo. Leve (`0` dias): atendimento, e o atleta de
    /// linha espera fora. Incapacitante: a politica padrao troca, mantem no
    /// sacrificio ou deixa o time com menos um.
    pub(super) fn lesionar(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        id: PlayerId,
        dias: u16,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let Some(indice) = self.times[lado]
            .jogadores
            .iter()
            .position(|j| j.id == id && !j.no_sacrificio)
        else {
            return Ok(());
        };
        let lance = self.lance(lado, id);
        let em_campo_max = self.leis.jogadores_em_campo;
        if dias == 0 {
            eventos.push(GameEventKind::AtendimentoMedico(lance));
            let fora = self.leis.contagens.minutos_fora_atendimento;
            let time = &mut self.times[lado];
            // o goleiro e atendido sem sair
            if time.jogadores[indice].posicao != Position::Gol {
                let atendido = time.jogadores.remove(indice);
                time.fora.push((atendido, fora));
                time.recalcular(em_campo_max);
            }
            return Ok(());
        }
        eventos.push(GameEventKind::JogadorLesionado(lance));
        self.atuar(id);
        if let Some(atuacao) = self.atuacoes.get_mut(&id) {
            atuacao.lesao_dias = dias;
        }
        match self.decidir_lesao(world, lado, id, dias) {
            Resposta::Substituir { sai, entra } | Resposta::SubstituirEm { sai, entra, .. } => {
                eventos.extend(self.substituir(world, seed, lado, sai, entra)?);
            }
            Resposta::AtuarComMenosUm => self.retirar(world, seed, lado, id, eventos)?,
            Resposta::Sacrificio | Resposta::Manter => {
                let time = &mut self.times[lado];
                let jogador = &mut time.jogadores[indice];
                jogador.sacrificar();
                time.recalcular(em_campo_max);
                eventos.push(GameEventKind::SeguiuNoSacrificio(lance));
            }
        }
        Ok(())
    }

    fn decidir(&self, world: &World, lado: usize, motivo: Motivo) -> Resposta {
        politica_padrao(
            world,
            Decisao {
                partida: self,
                lado,
                motivo,
            },
        )
    }

    /// A politica padrao ou, no lado do usuario, a resposta dele. Sem resposta
    /// ainda, anota a pendencia: quem avanca ao vivo descarta o minuto e
    /// pergunta.
    fn decidir_lesao(&mut self, world: &World, lado: usize, id: PlayerId, dias: u16) -> Resposta {
        let padrao = self.decidir(world, lado, Motivo::Lesao { jogador: id, dias });
        let Some(usuario) = self.usuario.as_mut().filter(|u| u.lado == lado) else {
            return padrao;
        };
        match usuario.decisoes.get(&id) {
            Some(resposta) => resposta.unwrap_or(padrao),
            None => {
                usuario.pendente.get_or_insert((id, dias));
                padrao
            }
        }
    }

    /// Aplica a resposta da politica, se for troca; `true` se trocou. Na
    /// [`Resposta::SubstituirEm`], quem entra vai para a posicao pedida.
    fn aplicar_troca(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        resposta: Resposta,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<bool, CoreError> {
        let (sai, entra, posicao) = match resposta {
            Resposta::Substituir { sai, entra } => (sai, entra, None),
            Resposta::SubstituirEm {
                sai,
                entra,
                posicao,
            } => (sai, entra, Some(posicao)),
            Resposta::Manter | Resposta::Sacrificio | Resposta::AtuarComMenosUm => {
                return Ok(false);
            }
        };
        eventos.extend(self.substituir(world, seed, lado, sai, entra)?);
        if let Some(posicao) = posicao {
            self.mover(world, lado, entra, posicao)?;
        }
        Ok(true)
    }

    /// Poe quem esta em campo (ou esperando fora) em outra posicao de linha,
    /// com a forca da nova posicao.
    fn mover(
        &mut self,
        world: &World,
        lado: usize,
        id: PlayerId,
        posicao: Position,
    ) -> Result<(), CoreError> {
        let em_campo_max = self.leis.jogadores_em_campo;
        let time = &mut self.times[lado];
        let dia_do_goleiro = time.dia_do_goleiro;
        for j in time
            .jogadores
            .iter_mut()
            .chain(time.fora.iter_mut().map(|f| &mut f.0))
            .filter(|j| j.id == id)
        {
            *j = em_campo(
                world,
                id,
                posicao,
                j.fatores,
                dia_do_goleiro,
                j.no_sacrificio,
            )?;
        }
        time.recalcular(em_campo_max);
        if let Some(atuacao) = self.atuacoes.get_mut(&id) {
            atuacao.posicao = posicao;
        }
        Ok(())
    }

    /// O `lado` e o do usuario ao vivo, que ja mexeu no time? Entao a IA nao
    /// decide por ele as trocas e a tatica opcionais.
    fn usuario_no_comando(&self, lado: usize) -> bool {
        self.usuario
            .as_ref()
            .is_some_and(|u| u.lado == lado && u.trocou)
    }

    /// Depois de uma expulsao de linha, a IA recompoe o setor (3.3.4): quem
    /// desce ocupa a vaga e, se der, sai para o reserva natural dela.
    fn recompor(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        vaga: Position,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        // como no dia nao assistido: so o usuario que ja mexeu no time cuida dele
        if self.fase == MatchPhase::Encerrada || self.usuario_no_comando(lado) {
            return Ok(());
        }
        let Some(desceu) = quem_desce(self, lado, vaga) else {
            return Ok(());
        };
        self.mover(world, lado, desceu, vaga)?;
        let resposta = self.decidir(
            world,
            lado,
            Motivo::Expulsao {
                desceu,
                posicao: vaga,
            },
        );
        self.aplicar_troca(world, seed, lado, resposta, eventos)?;
        Ok(())
    }

    /// A IA reage ao placar (3.3.3): ajusta a postura a cada minuto e, nos
    /// minutos de avaliacao, faz a troca do placar. Nao mexe no time do
    /// usuario que ja interveio.
    pub(super) fn reagir_ao_placar(
        &mut self,
        world: &World,
        seed: u64,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let em_campo_max = self.leis.jogadores_em_campo;
        for lado in 0..2 {
            if self.fase == MatchPhase::Encerrada || self.usuario_no_comando(lado) {
                continue;
            }
            if let Some(postura) = postura_da_ia(world, self, lado)
                && self.times[lado].tatica.postura != Some(postura)
            {
                let time = &mut self.times[lado];
                time.tatica.mudar_postura(postura);
                time.recalcular(em_campo_max);
            }
            let minuto = minuto_do_relogio(self);
            let avaliar = self.fase == MatchPhase::SegundoTempo
                && MINUTOS_DO_PLACAR.contains(&minuto)
                && self.minuto_do_tempo > 0;
            if avaliar {
                let resposta = self.decidir(world, lado, Motivo::Placar);
                self.aplicar_troca(world, seed, lado, resposta, eventos)?;
            }
        }
        Ok(())
    }

    /// Tira um atleta sem reposicao, confere o W.O. e garante um goleiro.
    fn retirar(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        id: PlayerId,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let em_campo_max = self.leis.jogadores_em_campo;
        let time = &mut self.times[lado];
        time.jogadores.retain(|j| j.id != id);
        time.recalcular(em_campo_max);
        if self.verificar_wo(eventos) {
            return Ok(());
        }
        self.garantir_goleiro(world, seed, lado, eventos)
    }

    /// Sem goleiro: entra o reserva (se der) ou um jogador de linha vai para o
    /// gol.
    fn garantir_goleiro(
        &mut self,
        world: &World,
        seed: u64,
        lado: usize,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let sem = |time: &Team| !time.jogadores.iter().any(|j| j.posicao == Position::Gol);
        if !sem(&self.times[lado]) {
            return Ok(());
        }
        let resposta = self.decidir(world, lado, Motivo::SemGoleiro);
        self.aplicar_troca(world, seed, lado, resposta, eventos)?;
        if !sem(&self.times[lado]) {
            return Ok(());
        }
        let em_campo_max = self.leis.jogadores_em_campo;
        let time = &mut self.times[lado];
        let mut melhor: Option<(bool, u32, usize, super::EmCampo)> = None;
        for (indice, j) in time.jogadores.iter().enumerate() {
            let no_gol = em_campo(
                world,
                j.id,
                Position::Gol,
                j.fatores,
                time.dia_do_goleiro,
                j.no_sacrificio,
            )?;
            let nota = (!j.no_sacrificio, no_gol.forca);
            if melhor.is_none_or(|(apto, forca, ..)| nota > (apto, forca)) {
                melhor = Some((nota.0, nota.1, indice, no_gol));
            }
        }
        if let Some((.., indice, no_gol)) = melhor {
            time.jogadores[indice] = no_gol;
            time.recalcular(em_campo_max);
        }
        Ok(())
    }

    /// Com menos que o minimo das Leis (contando quem esta em atendimento), a
    /// partida acaba: 3 x 0, ou o placar vigente se melhor para o vencedor.
    /// Quando o 3 x 0 sobrescreve o placar, o resultado pode divergir dos
    /// eventos de gol ja emitidos.
    pub(super) fn verificar_wo(&mut self, eventos: &mut Vec<GameEventKind>) -> bool {
        if self.fase == MatchPhase::Encerrada {
            return true;
        }
        let minimo = usize::from(self.leis.min_jogadores_em_campo);
        let Some(perdedor) = (0..2).find(|&l| self.times[l].total() < minimo) else {
            return false;
        };
        let vencedor = 1 - perdedor;
        let (pro, contra) = (self.times[vencedor].gols, self.times[perdedor].gols);
        let margem = i16::from(pro) - i16::from(contra);
        if (margem, pro) <= (i16::from(GOLS_WO), GOLS_WO) {
            self.times[vencedor].gols = GOLS_WO;
            self.times[perdedor].gols = 0;
        }
        // no jogo que decide o confronto, quem vence por W.O. avanca mesmo que o
        // outro lidere o agregado
        if self.tiebreak != TiebreakMode::None {
            self.vencedor_desempate = Some(self.times[vencedor].clube);
        }
        self.fase = MatchPhase::Encerrada;
        eventos.push(GameEventKind::VitoriaPorWo {
            partida: self.partida,
            vencedor: self.times[vencedor].clube,
        });
        true
    }

    /// A reposicao de `lado` levou `segundos`: estourada a contagem, o lateral
    /// passa ao adversario e o tiro de meta ou a bola nas maos viram escanteio
    /// dele.
    pub(super) fn contar_reposicao(
        &mut self,
        (lado, reposicao): (usize, Reposicao),
        segundos: u32,
        infrator: PlayerId,
        beneficiado: PlayerId,
        eventos: &mut Vec<GameEventKind>,
    ) {
        let contagens = &self.leis.contagens;
        let limite = match reposicao {
            Reposicao::Lateral | Reposicao::TiroDeMeta => contagens.reposicao_s,
            Reposicao::GoleiroComABola => contagens.goleiro_maos_s,
        };
        if segundos <= u32::from(limite) {
            return;
        }
        eventos.push(GameEventKind::ContagemEstourada(self.lance(lado, infrator)));
        let lance = self.lance(1 - lado, beneficiado);
        eventos.push(match reposicao {
            Reposicao::Lateral => GameEventKind::LateralRevertido(lance),
            Reposicao::TiroDeMeta | Reposicao::GoleiroComABola => {
                GameEventKind::EscanteioConquistado(lance)
            }
        });
    }

    pub(super) fn contagem_do_minuto(
        &mut self,
        seed: u64,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let mut rng = stream(self, seed, CONTAGEM, Some(tique_atual(self)));
        let lado = rng.below(2)? as usize;
        let reposicao = match rng.below(5)? {
            0 => Reposicao::TiroDeMeta,
            1 => Reposicao::GoleiroComABola,
            _ => Reposicao::Lateral,
        };
        let segundos = demora(&mut rng, CERA)?;
        let linha = |time: &Team, rng: &mut ChaCha8Rng| -> Result<_, CoreError> {
            let de_linha: Vec<PlayerId> = time
                .jogadores
                .iter()
                .filter(|j| j.posicao != Position::Gol)
                .map(|j| j.id)
                .collect();
            let n = rng.below(de_linha.len() as u32)?;
            Ok(de_linha[n as usize])
        };
        let infrator = match reposicao {
            Reposicao::Lateral => Some(linha(&self.times[lado], &mut rng)?),
            _ => self.times[lado]
                .jogadores
                .iter()
                .find(|j| j.posicao == Position::Gol)
                .map(|j| j.id),
        };
        let beneficiado = linha(&self.times[1 - lado], &mut rng)?;
        if let Some(infrator) = infrator {
            self.contar_reposicao((lado, reposicao), segundos, infrator, beneficiado, eventos);
        }
        Ok(())
    }

    /// Lesao sem contato, no maximo uma por minuto.
    pub(super) fn lesao_sem_contato(
        &mut self,
        world: &World,
        seed: u64,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        let mut rng = stream(self, seed, LESAO, Some(tique_atual(self) + 1_000));
        let lado = rng.below(2)? as usize;
        let n = rng.below(self.times[lado].jogadores.len() as u32)?;
        let Some(id) = self.times[lado].jogadores.get(n as usize).map(|j| j.id) else {
            return Ok(());
        };
        self.talvez_lesionar(
            world,
            seed,
            &mut rng,
            lado,
            id,
            Entrada::SemContato,
            eventos,
        )
    }

    /// Uma janela de trocas por cansaco, decidida pela politica padrao.
    pub(super) fn trocas_por_cansaco(
        &mut self,
        world: &World,
        seed: u64,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<(), CoreError> {
        for lado in 0..2 {
            // quem ja mexeu no time cuida das proprias trocas por cansaco
            if self
                .usuario
                .as_ref()
                .is_some_and(|u| u.lado == lado && u.trocou)
            {
                continue;
            }
            // o cansaco primeiro; sobrando troca na janela, o pendurado
            let mut feitas = 0;
            for motivo in [Motivo::Cansaco, Motivo::Amarelo] {
                while feitas < TROCAS_POR_JANELA {
                    let resposta = self.decidir(world, lado, motivo);
                    if !self.aplicar_troca(world, seed, lado, resposta, eventos)? {
                        break;
                    }
                    feitas += 1;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

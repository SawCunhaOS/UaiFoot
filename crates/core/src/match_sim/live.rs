//! O dia de jogo ao vivo: todas as partidas da data avancam juntas, um passo
//! por vez, e o usuario intervem no minuto atual da sua. Sem intervencao, o
//! resultado e o mesmo de [`simular`](super::simular).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Celula, FormationId, PlayStyle, Position, Posture, RegrasTatica};

use super::state::em_campo;
use super::{Lineup, MatchPhase, MatchState, PRELECAO, step_minute, stream};
use crate::cycle::{comandos_da_partida, entrada_da_partida};
use crate::inbox::{Resposta, vinculos_do_usuario};
use crate::tactics::posicoes::{Gravidade, MotivoProblema, Urgencia, melhor_para, validar_troca};
use crate::tactics::{GridSlotAssignment, TaticaEmJogo, grupo_do_estilo, posicao_na_grade};
use crate::{
    Club, ClubId, Command, CoreError, Escalacao, GameEvent, GameEventKind, MatchId, PlayerId,
    Sampling, World, forca_efetiva_posicao, par_map_sorted, partidas_do_dia,
};

// Chances da prelecao, em pontos-base; a calibragem fina fica para depois.
/// (animado, abalado) quando a fala combina com o momento.
const FALA_CERTA: (u16, u16) = (6_000, 500);
/// Idem, quando nao combina.
const FALA_ERRADA: (u16, u16) = (1_500, 4_000);
const ANIMADO_BPS: u32 = 10_400;
const ABALADO_BPS: u32 = 9_600;

/// Ate onde um passo ao vivo vai. O `postcard` grava o indice da variante.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MatchStepUntil {
    /// Passos do motor: um minuto, um intervalo ou uma cobranca da disputa.
    Minutes(u16),
    End,
}

/// Por que o avanco ao vivo devolveu o controle antes de o dia acabar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchPause {
    /// Os passos pedidos foram jogados.
    Passos,
    Intervalo,
    /// Lesao incapacitante no time do usuario; sem resposta, o proximo passo usa
    /// a politica padrao.
    Lesao {
        jogador: PlayerId,
        dias: u16,
    },
    /// K2: penalti a favor do usuario no passo que ia rodar; nada andou. O
    /// `batedor` e o 1o da ordem; [`ComandoAoVivo::Batedor`] troca antes da
    /// cobranca, e o proximo passo cobra sem parar de novo.
    Penalti {
        batedor: PlayerId,
    },
    /// 4.3, item 6: o confronto foi para os penaltis na partida do usuario.
    /// Nenhuma cobranca saiu: a disputa so comeca no proximo passo, que e o
    /// comando do usuario; antes dele cabe [`ComandoAoVivo::OrdemDosBatedores`].
    Disputa,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Prelecao {
    Elogiar,
    CobrarIntensidade,
    PedirCalma,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Reacao {
    Animado,
    Indiferente,
    Abalado,
}

impl Reacao {
    /// Quanto a reacao mexe no peso da moral, em pontos-base de 10_000.
    pub fn efeito_bps(self) -> u32 {
        match self {
            Self::Animado => ANIMADO_BPS,
            Self::Indiferente => 10_000,
            Self::Abalado => ABALADO_BPS,
        }
    }
}

/// Intervencao do usuario. Variante nova vai no fim (o log grava a posicao).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ComandoAoVivo {
    /// Troca comum ou a resposta a uma lesao pendente.
    Substituir {
        sai: PlayerId,
        entra: PlayerId,
    },
    Postura(Posture),
    Tatica {
        formacao: FormationId,
        estilos: Vec<PlayStyle>,
    },
    /// So no intervalo, uma vez.
    Prelecao(Prelecao),
    /// O lesionado fica em campo, rendendo 40% menos.
    SeguirNoSacrificio {
        jogador: PlayerId,
    },
    /// O lesionado sai e o time fica com um a menos.
    SairSemReposicao {
        jogador: PlayerId,
    },
    /// FR-58: na disputa de penaltis, quem cobra o proximo do usuario.
    Batedor {
        jogador: PlayerId,
    },
    /// So no pre-jogo: a camisa (`1..=3`, entre as do clube no pack) com que o
    /// usuario joga; o adversario troca para uma que nao se confunda.
    Camisa(u8),
    /// K1 (decisao 2 de 16/12/2026): poe a troca na fila; ela entra na
    /// proxima bola parada. Recusada se, somada as da fila, quebra limite,
    /// janela ou regra de posicao ([`validar_troca`]).
    EnfileirarTroca {
        sai: PlayerId,
        entra: PlayerId,
    },
    /// K1: tira da fila a troca de quem sai, enquanto ela nao entrou.
    DesfazerTroca {
        sai: PlayerId,
    },
    /// Dois titulares de linha trocam de vaga entre si (bug 5 de 16/12): nao
    /// e substituicao, entao nao gasta troca nem janela. O goleiro so muda
    /// por troca.
    TrocarPosicoes {
        a: PlayerId,
        b: PlayerId,
    },
    /// 4.3, item 5: na disputa de penaltis, antes da 1a cobranca do usuario,
    /// a ordem dos cobradores dele (quem nao veio segue depois, na ordem de
    /// antes).
    OrdemDosBatedores(Vec<PlayerId>),
    /// Frente 14A (achado 6 de 17/12/2026): um titular de linha vai para a
    /// `celula` da formacao que ficou sem ninguem (expulsao ou saida sem
    /// reposicao) e a vaga dele e a que fica vazia. Nao gasta troca nem
    /// janela; reserva nao entra por aqui (o expulso segue sem reposicao).
    OcuparVaga {
        jogador: PlayerId,
        celula: Celula,
    },
}

/// O que o usuario decidiu na sua partida.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Usuario {
    /// `0` mandante, `1` visitante.
    pub lado: usize,
    /// Lesao a espera de resposta no proximo passo: quem e por quantos dias.
    pub pendente: Option<(PlayerId, u16)>,
    /// Respostas as lesoes do proximo passo; `None` = a politica padrao.
    pub decisoes: BTreeMap<PlayerId, Option<Resposta>>,
    /// Ja trocou ou mexeu na tatica por conta propria: acabam as trocas
    /// automaticas por cansaco e as reacoes da IA ao placar.
    pub trocou: bool,
    /// A fala ja feita no intervalo.
    pub prelecao: Option<Prelecao>,
    /// K1: trocas (sai, entra) a espera da proxima bola parada, na ordem.
    /// Nao vai ao save: a partida aberta nao se grava (`save` recusa).
    pub fila: Vec<(PlayerId, PlayerId)>,
    /// K2: penalti a favor a espera de quem bate (o 1o da ordem agora).
    pub penalti: Option<PlayerId>,
    /// O ultimo passo terminou com a bola parada: a fila entra no proximo.
    pub bola_parada: bool,
}

/// Uma partida do dia ao vivo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct JogoAoVivo {
    pub partida: MatchId,
    /// `None`: nao realizada.
    pub estado: Option<MatchState>,
    /// Os lances ate aqui, em ordem.
    pub eventos: Vec<GameEventKind>,
}

impl JogoAoVivo {
    pub fn encerrado(&self) -> bool {
        self.estado
            .as_ref()
            .is_none_or(|s| s.fase == MatchPhase::Encerrada)
    }

    /// O jogo um passo adiante.
    fn adiante(&self, world: &World, seed: u64) -> Self {
        let mut jogo = self.clone();
        if let Some(estado) = jogo.estado.as_mut() {
            match step_minute(world, estado, seed) {
                Ok(eventos) => jogo.eventos.extend(eventos),
                // como no `MatchDay`: o erro deixa a partida nao realizada
                Err(_) => {
                    jogo.estado = None;
                    jogo.eventos.clear();
                }
            }
        }
        jogo
    }
}

/// As partidas da data enquanto o dia esta aberto.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DiaAberto {
    /// A partida do usuario.
    pub partida: MatchId,
    /// A do usuario: mandante e visitante, para refazer a tatica.
    pub inscritos: [Lineup; 2],
    /// Em ordem de [`MatchId`].
    pub jogos: Vec<JogoAoVivo>,
    /// Os eventos das etapas do dia anteriores as partidas.
    pub eventos_do_dia: Vec<GameEvent>,
    /// Passos jogados; o carimbo do log de replay.
    pub passos: u16,
    /// A camisa (`1..=3`) de mandante e visitante na partida do usuario: a
    /// escolhida por ele e a do adversario por [`camisa_distinta`].
    pub camisas: [u8; 2],
}

impl DiaAberto {
    /// Instancia as partidas do dia, com o usuario no comando do seu lado em
    /// `partida`. `None`: a dele nao tem como comecar.
    pub fn abrir(
        world: &World,
        seed: u64,
        partida: MatchId,
        eventos_do_dia: Vec<GameEvent>,
    ) -> Result<Option<Self>, CoreError> {
        let (clube, selecao) = vinculos_do_usuario(world, world.data);
        let fixture = world.partidas.get(partida)?;
        let lado = usize::from(![clube, selecao].contains(&Some(fixture.mandante)));
        let Ok(input) = entrada_da_partida(world, seed, partida, fixture) else {
            return Ok(None);
        };
        let Ok(mut do_usuario) = MatchState::new(world, &input, seed) else {
            return Ok(None);
        };
        do_usuario.usuario = Some(Usuario {
            lado,
            ..Usuario::default()
        });
        let jogos = par_map_sorted(&partidas_do_dia(world), |(id, fixture)| {
            let estado = if *id == partida {
                Some(do_usuario.clone())
            } else {
                entrada_da_partida(world, seed, *id, fixture)
                    .and_then(|input| MatchState::new(world, &input, seed))
                    .ok()
            };
            JogoAoVivo {
                partida: *id,
                estado,
                eventos: Vec::new(),
            }
        });
        let dia = Self {
            partida,
            inscritos: [input.mandante, input.visitante],
            jogos,
            eventos_do_dia,
            passos: 0,
            camisas: [1, 1],
        };
        // o usuario entra com a camisa 1 ate escolher outra
        Ok(Some(dia.com_camisa(world, 1)?))
    }

    /// O dia com o usuario de camisa `numero` e o adversario na primeira que
    /// nao se confunde com ela ([`camisa_distinta`]).
    pub fn com_camisa(mut self, world: &World, numero: u8) -> Result<Self, CoreError> {
        let lado = self
            .do_usuario()
            .and_then(|s| s.usuario.as_ref())
            .map(|u| u.lado)
            .ok_or(recusa("sem lado do usuario"))?;
        let meu = world.clubes.get(self.inscritos[lado].clube)?;
        if !(1..=camisas_do_clube(meu)).contains(&numero) {
            return Err(recusa("o clube nao tem essa camisa"));
        }
        let rival = world.clubes.get(self.inscritos[1 - lado].clube)?;
        self.camisas[lado] = numero;
        self.camisas[1 - lado] = camisa_distinta(rival, cor_da_camisa(meu, numero));
        Ok(self)
    }

    /// A camisa do usuario no dia (`1` fora da partida dele).
    pub fn camisa_do_usuario(&self) -> u8 {
        self.do_usuario()
            .and_then(|s| s.usuario.as_ref())
            .map_or(1, |u| self.camisas[u.lado])
    }

    pub fn encerrado(&self) -> bool {
        self.jogos.iter().all(JogoAoVivo::encerrado)
    }

    /// A partida do usuario, se realizada.
    pub fn do_usuario(&self) -> Option<&MatchState> {
        self.jogos
            .iter()
            .find(|j| j.partida == self.partida)?
            .estado
            .as_ref()
    }

    fn jogo_do_usuario(&mut self) -> Option<&mut JogoAoVivo> {
        let partida = self.partida;
        self.jogos.iter_mut().find(|j| j.partida == partida)
    }

    /// Um passo de todas as partidas. Devolve o dia seguinte, os lances novos e a
    /// pausa obrigatoria, se houve. Numa lesao do usuario sem resposta nada
    /// anda: so fica anotada a pendencia. O mesmo num penalti a favor dele
    /// (K2), uma vez por lance. Com a bola parada no passo anterior, a fila de
    /// trocas (K1) entra antes do passo.
    // ponytail: copia todos os jogos a cada minuto; avancar no lugar se o dia
    // ao vivo pesar no benchmark
    pub fn passo(
        &self,
        world: &World,
        seed: u64,
    ) -> (Self, Vec<GameEventKind>, Option<MatchPause>) {
        let mut base = self.clone();
        let mut penalti_decidido = None;
        if let Some(JogoAoVivo {
            estado: Some(estado),
            eventos,
            ..
        }) = base.jogo_do_usuario()
        {
            let mut ensaiado = false;
            if let Some(usuario) = estado.usuario.as_mut() {
                if let Some((jogador, _)) = usuario.pendente.take() {
                    usuario.decisoes.insert(jogador, None);
                }
                penalti_decidido = usuario.penalti.take();
                ensaiado = penalti_decidido.is_some() || !usuario.decisoes.is_empty();
            }
            // com o penalti ou a lesao ensaiados, a fila espera: trocar agora
            // mudaria o lance ja visto; entra na bola parada seguinte
            if !ensaiado {
                aplicar_fila(world, seed, estado, eventos);
            }
        }
        let antes_do_passo = base.do_usuario_eventos();
        let jogos = par_map_sorted(&base.jogos, |j| j.adiante(world, seed));
        let mut novo = Self {
            jogos,
            passos: base.passos.saturating_add(1),
            ..base.clone()
        };
        let pendente = novo
            .do_usuario()
            .and_then(|s| s.usuario.as_ref())
            .and_then(|u| u.pendente);
        if let Some((jogador, dias)) = pendente {
            if let Some(usuario) = base.usuario_mut() {
                usuario.pendente = Some((jogador, dias));
                usuario.penalti = penalti_decidido;
            }
            return (base, Vec::new(), Some(MatchPause::Lesao { jogador, dias }));
        }
        let lances_do_usuario: Vec<GameEventKind> = novo
            .jogos
            .iter()
            .find(|j| j.partida == novo.partida)
            .map(|j| j.eventos.iter().skip(antes_do_passo).copied().collect())
            .unwrap_or_default();
        let clube_do_usuario = novo
            .do_usuario()
            .and_then(|s| Some(s.times.get(s.usuario.as_ref()?.lado)?.clube));
        let penalti = lances_do_usuario.iter().find_map(|e| match e {
            GameEventKind::PenaltiMarcado(l) if Some(l.clube) == clube_do_usuario => {
                Some(l.jogador)
            }
            _ => None,
        });
        if penalti_decidido.is_none()
            && let Some(batedor) = penalti
        {
            if let Some(usuario) = base.usuario_mut() {
                usuario.penalti = Some(batedor);
            }
            return (base, Vec::new(), Some(MatchPause::Penalti { batedor }));
        }
        if let Some(usuario) = novo.usuario_mut() {
            usuario.decisoes.clear();
            usuario.bola_parada = lances_do_usuario.iter().any(para_a_bola);
        }
        let eventos = novo
            .jogos
            .iter()
            .zip(&self.jogos)
            .flat_map(|(depois, antes)| depois.eventos.iter().skip(antes.eventos.len()))
            .copied()
            .collect();
        let intervalo = |d: &Self| {
            d.do_usuario()
                .is_some_and(|s| s.fase == MatchPhase::Intervalo)
        };
        let disputa = |d: &Self| {
            d.do_usuario()
                .is_some_and(|s| s.fase == MatchPhase::PenaltyShootout)
        };
        // a entrada nos penaltis devolve o controle antes da 1a cobranca: a
        // disputa espera o proximo passo, o comando do usuario
        let pausa = if intervalo(&novo) && !intervalo(self) {
            Some(MatchPause::Intervalo)
        } else if disputa(&novo) && !disputa(self) {
            Some(MatchPause::Disputa)
        } else {
            None
        };
        (novo, eventos, pausa)
    }

    /// Quantos lances a partida do usuario ja tem.
    fn do_usuario_eventos(&self) -> usize {
        self.jogos
            .iter()
            .find(|j| j.partida == self.partida)
            .map_or(0, |j| j.eventos.len())
    }

    fn usuario_mut(&mut self) -> Option<&mut Usuario> {
        self.jogo_do_usuario()?.estado.as_mut()?.usuario.as_mut()
    }

    /// O dia com a intervencao aplicada no minuto atual. Numa lesao pendente so
    /// cabe a resposta a ela, que vale quando o minuto rodar.
    pub fn intervir(
        &self,
        world: &World,
        seed: u64,
        comando: &ComandoAoVivo,
    ) -> Result<Self, CoreError> {
        if let ComandoAoVivo::Camisa(numero) = comando {
            if self.passos > 0 {
                return Err(recusa("a camisa se escolhe antes do apito"));
            }
            return self.clone().com_camisa(world, *numero);
        }
        let mut novo = self.clone();
        let inscritos = &mut novo.inscritos;
        let partida = self.partida;
        let jogo = novo
            .jogos
            .iter_mut()
            .find(|j| j.partida == partida)
            .ok_or(recusa("sem partida do usuario"))?;
        let estado = jogo
            .estado
            .as_mut()
            .filter(|s| s.fase != MatchPhase::Encerrada)
            .ok_or(recusa("a partida do usuario acabou"))?;
        let usuario = estado
            .usuario
            .as_ref()
            .ok_or(recusa("sem lado do usuario"))?;
        let lado = usuario.lado;
        // K2: com o penalti a cobrar so cabe escolher quem bate
        // a fila so entra na bola parada seguinte, entao cabe mexer nela
        // mesmo com um lance ensaiado (penalti ou lesao ja respondida)
        let na_fila = matches!(
            comando,
            ComandoAoVivo::EnfileirarTroca { .. } | ComandoAoVivo::DesfazerTroca { .. }
        );
        if usuario.penalti.is_some() && !na_fila {
            let ComandoAoVivo::Batedor { jogador } = *comando else {
                return Err(recusa("ha um penalti a cobrar: escolha quem bate"));
            };
            escolher_batedor_do_lance(estado, inscritos, lado, jogador)?;
            return Ok(novo);
        }
        if usuario.pendente.is_some() || (!usuario.decisoes.is_empty() && !na_fila) {
            responder(world, seed, estado, comando)?;
            return Ok(novo);
        }
        // no pre-jogo a escalacao reabre o dia: uma intervencao aqui se perderia
        if self.passos == 0 {
            return Err(recusa("a bola ainda nao rolou"));
        }
        // antes de refazer a tatica, quem entrou ja ocupa a vaga de quem saiu
        if let Some(escalacao) = inscritos.get_mut(lado).and_then(|l| l.tatica.as_mut()) {
            herdar_vagas(escalacao, &jogo.eventos, estado.times[lado].clube);
        }
        match comando {
            ComandoAoVivo::Substituir { sai, entra } => {
                travar_troca(world, estado, lado, *sai, *entra)?;
                jogo.eventos
                    .extend(estado.substituir(world, seed, lado, *sai, *entra)?);
                if let Some(usuario) = estado.usuario.as_mut() {
                    usuario.trocou = true;
                }
            }
            ComandoAoVivo::Postura(postura) => {
                mudar_tatica(world, estado, inscritos, lado, |e| e.posture = *postura)?;
            }
            ComandoAoVivo::Tatica { formacao, estilos } => {
                let regras = &world.conjunto(regras_da(world, partida)?)?.tatica;
                if !regras.formacoes.iter().any(|f| f.id == *formacao) {
                    return Err(recusa("formacao desconhecida"));
                }
                let grupos: BTreeSet<u8> = estilos.iter().map(|&s| grupo_do_estilo(s)).collect();
                if grupos.len() != estilos.len() {
                    return Err(recusa("estilos repetidos ou contraditorios"));
                }
                let atual = inscritos.get_mut(lado).and_then(|l| l.tatica.as_mut());
                if let Some(escalacao) = atual
                    && escalacao.formation != *formacao
                {
                    reposicionar(world, regras, estado, lado, escalacao, formacao)?;
                }
                mudar_tatica(world, estado, inscritos, lado, |e| {
                    e.formation = formacao.clone();
                    e.styles = estilos.clone();
                })?;
            }
            ComandoAoVivo::Prelecao(fala) => {
                jogo.eventos
                    .extend(dar_prelecao(seed, estado, lado, *fala)?);
            }
            ComandoAoVivo::SeguirNoSacrificio { .. } | ComandoAoVivo::SairSemReposicao { .. } => {
                return Err(recusa("nao ha lesao pendente"));
            }
            ComandoAoVivo::Batedor { jogador } => {
                estado.escolher_batedor(world, seed, lado, *jogador)?;
            }
            ComandoAoVivo::OrdemDosBatedores(ordem) => {
                estado.ordenar_batedores(world, seed, lado, ordem)?;
            }
            // tratada no inicio, so no pre-jogo
            ComandoAoVivo::Camisa(_) => return Err(recusa("a camisa se escolhe antes do apito")),
            ComandoAoVivo::EnfileirarTroca { sai, entra } => {
                let usuario = estado.usuario.as_ref().ok_or(recusa("sem usuario"))?;
                let mut fila = usuario.fila.clone();
                if fila.iter().any(|&(s, e)| s == *sai || e == *entra) {
                    return Err(recusa("o jogador ja esta na fila de trocas"));
                }
                fila.push((*sai, *entra));
                ensaiar_fila(world, seed, estado, lado, &fila)?;
                if let Some(usuario) = estado.usuario.as_mut() {
                    usuario.fila = fila;
                }
            }
            ComandoAoVivo::TrocarPosicoes { a, b } => {
                trocar_posicoes(world, estado, inscritos, lado, *a, *b)?;
            }
            ComandoAoVivo::OcuparVaga { jogador, celula } => {
                ocupar_vaga(world, estado, inscritos, lado, *jogador, *celula)?;
            }
            ComandoAoVivo::DesfazerTroca { sai } => {
                let usuario = estado.usuario.as_mut().ok_or(recusa("sem usuario"))?;
                let antes = usuario.fila.len();
                usuario.fila.retain(|&(s, _)| s != *sai);
                if usuario.fila.len() == antes {
                    return Err(recusa("a troca nao esta na fila"));
                }
            }
        }
        Ok(novo)
    }

    /// Os comandos do `MatchDay` para o dia jogado ao vivo, que tambem o fecham.
    pub(crate) fn comandos(&self) -> Vec<Command> {
        self.jogos
            .iter()
            .flat_map(|j| {
                let jogada = j.estado.as_ref().map(|s| {
                    let atuacoes = s.atuacoes.values().copied().collect();
                    (s.resultado(), j.eventos.as_slice(), atuacoes)
                });
                comandos_da_partida(j.partida, jogada)
            })
            .chain([Command::GravarDiaAberto(None)])
            .collect()
    }
}

/// K2 (B2, tela 36): um jeito de reorganizar o time depois de uma expulsao.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reorganizacao {
    /// Segue na formacao, com um a menos.
    Manter,
    /// Recompoe a vaga do expulso (gol ou defesa): sai o titular mais
    /// avancado e mais fraco, entra o reserva da vaga. Vai para a fila (K1).
    Recompor { sai: PlayerId, entra: PlayerId },
    /// Postura ofensiva, sem troca.
    Atacar,
}

/// Uma opcao de reorganizacao e se e a que o auxiliar sugere.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpcaoExpulsao {
    pub reorganizacao: Reorganizacao,
    pub sugerida: bool,
}

/// As opcoes depois da expulsao de `expulso` no `lado`, na ordem da tela:
/// manter, recompor (so se o expulso era do gol ou da defesa e a troca cabe
/// com a fila de agora) e atacar. Sugere recompor quando ha; senao, atacar
/// se o time perde, e manter no resto.
pub fn reorganizar_na_expulsao(
    world: &World,
    seed: u64,
    estado: &MatchState,
    lado: usize,
    expulso: PlayerId,
) -> Vec<OpcaoExpulsao> {
    let Some(time) = estado.times.get(lado) else {
        return Vec::new();
    };
    let vaga = estado.atuacoes.get(&expulso).map(|a| a.posicao);
    let recompor = vaga.filter(|&v| v <= Position::Ala).and_then(|vaga| {
        let reservas: Vec<_> = time
            .banco
            .iter()
            .filter_map(|r| Some((r.id, world.jogadores.get(r.id).ok()?)))
            .collect();
        let entra = melhor_para(world, &reservas, vaga, Urgencia::Obrigatoria, |id, _| {
            estado.condicao_em_jogo(world, id)
        })?;
        // o mais avancado; empate, o mais fraco
        let sai = time
            .jogadores
            .iter()
            .filter(|j| j.posicao != Position::Gol)
            .max_by_key(|j| (j.posicao, Reverse(j.forca), j.id))?
            .id;
        let mut fila = estado
            .usuario
            .as_ref()
            .map(|u| u.fila.clone())
            .unwrap_or_default();
        fila.push((sai, entra));
        ensaiar_fila(world, seed, estado, lado, &fila).ok()?;
        Some(Reorganizacao::Recompor { sai, entra })
    });
    let perdendo = time.gols < estado.times.get(1 - lado).map_or(0, |t| t.gols);
    let sugerida = match (recompor, perdendo) {
        (Some(r), _) => r,
        (None, true) => Reorganizacao::Atacar,
        (None, false) => Reorganizacao::Manter,
    };
    [
        Some(Reorganizacao::Manter),
        recompor,
        Some(Reorganizacao::Atacar),
    ]
    .into_iter()
    .flatten()
    .map(|reorganizacao| OpcaoExpulsao {
        reorganizacao,
        sugerida: reorganizacao == sugerida,
    })
    .collect()
}

/// Quanto duas camisas precisam distar para nao se confundirem: o quadrado da
/// distancia "redmean" (RGB ponderado pela media do vermelho, aproximacao
/// barata da diferenca percebida) entre as cores. 250 separa branco de
/// amarelo (~360) e preto de branco, e junta tons da mesma cor (verde e verde
/// escuro, ~130). Calibragem a olho; refinar se a UI mostrar confusao.
pub const DISTANCIA_CAMISAS: u32 = 250 * 250;

/// Quantas camisas o clube tem no pack (`1..=3`); sem uniformes, so a 1.
pub fn camisas_do_clube(clube: &Club) -> u8 {
    u8::try_from(clube.uniformes.len().clamp(1, 3)).unwrap_or(1)
}

/// A cor (`#rrggbb`) da camisa `numero` do clube; sem esse uniforme no pack,
/// a cor primaria.
pub fn cor_da_camisa(clube: &Club, numero: u8) -> &str {
    usize::from(numero)
        .checked_sub(1)
        .and_then(|i| clube.uniformes.get(i))
        .map_or(&clube.cores.primaria, |u| &u.camisa)
}

/// A camisa de `clube` contra a cor `outra`: a primeira (1, 2, 3) a pelo
/// menos [`DISTANCIA_CAMISAS`] dela; se nenhuma, a mais distante (empate, a
/// de menor numero). Deterministica: so le as cores do pack.
pub fn camisa_distinta(clube: &Club, outra: &str) -> u8 {
    let distancias = (1..=camisas_do_clube(clube))
        .map(|n| (n, distancia_camisas(cor_da_camisa(clube, n), outra)));
    let mut mais_distante = (1, 0);
    for (n, d) in distancias {
        if d >= DISTANCIA_CAMISAS {
            return n;
        }
        if d > mais_distante.1 {
            mais_distante = (n, d);
        }
    }
    mais_distante.0
}

/// O quadrado da distancia "redmean" entre duas cores `#rrggbb`; cor
/// ilegivel conta como preto. Abaixo de [`DISTANCIA_CAMISAS`], as camisas se
/// confundem (a UI usa a mesma regra no gramado).
pub fn distancia_camisas(a: &str, b: &str) -> u32 {
    let rgb = |c: &str| -> [i64; 3] {
        let canal = |i: usize| {
            c.get(1 + 2 * i..3 + 2 * i)
                .and_then(|h| i64::from_str_radix(h, 16).ok())
                .unwrap_or(0)
        };
        [canal(0), canal(1), canal(2)]
    };
    let ([r1, g1, b1], [r2, g2, b2]) = (rgb(a), rgb(b));
    let media_r = (r1 + r2) / 2;
    let (dr, dg, db) = (r1 - r2, g1 - g2, b1 - b2);
    let d = (((512 + media_r) * dr * dr) >> 8) + 4 * dg * dg + (((767 - media_r) * db * db) >> 8);
    u32::try_from(d).unwrap_or(u32::MAX)
}

/// Recusa a troca do usuario que quebra uma regra de posicao (pedido de
/// 16/12/2026): linha no gol com goleiro no banco ou goleiro na linha com
/// jogador de linha no banco. A falta de troca ou de janela fica com o erro
/// de [`MatchState::substituir`].
fn travar_troca(
    world: &World,
    estado: &MatchState,
    lado: usize,
    sai: PlayerId,
    entra: PlayerId,
) -> Result<(), CoreError> {
    match validar_troca(world, estado, lado, sai, entra)
        .into_iter()
        .find(|p| p.gravidade == Gravidade::Trava && p.motivo != MotivoProblema::SemTroca)
    {
        Some(trava) => Err(recusa(trava.motivo_da_trava())),
        None => Ok(()),
    }
}

/// Os lances que param a bola: gol, falta, escanteio, impedimento, cartao,
/// atendimento, lesao, troca, penalti e chute (que sai ou o goleiro segura).
/// Num jogo por minuto quase todo minuto tem um; o intervalo tambem vale.
fn para_a_bola(evento: &GameEventKind) -> bool {
    matches!(
        evento,
        GameEventKind::GolMarcado(_)
            | GameEventKind::GolContraMarcado(_)
            | GameEventKind::FaltaCometida(_)
            | GameEventKind::EscanteioConquistado(_)
            | GameEventKind::ImpedimentoMarcado(_)
            | GameEventKind::CartaoAmarelo(_)
            | GameEventKind::CartaoVermelho(_)
            | GameEventKind::AtendimentoMedico(_)
            | GameEventKind::JogadorLesionado(_)
            | GameEventKind::SubstituicaoFeita { .. }
            | GameEventKind::PenaltiMarcado(_)
            | GameEventKind::ChuteDado(_)
            | GameEventKind::ContagemEstourada(_)
            | GameEventKind::LateralRevertido(_)
    )
}

/// A bola esta parada agora: o ultimo passo parou a bola, ou e um intervalo
/// (o da prorrogacao inclusive).
pub fn bola_parada(estado: &MatchState) -> bool {
    estado.parada_livre()
        || estado.fase == MatchPhase::Intervalo
        || estado.usuario.as_ref().is_some_and(|u| u.bola_parada)
}

/// K1: com a bola parada, faz as trocas da fila, na ordem. A que deixou de
/// caber (quem sai foi expulso, acabou a janela) cai fora sem trocar.
// ponytail: a troca que caiu some sem aviso; um evento proprio se a tela
// precisar explicar
fn aplicar_fila(
    world: &World,
    seed: u64,
    estado: &mut MatchState,
    eventos: &mut Vec<GameEventKind>,
) {
    let vazia = estado.usuario.as_ref().is_none_or(|u| u.fila.is_empty());
    if vazia || !bola_parada(estado) {
        return;
    }
    let Some(usuario) = estado.usuario.as_mut() else {
        return;
    };
    let (lado, fila) = (usuario.lado, std::mem::take(&mut usuario.fila));
    for (sai, entra) in fila {
        if travar_troca(world, estado, lado, sai, entra).is_err() {
            continue;
        }
        if let Ok(lances) = estado.substituir(world, seed, lado, sai, entra) {
            eventos.extend(lances);
            if let Some(usuario) = estado.usuario.as_mut() {
                usuario.trocou = true;
            }
        }
    }
}

/// Ensaia a `fila` inteira, na ordem, numa copia da partida: cada troca
/// passa pelas travas de posicao e pelo limite e pela janela de
/// [`MatchState::substituir`], como na hora em que vai entrar.
fn ensaiar_fila(
    world: &World,
    seed: u64,
    estado: &MatchState,
    lado: usize,
    fila: &[(PlayerId, PlayerId)],
) -> Result<(), CoreError> {
    let mut ensaio = estado.clone();
    for &(sai, entra) in fila {
        travar_troca(world, &ensaio, lado, sai, entra)?;
        ensaio.substituir(world, seed, lado, sai, entra)?;
    }
    Ok(())
}

/// K2: quem bate o penalti a cobrar passa a ser o 1o da ordem do `lado`, no
/// jogo e na escalacao (para a ordem seguir se a tatica for refeita).
fn escolher_batedor_do_lance(
    estado: &mut MatchState,
    inscritos: &mut [Lineup; 2],
    lado: usize,
    jogador: PlayerId,
) -> Result<(), CoreError> {
    let time = estado.times.get_mut(lado).ok_or(recusa("sem lado"))?;
    if !time.jogadores.iter().any(|j| j.id == jogador) {
        return Err(recusa("quem bate precisa estar em campo"));
    }
    let primeiro = |ordem: &mut Vec<PlayerId>| {
        ordem.retain(|&id| id != jogador);
        ordem.insert(0, jogador);
    };
    primeiro(&mut time.tatica.penaltis);
    if let Some(e) = inscritos.get_mut(lado).and_then(|l| l.tatica.as_mut()) {
        primeiro(&mut e.takers.penaltis);
    }
    Ok(())
}

fn recusa(motivo: &'static str) -> CoreError {
    CoreError::AcaoInvalida { motivo }
}

fn regras_da(world: &World, partida: MatchId) -> Result<&str, CoreError> {
    Ok(&world.partidas.get(partida)?.regras)
}

/// Anota a resposta a lesao pendente, depois de ensaiar o minuto com ela.
fn responder(
    world: &World,
    seed: u64,
    estado: &mut MatchState,
    comando: &ComandoAoVivo,
) -> Result<(), CoreError> {
    let usuario = estado.usuario.as_mut();
    let Some((usuario, (lesionado, _))) = usuario.and_then(|u| u.pendente.map(|p| (u, p))) else {
        return Err(recusa(
            "a lesao ja foi respondida: o jogo segue no proximo minuto",
        ));
    };
    let lado = usuario.lado;
    if let ComandoAoVivo::Substituir { sai, entra } = *comando {
        travar_troca(world, estado, lado, sai, entra)?;
    }
    let usuario = estado.usuario.as_mut().ok_or(recusa("sem usuario"))?;
    let resposta = match *comando {
        ComandoAoVivo::Substituir { sai, entra } if sai == lesionado => {
            Resposta::Substituir { sai, entra }
        }
        ComandoAoVivo::SeguirNoSacrificio { jogador } if jogador == lesionado => {
            Resposta::Sacrificio
        }
        ComandoAoVivo::SairSemReposicao { jogador } if jogador == lesionado => {
            Resposta::AtuarComMenosUm
        }
        _ => return Err(recusa("ha uma lesao pendente: responda a ela")),
    };
    usuario.pendente = None;
    usuario.decisoes.insert(lesionado, Some(resposta));
    // o minuto e deterministico: se a troca nao couber, aparece agora
    step_minute(world, &mut estado.clone(), seed)?;
    Ok(())
}

/// Passa vaga, funcao, instrucoes e cobrancas de quem saiu para quem entrou, em
/// cada troca ja feita pelo `clube`. Repetir nao muda nada.
fn herdar_vagas(escalacao: &mut Escalacao, eventos: &[GameEventKind], clube: ClubId) {
    for &evento in eventos {
        let GameEventKind::SubstituicaoFeita { lance, entrou } = evento else {
            continue;
        };
        if lance.clube != clube {
            continue;
        }
        let sai = lance.jogador;
        if let Some(slot) = escalacao.starters.iter_mut().find(|s| s.jogador == sai) {
            slot.jogador = entrou;
        }
        let cobradores = &mut escalacao.takers;
        for id in cobradores
            .penaltis
            .iter_mut()
            .chain(&mut cobradores.falta)
            .chain(&mut cobradores.escanteio)
        {
            if *id == sai {
                *id = entrou;
            }
        }
    }
}

/// Redistribui quem esta na partida pelas celulas da `formacao`; o goleiro fica
/// e, com gente a menos, sobram as ultimas celulas. A escalacao passa a ter
/// quem esta de fato em campo; funcao e instrucoes acompanham o atleta.
// ponytail: guloso, celula a celula, como na tela de tatica; a base da nota
// segue a posicao de entrada
fn reposicionar(
    world: &World,
    regras: &RegrasTatica,
    estado: &mut MatchState,
    lado: usize,
    escalacao: &mut Escalacao,
    formacao: &FormationId,
) -> Result<(), CoreError> {
    let time = &mut estado.times[lado];
    let formacao = regras
        .formacoes
        .iter()
        .find(|f| f.id == *formacao)
        .ok_or(recusa("formacao desconhecida"))?;
    let todos = || time.jogadores.iter().chain(time.fora.iter().map(|f| &f.0));
    let mut linha: Vec<PlayerId> = todos()
        .filter(|j| j.posicao != Position::Gol)
        .map(|j| j.id)
        .collect();
    let slot = |id, celula| {
        let antigo = escalacao.starters.iter().find(|s| s.jogador == id);
        let mut slot = antigo
            .cloned()
            .unwrap_or_else(|| GridSlotAssignment::novo(id, celula));
        slot.celula = celula;
        slot
    };
    let mut starters: Vec<GridSlotAssignment> = todos()
        .filter(|j| j.posicao == Position::Gol)
        .map(|j| slot(j.id, None))
        .collect();
    let mut posicoes = BTreeMap::new();
    for &celula in &formacao.celulas {
        let posicao =
            posicao_na_grade(regras, Some(celula)).ok_or(recusa("formacao fora da grade"))?;
        let mut melhor = None;
        for (i, &id) in linha.iter().enumerate() {
            let jogador = world.jogadores.get(id)?;
            let forca = forca_efetiva_posicao(jogador, posicao, &world.regras_jogadores);
            if melhor.is_none_or(|(maior, menor, _)| (forca, Reverse(id)) > (maior, menor)) {
                melhor = Some((forca, Reverse(id), i));
            }
        }
        let Some((.., i)) = melhor else {
            break;
        };
        let id = linha.remove(i);
        posicoes.insert(id, posicao);
        starters.push(slot(id, Some(celula)));
    }
    let dia_do_goleiro = time.dia_do_goleiro;
    for j in time
        .jogadores
        .iter_mut()
        .chain(time.fora.iter_mut().map(|f| &mut f.0))
    {
        if let Some(&posicao) = posicoes.get(&j.id) {
            *j = em_campo(
                world,
                j.id,
                posicao,
                j.fatores,
                dia_do_goleiro,
                j.no_sacrificio,
            )?;
        }
    }
    escalacao.starters = starters;
    Ok(())
}

/// Troca as vagas de `a` e `b`, titulares de linha em campo: a posicao no
/// motor (com a forca nela) e a celula na escalacao. A tatica e refeita.
fn trocar_posicoes(
    world: &World,
    estado: &mut MatchState,
    inscritos: &mut [Lineup; 2],
    lado: usize,
    a: PlayerId,
    b: PlayerId,
) -> Result<(), CoreError> {
    if a == b {
        return Err(recusa("escolha dois jogadores diferentes"));
    }
    let time = &mut estado.times[lado];
    let posicao = |id| {
        time.jogadores
            .iter()
            .find(|j| j.id == id)
            .map(|j| j.posicao)
            .ok_or(recusa("so quem esta em campo troca de posicao"))
    };
    let (pa, pb) = (posicao(a)?, posicao(b)?);
    if pa == Position::Gol || pb == Position::Gol {
        return Err(recusa("o goleiro so sai do gol por uma troca"));
    }
    let dia_do_goleiro = time.dia_do_goleiro;
    for j in &mut time.jogadores {
        let nova = if j.id == a {
            pb
        } else if j.id == b {
            pa
        } else {
            continue;
        };
        *j = em_campo(
            world,
            j.id,
            nova,
            j.fatores,
            dia_do_goleiro,
            j.no_sacrificio,
        )?;
    }
    mudar_tatica(world, estado, inscritos, lado, |e| {
        let celula = |id| {
            e.starters
                .iter()
                .find(|s| s.jogador == id)
                .map(|s| s.celula)
        };
        let (ca, cb) = (celula(a), celula(b));
        for s in &mut e.starters {
            if s.jogador == a
                && let Some(c) = cb
            {
                s.celula = c;
            } else if s.jogador == b
                && let Some(c) = ca
            {
                s.celula = c;
            }
        }
    })
}

/// [`ComandoAoVivo::OcuparVaga`]: `jogador`, titular de linha em campo, vai
/// para a `celula` vazia da formacao. Quem ja saiu da partida deixa a
/// escalacao (como no [`reposicionar`]), para a vaga que sobra ser a dele.
/// Uma celula conta como ocupada so se a posicao dela e a de quem esta nela
/// agora: a recomposicao da IA na expulsao muda a posicao sem mexer na
/// escalacao, e quem ela moveu ganha aqui a celula livre da posicao nova.
fn ocupar_vaga(
    world: &World,
    estado: &mut MatchState,
    inscritos: &mut [Lineup; 2],
    lado: usize,
    jogador: PlayerId,
    celula: Celula,
) -> Result<(), CoreError> {
    let regras = &world.conjunto(regras_da(world, estado.partida)?)?.tatica;
    let posicao = posicao_na_grade(regras, Some(celula)).ok_or(recusa("vaga fora da grade"))?;
    let time = &estado.times[lado];
    let atual = time
        .jogadores
        .iter()
        .find(|j| j.id == jogador)
        .ok_or(recusa("so quem esta em campo muda de vaga"))?;
    if atual.posicao == Position::Gol || posicao == Position::Gol {
        return Err(recusa("o goleiro so sai do gol por uma troca"));
    }
    let mut posicoes: BTreeMap<PlayerId, Position> = time
        .jogadores
        .iter()
        .chain(time.fora.iter().map(|f| &f.0))
        .map(|j| (j.id, j.posicao))
        .collect();
    let escalacao = inscritos
        .get(lado)
        .and_then(|l| l.tatica.as_ref())
        .ok_or(recusa("time sem escalacao"))?;
    let formacao = regras
        .formacoes
        .iter()
        .find(|f| f.id == escalacao.formation)
        .ok_or(recusa("formacao desconhecida"))?;
    let ocupa = |s: &GridSlotAssignment, c: Celula| {
        s.celula == Some(c)
            && posicoes.get(&s.jogador).copied() == posicao_na_grade(regras, Some(c))
    };
    if !formacao.celulas.contains(&celula) {
        return Err(recusa("a vaga nao e da formacao"));
    }
    if escalacao.starters.iter().any(|s| ocupa(s, celula)) {
        return Err(recusa("a vaga ja tem alguem"));
    }
    let celulas = formacao.celulas.clone();
    let time = &mut estado.times[lado];
    let dia_do_goleiro = time.dia_do_goleiro;
    for j in time.jogadores.iter_mut().filter(|j| j.id == jogador) {
        *j = em_campo(
            world,
            j.id,
            posicao,
            j.fatores,
            dia_do_goleiro,
            j.no_sacrificio,
        )?;
    }
    posicoes.insert(jogador, posicao);
    mudar_tatica(world, estado, inscritos, lado, |e| {
        e.starters.retain(|s| posicoes.contains_key(&s.jogador));
        if let Some(s) = e.starters.iter_mut().find(|s| s.jogador == jogador) {
            s.celula = Some(celula);
        }
        // quem esta numa celula de outra posicao vai para a livre da dele
        let fora_do_lugar: Vec<usize> = (0..e.starters.len())
            .filter(|&i| {
                let s = &e.starters[i];
                s.celula.is_some()
                    && posicao_na_grade(regras, s.celula) != posicoes.get(&s.jogador).copied()
            })
            .collect();
        for i in fora_do_lugar {
            let minha = posicoes.get(&e.starters[i].jogador).copied();
            let livre = celulas.iter().copied().find(|&c| {
                posicao_na_grade(regras, Some(c)) == minha
                    && !e.starters.iter().any(|s| s.celula == Some(c))
            });
            if let Some(c) = livre {
                e.starters[i].celula = Some(c);
            }
        }
    })
}

/// Muda a escalacao do `lado` e refaz a tatica dos dois (o encaixe depende do
/// adversario).
fn mudar_tatica(
    world: &World,
    estado: &mut MatchState,
    inscritos: &mut [Lineup; 2],
    lado: usize,
    mudar: impl FnOnce(&mut Escalacao),
) -> Result<(), CoreError> {
    if estado.fase == MatchPhase::PenaltyShootout {
        return Err(recusa("nos penaltis nao se muda a tatica"));
    }
    let escalacao = inscritos
        .get_mut(lado)
        .and_then(|l| l.tatica.as_mut())
        .ok_or(recusa("time sem escalacao"))?;
    mudar(escalacao);
    let regras = &world.conjunto(regras_da(world, estado.partida)?)?.tatica;
    let em_campo_max = estado.leis.jogadores_em_campo;
    for (i, time) in estado.times.iter_mut().enumerate() {
        // a postura que a IA do outro lado ja mudou no jogo continua
        let postura = time.tatica.postura;
        time.tatica = TaticaEmJogo::new(world, regras, &inscritos[i], &inscritos[1 - i]);
        if i != lado
            && let Some(postura) = postura
        {
            time.tatica.mudar_postura(postura);
        }
        time.recalcular(em_campo_max);
    }
    // quem mexeu na tatica cuida dela: a IA para de reagir pelo usuario
    if let Some(usuario) = estado.usuario.as_mut().filter(|u| u.lado == lado) {
        usuario.trocou = true;
    }
    Ok(())
}

/// A fala do intervalo e a reacao de cada um em campo.
fn dar_prelecao(
    seed: u64,
    estado: &mut MatchState,
    lado: usize,
    fala: Prelecao,
) -> Result<Vec<GameEventKind>, CoreError> {
    if estado.fase != MatchPhase::Intervalo {
        return Err(recusa("prelecao so no intervalo"));
    }
    match estado.usuario.as_mut() {
        Some(u) if u.prelecao.is_none() => u.prelecao = Some(fala),
        _ => return Err(recusa("a prelecao ja foi feita")),
    }
    let saldo = i16::from(estado.times[lado].gols) - i16::from(estado.times[1 - lado].gols);
    let mut rng = stream(estado, seed, PRELECAO, None);
    let time = &estado.times[lado];
    let ids: Vec<PlayerId> = time
        .jogadores
        .iter()
        .chain(time.fora.iter().map(|f| &f.0))
        .map(|j| j.id)
        .collect();
    let mut reacoes = BTreeMap::new();
    let mut eventos = Vec::with_capacity(ids.len());
    for id in ids {
        let certa = match fala {
            Prelecao::Elogiar => saldo >= 0,
            Prelecao::CobrarIntensidade => saldo <= 0,
            Prelecao::PedirCalma => {
                saldo > 0 || estado.atuacoes.get(&id).is_some_and(|a| a.amarelos > 0)
            }
        };
        let (animado, abalado) = if certa { FALA_CERTA } else { FALA_ERRADA };
        let sorteio = rng.below(10_000)?;
        let reacao = if sorteio < u32::from(animado) {
            Reacao::Animado
        } else if sorteio < u32::from(animado + abalado) {
            Reacao::Abalado
        } else {
            Reacao::Indiferente
        };
        reacoes.insert(id, reacao);
        eventos.push(GameEventKind::PrelecaoOuvida {
            lance: estado.lance(lado, id),
            reacao,
        });
    }
    let em_campo_max = estado.leis.jogadores_em_campo;
    let time = &mut estado.times[lado];
    for j in time
        .jogadores
        .iter_mut()
        .chain(time.fora.iter_mut().map(|f| &mut f.0))
    {
        match reacoes.get(&j.id) {
            Some(Reacao::Indiferente) | None => {}
            Some(reacao) => j.animar(reacao.efeito_bps()),
        }
    }
    time.recalcular(em_campo_max);
    Ok(eventos)
}

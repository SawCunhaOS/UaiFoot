//! O que o pre-jogo e o pos-jogo mostram alem do confronto e do placar
//! (telas 25, 28 e 48): a forca por setor, a chance pelo motor e o banco antes
//! da bola rolar; os efeitos da partida (torcida, diretoria, bilheteria e
//! lesoes) depois do apito final. Fica fora de `match_live.rs` para que o
//! [`PreMatchDto`](crate::dto::PreMatchDto) siga como esta: a tela le as duas
//! projecoes lado a lado.

use uaifoot_core::rules::Position;
use uaifoot_core::{
    DiaAberto, GameEventKind, MatchPhase, Money, PlayerId, Setor, World, forca_efetiva_posicao,
    step_minute,
};

use crate::views::home::contrato_de_clube;
use crate::views::squad::posicao_principal;
use crate::views::tactics::{codigo, percentual};
use crate::{EngineError, GameSession};

/// Simulacoes da chance pelo motor: cada uma vale 2 pontos percentuais.
/// Custa umas 50 partidas inteiras: a tela pede uma vez ao abrir o pre-jogo.
// ponytail: Monte Carlo com amostra fixa; subir se a chance oscilar demais
// entre duas escalacoes parecidas
pub const SIMULACOES_DA_CHANCE: u32 = 50;

/// A forca media (`0..=100`) dos titulares em cada setor do campo. O goleiro
/// conta na defesa. Setor sem titular vale 0.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ForcaPorSetor {
    pub defesa: u8,
    pub meio: u8,
    pub ataque: u8,
}

/// Um reserva inscrito para a partida.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReservaView {
    pub jogador: PlayerId,
    pub nome: String,
    /// Codigo da posicao principal (`"GOL"`, `"ZAG"`...).
    pub pos: String,
    /// Forca na posicao principal, `0..=100`.
    pub forca: u8,
}

/// Um lado do pre-jogo: setores e banco.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LadoExtrasView {
    pub setores: ForcaPorSetor,
    /// O banco inscrito, na ordem da inscricao (do adversario, o provavel).
    pub banco: Vec<ReservaView>,
}

/// A chance do usuario em percentual; a soma e sempre 100.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ChanceView {
    pub vitoria: u8,
    pub empate: u8,
    pub derrota: u8,
}

/// O que o pre-jogo mostra alem do [`PreMatchDto`](crate::dto::PreMatchDto).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PreJogoExtrasView {
    /// Mandante e visitante.
    pub lados: [LadoExtrasView; 2],
    /// Do ponto de vista do usuario; `None` quando a partida dele nao foi
    /// instanciada (W.O.).
    pub chance: Option<ChanceView>,
}

/// O setor em que a posicao joga: a mesma divisao de [`Setor::natural`], com o
/// goleiro na defesa.
fn setor_da_posicao(p: Position) -> Setor {
    match p {
        Position::Gol | Position::Zag | Position::Ld | Position::Le | Position::Ala => {
            Setor::Defesa
        }
        Position::Vol | Position::Mc | Position::Mei => Setor::Meio,
        Position::Pd | Position::Pe | Position::Sa | Position::Ca => Setor::Ataque,
    }
}

/// A media da forca de cada setor, na mesma escala do `averageStrength` do
/// pre-jogo ([`forca_efetiva_posicao`] na posicao em que o titular joga).
pub fn forca_por_setor(
    world: &World,
    titulares: &[(Position, PlayerId)],
) -> Result<ForcaPorSetor, EngineError> {
    // [defesa, meio, ataque]: (soma, quantos)
    let mut acc = [(0u32, 0u32); 3];
    for &(pos, id) in titulares {
        let p = world.jogadores.get(id)?;
        let i = match setor_da_posicao(pos) {
            Setor::Goleiro | Setor::Defesa => 0,
            Setor::Meio => 1,
            Setor::Ataque => 2,
        };
        acc[i].0 += u32::from(percentual(forca_efetiva_posicao(
            p,
            pos,
            &world.regras_jogadores,
        )));
        acc[i].1 += 1;
    }
    // media de valores ate 100: cabe em u8
    let media = |(s, n): (u32, u32)| s.checked_div(n).unwrap_or(0) as u8;
    Ok(ForcaPorSetor {
        defesa: media(acc[0]),
        meio: media(acc[1]),
        ataque: media(acc[2]),
    })
}

/// A chance de vitoria, empate e derrota do lado `lado`: a partida aberta
/// jogada [`SIMULACOES_DA_CHANCE`] vezes pela politica padrao, cada vez com uma
/// seed derivada da do save. Nao muda o estado; o mesmo dia da a mesma chance.
/// Empate e o placar igual ao fim do jogo, antes de uma disputa de penaltis.
pub fn chance_pelo_motor(
    world: &World,
    dia: &DiaAberto,
    lado: usize,
    seed: u64,
) -> Result<Option<ChanceView>, EngineError> {
    let Some(base) = dia.do_usuario() else {
        return Ok(None);
    };
    let mut base = base.clone();
    // ninguem no comando: as pausas do usuario nao travam a simulacao
    base.usuario = None;
    let (mut v, mut e) = (0u32, 0u32);
    for i in 0..SIMULACOES_DA_CHANCE {
        let mut s = base.clone();
        let semente = seed
            .wrapping_add(u64::from(i) + 1)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        while s.fase != MatchPhase::Encerrada {
            step_minute(world, &mut s, semente)?;
        }
        let meus = s.times[lado].gols;
        let deles = s.times[1 - lado].gols;
        match meus.cmp(&deles) {
            std::cmp::Ordering::Greater => v += 1,
            std::cmp::Ordering::Equal => e += 1,
            std::cmp::Ordering::Less => {}
        }
    }
    // cada simulacao vale 100 / N pontos; a derrota fecha a soma em 100
    let pct = |n: u32| (n * 100 / SIMULACOES_DA_CHANCE) as u8;
    let (vitoria, empate) = (pct(v), pct(e));
    Ok(Some(ChanceView {
        vitoria,
        empate,
        derrota: 100 - vitoria - empate,
    }))
}

fn banco(world: &World, reservas: &[PlayerId]) -> Result<Vec<ReservaView>, EngineError> {
    reservas
        .iter()
        .map(|&id| {
            let p = world.jogadores.get(id)?;
            let pos = posicao_principal(world, p);
            Ok(ReservaView {
                jogador: id,
                nome: world.nomes.get(p.nome)?.to_owned(),
                pos: codigo(pos),
                forca: percentual(forca_efetiva_posicao(p, pos, &world.regras_jogadores)),
            })
        })
        .collect()
}

/// A forca por setor, o banco dos dois lados e a chance pelo motor do
/// pre-jogo aberto; `None` sem sessao ou depois que a bola rolou. So le o
/// estado.
pub fn pre_jogo_extras_view(
    session: Option<&GameSession>,
) -> Result<Option<PreJogoExtrasView>, EngineError> {
    let Some(session) = session else {
        return Ok(None);
    };
    let Some(dia) = session.pre_jogo() else {
        return Ok(None);
    };
    let Some(lado) = dia
        .do_usuario()
        .and_then(|s| s.usuario.as_ref())
        .map(|u| u.lado)
    else {
        return Ok(None);
    };
    let state = session.sim_state();
    let world = &state.world;
    let lado_de = |l: usize| -> Result<LadoExtrasView, EngineError> {
        let inscritos = &dia.inscritos[l];
        Ok(LadoExtrasView {
            setores: forca_por_setor(world, &inscritos.titulares)?,
            banco: banco(world, &inscritos.reservas)?,
        })
    };
    Ok(Some(PreJogoExtrasView {
        lados: [lado_de(0)?, lado_de(1)?],
        chance: chance_pelo_motor(world, dia, lado, state.opcoes_fixas.seed)?,
    }))
}

/// Um atleta do usuario que se lesionou na partida.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LesaoView {
    pub jogador: PlayerId,
    pub nome: String,
    pub minuto: u8,
    /// Dias fora a partir de hoje (`0`: ja sarou).
    pub dias: u16,
}

/// O que a partida deixou para o clube do usuario (o cartao "Efeitos" da
/// tela 28).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EfeitosPartidaView {
    /// Quanto a confianca da torcida e da diretoria mudou no dia do jogo
    /// (pontos de `0..=100`). Num dia 1 entra tambem a revisao mensal do caixa
    /// e do ingresso, que corre no mesmo fechamento. `None` sem contrato de
    /// clube (selecao, modo livre sem clube).
    pub torcida: Option<i16>,
    pub diretoria: Option<i16>,
    /// A renda do jogo; so o mandante recebe, `None` fora de casa.
    pub bilheteria: Option<Money>,
    /// Lesoes do clube do usuario na partida, na ordem em que aconteceram.
    pub lesoes: Vec<LesaoView>,
}

/// A confianca `[torcida, diretoria]` do contrato de clube do usuario hoje.
pub(crate) fn confianca_do_usuario(world: &World) -> Option<[u8; 2]> {
    contrato_de_clube(world).map(|(_, c)| [c.fan_confidence, c.board_confidence])
}

/// Os efeitos da ultima partida ao vivo do usuario, para o pos-jogo; `None`
/// fora do pos-jogo (antes do proximo avanco).
pub fn efeitos_da_partida_view(
    session: Option<&GameSession>,
) -> Result<Option<EfeitosPartidaView>, EngineError> {
    let Some(session) = session else {
        return Ok(None);
    };
    let Some(dia) = session.dia_encerrado() else {
        return Ok(None);
    };
    let state = session.sim_state();
    let world = &state.world;
    let fixture = world.partidas.get(dia.partida)?;
    let lado = dia
        .do_usuario()
        .and_then(|s| s.usuario.as_ref())
        .map_or(0, |u| u.lado);
    let clube = dia.inscritos[lado].clube;
    let (torcida, diretoria) = match (
        session.confianca_antes_do_jogo(),
        confianca_do_usuario(world),
    ) {
        (Some([t0, d0]), Some([t1, d1])) => (
            Some(i16::from(t1) - i16::from(t0)),
            Some(i16::from(d1) - i16::from(d0)),
        ),
        _ => (None, None),
    };
    let em_casa = fixture.mandante == clube && world.gestao.financas.contains_key(&clube);
    let bilheteria = em_casa.then(|| {
        uaifoot_core::gestao::estadio::publico(world, state.opcoes_fixas.seed, fixture).renda
    });
    let mut lesoes = Vec::new();
    let eventos = dia
        .jogos
        .iter()
        .find(|j| j.partida == dia.partida)
        .map_or(&[][..], |j| j.eventos.as_slice());
    for e in eventos {
        if let GameEventKind::JogadorLesionado(l) = e
            && l.clube == clube
        {
            let p = world.jogadores.get(l.jogador)?;
            lesoes.push(LesaoView {
                jogador: l.jogador,
                nome: world.nomes.get(p.nome)?.to_owned(),
                minuto: l.minuto,
                dias: p.estado.lesao,
            });
        }
    }
    Ok(Some(EfeitosPartidaView {
        torcida,
        diretoria,
        bilheteria,
        lesoes,
    }))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::error::Error;

    use uaifoot_core::{ClubId, UserCommand};

    use super::*;
    use crate::{AdvanceOutcome, FixedSaveOptions, ModoJogo, new_game_com_ficha};

    type TestResult = Result<(), Box<dyn Error>>;

    /// Um jogo com o clube 0, parado no primeiro pre-jogo do usuario.
    pub(crate) fn sessao_em_pre_jogo(seed: u64) -> Result<GameSession, Box<dyn Error>> {
        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let opcoes = FixedSaveOptions {
            pack_id: String::new(),
            seed,
            modo: ModoJogo::Livre,
            selecao_alvo: None,
        };
        let ficha = crate::session::ficha_de_referencia();
        let mut s = new_game_com_ficha(&pack, seed, opcoes, "padrao", ficha)?;
        s.send(UserCommand::EscolherClube { clube: ClubId(0) })?;
        for _ in 0..366 {
            if matches!(s.advance()?, AdvanceOutcome::PreMatch(_)) {
                return Ok(s);
            }
        }
        Err("sem jogo do usuario em um ano".into())
    }

    #[test]
    fn pre_jogo_extras_is_deterministic_and_read_only() -> TestResult {
        let s = sessao_em_pre_jogo(42)?;
        let hash = s.content_hash()?;
        let v = pre_jogo_extras_view(Some(&s))?.ok_or("sem pre-jogo")?;
        assert_eq!(Some(&v), pre_jogo_extras_view(Some(&s))?.as_ref());
        assert_eq!(s.content_hash()?, hash);
        let c = v.chance.ok_or("sem chance")?;
        assert_eq!(
            u32::from(c.vitoria) + u32::from(c.empate) + u32::from(c.derrota),
            100
        );
        for lado in &v.lados {
            assert!(lado.setores.defesa > 0 && lado.setores.meio > 0 && lado.setores.ataque > 0);
            assert!(lado.setores.defesa <= 100 && lado.setores.ataque <= 100);
        }
        let dia = s.pre_jogo().ok_or("sem dia")?;
        assert_eq!(v.lados[0].banco.len(), dia.inscritos[0].reservas.len());
        Ok(())
    }

    #[test]
    fn sector_strength_averages_each_line_with_the_keeper_in_defense() -> TestResult {
        let s = sessao_em_pre_jogo(7)?;
        let world = &s.sim_state().world;
        let dia = s.pre_jogo().ok_or("sem dia")?;
        let (pos, id) = *dia.inscritos[0]
            .titulares
            .iter()
            .find(|(p, _)| *p == Position::Gol)
            .ok_or("sem goleiro")?;
        let so_goleiro = forca_por_setor(world, &[(pos, id)])?;
        let p = world.jogadores.get(id)?;
        let esperado = percentual(forca_efetiva_posicao(p, pos, &world.regras_jogadores));
        assert_eq!(
            so_goleiro,
            ForcaPorSetor {
                defesa: esperado,
                meio: 0,
                ataque: 0
            }
        );
        Ok(())
    }

    #[test]
    fn match_effects_show_after_the_final_whistle_only() -> TestResult {
        let mut s = sessao_em_pre_jogo(42)?;
        assert_eq!(efeitos_da_partida_view(Some(&s))?, None);
        s.pular_partida()?;
        let v = efeitos_da_partida_view(Some(&s))?.ok_or("sem pos-jogo")?;
        let dia = s.dia_encerrado().ok_or("sem dia")?;
        let world = &s.sim_state().world;
        let casa = world.partidas.get(dia.partida)?.mandante == ClubId(0);
        assert_eq!(v.bilheteria.is_some(), casa);
        // modo livre: sem contrato de clube nao ha confianca a comparar, ou ha
        // as duas
        assert_eq!(v.torcida.is_some(), v.diretoria.is_some());
        Ok(())
    }
}

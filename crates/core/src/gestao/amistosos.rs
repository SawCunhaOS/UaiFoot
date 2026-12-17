//! Story 10.6: amistosos marcados pelo usuário.
//!
//! O amistoso é uma partida sem fase: entra na agenda (e no ao vivo) como as
//! outras, rende bilheteria ao mandante e desgaste, mas nunca soma pontos em
//! tabela nenhuma.
//!
//! Os torneios curtos ficam em [`super::torneio`]: os do usuário (FR-60) e
//! o convite de um clube da IA na pré-temporada.

use crate::{ClubId, CoreError, Date, Fixture, MatchId, TipoPartida, World};

/// Erro de validação de um amistoso.
fn invalido(motivo: &'static str) -> CoreError {
    CoreError::AcaoInvalida { motivo }
}

/// O clube já tem partida na data?
pub fn ocupado(world: &World, clube: ClubId, data: Date) -> bool {
    world
        .partidas
        .iter()
        .any(|(_, f)| f.data == data && (f.mandante == clube || f.visitante == clube))
}

/// Confere a marcação: data futura e livre para os dois, adversário de clube.
pub fn validar_marcacao(
    world: &World,
    clube: ClubId,
    adversario: ClubId,
    data: Date,
    checar_fila: bool,
) -> Result<(), CoreError> {
    if clube == adversario {
        return Err(invalido("o clube não joga contra si mesmo"));
    }
    if data <= world.data {
        return Err(invalido("data passada"));
    }
    for c in [clube, adversario] {
        if world.clubes.get(c)?.selecao.is_some() {
            return Err(invalido("amistoso só entre clubes"));
        }
        if ocupado(world, c, data) {
            return Err(invalido("data ocupada por outro jogo"));
        }
    }
    // dois pedidos para o mesmo dia na fila (na execução o próprio está nela)
    let na_fila = checar_fila
        && super::amistosos_na_fila(world)
            .any(|(c, a, d)| d == data && [c, a].iter().any(|x| *x == clube || *x == adversario));
    if na_fila {
        return Err(invalido("data ocupada por outro jogo"));
    }
    Ok(())
}

/// A partida do amistoso.
pub fn partida(world: &World, mandante: ClubId, visitante: ClubId, data: Date) -> Fixture {
    Fixture {
        data,
        mandante,
        visitante,
        tipo: TipoPartida::Amistoso,
        regras: world.regras.keys().next().cloned().unwrap_or_default(),
        fase: None,
        resultado: None,
        notas: Vec::new(),
        publico: 0,
    }
}

/// O amistoso do clube que ainda pode ser cancelado.
pub fn validar_cancelamento(world: &World, clube: ClubId, id: MatchId) -> Result<(), CoreError> {
    let f = world.partidas.get(id)?;
    let do_clube = f.mandante == clube || f.visitante == clube;
    if f.tipo != TipoPartida::Amistoso || f.fase.is_some() || !do_clube {
        return Err(invalido("não é amistoso do clube"));
    }
    if f.resultado.is_some() || f.data <= world.data {
        return Err(invalido("o amistoso já foi jogado"));
    }
    Ok(())
}

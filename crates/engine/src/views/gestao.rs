//! Épico 10: Views de treino, base e finanças do clube do usuário.

use uaifoot_core::{
    Atividade, ClubId, Date, PedidoClube, PlanoTreino, Previsao, UserCommand, World,
    clube_do_usuario, plano_do_clube, prever,
};

/// Story 10.4: o plano de treino do clube e o efeito previsto no próximo jogo.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreinoView {
    pub clube: ClubId,
    pub plano: PlanoTreino,
    /// O clube segue o plano padrão (nunca definiu um).
    pub padrao: bool,
    /// Os próximos sete dias a partir de hoje: data, atividade do plano e se há
    /// jogo do clube (dia fixo, sem treino).
    pub semana: Vec<(Date, Atividade, bool)>,
    pub previsao: Previsao,
}

/// O treino do clube do usuário; `None` sem clube.
pub fn treino_view(world: &World) -> Option<TreinoView> {
    let clube = clube_do_usuario(world)?;
    // o pedido na fila vale já na tela: entra no próximo avanço
    let pendente = world
        .comandos_do_usuario
        .iter()
        .rev()
        .find_map(|c| match c {
            UserCommand::Clube(PedidoClube::DefinirTreino { clube: c, plano }) if *c == clube => {
                Some(plano.clone())
            }
            _ => None,
        });
    let plano = match &pendente {
        Some(p) => p.clone().unwrap_or_default(),
        None => plano_do_clube(world, clube),
    };
    let semana = (0..7)
        .filter_map(|n| world.data.add_days(n).ok())
        .map(|d| {
            let jogo = world
                .partidas
                .iter()
                .any(|(_, f)| f.data == d && (f.mandante == clube || f.visitante == clube));
            (d, plano.semana[d.weekday() as usize], jogo)
        })
        .collect();
    Some(TreinoView {
        clube,
        padrao: match &pendente {
            Some(p) => p.is_none(),
            None => !world.gestao.treinos.contains_key(&clube),
        },
        previsao: prever(world, clube, &plano),
        semana,
        plano,
    })
}

#[cfg(test)]
#[path = "gestao_tests.rs"]
mod tests;

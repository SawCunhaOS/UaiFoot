//! Épico 10: Views de treino, base e finanças do clube do usuário.

use uaifoot_core::{
    Atividade, ClubId, Date, PedidoClube, PlanoTreino, Previsao, UserCommand, World,
    clube_do_usuario, plano_do_clube, prever,
};

/// As contas do core, para hosts e testes que não dependem dele.
pub use uaifoot_core::gestao::financas;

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

/// Um amistoso marcado do clube do usuário.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmistosoView {
    pub partida: uaifoot_core::MatchId,
    pub data: Date,
    pub adversario: String,
    pub em_casa: bool,
}

/// Story 10.6: o que o modal de amistoso precisa.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmistososView {
    pub clube: ClubId,
    /// Os amistosos ainda por jogar.
    pub marcados: Vec<AmistosoView>,
    /// Os próximos 60 dias sem jogo do clube (nem pedido na fila).
    pub datas_livres: Vec<Date>,
    /// Os clubes do mundo: `(id, nome, divisão 1..=5)`, os da divisão do clube
    /// primeiro, depois por distância de divisão e nome.
    pub adversarios: Vec<(ClubId, String, u8)>,
}

pub fn amistosos_view(world: &World) -> Option<AmistososView> {
    let clube = clube_do_usuario(world)?;
    let nome = |c| super::competitions::nome_clube(world, c);
    let marcados = world
        .partidas
        .iter()
        .filter(|(_, f)| {
            f.tipo == uaifoot_core::TipoPartida::Amistoso
                && f.fase.is_none()
                && f.resultado.is_none()
                && f.data > world.data
                && (f.mandante == clube || f.visitante == clube)
        })
        .map(|(id, f)| AmistosoView {
            partida: id,
            data: f.data,
            em_casa: f.mandante == clube,
            adversario: nome(if f.mandante == clube {
                f.visitante
            } else {
                f.mandante
            }),
        })
        .collect();
    let fila: Vec<Date> = uaifoot_core::amistosos_na_fila(world)
        .filter(|(c, a, _)| *c == clube || *a == clube)
        .map(|(_, _, d)| d)
        .collect();
    let datas_livres = (1..=60)
        .filter_map(|n| world.data.add_days(n).ok())
        .filter(|d| {
            !uaifoot_core::gestao::amistosos::ocupado(world, clube, *d) && !fila.contains(d)
        })
        .collect();
    let regras = world.regras_carreira().ok();
    let mut adversarios: Vec<_> = world
        .clubes
        .iter()
        .filter(|(id, c)| *id != clube && c.selecao.is_none())
        .map(|(id, c)| {
            let d = regras.map_or(5, |r| uaifoot_core::divisao_do_clube(world, c, &r.ofertas));
            (id, nome(id), d)
        })
        .collect();
    let minha = match (world.clubes.get(clube), regras) {
        (Ok(c), Some(r)) => uaifoot_core::divisao_do_clube(world, c, &r.ofertas),
        _ => 5,
    };
    adversarios.sort_by_key(|a| (a.2.abs_diff(minha), a.2, a.1.clone()));
    Some(AmistososView {
        clube,
        marcados,
        datas_livres,
        adversarios,
    })
}

/// Story 10.7: as contas do clube do usuário.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FinancasView {
    pub clube: ClubId,
    pub caixa: uaifoot_core::Money,
    /// A folha que sai no próximo dia 1.
    pub folha_mensal: uaifoot_core::Money,
    /// Os lançamentos do mês corrente.
    pub mes: Vec<(
        uaifoot_core::gestao::financas::Categoria,
        uaifoot_core::Money,
    )>,
    /// Os últimos meses fechados, o mais recente primeiro.
    pub historico: Vec<uaifoot_core::gestao::financas::RelatorioMensal>,
    pub receita_anual: uaifoot_core::Money,
    /// FR-52: a dívida em aberto e o teto do banco hoje.
    pub emprestimo: Option<financas::Emprestimo>,
    pub teto_emprestimo: uaifoot_core::Money,
    /// Story 10.8: meses seguidos fechados no vermelho.
    pub meses_vermelho: u8,
    /// Story 10.8: verba de reforços (o caixa acima de três folhas) e teto da
    /// folha mensal (70% da receita média), que a diretoria cobra.
    pub orcamento: uaifoot_core::Money,
    pub teto_salarial: uaifoot_core::Money,
    /// Story 10.8: em crise a diretoria veta contratações.
    ///
    /// ponytail: ainda não há mercado de transferências que o respeite.
    pub transfer_ban: bool,
}

pub fn financas_view(world: &World) -> Option<FinancasView> {
    use uaifoot_core::gestao::financas::{folha, regras};
    let clube = clube_do_usuario(world)?;
    let f = world.gestao.financas.get(&clube)?;
    let folha_mensal = folha(world, &regras(world), clube);
    Some(FinancasView {
        clube,
        caixa: f.caixa,
        folha_mensal,
        mes: f.mes.iter().map(|(&c, &v)| (c, v)).collect(),
        historico: f.historico.iter().rev().take(12).cloned().collect(),
        receita_anual: f.receita_anual(),
        emprestimo: f.emprestimo,
        teto_emprestimo: if f.emprestimo.is_some() {
            uaifoot_core::Money::ZERO
        } else {
            financas::teto_emprestimo(world, clube)
        },
        meses_vermelho: f.meses_vermelho,
        orcamento: uaifoot_core::Money((f.caixa.0 - 3 * folha_mensal.0).max(0)),
        teto_salarial: uaifoot_core::Money(financas::receita_base(world, clube).0 * 7 / 120),
        transfer_ban: f.meses_vermelho >= financas::regras(world).meses_venda_forcada,
    })
}

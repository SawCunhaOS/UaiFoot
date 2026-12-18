//! Épico 10: Views de treino, base e finanças do clube do usuário.

use std::collections::BTreeSet;

use uaifoot_core::{
    Atividade, ClubId, CompetitionId, Date, PedidoClube, PlanoTreino, Previsao, UserCommand, World,
    clube_do_usuario, plano_do_auxiliar, plano_do_clube, prever,
};

/// As contas do core, para hosts e testes que não dependem dele.
pub use uaifoot_core::gestao::{estadio, financas, patrocinio};

/// Story 10.4: o plano de treino do clube e o efeito previsto no próximo jogo.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreinoView {
    pub clube: ClubId,
    pub plano: PlanoTreino,
    /// O clube segue o plano padrão (nunca definiu um).
    pub padrao: bool,
    /// FR-56: o auxiliar planeja o treino (`plano` é o dele).
    pub delegado: bool,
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
    // a delegacao na fila tambem vale ja na tela; a ultima palavra ganha
    let delegado = world
        .comandos_do_usuario
        .iter()
        .rev()
        .find_map(|c| match c {
            UserCommand::Clube(PedidoClube::DelegarTreino { clube: c, delegar }) if *c == clube => {
                Some(*delegar)
            }
            UserCommand::Clube(PedidoClube::DefinirTreino { clube: c, .. }) if *c == clube => {
                Some(false)
            }
            _ => None,
        })
        .unwrap_or_else(|| world.gestao.treino_delegado.contains(&clube));
    let plano = match &pendente {
        _ if delegado => plano_do_auxiliar(world, clube),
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
        delegado,
        padrao: !delegado
            && match &pendente {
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
pub(crate) mod tests;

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
    /// Os clubes do mundo: `(id, nome, divisão 1..=5)`. Item 28 de
    /// 16/12/2026: por distância de divisão, depois os da mesma região (estado
    /// ou país) e, dentro disso, um sorteio pela seed e pela data, para a
    /// lista mudar de um dia para o outro. Fora os adversários dos amistosos já
    /// marcados ou na fila e o do último amistoso jogado.
    pub adversarios: Vec<(ClubId, String, u8)>,
    /// Item 28: os pedidos de amistoso na fila, `(data, em casa, adversário)`;
    /// viram partida quando o dia avança.
    pub na_fila: Vec<(Date, bool, String)>,
}

/// A divisão do `clube` e os clubes que podem enfrentá-lo num amistoso:
/// `(id, nome, divisão)`, em ordem de ID.
fn adversarios_possiveis(world: &World, clube: ClubId) -> (u8, Vec<(ClubId, String, u8)>) {
    let regras = world.regras_carreira().ok();
    let divisao = |c| regras.map_or(5, |r| uaifoot_core::divisao_do_clube(world, c, &r.ofertas));
    let minha = world.clubes.get(clube).map_or(5, divisao);
    let todos = world
        .clubes
        .iter()
        .filter(|(id, c)| *id != clube && c.selecao.is_none())
        .map(|(id, c)| (id, super::competitions::nome_clube(world, id), divisao(c)))
        .collect();
    (minha, todos)
}

/// Item 28: o sorteio da lista de adversários (só a ordem; nada muda no mundo).
const PROPOSITO_ADVERSARIO_AMISTOSO: u32 = 900;

pub fn amistosos_view(state: &uaifoot_core::SimState) -> Option<AmistososView> {
    let world = &state.world;
    let seed = state.opcoes_fixas.seed;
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
    // os adversarios a nao repetir: amistosos por jogar, na fila e o ultimo
    let outro = |f: &uaifoot_core::Fixture| {
        if f.mandante == clube {
            f.visitante
        } else {
            f.mandante
        }
    };
    let amistosos_do_clube: Vec<_> = world
        .partidas
        .iter()
        .filter(|(_, f)| {
            f.tipo == uaifoot_core::TipoPartida::Amistoso
                && f.fase.is_none()
                && (f.mandante == clube || f.visitante == clube)
        })
        .collect();
    let ultimo = amistosos_do_clube
        .iter()
        .filter(|(_, f)| f.resultado.is_some())
        .max_by_key(|(id, f)| (f.data, id.0))
        .map(|(_, f)| outro(f));
    let fila_do_clube: Vec<(ClubId, ClubId, Date)> = uaifoot_core::amistosos_na_fila(world)
        .filter(|(c, a, _)| *c == clube || *a == clube)
        .collect();
    let evitar: BTreeSet<ClubId> = amistosos_do_clube
        .iter()
        .filter(|(_, f)| f.resultado.is_none())
        .map(|(_, f)| outro(f))
        .chain(
            fila_do_clube
                .iter()
                .map(|&(c, a, _)| if c == clube { a } else { c }),
        )
        .chain(ultimo)
        .collect();
    let na_fila = world
        .comandos_do_usuario
        .iter()
        .filter_map(|c| match c {
            UserCommand::Clube(PedidoClube::MarcarAmistoso {
                clube: c,
                adversario,
                data,
                em_casa,
            }) if *c == clube => Some((*data, *em_casa, nome(*adversario))),
            _ => None,
        })
        .collect();
    let meu = world.clubes.get(clube).ok();
    let mesma_regiao = |c: &uaifoot_core::Club| {
        meu.is_some_and(|m| match (&m.estado, &c.estado) {
            (Some(a), Some(b)) => a == b,
            _ => m.pais == c.pais,
        })
    };
    let sorteio = |id: ClubId| {
        use uaifoot_core::rng::Rng;
        uaifoot_core::SeedTree::stream(
            seed,
            uaifoot_core::SystemTag::Clube,
            PROPOSITO_ADVERSARIO_AMISTOSO,
            world.data,
            id.0,
            None,
        )
        .next_u32()
    };
    let (minha, todos) = adversarios_possiveis(world, clube);
    let mut adversarios: Vec<_> = todos
        .into_iter()
        .filter(|a| !evitar.contains(&a.0))
        .map(|a| {
            let regiao = world.clubes.get(a.0).is_ok_and(mesma_regiao);
            ((a.2.abs_diff(minha), !regiao, sorteio(a.0)), a)
        })
        .collect();
    adversarios.sort_by_key(|(k, a)| (*k, a.0));
    Some(AmistososView {
        clube,
        marcados,
        datas_livres,
        adversarios: adversarios.into_iter().map(|(_, a)| a).collect(),
        na_fila,
    })
}

/// FR-60: um jogo do torneio amistoso.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JogoTorneioView {
    pub data: Date,
    pub mandante: String,
    pub visitante: String,
    pub placar: Option<[u8; 2]>,
}

/// FR-60: o torneio amistoso do usuário (o mais recente).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TorneioView {
    pub nome: String,
    pub mata_mata: bool,
    /// `(clube, nome, pontos, jogos, saldo)`, do primeiro ao último.
    pub tabela: Vec<(ClubId, String, u16, u16, i32)>,
    pub jogos: Vec<JogoTorneioView>,
    pub campeao: Option<String>,
}

/// FR-60: o torneio mais recente do clube do usuário.
pub fn torneio_view(world: &World) -> Option<TorneioView> {
    let clube = clube_do_usuario(world)?;
    let t = world
        .gestao
        .torneios
        .iter()
        .rev()
        .find(|t| t.clubes.contains(&clube))?;
    let nome = |c| super::competitions::nome_clube(world, c);
    let tabela = uaifoot_core::gestao::torneio::classificacao(world, t)
        .into_iter()
        .map(|l| (l.clube, nome(l.clube), l.pontos, l.jogos, l.saldo))
        .collect();
    let jogos = t
        .partidas
        .iter()
        .filter_map(|&id| world.partidas.get(id).ok())
        .map(|f| JogoTorneioView {
            data: f.data,
            mandante: nome(f.mandante),
            visitante: nome(f.visitante),
            placar: f.resultado.map(|r| [r.gols_mandante, r.gols_visitante]),
        })
        .collect();
    Some(TorneioView {
        nome: t.nome.clone(),
        mata_mata: t.mata_mata,
        tabela,
        jogos,
        campeao: t.campeao.map(nome),
    })
}

/// FR-60: um torneio pronto para pedir, com os convidados que aceitam (os mais
/// próximos da divisão) e a primeira data que serve a todos; `None` se nada
/// serve. `clubes` é 3 ou 4.
pub fn proposta_torneio(
    state: &uaifoot_core::SimState,
    clubes: usize,
    mata_mata: bool,
) -> Option<uaifoot_core::gestao::PedidoClube> {
    use uaifoot_core::gestao::torneio::aceita;
    let world = &state.world;
    let v = amistosos_view(state)?;
    // o torneio pede datas livres para todos: todos os clubes na ordem estavel
    // (divisao e nome), nao o sorteio dos amistosos avulsos (item 28)
    let (minha, mut ordem) = adversarios_possiveis(world, v.clube);
    ordem.sort_by_key(|a| (a.2.abs_diff(minha), a.2, a.1.clone()));
    let convidados: Vec<ClubId> = ordem
        .iter()
        .map(|a| a.0)
        .filter(|&c| aceita(world, v.clube, c))
        .take(clubes.saturating_sub(1))
        .collect();
    let nome = format!(
        "Taça {} {}",
        super::competitions::nome_clube(world, v.clube),
        world.season
    );
    v.datas_livres.iter().find_map(|&inicio| {
        let pedido = uaifoot_core::gestao::PedidoClube::CriarTorneio {
            clube: v.clube,
            nome: nome.clone(),
            convidados: convidados.clone(),
            mata_mata,
            inicio,
        };
        uaifoot_core::gestao::validar(world, &pedido)
            .is_ok()
            .then_some(pedido)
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
    /// Story 10.8: verba de reforços (o caixa acima de três folhas, até o
    /// que resta do orçamento da virada) e teto da folha mensal fixado na
    /// virada, que a diretoria cobra.
    pub orcamento: uaifoot_core::Money,
    pub teto_salarial: uaifoot_core::Money,
    /// Story 10.8: em crise a diretoria veta contratações; o mercado
    /// (épico 11) respeita.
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
        orcamento: uaifoot_core::mercado::ofertas::orcamento(world, clube),
        teto_salarial: financas::teto_folha(world, clube),
        transfer_ban: uaifoot_core::mercado::ofertas::transfer_ban(world, clube),
    })
}

/// Story 12.5: um setor do estádio na tela Meu clube.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SetorView {
    pub setor: uaifoot_core::gestao::estadio::SetorEstadio,
    pub lugares: u32,
    /// Abertos hoje (obra fecha parte do setor).
    pub disponiveis: u32,
    pub preco: i64,
    pub referencia: i64,
    pub publico: u32,
}

/// Story 12.5: uma obra da lista, com custo e prazo.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObraView {
    pub tipo: uaifoot_core::gestao::estadio::TipoObra,
    pub custo: uaifoot_core::Money,
    pub dias: u16,
    /// Pronta nesta data, se em andamento.
    pub fim: Option<Date>,
    /// O motivo de não poder começar hoje.
    pub bloqueio: Option<&'static str>,
}

/// Story 12.5: uma cota, com contrato ou proposta.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CotaView {
    pub cota: uaifoot_core::gestao::patrocinio::Cota,
    pub marca: String,
    pub termos: uaifoot_core::gestao::patrocinio::Termos,
    /// Contrato: meses a pagar, o já pago e o que falta conquistar (fixo
    /// restante e bônus da meta).
    pub contrato: Option<(u8, uaifoot_core::Money, uaifoot_core::Money)>,
    /// Proposta: o prazo da resposta.
    pub prazo: Option<Date>,
    /// Já há pedido do usuário na fila para a cota.
    pub pedido: bool,
}

/// Story 12.5: a tela Meu clube.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MeuClubeView {
    pub clube: ClubId,
    pub nome: String,
    pub estadio: String,
    pub config: uaifoot_core::gestao::estadio::ConfigEstadio,
    pub setores: Vec<SetorView>,
    /// O jogo em casa da projeção: o próximo, ou um de liga hoje.
    pub contra: Option<String>,
    pub publico: uaifoot_core::gestao::estadio::Publico,
    pub fator_casa_bps: u32,
    pub gramado: u8,
    pub iluminacao: bool,
    pub cobertura: bool,
    pub altitude_m: u16,
    pub cumpre_exigencias: bool,
    pub ct: u8,
    pub base: u8,
    pub nivel_max: u8,
    pub obras: Vec<ObraView>,
    pub cotas: Vec<CotaView>,
    /// Diretoria: perfil, confiança da diretoria e da torcida.
    pub perfil: uaifoot_core::rules::BoardProfile,
    pub confianca: Option<(u8, u8)>,
    /// Títulos do clube: `(ano, competição, id)`, o mais novo primeiro; o id
    /// acha a taça do pack (frente BF).
    pub trofeus: Vec<(u16, String, CompetitionId)>,
}

pub fn meu_clube_view(world: &World, seed: u64) -> Option<MeuClubeView> {
    use uaifoot_core::gestao::{estadio as e, patrocinio as pt};
    let clube = clube_do_usuario(world)?;
    let c = world.clubes.get(clube).ok()?;
    let r = e::regras(world);
    let est = e::estadio(world, clube);
    let config = e::config_pendente(world, clube);
    // a projeção: o próximo jogo em casa ou um de liga hoje contra o primeiro rival
    let proximo = world
        .partidas
        .iter()
        .filter(|(_, f)| f.mandante == clube && f.resultado.is_none() && f.data >= world.data)
        .min_by_key(|(id, f)| (f.data, *id))
        .map(|(_, f)| f.clone());
    let jogo = proximo.clone().unwrap_or(uaifoot_core::Fixture {
        data: world.data,
        mandante: clube,
        visitante: clube,
        tipo: uaifoot_core::TipoPartida::Liga,
        regras: String::new(),
        fase: None,
        resultado: None,
        notas: Vec::new(),
        publico: 0,
    });
    // os preços da tela já com o pedido na fila
    let mut w2;
    let w = if config == e::config(world, clube) {
        world
    } else {
        w2 = world.clone();
        w2.gestao.config_estadio.insert(clube, config.clone());
        &w2
    };
    let publico = e::publico(w, seed, &jogo);
    let precos = e::precos(w, clube, jogo.fase.map(|x| x.competicao));
    let referencia = e::referencia(w, clube);
    let disponiveis = est.disponiveis(&r);
    let setores = e::SetorEstadio::ALL
        .iter()
        .enumerate()
        .map(|(i, &setor)| SetorView {
            setor,
            lugares: est.lugares[i],
            disponiveis: disponiveis[i],
            preco: precos[i],
            referencia: referencia[i],
            publico: publico.setores[i],
        })
        .collect();
    let obras = e::TipoObra::ALL
        .iter()
        .map(|&tipo| ObraView {
            tipo,
            custo: e::custo_obra(&r, &est, tipo),
            dias: r.obras[tipo.indice()].dias,
            fim: est.obras.iter().find(|o| o.tipo == tipo).map(|o| o.fim),
            bloqueio: e::validar_obra(world, clube, tipo)
                .err()
                .map(|err| match err {
                    uaifoot_core::CoreError::AcaoInvalida { motivo } => motivo,
                    _ => "indisponível",
                }),
        })
        .collect();
    let p = pt::do_clube(world, clube);
    let na_fila = |cota| {
        world.comandos_do_usuario.iter().any(|cmd| {
            matches!(cmd, UserCommand::Clube(
                PedidoClube::ResponderPatrocinio { cota: k, .. }
                | PedidoClube::RescindirPatrocinio { cota: k, .. }
            ) if *k == cota)
        })
    };
    let mut cotas = Vec::new();
    for cota in pt::Cota::ALL {
        if let Some(k) = p.contrato(cota) {
            let falta = k
                .termos
                .mensal
                .0
                .saturating_mul(i64::from(k.meses_restantes))
                + k.termos.bonus.0;
            cotas.push(CotaView {
                cota,
                marca: pt::nome_marca(cota, k.termos.marca),
                termos: k.termos,
                contrato: Some((k.meses_restantes, k.pago, uaifoot_core::Money(falta))),
                prazo: None,
                pedido: na_fila(cota),
            });
        } else if let Some(o) = p.oferta(cota) {
            cotas.push(CotaView {
                cota,
                marca: pt::nome_marca(cota, o.termos.marca),
                termos: o.termos,
                contrato: None,
                prazo: Some(o.prazo),
                pedido: na_fila(cota),
            });
        }
    }
    let confianca = world.contratos.iter().find_map(|(_, k)| {
        (k.employer == uaifoot_core::EmployerKind::Clube(clube) && k.ativo(world.data))
            .then_some((k.board_confidence, k.fan_confidence))
    });
    let nome = |id| super::competitions::nome_clube(world, id);
    let mut trofeus: Vec<(u16, String, CompetitionId)> = world
        .historico
        .recent_seasons
        .iter()
        .map(|(&ano, h)| (ano, &h.summary))
        .chain(
            world
                .historico
                .archived_seasons
                .iter()
                .map(|(&ano, s)| (ano, s)),
        )
        .flat_map(|(ano, s)| {
            s.competitions
                .iter()
                .filter(|(_, k)| k.campeao == Some(clube))
                .map(move |(id, _)| (ano, *id))
        })
        .map(|(ano, id)| {
            let comp = world
                .competicoes
                .get(id)
                .map_or_else(|_| "Competição".to_owned(), |k| k.def.nome.clone());
            (ano, comp, id)
        })
        .collect();
    trofeus.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let altitude_m = world.estadios.get(c.estadio).map_or(0, |s| s.altitude_m);
    Some(MeuClubeView {
        clube,
        nome: nome(clube),
        estadio: world
            .estadios
            .get(c.estadio)
            .ok()
            .and_then(|s| world.nomes.get(s.nome).ok())
            .unwrap_or_default()
            .to_owned(),
        contra: proximo.map(|f| nome(f.visitante)),
        fator_casa_bps: e::fator_casa_bps(w, seed, &jogo).unwrap_or(10_000),
        publico,
        setores,
        gramado: est.gramado,
        iluminacao: est.iluminacao,
        cobertura: est.cobertura,
        altitude_m,
        cumpre_exigencias: e::cumpre_exigencias(world, clube),
        ct: est.ct,
        base: est.base,
        nivel_max: r.nivel_max,
        obras,
        cotas,
        perfil: uaifoot_core::rules::BoardProfile::do_clube(clube.0),
        confianca,
        trofeus,
        config,
    })
}

/// Story 12.5: as metas de patrocínio em aberto do clube do usuário, para o
/// Início: a marca e as metas dela ([`metas_view`]).
pub fn metas_de_patrocinio(world: &World) -> Vec<(String, Vec<MetaView>)> {
    use uaifoot_core::gestao::patrocinio as pt;
    let Some(clube) = clube_do_usuario(world) else {
        return Vec::new();
    };
    pt::do_clube(world, clube)
        .contratos
        .iter()
        .map(|k| {
            (
                pt::nome_marca(k.termos.cota, k.termos.marca),
                metas_view(world, clube, &k.termos),
            )
        })
        .collect()
}

/// Itens 8 e 16 (16/12/2026): uma meta de patrocínio, o mínimo que o clube
/// precisa fazer na competição para ganhar o `bonus` da temporada.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetaView {
    pub tipo: uaifoot_core::gestao::patrocinio::TipoMeta,
    /// Posição, fase (clubes que restam no mata-mata), vitórias ou média de
    /// público em milhares.
    pub alvo: u8,
    pub bonus: uaifoot_core::Money,
    /// O nome da competição que o clube disputa na temporada, nesta família.
    pub competicao: String,
}

/// As metas dos `termos` do clube, na ordem estadual, liga, copa e
/// continental. O contrato de antes do item 16 tem uma só: a colocação na
/// liga.
pub fn metas_view(
    world: &World,
    clube: ClubId,
    termos: &uaifoot_core::gestao::patrocinio::Termos,
) -> Vec<MetaView> {
    use uaifoot_core::gestao::patrocinio as pt;
    let comps = pt::competicoes_do_clube(world, clube);
    let nome = |i: usize| {
        comps[i]
            .as_ref()
            .and_then(|(id, _, _)| world.competicoes.get(*id).ok())
            .map_or_else(String::new, |c| c.def.nome.clone())
    };
    if termos.metas.iter().all(Option::is_none) {
        return vec![MetaView {
            tipo: pt::TipoMeta::Posicao,
            alvo: termos.meta_posicao,
            bonus: termos.bonus,
            competicao: nome(1),
        }];
    }
    termos
        .metas
        .iter()
        .enumerate()
        .filter_map(|(i, m)| {
            m.map(|m| MetaView {
                tipo: m.tipo,
                alvo: m.alvo,
                bonus: m.bonus,
                competicao: nome(i),
            })
        })
        .collect()
}

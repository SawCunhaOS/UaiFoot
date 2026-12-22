//! Confianca da diretoria e da torcida: deltas pos-jogo, alerta, ultimato e
//! demissao (marco 0.1: sem financas). Puro e inteiro; so `apply` grava.

use std::collections::BTreeMap;

use uaifoot_rules::{BoardProfile, ConfiancaRules};

use crate::{
    BoardPressureState, ClubId, Command, Contract, ContractId, CoreError, Date, EmployerKind,
    EventPriority, GameEventKind, InboxItem, InboxItemId, InboxKind, InboxOption, InboxOptionId,
    InboxStatus, MatchId, NewEntity, TmpRef, Weekday, World, forca_efetiva_posicao,
};

const TMP_DIRETORIA_SELECAO: u32 = 2_000_000;

/// A unica opcao dos itens da diretoria: tomar ciencia.
pub const OPCAO_CIENTE: InboxOptionId = InboxOptionId(0);

#[derive(Clone, Copy, Eq, PartialEq)]
enum Resultado {
    Vitoria,
    Empate,
    Derrota,
}

struct Jogo {
    data: Date,
    resultado: Resultado,
    /// Gols do clube menos os do adversario.
    saldo: i32,
    classico: bool,
    adversario: ClubId,
}

/// Os jogos encerrados ate hoje de cada clube, em ordem de `MatchId`: uma
/// passada so por `world.partidas` para todos os contratos avaliados no dia
/// (o carrossel da IA varria todos os jogos para cada clube).
pub(crate) type JogosPorClube = BTreeMap<ClubId, Vec<MatchId>>;

/// Monta o [`JogosPorClube`] de hoje.
pub(crate) fn jogos_por_clube(world: &World) -> JogosPorClube {
    let mut indice = JogosPorClube::new();
    for (id, f) in world.partidas.iter() {
        if f.data <= world.data && f.resultado.is_some() {
            indice.entry(f.mandante).or_default().push(id);
            if f.visitante != f.mandante {
                indice.entry(f.visitante).or_default().push(id);
            }
        }
    }
    indice
}

/// Os jogos encerrados do clube desde `desde`, em ordem de data e `MatchId`.
fn jogos_do_clube(world: &World, indice: &JogosPorClube, clube: ClubId, desde: Date) -> Vec<Jogo> {
    let mut jogos: Vec<(Date, MatchId, Jogo)> = indice
        .get(&clube)
        .into_iter()
        .flatten()
        .filter_map(|&id| Some((id, world.partidas.get(id).ok()?)))
        .filter(|(_, f)| f.data >= desde)
        .filter_map(|(id, f)| {
            let r = f.resultado.as_ref()?;
            let (pro, contra, adversario) = if f.mandante == clube {
                (r.gols_mandante, r.gols_visitante, f.visitante)
            } else {
                (r.gols_visitante, r.gols_mandante, f.mandante)
            };
            let resultado = match pro.cmp(&contra) {
                std::cmp::Ordering::Greater => Resultado::Vitoria,
                std::cmp::Ordering::Equal => Resultado::Empate,
                std::cmp::Ordering::Less => Resultado::Derrota,
            };
            let jogo = Jogo {
                data: f.data,
                resultado,
                saldo: i32::from(pro) - i32::from(contra),
                classico: world.classico(f),
                adversario,
            };
            Some((f.data, id, jogo))
        })
        .collect();
    jogos.sort_by_key(|(d, id, _)| (*d, *id));
    jogos.into_iter().map(|(_, _, j)| j).collect()
}

/// Convocar do proprio clube (dupla funcao) pesa na diretoria e na torcida:
/// um delta inteiro por convocado do clube, no dia em que a lista e confirmada.
pub(crate) fn comandos_convocacao_proprio_clube(world: &World) -> Vec<Command> {
    let hoje = world.data;
    let (Some(coach), Ok(carreira)) = (world.tecnico_do_usuario(), world.regras_carreira()) else {
        return Vec::new();
    };
    let r = &carreira.selecao;
    let Some((contrato, clube)) = world.contratos.iter().find_map(|(id, c)| match c.employer {
        EmployerKind::Clube(k) if c.coach_id == coach && c.ativo(hoje) => Some((id, k)),
        _ => None,
    }) else {
        return Vec::new();
    };
    let Ok(clube) = world.clubes.get(clube) else {
        return Vec::new();
    };
    let nacao = crate::national::callup::selecao_do_usuario(world, hoje);
    let proprios = world
        .convocacoes
        .iter()
        .filter(|a| a.confirmada_em == hoje && Some(a.nation) == nacao)
        .flat_map(|a| &a.players)
        .filter(|p| clube.profissionais.contains(p) || clube.juniores.contains(p))
        .count();
    let n = i64::try_from(proprios).unwrap_or(i64::MAX);
    if n == 0 {
        return Vec::new();
    }
    vec![
        Command::DeltaBoardConfidence {
            contrato,
            delta: i64::from(r.convocacao_proprio_diretoria).saturating_mul(n),
        },
        Command::DeltaFanConfidence {
            contrato,
            delta: i64::from(r.convocacao_proprio_torcida).saturating_mul(n),
        },
    ]
}

/// Forca do elenco: media dos 11 melhores, cada um na sua melhor posicao
/// (pontos-base).
pub(crate) fn forca_do_clube(world: &World, clube: ClubId) -> i64 {
    let Ok(club) = world.clubes.get(clube) else {
        return 0;
    };
    let mut forcas: Vec<i64> = club
        .profissionais
        .iter()
        .filter_map(|&id| world.jogadores.get(id).ok())
        .map(|p| {
            p.posicoes
                .keys()
                .map(|&pos| i64::from(forca_efetiva_posicao(p, pos, &world.regras_jogadores)))
                .max()
                .unwrap_or(0)
        })
        .collect();
    forcas.sort_unstable_by(|a, b| b.cmp(a));
    forcas.truncate(11);
    forcas.iter().sum::<i64>() / i64::try_from(forcas.len().max(1)).unwrap_or(1)
}

/// Quanto o clube era favorito, em percentual (`-max..=max`).
fn favoritismo(world: &World, clube: ClubId, adversario: ClubId, r: &ConfiancaRules) -> i32 {
    let diff = forca_do_clube(world, clube) - forca_do_clube(world, adversario);
    let pct = diff / i64::from(r.expectativa_divisor_bps.max(1));
    let max = i64::from(r.expectativa_max_pct);
    // o clamp garante que cabe em i32
    pct.clamp(-max, max) as i32
}

/// O clube foi campeao de alguma competicao na temporada arquivada mais
/// recente.
fn campeao_recente(world: &World, clube: ClubId) -> bool {
    let recente = world
        .historico
        .recent_seasons
        .values()
        .next_back()
        .map(|h| &h.summary)
        .or_else(|| world.historico.archived_seasons.values().next_back());
    recente.is_some_and(|s| s.competitions.values().any(|c| c.campeao == Some(clube)))
}

/// Delta da diretoria e da torcida por um jogo.
fn delta_do_jogo(
    r: &ConfiancaRules,
    perfil: BoardProfile,
    jogo: &Jogo,
    favorito: i32,
    sequencia: u8,
    titulo: bool,
) -> (i32, i32) {
    let escala = |base: i32, pct: i32| base * pct / 100;
    let (mut diretoria, mut torcida) = match jogo.resultado {
        Resultado::Vitoria => (
            escala(r.vitoria_diretoria, 100 - favorito),
            escala(r.vitoria_torcida, 100 - favorito),
        ),
        Resultado::Derrota => (
            escala(r.derrota_diretoria, 100 + favorito),
            escala(r.derrota_torcida, 100 + favorito),
        ),
        // empate: o favorito perde um pouco e o azarao ganha
        Resultado::Empate => (
            -escala(r.vitoria_diretoria, favorito) / 2,
            -escala(r.vitoria_torcida, favorito) / 2,
        ),
    };
    if sequencia >= r.sequencia_min && jogo.resultado != Resultado::Empate {
        let degraus = i32::from(
            sequencia
                .saturating_sub(r.sequencia_min)
                .saturating_add(1)
                .min(r.sequencia_max),
        );
        let extra = degraus * r.sequencia_passo;
        let sinal = if jogo.resultado == Resultado::Vitoria {
            1
        } else {
            -1
        };
        diretoria += sinal * extra;
        torcida += sinal * extra;
    }
    if jogo.classico {
        diretoria = escala(diretoria, r.classico_pct);
        torcida = escala(torcida, r.classico_pct);
    }
    diretoria = escala(diretoria, r.pct_do_perfil(perfil));
    if diretoria < 0 && titulo {
        diretoria = escala(diretoria, 100 - r.margem_titulo_pct);
    }
    (diretoria, torcida)
}

fn pontos(resultado: Resultado) -> u8 {
    match resultado {
        Resultado::Vitoria => 3,
        Resultado::Empate => 1,
        Resultado::Derrota => 0,
    }
}

fn goleada(r: &ConfiancaRules, jogo: &Jogo) -> bool {
    jogo.resultado == Resultado::Derrota && jogo.saldo <= -i32::from(r.goleada_margem.max(1))
}

/// A protecao dos primeiros jogos do contrato: vale ate `rodadas_protegidas`
/// jogos, salvo goleadas sofridas em sequencia.
fn protegido(r: &ConfiancaRules, jogos: &[Jogo]) -> bool {
    if jogos.len() > usize::from(r.rodadas_protegidas) {
        return false;
    }
    let mut seguidas = 0u8;
    for j in jogos {
        seguidas = if goleada(r, j) {
            seguidas.saturating_add(1)
        } else {
            0
        };
        if seguidas >= r.goleadas_para_quebrar.max(1) {
            return false;
        }
    }
    true
}

/// O clube ainda tem partida marcada depois de hoje.
fn tem_jogo_marcado(world: &World, clube: ClubId) -> bool {
    world.partidas.iter().any(|(_, f)| {
        f.data > world.data
            && f.resultado.is_none()
            && (f.mandante == clube || f.visitante == clube)
    })
}

fn item_da_diretoria(world: &World, r: &ConfiancaRules, tmp: u32) -> Result<Command, CoreError> {
    let item = InboxItem {
        id: InboxItemId(0),
        tipo: InboxKind::Diretoria,
        criado_em: world.data,
        prazo: world.data.add_days(i32::from(r.prazo_dias))?,
        urgente: true,
        estado: InboxStatus::Pendente,
        opcoes: vec![InboxOption {
            id: OPCAO_CIENTE,
            padrao: true,
        }],
        proposta: None,
    };
    Ok(Command::Create {
        tmp: TmpRef(tmp),
        entity: NewEntity::Inbox(item),
    })
}

/// Os contratos vigentes do usuario (clube e selecao) com o `ClubId` que
/// jogou por cada um; a selecao e o clube da nacao.
fn contratos_ativos(world: &World) -> Vec<(ContractId, Contract, ClubId)> {
    let Some(coach) = world.tecnico_do_usuario() else {
        return Vec::new();
    };
    world
        .contratos
        .iter()
        .filter(|(_, c)| {
            c.coach_id == coach && c.start_date <= world.data && c.end_date > world.data
        })
        .filter_map(|(id, c)| {
            let clube = match c.employer {
                EmployerKind::Clube(clube) => clube,
                EmployerKind::Selecao(n) => world
                    .clubes
                    .iter()
                    .find_map(|(k, club)| (club.selecao == Some(n)).then_some(k))?,
            };
            Some((id, *c, clube))
        })
        .collect()
}

/// O que a diretoria e a torcida fazem hoje com o tecnico do usuario, em cada
/// cargo: confianca, metas e demissao nao se misturam entre clube e selecao.
pub fn comandos_confianca(world: &World) -> Result<Vec<Command>, CoreError> {
    let mut comandos = Vec::new();
    let indice = jogos_por_clube(world);
    for (contrato, c, clube) in contratos_ativos(world) {
        comandos.extend(confianca_do_contrato(
            world, &indice, contrato, &c, clube, false,
        )?);
    }
    Ok(comandos)
}

/// As mesmas regras para um contrato de clube qualquer. Com `ia`, o tecnico
/// e da IA: sem item na caixa de entrada do usuario e com eventos de `Feed`;
/// a demissao so difere no limiar: ele derruba o tecnico da IA na hora, e o
/// usuario recebe antes um ultimato. Quem chama detecta a demissao por `Command::SackCoach`
/// na lista devolvida.
pub(crate) fn confianca_do_contrato(
    world: &World,
    indice: &JogosPorClube,
    contrato: ContractId,
    c: &Contract,
    clube: ClubId,
    ia: bool,
) -> Result<Vec<Command>, CoreError> {
    let r = &world.regras_carreira()?.confianca;
    let perfil = BoardProfile::do_clube(clube.0);
    let titulo = campeao_recente(world, clube);
    // a lista de jogos so e montada se o clube jogou hoje ou se a protecao das
    // primeiras rodadas decidir algo: o carrossel avalia todo clube todo dia
    let joga_hoje = indice.get(&clube).is_some_and(|ids| {
        ids.iter()
            .any(|&id| world.partidas.get(id).is_ok_and(|f| f.data == world.data))
    });
    let mut jogos = joga_hoje.then(|| jogos_do_clube(world, indice, clube, c.start_date));
    let prioridade = if ia {
        EventPriority::Feed
    } else {
        EventPriority::Interrompe
    };
    let emitir = |kind| {
        // a IA so noticia a demissao; protesto, alerta e ultimato sao do usuario
        if ia && !matches!(kind, GameEventKind::TecnicoDemitido { .. }) {
            return None;
        }
        Some(Command::Emit {
            priority: prioridade,
            kind,
        })
    };
    // um `TmpRef` por cargo: clube e selecao do usuario criam itens no mesmo lote
    let tmp = match c.employer {
        EmployerKind::Clube(_) => 0,
        EmployerKind::Selecao(_) => TMP_DIRETORIA_SELECAO,
    };
    let mut comandos = Vec::new();
    let mut diretoria = i32::from(c.board_confidence);
    let torcida = i32::from(c.fan_confidence);
    let mut delta_diretoria = 0i32;
    let mut delta_torcida = 0i32;
    let mut estado = c.pressure;
    let mut ultimato_falhou = false;

    for (i, jogo) in jogos
        .as_deref()
        .unwrap_or_default()
        .iter()
        .enumerate()
        .filter(|(_, j)| j.data == world.data)
    {
        let sequencia = jogos
            .as_deref()
            .unwrap_or_default()
            .get(..=i)
            .unwrap_or_default()
            .iter()
            .rev()
            .take_while(|j| j.resultado == jogo.resultado)
            .count();
        let favorito = favoritismo(world, clube, jogo.adversario, r);
        let (d, t) = delta_do_jogo(
            r,
            perfil,
            jogo,
            favorito,
            u8::try_from(sequencia).unwrap_or(u8::MAX),
            titulo,
        );
        delta_diretoria += d;
        delta_torcida += t;
        let pts = pontos(jogo.resultado);
        estado = match estado {
            BoardPressureState::Normal => estado,
            BoardPressureState::Alert {
                min_points,
                games_remaining,
            } => {
                let falta = min_points.saturating_sub(pts);
                let resta = games_remaining.saturating_sub(1);
                if falta == 0 {
                    delta_diretoria += r.meta_cumprida_diretoria;
                    BoardPressureState::Normal
                } else if resta == 0 {
                    BoardPressureState::Normal
                } else {
                    BoardPressureState::Alert {
                        min_points: falta,
                        games_remaining: resta,
                    }
                }
            }
            BoardPressureState::Ultimatum {
                min_points,
                games_remaining,
            } => {
                let falta = min_points.saturating_sub(pts);
                let resta = games_remaining.saturating_sub(1);
                if falta == 0 {
                    delta_diretoria += r.ultimato_cumprido_diretoria;
                    BoardPressureState::Normal
                } else if resta == 0 {
                    ultimato_falhou = true;
                    BoardPressureState::Normal
                } else {
                    BoardPressureState::Ultimatum {
                        min_points: falta,
                        games_remaining: resta,
                    }
                }
            }
        };
    }

    // fechamento da semana: torcida abaixo do limiar protesta
    let torcida_hoje = (torcida + delta_torcida).clamp(0, 100);
    if world.data.weekday() == Weekday::Domingo && torcida_hoje < i32::from(r.protesto_limiar) {
        delta_diretoria -= r.protesto_diretoria;
        comandos.push(Command::DeltaPublico {
            clube,
            delta: -i64::from(r.protesto_publico_bps),
        });
        comandos.extend(emitir(GameEventKind::ProtestoDaTorcida { clube }));
    }
    // story 11.10: o elenco insatisfeito com o técnico pesa na diretoria
    if world.data.weekday() == Weekday::Domingo
        && crate::mercado::satisfacao::motim(world) == Some(clube)
    {
        delta_diretoria -= r.protesto_diretoria;
    }
    // story 10.9: no dia 1 a diretoria do clube olha o caixa
    if world.data.day() == 1 && matches!(c.employer, EmployerKind::Clube(_)) {
        delta_diretoria += crate::gestao::financas::delta_confianca(world, clube);
        // story 12.1: o preço do ingresso pesa na torcida
        delta_torcida += crate::gestao::estadio::delta_torcida(world, clube);
    }
    diretoria = (diretoria + delta_diretoria).clamp(0, 100);
    if delta_diretoria != 0 {
        comandos.push(Command::DeltaBoardConfidence {
            contrato,
            delta: i64::from(delta_diretoria),
        });
    }
    if delta_torcida != 0 {
        comandos.push(Command::DeltaFanConfidence {
            contrato,
            delta: i64::from(delta_torcida),
        });
    }

    // a protecao so muda algo quando demissao, ultimato ou alerta disparariam
    let limiar = r
        .limiar_demissao
        .max(r.limiar_ultimato)
        .max(r.limiar_alerta);
    let protegido = (ultimato_falhou || diretoria < i32::from(limiar))
        && protegido(
            r,
            jogos.get_or_insert_with(|| jogos_do_clube(world, indice, clube, c.start_date)),
        );
    // sem disparo novo no dia em que a meta acabou: evita item repetido
    let mudou = estado != c.pressure;
    // UJ-3: o usuario so cai depois de um ultimato. Nos jogos protegidos a
    // confianca despenca sem aviso (e os protestos de domingo seguem tirando
    // pontos sem jogo): abaixo do limiar ele era demitido no primeiro dia sem
    // protecao, sem nada na Caixa. Com o ultimato aberto, os jogos marcados
    // decidem; o limiar so volta a valer se o clube nao tem mais nenhum
    // (eliminado), senao o ultimato ficava parado ate a temporada seguinte.
    let avisado = matches!(c.pressure, BoardPressureState::Ultimatum { .. });
    let pelo_limiar = diretoria < i32::from(r.limiar_demissao)
        && (ia || (avisado && !tem_jogo_marcado(world, clube)));
    if !protegido && (ultimato_falhou || pelo_limiar) {
        comandos.push(Command::SackCoach { contrato });
        comandos.extend(emitir(GameEventKind::TecnicoDemitido {
            clube,
            tecnico: c.coach_id,
            multa: c.club_buyout,
        }));
        return Ok(comandos);
    }
    if !protegido
        && !mudou
        && diretoria < i32::from(r.limiar_ultimato)
        && !matches!(estado, BoardPressureState::Ultimatum { .. })
    {
        comandos.push(Command::TriggerBoardUltimatum { contrato });
        if !ia {
            comandos.push(item_da_diretoria(world, r, tmp)?);
            comandos.extend(emitir(GameEventKind::UltimatoDado {
                clube,
                jogos: r.ultimato_jogos,
            }));
            comandos.push(Command::Emit {
                priority: EventPriority::Feed,
                kind: GameEventKind::SondagensNoUltimato { clube },
            });
        }
    } else if !protegido
        && !mudou
        && diretoria < i32::from(r.limiar_alerta)
        && estado == BoardPressureState::Normal
    {
        comandos.push(Command::SetBoardPressure {
            contrato,
            estado: BoardPressureState::Alert {
                min_points: r.alerta_pontos,
                games_remaining: r.alerta_jogos,
            },
        });
        if !ia {
            comandos.push(item_da_diretoria(world, r, tmp)?);
            comandos.extend(emitir(GameEventKind::ReuniaoDeAlerta {
                clube,
                meta_pontos: r.alerta_pontos,
                jogos: r.alerta_jogos,
            }));
        }
    } else if mudou {
        comandos.push(Command::SetBoardPressure { contrato, estado });
    }
    Ok(comandos)
}

#[cfg(test)]
#[path = "confidence_tests.rs"]
pub(crate) mod tests;

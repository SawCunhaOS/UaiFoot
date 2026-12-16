//! A caixa de entrada: as decisoes do usuario, em ordem de ID.

use serde::{Deserialize, Serialize};
use specta::Type;
use uaifoot_core::{
    Date, InboxItem, InboxItemId, InboxKind, InboxOption, InboxStatus, OPCAO_ACEITAR,
    OPCAO_NEGOCIAR, SimState, UserCommand, World, politica_padrao_item,
};

use crate::dto::{MoneyCents, format_date};
use crate::views::home::{HomeClubDto, club_dto};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InboxItemView {
    pub id: InboxItemId,
    pub tipo: InboxKind,
    pub criado_em: Date,
    pub prazo: Date,
    pub urgente: bool,
    pub estado: InboxStatus,
    pub opcoes: Vec<InboxOption>,
    /// A opcao que a politica padrao escolheria no prazo.
    pub padrao: uaifoot_core::InboxOptionId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InboxView {
    pub itens: Vec<InboxItemView>,
    /// Itens que hoje barram o avanco.
    pub bloqueantes: Vec<InboxItemId>,
    /// Tela 04: as ofertas de patrocinio abertas do clube do usuario, varias
    /// por cota, em ordem de cota e, dentro dela, da melhor para a pior. Nao
    /// barram o avanco: no prazo a diretoria aceita a melhor de cada cota.
    pub patrocinios: Vec<PatrocinioPendenteView>,
}

/// Uma oferta de patrocinio aberta na Caixa.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatrocinioPendenteView {
    pub marca: String,
    /// Cota, valor, duracao, meta, bonus e multa.
    pub termos: uaifoot_core::gestao::patrocinio::Termos,
    pub prazo: Date,
    /// A melhor da cota: a que a resposta (`PedidoClube::ResponderPatrocinio`)
    /// atinge e a que a diretoria aceita no prazo.
    pub melhor_da_cota: bool,
    /// Ja ha resposta do usuario na fila para a cota.
    pub na_fila: bool,
}

/// As ofertas de patrocinio abertas do clube do usuario.
fn patrocinios(world: &World) -> Vec<PatrocinioPendenteView> {
    use uaifoot_core::gestao::{PedidoClube, patrocinio};
    let Some(clube) = uaifoot_core::gestao::clube_do_usuario(world) else {
        return Vec::new();
    };
    let p = patrocinio::do_clube(world, clube);
    let mut out = Vec::new();
    for cota in patrocinio::Cota::ALL {
        let melhor = p.oferta(cota).map(|o| o.termos.marca);
        let na_fila = world.comandos_do_usuario.iter().any(|c| {
            matches!(c, UserCommand::Clube(PedidoClube::ResponderPatrocinio { clube: k, cota: q, .. })
                if *k == clube && *q == cota)
        });
        let mut da_cota: Vec<_> = p.ofertas_da_cota(cota).collect();
        // estavel: no empate fica a que chegou antes, como em `patrocinio::melhor`
        da_cota.sort_by_key(|o| std::cmp::Reverse(patrocinio::valor_total(&o.termos)));
        out.extend(da_cota.into_iter().map(|o| PatrocinioPendenteView {
            marca: patrocinio::nome_marca(cota, o.termos.marca),
            termos: o.termos,
            prazo: o.prazo,
            melhor_da_cota: Some(o.termos.marca) == melhor,
            na_fila,
        }));
    }
    out
}

/// Projecao pura do `World`; sem RNG nem mutacao.
pub fn inbox_view(world: &World) -> InboxView {
    let itens = world
        .inbox
        .iter()
        .map(|(id, i): (InboxItemId, &InboxItem)| InboxItemView {
            id,
            tipo: i.tipo,
            criado_em: i.criado_em,
            prazo: i.prazo,
            urgente: i.urgente,
            estado: i.estado,
            opcoes: i.opcoes.clone(),
            padrao: politica_padrao_item(world, i),
        })
        .collect();
    InboxView {
        itens,
        bloqueantes: world.inbox_bloqueante(),
        patrocinios: patrocinios(world),
    }
}

/// Que decisao o item pede (a UI so traduz).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum InboxKindDto {
    Proposta,
    Contrato,
    Diretoria,
    Delegacao,
    ConviteSelecao,
    Convocacao,
    TaxaLicenca,
    CandidaturaRecusada,
    /// Épico 11: o assunto vem em `market`.
    Mercado,
}

/// Estado do item; `Queued` = resposta ja na fila, so falta o dia rodar.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum InboxStatusDto {
    Pending,
    Queued,
    Answered,
    Expired,
}

/// Efeitos de uma acao irreversivel, ja calculados pelo motor.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IrreversibleConfirmDto {
    pub club: HomeClubDto,
    pub salary: MoneyCents,
    /// Multa rescisoria paga ao clube atual para sair.
    pub buyout: MoneyCents,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InboxActionDto {
    pub action_id: u8,
    /// Chave i18n sob `inbox.action.*`.
    pub label_key: String,
    pub is_default: bool,
    /// `false`: pede dados (negociar, convocar) e se resolve em outra tela.
    pub direct: bool,
    pub confirm: Option<IrreversibleConfirmDto>,
}

/// Proposta carregada pelo item.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InboxOfferDto {
    pub club: HomeClubDto,
    pub salary: MoneyCents,
    pub duration_years: u8,
    pub club_buyout: MoneyCents,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InboxItemDto {
    pub item_id: u32,
    pub kind: InboxKindDto,
    /// `AAAA-MM-DD`.
    pub created_on: String,
    /// `AAAA-MM-DD`.
    pub deadline: String,
    /// Dias ate o prazo (`0` = hoje ou vencido).
    pub days_left: u32,
    pub urgent: bool,
    pub status: InboxStatusDto,
    /// A acao respondida, enfileirada ou aplicada pela politica padrao.
    pub chosen_action_id: Option<u8>,
    pub offer: Option<InboxOfferDto>,
    pub actions: Vec<InboxActionDto>,
}

/// View da Caixa de entrada: itens em ordem de ID e as contagens.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InboxViewDto {
    pub has_session: bool,
    pub items: Vec<InboxItemDto>,
    /// Itens ainda sem resposta (nem na fila).
    pub pending_count: u32,
    /// Pendentes marcados como urgentes.
    pub urgent_count: u32,
    /// Itens que hoje barram o avanco.
    pub blocking_count: u32,
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn label_key(tipo: InboxKind, opcao: u8) -> &'static str {
    match (tipo, opcao) {
        (InboxKind::Proposta | InboxKind::ConviteSelecao, 0) => "accept",
        (InboxKind::Proposta | InboxKind::ConviteSelecao, 1) => "negotiate",
        (InboxKind::Proposta | InboxKind::ConviteSelecao, 2) => "decline",
        (
            InboxKind::Diretoria
            | InboxKind::Contrato
            | InboxKind::Delegacao
            | InboxKind::TaxaLicenca
            | InboxKind::CandidaturaRecusada,
            0,
        ) => "acknowledge",
        (InboxKind::Convocacao, 0) => "callup",
        _ => "respond",
    }
}

/// Projecao pura para a tela; sem RNG nem mutacao.
pub fn inbox_dto(state: Option<&SimState>) -> InboxViewDto {
    let Some(sim) = state else {
        return InboxViewDto {
            has_session: false,
            items: Vec::new(),
            pending_count: 0,
            urgent_count: 0,
            blocking_count: 0,
        };
    };
    let world = &sim.world;
    let cents = |m: uaifoot_core::Money| MoneyCents(m.0);
    let items: Vec<InboxItemDto> = world
        .inbox
        .iter()
        .map(|(id, i)| {
            // o ultimo `Responder` enfileirado e o que vale
            let queued = world
                .comandos_do_usuario
                .iter()
                .rev()
                .find_map(|c| match c {
                    UserCommand::Responder { id: r, opcao, .. } if *r == id => Some(opcao.0),
                    _ => None,
                });
            // a lista confirmada na tela Seleção responde a convocação (como
            // em `World::inbox_bloqueante`)
            let convocou = i.tipo == InboxKind::Convocacao
                && world
                    .comandos_do_usuario
                    .iter()
                    .any(|c| matches!(c, UserCommand::Convocar(_)));
            let (status, chosen) = match (i.estado, queued) {
                (InboxStatus::Respondido(o), _) => (InboxStatusDto::Answered, Some(o.0)),
                (InboxStatus::Expirado(o), _) => (InboxStatusDto::Expired, Some(o.0)),
                (InboxStatus::Pendente, Some(o)) => (InboxStatusDto::Queued, Some(o)),
                (InboxStatus::Pendente, None) if convocou => (InboxStatusDto::Queued, None),
                (InboxStatus::Pendente, None) => (InboxStatusDto::Pending, None),
            };
            let offer = i.proposta.map(|p| InboxOfferDto {
                club: club_dto(sim, p.clube),
                salary: cents(p.termos.salario),
                duration_years: p.termos.duracao_anos,
                club_buyout: cents(p.termos.multa_clube),
            });
            let actions = i
                .opcoes
                .iter()
                .map(|o| {
                    let proposta =
                        matches!(i.tipo, InboxKind::Proposta | InboxKind::ConviteSelecao);
                    let confirm = i
                        .proposta
                        .filter(|_| proposta && o.id == OPCAO_ACEITAR)
                        .and_then(|p| {
                            p.multa_troca.map(|multa| IrreversibleConfirmDto {
                                club: club_dto(sim, p.clube),
                                salary: cents(p.termos.salario),
                                buyout: cents(multa),
                            })
                        });
                    InboxActionDto {
                        action_id: o.id.0,
                        label_key: if i.tipo == InboxKind::Mercado {
                            uaifoot_core::mercado::rotulo_opcao(world, id, o.id)
                        } else {
                            label_key(i.tipo, o.id.0)
                        }
                        .to_owned(),
                        is_default: o.padrao,
                        direct: i.tipo != InboxKind::Convocacao
                            && !(proposta && o.id == OPCAO_NEGOCIAR),
                        confirm,
                    }
                })
                .collect();
            InboxItemDto {
                item_id: id.0,
                kind: match i.tipo {
                    InboxKind::Proposta => InboxKindDto::Proposta,
                    InboxKind::Contrato => InboxKindDto::Contrato,
                    InboxKind::Diretoria => InboxKindDto::Diretoria,
                    InboxKind::Delegacao => InboxKindDto::Delegacao,
                    InboxKind::ConviteSelecao => InboxKindDto::ConviteSelecao,
                    InboxKind::Convocacao => InboxKindDto::Convocacao,
                    InboxKind::TaxaLicenca => InboxKindDto::TaxaLicenca,
                    InboxKind::CandidaturaRecusada => InboxKindDto::CandidaturaRecusada,
                    InboxKind::Mercado => InboxKindDto::Mercado,
                },
                created_on: format_date(i.criado_em),
                deadline: format_date(i.prazo),
                days_left: u32::try_from(i.prazo.days_since(world.data)).unwrap_or(0),
                urgent: i.urgente,
                status,
                chosen_action_id: chosen,
                offer,
                actions,
            }
        })
        .collect();
    let pendentes = items.iter().filter(|i| i.status == InboxStatusDto::Pending);
    InboxViewDto {
        has_session: true,
        pending_count: count(pendentes.clone().count()),
        urgent_count: count(pendentes.filter(|i| i.urgent).count()),
        blocking_count: count(world.inbox_bloqueante().len()),
        items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uaifoot_core::{Command, InboxOptionId, Money, NewEntity, Proposta, Termos, TmpRef, apply};

    fn com_item(
        urgente: bool,
        kind: InboxKind,
    ) -> Result<(SimState, InboxItemId), Box<dyn std::error::Error>> {
        com_item_de(
            urgente,
            kind,
            5,
            InboxStatus::Pendente,
            None,
            &[(0, false), (2, true)],
        )
    }

    fn proposta(state: &SimState, multa_troca: Option<Money>) -> Option<Proposta> {
        let (clube, _) = state.world.clubes.iter().next()?;
        Some(Proposta {
            clube,
            divisao: 1,
            meta_posicao: 5,
            termos: Termos {
                salario: Money(1_200_000),
                duracao_anos: 2,
                multa_clube: Money(5_000_000),
                multa_tecnico: Money(0),
                bonus_meta: Money(0),
                orcamento: Money(0),
                autonomia: 50,
                exclusividade: false,
                clausula_saida: false,
            },
            rodada: 0,
            pedido: None,
            processada: false,
            multa_troca,
        })
    }

    fn com_item_de(
        urgente: bool,
        kind: InboxKind,
        dias: i32,
        estado: InboxStatus,
        multa: Option<Option<Money>>,
        opcoes: &[(u8, bool)],
    ) -> Result<(SimState, InboxItemId), Box<dyn std::error::Error>> {
        let mut state = crate::tests::sample_game()?.sim_state().clone();
        let hoje = state.world.data;
        let item = InboxItem {
            id: InboxItemId(0),
            tipo: kind,
            criado_em: hoje,
            prazo: hoje.add_days(5)?,
            urgente,
            estado: InboxStatus::Pendente,
            opcoes: opcoes
                .iter()
                .map(|&(id, padrao)| InboxOption {
                    id: InboxOptionId(id),
                    padrao,
                })
                .collect(),
            proposta: multa.and_then(|m| proposta(&state, m)),
        };
        apply(
            &mut state.world,
            Command::Create {
                tmp: TmpRef(0),
                entity: NewEntity::Inbox(item),
            },
        )?;
        let id = state
            .world
            .inbox
            .iter()
            .map(|(i, _)| i)
            .last()
            .ok_or("sem item")?;
        // `Create` exige pendente e prazo futuro; ajusta depois
        let it = state.world.inbox.get_mut(id)?;
        it.estado = estado;
        it.prazo = hoje.add_days(dias)?;
        Ok((state, id))
    }

    #[test]
    fn sem_sessao_e_vazia() {
        let v = inbox_dto(None);
        assert!(!v.has_session && v.items.is_empty() && v.blocking_count == 0);
    }

    #[test]
    fn urgente_pendente_conta_prazo_e_bloqueia() -> Result<(), Box<dyn std::error::Error>> {
        let (state, id) = com_item(true, InboxKind::Proposta)?;
        let v = inbox_dto(Some(&state));
        let item = v
            .items
            .iter()
            .find(|i| i.item_id == id.0)
            .ok_or("sem item")?;
        assert_eq!(
            (v.pending_count, v.urgent_count, v.blocking_count),
            (1, 1, 1)
        );
        assert_eq!((item.days_left, item.status), (5, InboxStatusDto::Pending));
        assert_eq!(item.actions.len(), 2);
        assert!(item.actions[1].is_default && item.actions[1].confirm.is_none());
        assert_eq!(item.actions[1].label_key, "decline");
        Ok(())
    }

    #[test]
    fn convocacao_confirmada_na_fila_libera_o_bloqueio() -> Result<(), Box<dyn std::error::Error>> {
        let (mut state, id) = com_item(true, InboxKind::Convocacao)?;
        state
            .world
            .comandos_do_usuario
            .push(UserCommand::Convocar(Vec::new()));
        let v = inbox_dto(Some(&state));
        let item = v
            .items
            .iter()
            .find(|i| i.item_id == id.0)
            .ok_or("sem item")?;
        assert_eq!(item.status, InboxStatusDto::Queued);
        assert_eq!(v.blocking_count, 0);
        Ok(())
    }

    #[test]
    fn resposta_na_fila_libera_o_bloqueio_e_mostra_o_resultado()
    -> Result<(), Box<dyn std::error::Error>> {
        let (mut state, id) = com_item(true, InboxKind::Diretoria)?;
        state
            .world
            .comandos_do_usuario
            .push(UserCommand::Responder {
                id,
                opcao: InboxOptionId(0),
                negociacao: None,
            });
        let v = inbox_dto(Some(&state));
        let item = v
            .items
            .iter()
            .find(|i| i.item_id == id.0)
            .ok_or("sem item")?;
        assert_eq!(
            (v.pending_count, v.urgent_count, v.blocking_count),
            (0, 0, 0)
        );
        assert_eq!(item.status, InboxStatusDto::Queued);
        assert_eq!(item.chosen_action_id, Some(0));
        assert_eq!(item.actions[0].label_key, "acknowledge");
        Ok(())
    }

    fn so_item(state: &SimState, id: InboxItemId) -> Result<InboxItemDto, &'static str> {
        inbox_dto(Some(state))
            .items
            .into_iter()
            .find(|i| i.item_id == id.0)
            .ok_or("sem item")
    }

    const TRES: [(u8, bool); 3] = [(0, false), (1, false), (2, true)];

    #[test]
    fn proposta_com_multa_confirma_aceitar_e_negociar_e_indireto()
    -> Result<(), Box<dyn std::error::Error>> {
        let (state, id) = com_item_de(
            true,
            InboxKind::Proposta,
            5,
            InboxStatus::Pendente,
            Some(Some(Money(7_500_000))),
            &TRES,
        )?;
        let item = so_item(&state, id)?;
        let c = item.actions[0].confirm.as_ref().ok_or("sem confirm")?;
        assert_eq!((c.salary.0, c.buyout.0), (1_200_000, 7_500_000));
        assert!(!c.club.name.is_empty());
        assert!(item.offer.is_some() && item.actions[0].direct);
        assert!(!item.actions[1].direct && item.actions[1].confirm.is_none());
        assert!(item.actions[2].direct && item.actions[2].confirm.is_none());
        Ok(())
    }

    #[test]
    fn proposta_sem_multa_de_troca_nao_pede_confirmacao() -> Result<(), Box<dyn std::error::Error>>
    {
        let (state, id) = com_item_de(
            false,
            InboxKind::Proposta,
            5,
            InboxStatus::Pendente,
            Some(None),
            &TRES,
        )?;
        assert!(so_item(&state, id)?.actions[0].confirm.is_none());
        Ok(())
    }

    #[test]
    fn convocacao_nao_e_direta() -> Result<(), Box<dyn std::error::Error>> {
        let (state, id) = com_item_de(
            true,
            InboxKind::Convocacao,
            5,
            InboxStatus::Pendente,
            None,
            &[(0, true)],
        )?;
        let a = &so_item(&state, id)?.actions[0];
        assert!(!a.direct && a.label_key == "callup");
        Ok(())
    }

    #[test]
    fn respondido_e_expirado_trazem_a_opcao_escolhida() -> Result<(), Box<dyn std::error::Error>> {
        for (estado, esperado) in [
            (
                InboxStatus::Respondido(InboxOptionId(0)),
                InboxStatusDto::Answered,
            ),
            (
                InboxStatus::Expirado(InboxOptionId(2)),
                InboxStatusDto::Expired,
            ),
        ] {
            let (state, id) = com_item_de(true, InboxKind::Diretoria, 5, estado, None, &TRES)?;
            let item = so_item(&state, id)?;
            let (InboxStatus::Respondido(o) | InboxStatus::Expirado(o)) = estado else {
                return Err("estado".into());
            };
            assert_eq!((item.status, item.chosen_action_id), (esperado, Some(o.0)));
            assert_eq!(inbox_dto(Some(&state)).pending_count, 0);
        }
        Ok(())
    }

    #[test]
    fn prazo_vencido_zera_days_left() -> Result<(), Box<dyn std::error::Error>> {
        let (state, id) = com_item_de(
            false,
            InboxKind::Diretoria,
            -3,
            InboxStatus::Pendente,
            None,
            &TRES,
        )?;
        assert_eq!(so_item(&state, id)?.days_left, 0);
        Ok(())
    }

    #[test]
    fn ultimo_responder_enfileirado_vence() -> Result<(), Box<dyn std::error::Error>> {
        let (mut state, id) = com_item(false, InboxKind::Proposta)?;
        for o in [0, 2] {
            state
                .world
                .comandos_do_usuario
                .push(UserCommand::Responder {
                    id,
                    opcao: InboxOptionId(o),
                    negociacao: None,
                });
        }
        let item = so_item(&state, id)?;
        assert_eq!(
            (item.status, item.chosen_action_id),
            (InboxStatusDto::Queued, Some(2))
        );
        Ok(())
    }

    #[test]
    fn serialize_view_expoe_as_chaves_da_caixa() -> Result<(), Box<dyn std::error::Error>> {
        let session = crate::tests::sample_game()?;
        let raw = crate::dto::serialize_view(Some(&session), crate::dto::ViewKey::Inbox)?;
        let v: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(v["hasSession"], true);
        assert!(v["items"].is_array());
        for k in ["pendingCount", "urgentCount", "blockingCount"] {
            assert!(v[k].is_u64(), "{k}");
        }
        Ok(())
    }

    /// Todo `label_key`, `kind` e `status` que o motor emite existe no pt-BR.
    #[test]
    fn chaves_emitidas_existem_no_i18n() -> Result<(), Box<dyn std::error::Error>> {
        use crate::storage::{FileStorage, Storage};
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../app/ui/src/i18n/pt-BR");
        let json: serde_json::Value =
            serde_json::from_slice(&FileStorage::new(dir).read("inbox.json", 1 << 20)?)?;
        let has = |ns: &str, k: &str| json[ns][k].is_string();
        let kinds = [
            (InboxKind::Proposta, InboxKindDto::Proposta),
            (InboxKind::Contrato, InboxKindDto::Contrato),
            (InboxKind::Diretoria, InboxKindDto::Diretoria),
            (InboxKind::Delegacao, InboxKindDto::Delegacao),
            (InboxKind::ConviteSelecao, InboxKindDto::ConviteSelecao),
            (InboxKind::Convocacao, InboxKindDto::Convocacao),
        ];
        for (tipo, dto) in kinds {
            let name = serde_json::to_value(dto)?;
            let name = name.as_str().ok_or("kind")?;
            assert!(has("kind", name) && has("title_by_kind", name), "{name}");
            for opcao in 0..=2 {
                let k = label_key(tipo, opcao);
                assert!(has("action", k), "{name}/{opcao}: {k}");
            }
        }
        for s in [
            InboxStatusDto::Queued,
            InboxStatusDto::Answered,
            InboxStatusDto::Expired,
        ] {
            let name = serde_json::to_value(s)?;
            assert!(has("result", name.as_str().ok_or("status")?));
        }
        Ok(())
    }
}

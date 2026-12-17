use super::*;
use crate::career::experiencia::tests::mundo;
use crate::{Chave, Confronto, CoreError, MatchId};

type TestResult = Result<(), CoreError>;

const COPA: CompetitionId = CompetitionId(0);

fn confronto(a: u32, b: u32, vencedor: Option<u32>) -> Confronto {
    Confronto {
        clubes: [ClubId(a), ClubId(b)],
        ida: MatchId(0),
        volta: None,
        vencedor: vencedor.map(ClubId),
    }
}

#[test]
fn meta_da_folha_muda_de_estado_ao_estourar() {
    let teto = Money(1_000);
    assert_eq!(estado_da_folha(Money(900), teto), EstadoMeta::NoCaminho);
    assert_eq!(estado_da_folha(Money(960), teto), EstadoMeta::EmRisco);
    assert_eq!(estado_da_folha(Money(1_000), teto), EstadoMeta::EmRisco);
    assert_eq!(estado_da_folha(Money(1_001), teto), EstadoMeta::Falhou);
}

#[test]
fn copa_conta_confrontos_vencidos_e_falha_na_eliminacao() -> TestResult {
    let mut w = mundo()?;
    let fase = FaseId {
        competicao: COPA,
        fase: 0,
    };
    let clubes = vec![ClubId(0), ClubId(1), ClubId(2), ClubId(3)];
    w.chaves.insert(
        fase,
        Chave {
            temporada: w.season,
            clubes,
            rodadas: vec![vec![confronto(0, 1, Some(0)), confronto(2, 3, Some(2))]],
        },
    );
    let s = situacao_na_competicao(&w, 7, ClubId(0), COPA);
    assert_eq!((s.fase, s.avancos, s.eliminado), (Some(fase), 1, false));
    assert_eq!(
        estado_da_competicao(AlvoMeta::Avancos(2), &s),
        EstadoMeta::NoCaminho
    );
    assert_eq!(
        estado_da_competicao(AlvoMeta::Avancos(1), &s),
        EstadoMeta::Cumprida
    );
    // perde a final: a meta de 2 avancos falha
    if let Some(c) = w.chaves.get_mut(&fase) {
        c.rodadas.push(vec![confronto(0, 2, Some(2))]);
    }
    let s = situacao_na_competicao(&w, 7, ClubId(0), COPA);
    assert!(s.eliminado);
    assert_eq!(
        estado_da_competicao(AlvoMeta::Avancos(2), &s),
        EstadoMeta::Falhou
    );
    Ok(())
}

#[test]
fn liga_em_risco_fora_da_meta_e_fechada_sem_jogos() {
    let mut s = SituacaoCompeticao {
        posicao: Some(5),
        total: 20,
        ..Default::default()
    };
    assert_eq!(
        estado_da_competicao(AlvoMeta::Posicao(4), &s),
        EstadoMeta::EmRisco
    );
    assert_eq!(
        estado_da_competicao(AlvoMeta::Posicao(6), &s),
        EstadoMeta::NoCaminho
    );
    s.sem_jogos = true;
    assert_eq!(
        estado_da_competicao(AlvoMeta::Posicao(4), &s),
        EstadoMeta::Falhou
    );
    assert_eq!(
        estado_da_competicao(AlvoMeta::Posicao(6), &s),
        EstadoMeta::Cumprida
    );
}

#[test]
fn metas_gravadas_nao_mudam_e_competicao_nova_entra() -> TestResult {
    let mut w = mundo()?;
    let fase = FaseId {
        competicao: COPA,
        fase: 0,
    };
    w.chaves.insert(
        fase,
        Chave {
            temporada: w.season,
            clubes: vec![ClubId(0), ClubId(1), ClubId(2), ClubId(3)],
            rodadas: Vec::new(),
        },
    );
    let cmds = comandos_metas(&w);
    assert_eq!(cmds.len(), 1);
    for c in cmds {
        crate::apply(&mut w, c)?;
    }
    let metas = w
        .patrimonio
        .carreira
        .metas
        .clone()
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(metas.metas.len(), 1);
    assert!(matches!(metas.metas[0].alvo, AlvoMeta::Avancos(_)));
    // nada mudou: nada a gravar
    assert!(comandos_metas(&w).is_empty());
    // a meta e a folha aparecem com estado
    let s = situacao_metas(&w, 7);
    assert_eq!(s.len(), 2);
    assert!(matches!(s[1].meta, Meta::Folha { .. }));
    Ok(())
}

/// Frente PQ: o mais fraco de uma copa de 4 deve cair na 1ª fase; "passar 0
/// fase(s)" seria meta cumprida no 1º dia, entao a copa fica sem meta.
#[test]
fn copa_sem_fase_a_passar_nao_vira_meta() -> TestResult {
    let mut w = mundo()?;
    w.chaves.insert(
        FaseId {
            competicao: COPA,
            fase: 0,
        },
        Chave {
            temporada: w.season,
            clubes: vec![ClubId(0), ClubId(1), ClubId(2), ClubId(3)],
            rodadas: Vec::new(),
        },
    );
    // sem elenco, o clube do usuario e o mais fraco da chave
    w.clubes.get_mut(ClubId(0))?.profissionais.clear();
    assert_eq!(metas_do_clube(&w, ClubId(0)), Vec::new());
    for c in comandos_metas(&w) {
        crate::apply(&mut w, c)?;
    }
    let gravadas = w.patrimonio.carreira.metas.as_ref().map(|m| m.metas.len());
    assert_eq!(gravadas.unwrap_or(0), 0);
    Ok(())
}

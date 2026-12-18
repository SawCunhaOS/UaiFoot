//! Portoes do `.uaifoot`: retomada identica, save dourado e escrita atomica.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use uaifoot_engine::dto::{ModoJogoDto, NewGameRequest};
use uaifoot_engine::novo_jogo::new_game_from_request;
use uaifoot_engine::{
    AdvanceOutcome, ClubId, EngineError, EventKind, FORMAT_1_0_0, FORMAT_VERSION, FORMATOS,
    FixedSaveOptions, GameSession, MatchResult, ModoJogo, OpcaoAjustavel, PackFiles, ReplayAction,
    SaveError, SaveFile, Stage, TipoPartida, UserCommand, build_pack, cbf_ranking_view,
    decode_save, encode_save, formato_semver, load, new_game, replay,
};

type TestResult = Result<(), Box<dyn Error>>;

/// crates/cli/ -> raiz do workspace.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

fn sample_files() -> std::io::Result<PackFiles> {
    let mut files = PackFiles::new();
    read_dir(&root().join("data/mini"), "", &mut files)?;
    Ok(files)
}

fn game(files: &PackFiles) -> Result<GameSession, Box<dyn Error>> {
    let (pack, _) = build_pack(files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack, 42, options)?)
}

fn advance(session: &mut GameSession, days: u32) -> TestResult {
    for _ in 0..days {
        session.advance()?;
    }
    Ok(())
}

#[test]
fn thirty_days_save_load_thirty_equals_sixty() -> TestResult {
    let files = sample_files()?;
    let mut straight = game(&files)?;
    advance(&mut straight, 60)?;

    let mut first = game(&files)?;
    advance(&mut first, 30)?;
    let mut resumed = load(&first.save()?)?;
    advance(&mut resumed, 30)?;

    assert_eq!(resumed.content_hash()?, straight.content_hash()?);
    assert_eq!(resumed.save()?, straight.save()?);
    Ok(())
}

/// Autosave, entradas de todo tipo e um save no meio, carregado e continuado.
fn session_after_autosave() -> Result<(Vec<u8>, GameSession), Box<dyn Error>> {
    let mut session = game(&sample_files()?)?;
    advance(&mut session, 5)?;
    let mut autosave = Vec::new();
    session.autosave(|bytes| {
        autosave = bytes.to_vec();
        Ok::<(), Box<dyn Error>>(())
    })?;
    session.send(UserCommand::Registrar { codigo: 1 })?;
    session.send(UserCommand::DefinirOpcao(OpcaoAjustavel::NivelCaos(9)))?;
    advance(&mut session, 2)?;
    let mut session = load(&session.save()?)?;
    session.send(UserCommand::Registrar { codigo: 2 })?;
    advance(&mut session, 1)?;
    // fica na fila
    session.send(UserCommand::Registrar { codigo: 3 })?;
    Ok((autosave, session))
}

#[test]
fn autosave_plus_the_log_reproduces_the_direct_run() -> TestResult {
    let (autosave, direct) = session_after_autosave()?;
    let saved = decode_save(&direct.save()?)?;
    assert_eq!(saved.log.entries, direct.replay_entries());
    assert_eq!(saved.log.entries.len(), 7);
    // o log fica fora do hash
    let bare = GameSession::from_sim_state(direct.sim_state().clone());
    assert_eq!(saved.header.content_hash, bare.content_hash()?);

    // cada entrada leva a data em que chegou
    let start = load(&autosave)?.sim_state().world.data;
    for (entry, day) in saved.log.entries.iter().zip([0, 0, 0, 1, 2, 2, 3]) {
        assert_eq!(entry.stamp.data, start.add_days(day)?, "{entry:?}");
        assert_eq!(entry.stamp.etapa, Stage::ComandosDoUsuario);
        assert_eq!(entry.stamp.minuto, 0);
    }

    // o autosave carregado, com o log anexado a mao
    let mut resumed = load(&autosave)?;
    assert!(resumed.replay_entries().is_empty());
    assert_eq!(saved.log.base.as_ref(), Some(resumed.sim_state()));
    for entry in &saved.log.entries {
        match &entry.action {
            ReplayAction::Send(command) => resumed.send(command.clone())?,
            ReplayAction::Advance => drop(resumed.advance()?),
            ReplayAction::MatchStep(until) => drop(resumed.match_step(*until)?),
        }
    }
    assert_eq!(resumed.content_hash()?, direct.content_hash()?);

    let replayed = replay(saved)?;
    assert_eq!(replayed.content_hash()?, direct.content_hash()?);
    assert_eq!(replayed.save()?, direct.save()?);
    // um autosave tem log vazio e reproduz a si mesmo
    let still = replay(decode_save(&autosave)?)?;
    assert_eq!(still.save()?, autosave);
    Ok(())
}

#[test]
fn only_accepted_inputs_are_logged_and_a_failed_autosave_keeps_them() -> TestResult {
    let (_, mut session) = session_after_autosave()?;
    let before = session.save()?;
    let refused = OpcaoAjustavel::AutosaveDias(0);
    assert!(matches!(
        session.send(UserCommand::DefinirOpcao(refused)),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_engine::CoreError::InvalidOptionValue
        ))
    ));
    let failed = session.autosave(|_| Err::<(), Box<dyn Error>>("disco cheio".into()));
    assert!(matches!(failed, Err(e) if e.to_string() == "disco cheio"));
    assert_eq!(session.save()?, before);
    session.autosave(|_| Ok::<(), Box<dyn Error>>(()))?;
    assert!(session.replay_entries().is_empty());
    Ok(())
}

#[test]
fn a_tampered_log_fails_the_replay() -> TestResult {
    let (_, session) = session_after_autosave()?;
    let good = decode_save(&session.save()?)?;
    let refused = |save: SaveFile| replay(save).err().ok_or("aceitou");

    let mut missing = good.clone();
    missing.log.entries.pop();
    assert!(matches!(refused(missing)?, EngineError::ReplayDivergente));

    let mut stamp = good.clone();
    stamp.log.entries.get_mut(3).ok_or("curto")?.stamp.minuto = 1;
    assert!(matches!(
        refused(stamp)?,
        EngineError::ReplayForaDeOrdem { indice: 3 }
    ));

    let mut base = good.clone();
    base.log
        .base
        .as_mut()
        .ok_or("sem base")?
        .world
        .opcoes
        .autosave_dias = 0;
    let error = refused(base)?;
    assert!(
        matches!(&error, EngineError::Core(e) if e.to_string() == "valor de opcao invalido"),
        "{error:?}"
    );

    let mut invalid = good;
    let entry = invalid.log.entries.get_mut(0).ok_or("curto")?;
    let option = OpcaoAjustavel::AutosaveDias(0);
    entry.action = ReplayAction::Send(UserCommand::DefinirOpcao(option));
    assert!(matches!(
        refused(invalid)?,
        EngineError::ReplayEntrada { indice: 0, .. }
    ));
    Ok(())
}

#[test]
fn cli_replay_prints_the_saved_hash_and_logs() -> TestResult {
    let (dir, save) = new_save("replay")?;
    // 10 dias: autosave no 7o e 3 entradas depois dele
    let simulated = sim(&dir, "jogo.uaifoot", "10")?;
    assert!(simulated.status.success(), "{simulated:?}");
    let before = fs::read(&save)?;
    assert_eq!(decode_save(&before)?.log.entries.len(), 3);
    let expected = hex(&load(&before)?.content_hash()?);

    let run = |file: &str| uaifoot().args(["replay", file]).current_dir(&dir).output();
    let output = run("jogo.uaifoot")?;
    assert!(output.status.success(), "{output:?}");
    let message = String::from_utf8(output.stdout)?;
    assert!(
        message.contains(&format!("3 entradas, content_hash {expected}")),
        "{message}"
    );
    assert!(String::from_utf8(simulated.stdout)?.contains(&expected));
    assert_eq!(fs::read(&save)?, before);
    let logged = || -> std::io::Result<String> {
        let files = contents(&dir.join("logs"))?;
        let bytes: Vec<u8> = files.into_iter().flat_map(|(_, b)| b).collect();
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    let text = logged()?;
    assert!(text.contains(&expected), "{text}");
    assert!(text.contains("indice="), "{text}");
    assert!(!text.contains("diverge"), "{text}");

    let mut other_version = before.clone();
    // o primeiro byte depois do magic e a versao
    *other_version.get_mut(8).ok_or("curto")? += 1;
    let truncated = before.get(..before.len() / 2).ok_or("curto")?;
    for (bytes, expected) in [
        (truncated, "save"),
        (&other_version[..], "versão mais nova do jogo"),
    ] {
        fs::write(dir.join("ruim.uaifoot"), bytes)?;
        assert_rejected(run("ruim.uaifoot")?, expected)?;
    }
    let mut tampered = decode_save(&before)?;
    tampered.log.entries.pop();
    fs::write(dir.join("ruim.uaifoot"), encode_save(&tampered)?)?;
    assert_rejected(run("ruim.uaifoot")?, "diverge")?;
    let text = logged()?;
    assert!(text.contains("diverge"), "{text}");
    assert_rejected(run("nao-existe.uaifoot")?, "nao-existe.uaifoot")?;
    Ok(())
}

#[test]
fn cli_replay_runs_without_a_log() -> TestResult {
    let (dir, _) = new_save("replay-sem-log")?;
    let run = |file: &str| uaifoot().args(["replay", file]).current_dir(&dir).output();
    // um caminho errado nao cria `logs/`
    assert_rejected(run("nao-existe.uaifoot")?, "nao-existe.uaifoot")?;
    assert!(!dir.join("logs").exists());

    fs::write(dir.join("logs"), "ocupado")?;
    let output = run("jogo.uaifoot")?;
    assert!(output.status.success(), "{output:?}");
    let warning = String::from_utf8(output.stderr)?;
    assert!(warning.contains("log indisponivel"), "{warning}");
    assert!(String::from_utf8(output.stdout)?.contains("content_hash"));
    Ok(())
}

#[test]
fn saving_twice_has_no_side_effect() -> TestResult {
    let session = game(&sample_files()?)?;
    let state = session.sim_state().clone();
    let hash = session.content_hash()?;
    assert_eq!(session.save()?, session.save()?);
    assert_eq!(session.sim_state(), &state);
    assert_eq!(session.content_hash()?, hash);
    Ok(())
}

/// A sessao do save dourado: o pack ficticio mais uma competicao com todos os
/// tipos de fase, uma virada, opcoes preenchidas e um comando na fila, para
/// nada ficar vazio no layout.
fn golden_session() -> Result<GameSession, Box<dyn Error>> {
    let mut files = sample_files()?;
    files.insert(
        "competicoes/copa.ron".to_owned(),
        br#"(id: "copa", nome: "Copa", regras: "padrao",
            participantes: ["jatoba-rubro", "monte-farol"], valid_from: 2000,
            valid_until: Some(2026), var_disponivel: true,
            serie: Some("copa-nacional"),
            renovacao: Some(Combined([
                FromOutcome(comp_id: "copa-nacional", stage_idx: 0, from_rank: 1, to_rank: 1),
                CbfRanking(from_rank: 1, count: 1, exclude_comp: None),
            ])),
            fases: [League((
                entrada: Fixed(2), turnos: TurnoEReturno,
                datas: [(mes: 11, dia: 30), (mes: 12, dia: 1)],
                desempates: [Points, DrawLot],
                zonas: [(from_pos: 1, to_pos: 1, label: "Campeao", kind: Qualification)],
                premios: [(posicao: 1, valor: 100)],
            )), Knockout((
                entrada: Fixed(2), jogos: Single, mando: Draw, sorteio: Open,
                datas: [(mes: 11, dia: 29)],
            )), Playoff((
                entrada: Fixed(2), jogos: TwoLegs, mando: BetterSeed, sorteio: TwoPots,
                datas: [(mes: 12, dia: 2), (mes: 12, dia: 3)],
            )), Final((
                entrada: Fixed(2), jogos: Single,
                mando: NeutralVenue(stadium: "estadio-farol"), sorteio: Seeded,
                datas: [(mes: 12, dia: 4)],
            ))])"#
            .to_vec(),
    );
    // a copa do ranking: agendada, depois das datas da `copa`
    files.insert(
        "competicoes/torneio-regional.ron".to_owned(),
        br#"(id: "torneio-regional", nome: "Torneio", regras: "padrao",
            participantes: ["atletico-brumavento", "cacimba-dourada"], valid_from: 2000,
            valid_until: None, fases: [League((entrada: Fixed(2), turnos: Unico,
                datas: [(mes: 12, dia: 20)], desempates: [Points, DrawLot]))])"#
            .to_vec(),
    );
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["copa", "torneio-regional"], virada: Some((mes: 12, dia: 31)),
            ranking_cbf: ["ferrolandia"],
            cbf: Some((regras: "padrao", copa: "torneio-regional",
                ligas: {1: (comp_id: "copa-nacional", fase: Some(0))},
                pontos: {"ferrolandia": [10, 5]})),
            continental: Some((liga: "copa-nacional", libertadores_grupos: 1,
                copas: [(comp_id: "copa-nacional", grupos: 1, previa: 0)],
                reputacao_libertadores: 2, reputacao_sul_americana: 1)))"#
            .to_vec(),
    );
    let mut session = game(&files)?;
    advance(&mut session, 3)?;
    let mut state = session.sim_state().clone();
    let (competition, _) = state.world.competicoes.iter().next().ok_or("sem copa")?;
    let (nation, _) = state.world.selecoes.iter().next().ok_or("sem selecao")?;
    state
        .world
        .opcoes
        .var_por_competicao
        .insert(competition, true);
    state
        .world
        .opcoes
        .interrupcoes
        .insert(EventKind::ViradaDeTemporada);
    state.opcoes_fixas.selecao_alvo = Some(nation);
    let (clube, _) = state.world.clubes.iter().next().ok_or("sem clube")?;
    state.world.vagas_continentais.sul_americana = vec![clube];
    state.world.reputacao.insert(clube, 3);
    // uma partida jogada, com valores distintos entre si
    let (id, mut fixture) = state
        .world
        .partidas
        .iter()
        .next()
        .map(|(id, f)| (id, f.clone()))
        .ok_or("sem partida")?;
    fixture.tipo = TipoPartida::Classico;
    fixture.resultado = Some(MatchResult {
        gols_mandante: 3,
        gols_visitante: 2,
        acrescimos: [4, 5],
        penaltis: Some([6, 7]),
        vencedor_desempate: Some(fixture.visitante),
    });
    *state.world.partidas.get_mut(id)? = fixture;
    let mut session = GameSession::from_sim_state(state);
    session.send(UserCommand::Registrar { codigo: 7 })?;
    session.advance()?;
    // o log fica com `Send` e `Advance`, e a fila nao fica vazia
    session.send(UserCommand::Registrar { codigo: 8 })?;
    session.send(UserCommand::DefinirOpcao(OpcaoAjustavel::AutosaveDias(14)))?;
    Ok(session)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// O dourado do formato liberado `semver` (`save-<semver>.uaifoot` e o
/// `.hash` com o `content_hash` dele).
fn dourado(semver: &str) -> (PathBuf, PathBuf) {
    let dir = root().join("tests/golden");
    (
        dir.join(format!("save-{semver}.uaifoot")),
        dir.join(format!("save-{semver}.hash")),
    )
}

/// `content_hash` do dourado `1.0.0`, fixo aqui alem do `.hash`: o arquivo
/// nunca e regenerado (veja [`released_formats_load_forever`]).
const HASH_1_0_0: &str = "912108a02313d4e42e991614132778ece611c077f9c4b153ed7a9f5151e0bb74";

/// Formato `1.0.0` (Epico 9, o release): a versao 74 congelada. Daqui em
/// diante uma mudanca de layout sobe `FORMAT_VERSION`, ganha uma versao
/// semantica nova em `FORMATOS`, um passo de migracao e o dourado dela;
/// o `save-1.0.0` nunca e regenerado.
///
/// Versao 74 (frente S7): os grupos por potes, pela ordem da entrada
/// (`GroupConstraint::potes`, os estaduais do Brasfoot), e a classificacao
/// pela tabela geral da fase de grupos (`GroupsDef::classificacao_geral`, o
/// playoff de acesso com grupos). O dourado e o hash da sessao com virada
/// foram regenerados de proposito.
///
/// Versao 73 (frente SE): o dia do ultimo pedido de aumento por atleta
/// (`Mercado::ultimo_aumento`) e as ausencias recentes do clube do usuario
/// no entrosamento (`Entrosamento::ausencias`). O dourado e o hash da sessao
/// com virada foram regenerados de proposito.
///
/// Versao 72 (frente SB): a cota continental por jogo passa a ser por
/// divisao (`RegrasFinancas::cota_jogo_continental: [i64; 5]`), as ligas
/// proprias dos clubes estrangeiros sem liga (`liga-ext-*`) e o estadio
/// menor do clube gerado. O dourado e o hash da sessao com virada foram
/// regenerados de proposito.
///
/// Versao 71 (frente TC, juntada depois da AV): liderança nos atributos do tecnico, cursos e
/// auxiliar no patrimonio (`Patrimonio::cursos`, `auxiliar`), entrosamento por
/// clube (`Gestao::entrosamento`), titulos dos jogadores
/// (`Premiacoes::titulos_jogadores`), premios de craque e selecao do
/// campeonato e os comandos `Curso` e `EscolherAuxiliar`. O dourado e o hash
/// da sessao com virada foram regenerados de proposito.
///
/// Versao 70 (frente AV): a renovacao recusada pelo atleta
/// (`Mercado::renovacao_recusada`), que so volta a ser negociada em 30 dias
/// (V13, tela 70). O dourado e o hash da sessao com virada foram regenerados
/// de proposito.
///
/// Versao 69 (frente MK): o publico gravado por partida (`Fixture::publico`)
/// e somado na campanha (`ClubStats::publico_casa`, `jogos_com_publico`), a
/// meta `TipoMeta::MediaPublico` do patrocinio, o evento
/// `ClassificadoMataMata` e a verba garantida no contrato do tecnico do
/// usuario (`FinancasClube::verba_garantida`, FR-27). O dourado e o hash da sessao com virada foram
/// regenerados de proposito.
///
/// Versao 68 (perf item M): treino e recuperacao viram o comando em lote
/// `AjustarJogadores` (fora do save), junto com o treino semanal do mundo
/// nao visto (item L). O dourado e o hash da sessao com virada foram
/// regenerados de proposito.
///
/// Versao 67 (frente FC, formatos do Brasfoot): a variante
/// `Pairing::OtherGroups` (grupos que jogam contra todos os outros grupos,
/// Paulista e Mineiro reais). O dourado foi regenerado de proposito.
///
/// Versao 66 (frente C2, economia): `Termos::metas` (`Meta`, `TipoMeta`),
/// `Mercado::insatisfeito_desde` e as regras `RegrasFinancas::{premio_posicao_liga,
/// cota_jogo_copa, cota_jogo_continental}` e `RegrasMercado::{rescisao_meses_insatisfeito,
/// rescisao_carencia_meses}`. O dourado e o hash da sessao com virada foram
/// regenerados de proposito.
///
/// Versao 65 (frente C1, campeao na hora): `SeasonArchive::decidido`
/// (`DecididoNaTemporada`), as variantes `EncerrarCompeticao` e
/// `MarcarLiderGarantido` e os eventos `CompeticaoEncerrada` e
/// `LiderGarantido`. O dourado e o hash da sessao com virada foram
/// regenerados de proposito.
///
/// Versao 64 (frente C3, carreira e mundo): `Negociacao::sem_exclusividade`,
/// `CarreiraUsuario::exclusividade`, `ClubRecords::classicos`, regras novas em
/// `OfertasRules` e `CoachRankingWeights`, e as variantes
/// `UserCommand::PedirFimExclusividade` e `ComandoCarreira::ResponderExclusividade`.
/// As frentes BF, N, T e Q entraram antes sem mudar o formato. O dourado e o
/// hash da sessao com virada foram regenerados de proposito.
///
/// Versao 63 (frente J2, patrocinio por marca): o campo `marca` em
/// `PedidoClube::ResponderPatrocinio`. A frente CA (calendario espalhado e
/// pack de exemplo com o Brasileiro depois dos estaduais) e a F2 entraram antes
/// sem mudar o formato. O dourado e o hash da sessao com virada foram
/// regenerados de proposito.
///
/// Versao 62 (frente J, variedade das propostas de emprego): a regra
/// `OfertasRules::ruido_escore` (com `serde(default)`). As frentes A, B, D3 e R
/// entraram antes sem mudar o formato. O dourado e o hash da sessao com virada
/// foram regenerados de proposito.
///
/// Versao 61 (frente S, patrocinio com varias ofertas): `Patrocinios::recusadas`
/// e as regras `RegrasPatrocinio::{ofertas, variacao_bps}` e
/// `OfertasRules::reputacao_demissao_bps`; a frente L entrou antes sem mudar o
/// formato. O dourado e o hash da sessao com virada foram regenerados de
/// proposito.
///
/// Versao 60 (frente K, Inicio e carreira): `Patrimonio::carreira`
/// (`pontos_livres`, `pontos_ganhos`, `confianca`, `metas`),
/// `DesempenhoTemporada::conquistas`, `SeasonArchive::anteriores` e a variante
/// `UserCommand::Carreira`; a frente V2 entrou na mesma versao. O dourado e o
/// hash da sessao com virada foram regenerados de proposito.
///
/// Versao 59 (frente P2, regras de posicao e tatica): `PlayerRulesDef`
/// ganha `compatibilidade` e `perda_emergencia_bps`; `TaticaEmJogo` ganha
/// `encaixe`, `estilos`, `posturas`, `postura` e `postura_base`; variante nova
/// `Resposta::SubstituirEm`. O dourado e o hash da sessao com virada foram
/// regenerados de proposito.
///
/// Versao 58 (frente R2, story 10.10): `regen_inicio_pct` vira
/// `regen_inicio_abaixo` (mesmo `u8`, outro significado: pontos abaixo do
/// potencial) e jogar faz o atleta evoluir ate a aposentadoria; a frente M2
/// (peneira da IA, livres, continentais) entrou na mesma versao. O dourado e o
/// hash da sessao com virada foram regenerados de proposito.
///
/// Versao 56 (frente G, sobras de gestao): `FinancasClube::orcamento`,
/// `Gestao::convite`, `RegrasFinancas::premio_titulo`, `RegrasEstadio::ia_obra_*`
/// e variantes novas no fim de enums; o dourado e o hash da sessao com virada
/// foram regenerados de proposito.
///
/// Versao 55 (16/12/2026): sai o par artificial `1.0.0`/`1.1.0` da frente K
/// (o `1.0.0` e o formato do release do Epico 9): o `SimState` perde
/// `formatos_anteriores`, a cadeia de migracao fica vazia e os dourados
/// `save-1.0.0` e `save-1.1.0` saem; o dourado e o hash da sessao com virada
/// foram regenerados de proposito.
///
/// Versao 54 (story 10.10, frente R): `regen_inicio_pct` e `regen_potencial`
/// em `RegrasEstadio` e `ia_faixa_acima` em `RegrasMercado`, que calibram o
/// nivel das ligas em 20 temporadas; o dourado e o hash da sessao com virada
/// foram regenerados de proposito.
///
/// Versao 53 (frente L, junto com a v51 e a v52): `Gestao::treino_delegado` (FR-56, o treino
/// planejado pelo auxiliar) e o pedido `PedidoClube::DelegarTreino`; o dourado
/// e o hash da sessao com virada foram regenerados de proposito.
///
/// Versao 52 (frente I, junto com a v51 da 20.1): `Mercado::leiloes` e `prox_leilao`, os eventos e
/// avisos do leilao e os parametros dele em `RegrasMercado` (Story 19.1);
/// `Mercado::peneira`, `Assunto::Peneira`, `SystemTag::Peneira` e
/// `RegrasPeneira` em `RegrasClube` (Story 19.2); o dourado e o hash da
/// sessao com virada foram regenerados de proposito.
///
/// Versao 51 (Story 20.1): `Calendario::tabelas_continentais` (as tabelas das
/// ligas de elite que dao as vagas `EntrySource::ConfederationQualifiers`) e
/// as continentais das outras confederacoes no pack de amostra; o dourado e o
/// hash da sessao com virada foram regenerados de proposito.
///
/// Versao 50 (Epico 18, junto com a v49 da frente H): `World::recorte` (paises ativos e grupos de
/// competicoes desligados, FR-51), `CompetitionDef::virada` (Story 18.2) e
/// `CompetitionDef::divisao` (Story 18.3); o dourado e o hash da sessao com
/// virada foram regenerados de proposito.
///
/// Versao 49 (frente H): `Gestao::torneios` (FR-60) e o sorteio com potes
/// pelo ranking de selecoes (FR-59); o dourado e o hash da sessao com virada
/// foram regenerados de proposito.
///
/// Versao 48 (Epico 11 completo, junto com a v47): sai `Mercado::observados`
/// (a lista e so a `Gestao::observados`), rumores, promessas, estrelas,
/// renovacao automatica, multas e as `RegrasFinancas` do balanceamento; o
/// dourado e o hash da sessao com virada foram regenerados de proposito.
///
/// Versao 47 (Epico 12, Meu clube, junto com a v46): `RegrasEstadio` e
/// `RegrasPatrocinio`, `Gestao` com estadios, precos, obras, pedidos e
/// patrocinios, e o publico por setor; o dourado e o hash da sessao com virada
/// foram regenerados de proposito.
///
/// Versao 46 (frente C, junto com a v45): `RuleSet::financas` (as
/// `RegrasFinancas` saem do core para `uaifoot-rules` e o pack), premios em
/// dinheiro e `Gestao::observados`; o dourado e o hash da sessao com virada
/// foram regenerados de proposito.
///
/// Versao 45 (Epico 11, mercado de jogadores): `World::mercado` (contratos,
/// propostas, rumores, satisfacao, promessas e estrelas), `RegrasMercado` no
/// `RuleSet`, `Command::Mercado`, `UserCommand::Mercado`, `InboxKind::Mercado`,
/// `GameEventKind::Mercado` e o recorde de transferencia; o dourado e o hash da
/// sessao com virada foram regenerados de proposito.
///
/// Versao 44 (Epico 10: 10.3 a 10.9 e FR-52): `World::gestao` (treinos,
/// sequencia, financas e emprestimos), `Command::Gestao`, `UserCommand::Clube`,
/// `RegrasLesao` e os eventos de treino e financas; o dourado e o hash da
/// sessao com virada foram regenerados de proposito.
///
/// Versao 43 (Epico 14: 14.1, 14.3, 14.4, FR-53 e extras da 14.2, junto com
/// a v42): `EvolucaoRules`, `PremiosRules`, `CandidaturaRules`,
/// `World::premiacoes` e `historico_carreira`, `UserCommand::Candidatar`,
/// `DelegationReason::CursoDeLicenca` e a licenca minima nos packs; o dourado
/// e o hash da sessao com virada foram regenerados de proposito.
///
/// Versao 42 (Epico 13, junto com a v41): `World::clubes_estrangeiros`,
/// `EntrySource` com as fontes continentais, `Confederation` em
/// `uaifoot-rules`, `Command::CreditarTitulo` e as continentais no pack; o
/// dourado e o hash da sessao com virada foram regenerados de proposito.
///
/// Versao 41 (stories 20.3, 20.4 e 21.2, juntas com o FR-57 e a 14.2):
/// `DifficultyPreset`, `Club::rivais`, `World::recordes` e
/// `Command::DefinirRecordes`; o dourado foi regenerado de proposito.
///
/// Versao 40 (Story 14.2): curso e taxa pendente no `Patrimonio`,
/// `LicencaRules`, `InboxKind::TaxaLicenca` e os comandos de licenca; o
/// dourado foi regenerado de proposito.
///
/// Versao 39 (FR-57): `World::patrimonio` e `Command::LancarPatrimonio`; o
/// dourado foi regenerado de proposito.
///
/// Versao 37 (Story 7.5): `World::dia_aberto` e `MatchState` serializavel; o
/// dourado foi regenerado de proposito.
///
/// Versao 36 (Story 7.4): a cobranca direta de falta mudou a simulacao (o
/// layout e o mesmo), e o replay de um log anterior divergiria; o dourado foi
/// regenerado de proposito.
///
/// Versao 35 (Story 5.5): `World::convocacoes`, `UserCommand::Convocar`,
/// `Command::RegistrarConvocacao`, `InboxKind::Convocacao`, `JanelaDeConvocacao`
/// e os campos de convocacao em `SelecaoRules`; o dourado foi regenerado de
/// proposito.
///
/// Versao 33 (Story 5.3): `Nation::vaga`/`resfriamento`, `SelecaoRules` em
/// `RegrasCarreira`, `InboxKind::ConviteSelecao`, `ConviteDeSelecao` e os
/// comandos de vaga, contratacao e resfriamento de selecao; o dourado foi
/// regenerado de proposito.
///
/// Versao 32 (Story 5.2): `Club::selecao`, `TipoPartida` de amistoso de selecao
/// e `Calendario::fifa_windows`; o dourado foi regenerado de proposito.
///
/// Versao 31 (Story 5.1): `Player::no_exterior` e forca/confederacao em `Nation`;
/// o dourado foi regenerado de proposito.
///
/// Versao 21 (Story 3.8): `World::historico`; o dourado foi regenerado de
/// proposito.
///
/// Versao 19 (Story 3.6): `Calendario::cbf` e a formula do ranking nas regras
/// de carreira.
///
/// Versao 29 (Story 4.8): `IaRules` em `RegrasCarreira`, `SystemTag::CarreiraIa`,
/// `NewEntity::Coach`, `ContratarTecnicoIa` e `TecnicoContratado`.
///
/// Versao 27 (Story 4.6): `World::relatorios_temporada`, `AvaliacaoRules` em
/// `ConfiancaRules` e os comandos de confianca inicial e de relatorio.
///
/// Versao 26 (Story 4.5): `Contract` ganha confianca, pressao e multa devida;
/// `Club::fator_publico_bps`; `ConfiancaRules` e os comandos e eventos de
/// diretoria e torcida.
///
/// Versao 25 (Story 4.4): `World::contratos`, `World::modo`,
/// `World::data_inicial`, `InboxItem::proposta`, `OfertasRules` e os comandos de
/// proposta e escolha de clube.
///
/// Versao 24 (Story 4.3): `World::eventos`, `World::eventos_anterior` e
/// `SaveOptions::prioridades`.
///
/// Versao 23 (Story 4.2): `World::inbox`, `UserCommand::Responder` e os eventos
/// da caixa de entrada.
///
/// Versao 22 (Story 4.1): `Coach` ganha controle, ficha, reputacao e objetivo e
/// `RegrasCarreira` ganha `reputacao_inicial`.
///
/// Versao 18 (Story 3.5): temporada, vagas continentais e reputacao no `World`,
/// serie e renovacao nas competicoes e a regra continental no calendario.
///
/// Versao 16 (Story 3.3): grupos e campanha herdada em `World::ligas`, UF e
/// regiao dos clubes, entradas por origem e ranking; o dourado foi regenerado
/// de proposito e os de 1 a 15 seguem versionados para a recusa.
///
/// Versao 15 (Story 3.2): `World::chaves` e as fases eliminatorias mudaram o
/// layout; o dourado foi regenerado de proposito.
///
/// Falhou? O layout mudou: incremente `FORMAT_VERSION`, de a ela uma versao
/// semantica nova em `FORMATOS`, escreva o passo de migracao e gere o
/// dourado do formato novo com
/// `UAIFOOT_GERAR_DOURADO=1 cargo test --test golden_save`. So gera com os
/// dois arquivos ausentes: nada e sobrescrito, e o de um formato liberado
/// nunca e apagado.
#[test]
fn golden_save_is_frozen() -> TestResult {
    let semver = formato_semver(FORMAT_VERSION).ok_or("formato atual sem versao semantica")?;
    let (save_path, hash_path) = dourado(semver);
    let session = golden_session()?;
    let fresh = session.save()?;
    let hash = hex(&session.content_hash()?);
    let absent = !save_path.exists() && !hash_path.exists();
    if std::env::var_os("UAIFOOT_GERAR_DOURADO").is_some() && absent {
        if let Some(dir) = save_path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&save_path, &fresh)?;
        fs::write(&hash_path, format!("{hash}\n"))?;
    }
    let golden = fs::read(&save_path).map_err(|e| format!("{}: {e}", save_path.display()))?;
    assert_eq!(hash, fs::read_to_string(&hash_path)?.trim_end());

    let loaded = load(&golden)?;
    assert_eq!(loaded.sim_state(), session.sim_state());
    // 10 * 5 + 5 * 4
    let ranking = cbf_ranking_view(loaded.sim_state())?;
    assert_eq!(ranking.linhas.first().map(|l| l.pontos), Some(70));
    // a liga da copa abriu e ja apurou jogos: nada de classificacao vazia
    let liga = loaded.sim_state().world.ligas.values().next();
    assert!(liga.is_some_and(|l| !l.registro.partidas.is_empty()));
    // e as tres chaves abriram, com ao menos um confronto decidido
    let chaves = &loaded.sim_state().world.chaves;
    assert_eq!(chaves.len(), 3);
    assert!(
        chaves
            .values()
            .flat_map(|c| c.rodadas.iter().flatten())
            .any(|c| c.vencedor.is_some())
    );

    // a versao do app muda a cada release sem mudar o formato
    let mut current: SaveFile = decode_save(&fresh)?;
    current.header.app_version = decode_save(&golden)?.header.app_version;
    assert_eq!(encode_save(&current)?, golden);
    Ok(())
}

/// Guarda do formato desde o `1.0.0`: a tabela `FORMATOS` comeca no `1.0.0`
/// e termina no atual, e o dourado de cada formato liberado segue no disco,
/// com o mesmo `content_hash`, abre pela cadeia de migracao e segue jogavel.
/// Mudar a estrutura do save sem formato novo quebra [`golden_save_is_frozen`];
/// subir `FORMAT_VERSION` sem formato novo ou sem passo quebra aqui (e
/// `cadeia_real_vai_do_1_0_0_ate_a_atual` no `uaifoot-save`); regenerar o
/// `save-1.0.0` quebra o [`HASH_1_0_0`].
#[test]
fn released_formats_load_forever() -> TestResult {
    assert_eq!(FORMATOS.first(), Some(&(FORMAT_1_0_0, "1.0.0")));
    assert_eq!(FORMATOS.last().map(|f| f.0), Some(FORMAT_VERSION));
    assert!(FORMATOS.windows(2).all(|w| w[0].0 < w[1].0));

    for &(versao, semver) in FORMATOS {
        let (save_path, hash_path) = dourado(semver);
        let golden = fs::read(&save_path).map_err(|e| format!("{}: {e}", save_path.display()))?;
        let hash = fs::read_to_string(&hash_path)?;
        if versao == FORMAT_1_0_0 {
            assert_eq!(hash.trim_end(), HASH_1_0_0);
        }
        assert_eq!(uaifoot_engine::versao_save(&golden)?, versao);
        // a migracao confere o `content_hash` do cabecalho contra o estado;
        // no atual, o cabecalho e lido direto
        let atual = match uaifoot_engine::migrar_save(&golden)? {
            Some(migrado) => migrado,
            None => {
                let header = uaifoot_engine::decode_save_header(&golden)?;
                assert_eq!(hex(&header.content_hash), hash.trim_end());
                golden
            }
        };
        let migrado = decode_save(&atual)?;
        assert_eq!(migrado.header.format_version, FORMAT_VERSION);
        // o log do dourado reproduz o estado (migrado ou nao)
        let replayed = replay(migrado.clone())?;
        assert_eq!(
            hex(&replayed.content_hash()?),
            hex(&migrado.header.content_hash)
        );
        let mut session = load(&atual)?;
        let data = session.sim_state().world.data;
        advance(&mut session, 5)?;
        let reloaded = load(&session.save()?)?;
        assert_eq!(reloaded.sim_state().world.data, data.add_days(5)?);
    }
    Ok(())
}

/// Os dourados `save-v<N>` sao todos de antes do `1.0.0`: recusados pela
/// leitura e pela cadeia, que comeca no `1.0.0`.
#[test]
fn pre_1_0_golden_saves_are_refused() -> TestResult {
    let mut vistos = 0;
    for entry in fs::read_dir(root().join("tests/golden"))? {
        let path = entry?.path();
        let nome = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let Some(version) = nome
            .strip_prefix("save-v")
            .and_then(|n| n.strip_suffix(".uaifoot"))
        else {
            continue;
        };
        let version: u32 = version.parse()?;
        assert!(version < FORMAT_1_0_0, "{nome} nao e anterior ao 1.0.0");
        let bytes = fs::read(&path)?;
        let result = load(&bytes);
        assert!(
            matches!(
                result,
                Err(EngineError::Save(SaveError::VersaoIncompativel {
                    encontrada,
                    esperada: FORMAT_VERSION,
                })) if encontrada == version
            ),
            "{nome}: {result:?}"
        );
        assert!(
            matches!(
                uaifoot_engine::migrar_save(&bytes),
                Err(SaveError::VersaoIncompativel { .. })
            ),
            "{nome}"
        );
        vistos += 1;
    }
    assert!(vistos > 0);
    Ok(())
}

/// O `uaifoot sim` sobre o dourado `1.0.0` joga e grava o save (migrado,
/// com o original em `.v<N>.bak`, quando o formato atual for outro).
#[test]
fn cli_sim_plays_a_1_0_0_save() -> TestResult {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sim-1.0.0");
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    let original = fs::read(dourado("1.0.0").0)?;
    fs::write(dir.join("velho.uaifoot"), &original)?;
    let output = sim(&dir, "velho.uaifoot", "2")?;
    assert!(output.status.success(), "{output:?}");
    let antes = load(&original)?.sim_state().world.data;
    let novo = load(&fs::read(dir.join("velho.uaifoot"))?)?;
    assert_eq!(novo.sim_state().world.data, antes.add_days(2)?);
    if FORMAT_VERSION != FORMAT_1_0_0 {
        let bak = format!("velho.uaifoot.v{FORMAT_1_0_0}.bak");
        assert_eq!(fs::read(dir.join(bak))?, original);
    }
    Ok(())
}

fn uaifoot() -> Command {
    Command::new(env!("CARGO_BIN_EXE_uaifoot"))
}

/// Diretorio so deste teste, com um save recem criado.
fn new_save(name: &str) -> Result<(PathBuf, PathBuf), Box<dyn Error>> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    let (pack, _) = build_pack(&sample_files()?)?;
    fs::write(dir.join("sample.uaipack"), pack)?;
    let created = uaifoot()
        .args([
            "new",
            "--seed",
            "42",
            "--pack",
            "sample.uaipack",
            "--out",
            "jogo.uaifoot",
        ])
        .current_dir(&dir)
        .output()?;
    assert!(created.status.success(), "{created:?}");
    let save = dir.join("jogo.uaifoot");
    Ok((dir, save))
}

fn names(dir: &Path) -> std::io::Result<Vec<String>> {
    let mut names = fs::read_dir(dir)?
        .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
        .collect::<std::io::Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

#[test]
fn cli_resumes_from_the_rewritten_save() -> TestResult {
    let (dir, save) = new_save("resume")?;
    let straight = dir.join("direto.uaifoot");
    fs::copy(&save, &straight)?;
    for (path, days) in [(&save, "30"), (&save, "30"), (&straight, "60")] {
        let output = uaifoot()
            .args(["sim", "--days", days, "--save"])
            .arg(path)
            .output()?;
        assert!(output.status.success(), "{output:?}");
    }
    assert_eq!(fs::read(&save)?, fs::read(&straight)?);
    for slot in [1, 2] {
        assert_eq!(
            fs::read(dir.join(format!("jogo.autosave-{slot}.uaifoot")))?,
            fs::read(dir.join(format!("direto.autosave-{slot}.uaifoot")))?
        );
    }
    // nenhum temporario sobra
    assert_eq!(
        names(&dir)?,
        [
            "direto.autosave-1.uaifoot",
            "direto.autosave-2.uaifoot",
            "direto.uaifoot",
            "jogo.autosave-1.uaifoot",
            "jogo.autosave-2.uaifoot",
            "jogo.uaifoot",
            "sample.uaipack"
        ]
    );
    Ok(())
}

#[test]
fn cli_plays_out_the_user_match_day() -> TestResult {
    let (dir, save) = new_save("tecnico")?;
    let (pack, _) = build_pack(&sample_files()?)?;
    let pedido = NewGameRequest {
        pack_id: String::new(),
        seed: 42,
        modo: ModoJogoDto::Livre,
        coach: None,
        options: None,
    };
    let mut session = new_game_from_request(&pack, &pedido)?;
    session.send(UserCommand::EscolherClube { clube: ClubId(0) })?;
    let inicio = session.sim_state().world.data;
    fs::write(&save, session.save()?)?;
    // quantos dias ate o primeiro pre-jogo
    let mut antes = 0;
    while !matches!(session.advance()?, AdvanceOutcome::PreMatch(_)) {
        antes += 1;
        assert!(antes < 366, "sem jogo do usuario em um ano");
    }
    let dias = antes + 3;
    let output = sim(&dir, "jogo.uaifoot", &dias.to_string())?;
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout)?;
    assert!(stdout.contains(&format!("ok, {dias} dias")), "{stdout}");
    let fim = load(&fs::read(&save)?)?;
    assert_eq!(fim.sim_state().world.data, inicio.add_days(dias)?);
    Ok(())
}

#[test]
fn cli_keeps_the_two_latest_autosaves() -> TestResult {
    let (dir, save) = new_save("autosave")?;
    let start = load(&fs::read(&save)?)?.sim_state().world.data;
    // (dias desta execucao, dia de jogo de cada autosave: o 1 e o 2)
    for (days, expected) in [
        ("6", &[][..]),
        ("1", &[7]),
        ("7", &[14, 7]),
        ("20", &[28, 21]),
    ] {
        let output = sim(&dir, "jogo.uaifoot", days)?;
        assert!(output.status.success(), "{output:?}");
        let mut files = vec!["jogo.uaifoot".to_owned(), "sample.uaipack".to_owned()];
        for (slot, day) in (1..).zip(expected) {
            let name = format!("jogo.autosave-{slot}.uaifoot");
            let session = load(&fs::read(dir.join(&name))?)?;
            let world = &session.sim_state().world;
            assert_eq!(world.data, start.add_days(*day)?, "{name} apos {days}");
            assert_eq!(world.dias_desde_autosave, 0);
            files.push(name);
        }
        files.sort();
        assert_eq!(names(&dir)?, files);
    }
    Ok(())
}

#[test]
fn a_failed_autosave_keeps_the_save_and_fails() -> TestResult {
    let (dir, save) = new_save("autosave-blocked")?;
    fs::create_dir(dir.join("jogo.autosave-1.uaifoot"))?;
    let before = fs::read(&save)?;
    let output = sim(&dir, "jogo.uaifoot", "7")?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8(output.stderr)?;
    assert!(message.contains("jogo.autosave-1.uaifoot"), "{message}");
    assert_eq!(fs::read(&save)?, before);
    assert!(dir.join("jogo.autosave-1.uaifoot").is_dir());
    Ok(())
}

fn sim(dir: &Path, save: &str, days: &str) -> std::io::Result<Output> {
    uaifoot()
        .args(["sim", "--days", days, "--save", save])
        .current_dir(dir)
        .output()
}

#[test]
fn zero_days_do_not_write() -> TestResult {
    let (dir, save) = new_save("zero-days")?;
    // regravar daria os mesmos bytes; num destino somente leitura, daria erro
    let mut permissions = fs::metadata(&save)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&save, permissions)?;
    let output = sim(&dir, "jogo.uaifoot", "0")?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

#[cfg(unix)]
fn mode(path: &Path) -> std::io::Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    Ok(fs::metadata(path)?.permissions().mode() & 0o777)
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(unix)]
#[test]
fn a_read_only_save_is_refused() -> TestResult {
    let (dir, save) = new_save("read-only")?;
    set_mode(&save, 0o400)?;
    let before = fs::read(&save)?;
    let files = names(&dir)?;
    let over = uaifoot()
        .args(["new", "--pack", "sample.uaipack", "--out", "jogo.uaifoot"])
        .current_dir(&dir)
        .output()?;
    for output in [sim(&dir, "jogo.uaifoot", "1")?, over] {
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let message = String::from_utf8(output.stderr)?;
        assert!(message.contains("somente leitura"), "{message}");
    }
    assert_eq!(fs::read(&save)?, before);
    assert_eq!(mode(&save)?, 0o400);
    assert_eq!(names(&dir)?, files);
    Ok(())
}

#[cfg(unix)]
#[test]
fn sim_keeps_permissions() -> TestResult {
    let (dir, save) = new_save("permissions")?;
    set_mode(&save, 0o600)?;
    let before = fs::read(&save)?;
    let output = sim(&dir, "jogo.uaifoot", "1")?;
    assert!(output.status.success(), "{output:?}");
    assert_ne!(fs::read(&save)?, before);
    assert_eq!(mode(&save)?, 0o600);
    Ok(())
}

#[cfg(unix)]
#[test]
fn sim_through_a_symlink_updates_the_target() -> TestResult {
    let (dir, save) = new_save("symlink")?;
    let link = dir.join("atalho.uaifoot");
    std::os::unix::fs::symlink("jogo.uaifoot", &link)?;
    let before = fs::read(&save)?;
    let output = sim(&dir, "atalho.uaifoot", "1")?;
    assert!(output.status.success(), "{output:?}");
    assert!(fs::symlink_metadata(&link)?.is_symlink());
    assert_ne!(fs::read(&save)?, before);
    Ok(())
}

#[test]
fn a_directory_as_output_is_refused() -> TestResult {
    let (dir, _) = new_save("directory-out")?;
    fs::create_dir(dir.join("ocupado"))?;
    let before = names(&dir)?;
    let output = uaifoot()
        .args(["new", "--pack", "sample.uaipack", "--out", "ocupado"])
        .current_dir(&dir)
        .output()?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(names(&dir)?, before);
    Ok(())
}

/// Roda a CLI com arquivos limitados a um bloco: a escrita do save para no meio.
#[cfg(unix)]
fn limited(dir: &Path, setup: &str, args: &[&str]) -> std::io::Result<Output> {
    Command::new("sh")
        .arg("-c")
        .arg(format!(
            "{setup} ulimit -c 0; ulimit -f 1; exec \"$0\" \"$@\""
        ))
        .arg(env!("CARGO_BIN_EXE_uaifoot"))
        .args(args)
        .current_dir(dir)
        .output()
}

/// Com `SIGXFSZ` ignorado, a escrita falha com erro em vez de matar o processo.
#[cfg(unix)]
#[test]
fn a_failed_write_removes_the_temporary() -> TestResult {
    let (dir, save) = new_save("failed-write")?;
    let before = fs::read(&save)?;
    let files = names(&dir)?;
    let args = ["sim", "--days", "1", "--save", "jogo.uaifoot"];
    let output = limited(&dir, "trap '' XFSZ;", &args)?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(fs::read(&save)?, before);
    assert_eq!(names(&dir)?, files);
    Ok(())
}

/// O limite de tamanho de arquivo mata o processo (`SIGXFSZ`) no meio da
/// escrita, sem chance de limpeza, como um `kill -9`.
#[cfg(unix)]
#[test]
fn a_process_killed_while_writing_keeps_the_previous_save() -> TestResult {
    for (name, args) in [
        (
            "killed-sim",
            &["sim", "--days", "1", "--save", "jogo.uaifoot"][..],
        ),
        (
            "killed-new",
            &[
                "new",
                "--seed",
                "43",
                "--pack",
                "sample.uaipack",
                "--out",
                "jogo.uaifoot",
            ],
        ),
    ] {
        let (dir, save) = new_save(name)?;
        let before = fs::read(&save)?;
        assert!(before.len() > 1024, "o limite precisa cortar o save");
        let output = limited(&dir, "", args)?;
        assert_eq!(output.status.code(), None, "{output:?}");
        assert_eq!(fs::read(&save)?, before);
        load(&before)?;
        let left = names(&dir)?;
        let orphan = left.first().ok_or("vazio")?;
        assert!(
            orphan.starts_with(".jogo.uaifoot.") && orphan.ends_with(".tmp"),
            "{left:?}"
        );
        let partial = fs::metadata(dir.join(orphan))?.len();
        assert!(partial < before.len() as u64, "{partial}");
    }
    Ok(())
}

#[test]
fn a_save_without_extension_names_its_autosave_after_it() -> TestResult {
    let (dir, save) = new_save("autosave-no-extension")?;
    fs::rename(save, dir.join("jogo"))?;
    let output = sim(&dir, "jogo", "7")?;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(names(&dir)?, ["jogo", "jogo.autosave-1", "sample.uaipack"]);
    Ok(())
}

/// Save com os dois autosaves ja gravados.
#[cfg(unix)]
fn with_autosaves(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let (dir, _) = new_save(name)?;
    let output = sim(&dir, "jogo.uaifoot", "14")?;
    assert!(output.status.success(), "{output:?}");
    Ok(dir)
}

/// Nome e conteudo de cada arquivo (links seguidos).
fn contents(dir: &Path) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    names(dir)?
        .into_iter()
        .map(|name| Ok((name.clone(), fs::read(dir.join(name))?)))
        .collect()
}

#[cfg(unix)]
#[test]
fn autosaves_take_the_permissions_of_the_save() -> TestResult {
    let (dir, save) = new_save("autosave-permissions")?;
    set_mode(&save, 0o600)?;
    let output = sim(&dir, "jogo.uaifoot", "14")?;
    assert!(output.status.success(), "{output:?}");
    for slot in [1, 2] {
        let autosave = dir.join(format!("jogo.autosave-{slot}.uaifoot"));
        assert_eq!(mode(&autosave)?, 0o600, "{slot}");
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_symlinked_autosave_is_refused_untouched() -> TestResult {
    let dir = with_autosaves("autosave-symlink")?;
    let link = dir.join("jogo.autosave-1.uaifoot");
    fs::rename(&link, dir.join("alvo"))?;
    std::os::unix::fs::symlink("alvo", &link)?;
    let before = contents(&dir)?;
    let output = sim(&dir, "jogo.uaifoot", "7")?;
    assert_rejected(output, "nao e um arquivo comum")?;
    assert!(fs::symlink_metadata(&link)?.is_symlink());
    assert_eq!(contents(&dir)?, before);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_read_only_autosave_is_refused_untouched() -> TestResult {
    for slot in [1, 2] {
        let dir = with_autosaves(&format!("autosave-read-only-{slot}"))?;
        let locked = dir.join(format!("jogo.autosave-{slot}.uaifoot"));
        set_mode(&locked, 0o400)?;
        let before = contents(&dir)?;
        let output = sim(&dir, "jogo.uaifoot", "7")?;
        assert_rejected(output, "somente leitura")?;
        assert_eq!(mode(&locked)?, 0o400);
        assert_eq!(contents(&dir)?, before);
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_failed_autosave_write_keeps_both_autosaves() -> TestResult {
    let dir = with_autosaves("autosave-failed-write")?;
    let before = contents(&dir)?;
    let args = ["sim", "--days", "7", "--save", "jogo.uaifoot"];
    let output = limited(&dir, "trap '' XFSZ;", &args)?;
    assert_rejected(output, "jogo.autosave-1.uaifoot")?;
    assert_eq!(contents(&dir)?, before);
    Ok(())
}

#[test]
fn epic2_session_with_matches_post_match_and_recovery_round_trips_and_replays() -> TestResult {
    let files = sample_files()?;
    let mut direct = game(&files)?;
    advance(&mut direct, 40)?;
    let clube = uaifoot_engine::ClubId(0);
    let mut escalacao =
        uaifoot_engine::tactics_view(&direct.sim_state().world, clube, "padrao", None)?
            .automatica
            .ok_or("sem escalacao automatica")?;
    escalacao.posture = uaifoot_engine::Posture::Ofensiva;
    direct.send(UserCommand::DefinirEscalacao {
        clube,
        escalacao: escalacao.clone(),
    })?;
    advance(&mut direct, 25)?;

    let mut resumed = game(&files)?;
    advance(&mut resumed, 40)?;
    resumed.send(UserCommand::DefinirEscalacao { clube, escalacao })?;
    advance(&mut resumed, 10)?;
    let mut resumed = load(&resumed.save()?)?;
    advance(&mut resumed, 15)?;

    assert!(
        resumed
            .sim_state()
            .world
            .partidas
            .iter()
            .any(|(_, f)| f.resultado.is_some())
    );
    assert!(
        resumed
            .sim_state()
            .world
            .partidas
            .iter()
            .any(|(_, f)| !f.notas.is_empty())
    );
    assert_eq!(resumed.content_hash()?, direct.content_hash()?);
    assert_eq!(resumed.save()?, direct.save()?);

    let replayed = replay(decode_save(&resumed.save()?)?)?;
    assert_eq!(replayed.content_hash()?, direct.content_hash()?);
    Ok(())
}

fn assert_rejected(output: Output, expected: &str) -> TestResult {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8(output.stderr)?;
    assert!(message.contains(expected), "{expected}: {message}");
    Ok(())
}

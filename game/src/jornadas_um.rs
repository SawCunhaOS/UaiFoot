//! Jornadas da frente UM (13ª rodada), pelos botões da tela como as do PRD:
//! inscrever num curso (sucesso e recusa), escolher o auxiliar, distribuir
//! pontos (G12) e comparar 3 jogadores (tela 80).

use super::{Ui, texts};
use crate::screens::Confirmar;
use crate::um::Acao;
use crate::{Action, Screen};
use uaifoot_core::{AtributoTecnico, CursoTecnico, Money, PerfilAuxiliar};

/// Uma carreira assinada, na tela de Carreira, com `saldo` no patrimônio e
/// `pontos` livres (o mundo novo começa sem os dois).
fn na_carreira(seed: u64, saldo: i64, pontos: u16) -> Ui {
    let mut ui = Ui::new();
    ui.new_career(seed, "Cursos");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    let c = ui.g.career.as_mut().expect("carreira");
    let mut st = c.session.sim_state().clone();
    st.world.patrimonio.saldo = Money(saldo);
    st.world.patrimonio.carreira.pontos_livres = pontos;
    c.session = uaifoot_engine::GameSession::from_sim_state(st);
    click!(ui, Action::Go(Screen::Career));
    ui
}

fn mostra(ui: &Ui, t: &str) -> bool {
    texts(&ui.g).iter().any(|x| x == t)
}

/// Item 9: o curso que cabe vira "Inscrito" na hora; o de requisito
/// faltando aparece desabilitado com o motivo, e o pedido direto volta com
/// a mesma frase.
#[test]
fn inscrever_num_curso_mostra_inscrito_e_a_recusa_com_o_motivo() {
    let mut ui = na_carreira(21, 100_000_000, 0);
    assert!(!mostra(&ui, "✓ Inscrito · começa amanhã"));
    click!(
        ui,
        Action::Um(Acao::Curso(CursoTecnico::Atributo(AtributoTecnico::Tatica)))
    );
    assert!(
        mostra(&ui, "✓ Inscrito · começa amanhã"),
        "{:?}",
        texts(&ui.g)
    );
    assert!(
        !ui.has(|a| matches!(
            a,
            Action::Um(Acao::Curso(CursoTecnico::Atributo(AtributoTecnico::Tatica)))
        )),
        "o botão segue ativo depois da inscrição"
    );
    // a licença passa pela confirmação 71c
    click!(ui, Action::Confirmar(Some(Confirmar::CursoLicenca)));
    assert!(
        texts(&ui.g)
            .iter()
            .any(|t| t.starts_with("Inscrever no curso da Licença"))
    );
    click!(ui, Action::Um(Acao::Curso(CursoTecnico::Licenca)));
    assert!(ui.g.confirmar.is_none());
    // seleções exige a licença A: sem botão, com o motivo à vista
    assert!(!ui.has(|a| matches!(a, Action::Um(Acao::Curso(CursoTecnico::Selecoes)))));
    assert!(
        texts(&ui.g)
            .iter()
            .any(|t| t.starts_with("Exige a licença"))
    );
    ui.g.handle(Action::Um(Acao::Curso(CursoTecnico::Selecoes)));
    let (msg, t) = ui.g.toast.clone().expect("sem aviso da recusa");
    assert!(t.is_infinite(), "a recusa não virou erro: {msg}");
    assert!(
        msg.starts_with("Inscrição recusada: exige a licença"),
        "{msg}"
    );
}

/// Item 9: sem dinheiro, o botão fica desabilitado e diz quanto falta.
#[test]
fn sem_dinheiro_o_curso_diz_quanto_falta() {
    let ui = na_carreira(22, 0, 0);
    assert!(!ui.has(|a| matches!(a, Action::Um(Acao::Curso(_)))));
    assert!(texts(&ui.g).iter().any(|t| t.starts_with("Faltam R$")));
}

/// Item 12: o auxiliar escolhido fica "Contratado" no dia e vira o seu
/// auxiliar, nível 1, no dia seguinte.
#[test]
fn escolher_o_auxiliar() {
    let mut ui = na_carreira(23, 100_000_000, 0);
    click!(ui, Action::Um(Acao::Auxiliar(PerfilAuxiliar::Estrategista)));
    assert!(mostra(&ui, "✓ Contratado · começa amanhã"));
    // um de cada vez na fila
    assert!(!ui.has(|a| matches!(a, Action::Um(Acao::Auxiliar(_)))));
    click!(ui, Action::StepDay);
    ui.until(20, "o dia virar", |g| g.advancing.is_none() && !g.auto);
    click!(ui, Action::Go(Screen::Career));
    let aux = ui.career().cursos().auxiliar.expect("sem auxiliar");
    assert_eq!(aux.perfil, PerfilAuxiliar::Estrategista);
    assert!(mostra(&ui, "✓ Seu auxiliar · nível 1"));
    // trocar de perfil segue possível
    assert!(ui.has(|a| matches!(a, Action::Um(Acao::Auxiliar(PerfilAuxiliar::Motivador)))));
}

/// G12: os "+" montam o rascunho, Desfazer apaga e Aplicar manda à fila.
#[test]
fn pontos_do_tecnico_com_desfazer_e_aplicar() {
    let mut ui = na_carreira(24, 0, 3);
    assert!(mostra(&ui, "3 de 3 pontos restantes"));
    click!(ui, Action::Um(Acao::Ponto(0)));
    click!(ui, Action::Um(Acao::Ponto(6)));
    assert!(mostra(&ui, "1 de 3 pontos restantes"));
    click!(ui, Action::Um(Acao::PontosDesfazer));
    assert_eq!(ui.g.pontos, [0; 7]);
    click!(ui, Action::Um(Acao::Ponto(6)));
    click!(ui, Action::Um(Acao::Ponto(6)));
    click!(ui, Action::Um(Acao::PontosAplicar));
    assert_eq!(ui.career().pontos_na_fila(), [0, 0, 0, 0, 0, 0, 2]);
    assert!(mostra(&ui, "1 de 1 pontos restantes"));
}

/// Tela 80: marcar 3 abre o quadro com os 3; Esc fecha e mantém, Limpar
/// desmarca.
#[test]
fn comparar_tres_jogadores() {
    let mut ui = Ui::new();
    ui.new_career(25, "Comparar3");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Squad));
    let ids: Vec<u32> = ui
        .actions()
        .iter()
        .filter_map(|a| match a {
            Action::Compare(id) => Some(*id),
            _ => None,
        })
        .collect();
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    click!(ui, Action::Compare(x) if *x == a);
    click!(ui, Action::Compare(x) if *x == b);
    assert!(ui.g.compare_open);
    assert!(mostra(&ui, "2 de 3"));
    assert!(mostra(
        &ui,
        "+ Marque mais um em Comparar, no Elenco ou na ficha (C)"
    ));
    click!(ui, Action::Dismiss);
    assert!(!ui.g.compare_open);
    assert_eq!(ui.g.compare, [a, b], "Esc desmarcou");
    click!(ui, Action::Compare(x) if *x == c);
    assert!(mostra(&ui, "3 de 3"));
    assert!(!mostra(
        &ui,
        "+ Marque mais um em Comparar, no Elenco ou na ficha (C)"
    ));
    click!(ui, Action::Um(Acao::CompararLimpar));
    assert!(ui.g.compare.is_empty() && !ui.g.compare_open);
}

/// G11 (tela 41): "Propor" abre o modal no pedido do clube; − e + mudam o
/// valor, as parcelas trocam, e "Enviar proposta" põe o pedido na fila.
#[test]
fn proposta_de_contratacao_no_modal() {
    use uaifoot_core::PlayerId;
    use uaifoot_core::mercado::ofertas;
    use uaifoot_core::mercado::pedidos::PedidoMercado;
    let mut ui = Ui::new();
    ui.new_career(26, "Propor");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Contratacoes));
    click!(ui, Action::Um(Acao::PropostaAbrir(_)));
    let aberta = |ui: &Ui| {
        let w = &ui.career().session.sim_state().world;
        uaifoot_core::mercado::ofertas::janela_aberta(w, w.data)
    };
    if !aberta(&ui) {
        // janela fechada: o modal já diz o motivo antes do clique
        let motivo = texts(&ui.g).iter().any(|t| t.contains("janela fechada"));
        assert!(motivo, "sem o motivo da recusa no modal");
        click!(ui, Action::Dismiss);
        while !aberta(&ui) {
            click!(ui, Action::StepDay);
        }
    }
    // o filtro de valor mais baixo: a verba do início é curta
    click!(ui, Action::MktFiltro(f) if f.valor_max.is_some() && f.setor.is_none() && f.valor_max == Some(uaifoot_core::Money(50_000_000)));
    // um atleta cujo pedido cabe na verba (o primeiro da lista pode não caber)
    let cabe = {
        let w = &ui.career().session.sim_state().world;
        let verba = ofertas::orcamento(w, ui.career().my_club().expect("clube")).0;
        move |id: u32| ofertas::pedido_do_clube(w, PlayerId(id)).0 * 2 <= verba
    };
    let alvo = ui
        .actions()
        .into_iter()
        .find_map(|a| match a {
            Action::Um(Acao::PropostaAbrir(id)) if cabe(id) => Some(id),
            _ => None,
        })
        .expect("nenhum atleta cabe na verba");
    click!(ui, Action::Um(Acao::PropostaAbrir(x)) if *x == alvo);
    let antes = ui.g.um.proposta.clone().expect("modal fechado");
    assert!(mostra(&ui, "Enviar proposta"));
    click!(ui, Action::Um(Acao::PropostaValor(1)));
    let depois = ui.g.um.proposta.clone().expect("modal fechado");
    assert!(depois.valor.0 > antes.valor.0);
    click!(ui, Action::Um(Acao::PropostaParcelas(3)));
    // o contrato ao atleta: + no salário e 4 anos
    click!(ui, Action::Um(Acao::PropostaSalario(1)));
    click!(ui, Action::Um(Acao::PropostaAnos(4)));
    let termos = ui.g.um.proposta.clone().expect("modal fechado");
    assert!(termos.salario.0 > antes.salario.0);
    assert!(
        texts(&ui.g)
            .iter()
            .any(|t| t.starts_with("Se aceitarem, ele chega em")),
        "sem a faixa da chegada"
    );
    assert!(
        texts(&ui.g)
            .iter()
            .any(|t| t.starts_with("Clube: ") && t.contains("Jogador: "))
    );
    click!(ui, Action::Um(Acao::PropostaEnviar));
    assert!(ui.g.um.proposta.is_none(), "o modal ficou aberto");
    let fila =
        uaifoot_core::mercado::pedidos::na_fila(&ui.career().session.sim_state().world).any(|p| {
            matches!(p, PedidoMercado::ProporComTermos { valor, parcelas: 3, termos: t, .. }
            if *valor == depois.valor && t.anos == 4 && t.salario == termos.salario)
        });
    assert!(fila, "a proposta não entrou na fila");
}

/// E25 e item 9 de 16/12: cada proposta de emprego diz se a vaga é real ou
/// convite, e o salário contra a média da divisão.
#[test]
fn propostas_de_emprego_com_selo_de_vaga_e_media() {
    let mut ui = Ui::new();
    ui.new_career(27, "Selos");
    ui.wait_offers();
    let t = texts(&ui.g);
    let selo = t
        .iter()
        .any(|x| x == "Vaga aberta" || x == "Convite: o técnico atual sai");
    assert!(selo, "proposta sem o selo de vaga");
    assert!(
        t.iter().any(|x| x.ends_with("da média da divisão")),
        "proposta sem a comparação com a média"
    );
}

/// E27: a ficha cuja view falha mostra o motivo, não some em silêncio.
#[test]
fn ficha_que_falha_mostra_o_motivo() {
    let mut ui = Ui::new();
    ui.new_career(28, "Erro");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    // o clique já avisa; a gaveta aberta cujo atleta some depois também
    ui.g.drawer = Some(u32::MAX);
    assert!(
        mostra(&ui, "Não deu para mostrar esta tela"),
        "a ficha falhou sem aviso"
    );
}

/// Tela 71: pedir demissão abre a confirmação com multa, reputação e
/// salário; sem saldo, o botão vem desabilitado com quanto falta.
#[test]
fn pedir_demissao_na_confirmacao_71() {
    use crate::screens::Confirmar;
    let mut ui = na_carreira(29, 0, 0);
    click!(ui, Action::Confirmar(Some(Confirmar::Demissao)));
    let t = texts(&ui.g);
    assert!(t.iter().any(|x| x.starts_with("Pedir demissão do ")));
    let sem_saldo = t.iter().any(|x| x.starts_with("Faltam "));
    assert_eq!(sem_saldo, !ui.has(|a| matches!(a, Action::Resign)));
    // com dinheiro, confirma e fica sem clube
    let mut ui = na_carreira(29, 1_000_000_000, 0);
    click!(ui, Action::Confirmar(Some(Confirmar::Demissao)));
    click!(ui, Action::Resign);
    assert!(ui.g.confirmar.is_none(), "a confirmação ficou aberta");
}

/// Tela 72: o empréstimo passa pela confirmação com parcela e juros antes
/// de ir para a fila.
#[test]
fn emprestimo_pela_confirmacao_72() {
    use uaifoot_core::PedidoClube;
    let mut ui = na_carreira(30, 0, 0);
    click!(ui, Action::Go(Screen::Finance));
    click!(ui, Action::Confirmar(Some(_)));
    assert!(
        texts(&ui.g).iter().any(|t| t.ends_with("emprestados?")),
        "sem a confirmação 72"
    );
    click!(ui, Action::Clube(PedidoClube::PedirEmprestimo { .. }));
    assert!(ui.g.confirmar.is_none(), "a confirmação ficou aberta");
}

using System;
using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>Text the player reads about each match event.</summary>
    public static class Narration
    {
        public static string Text(in MatchEvent e, Func<int, string> player, Func<int, string> club)
        {
            string who = e.PlayerId >= 0 ? player(e.PlayerId) : "";
            string other = e.OtherPlayerId >= 0 ? player(e.OtherPlayerId) : "";
            string team = e.ClubId >= 0 ? club(e.ClubId) : "";
            switch (e.Kind)
            {
                case MatchEventKind.Goal: return $"GOOOL do {team}! {who} balança a rede.";
                case MatchEventKind.Assist: return $"Assistência de {who}.";
                case MatchEventKind.Shot: return $"{who} arrisca o chute.";
                case MatchEventKind.Tackle: return $"Desarme limpo de {who}.";
                case MatchEventKind.Corner: return $"Escanteio para o {team}. {who} vai cobrar.";
                case MatchEventKind.Foul: return $"Falta de {who}.";
                case MatchEventKind.DifficultSave: return $"Que defesa de {who}!";
                case MatchEventKind.OwnGoal: return $"Gol contra! {who} manda para a própria rede.";
                case MatchEventKind.PenaltyAwarded: return $"Pênalti para o {team}! {who} na cobrança.";
                case MatchEventKind.Offside: return $"{who} está impedido.";
                case MatchEventKind.YellowCard: return $"Cartão amarelo para {who} ({team}).";
                case MatchEventKind.RedCard: return $"Cartão vermelho! {who} está expulso.";
                case MatchEventKind.Advantage: return $"O juiz dá a vantagem depois da falta de {who}.";
                case MatchEventKind.MedicalAttention: return $"{who} recebe atendimento.";
                case MatchEventKind.Injury: return $"{who} se machucou e não tem condição de continuar.";
                case MatchEventKind.PlaysThroughInjury: return $"{who} volta mancando e segue no jogo.";
                case MatchEventKind.Substitution:
                    return other.Length > 0 ? $"Troca no {team}: sai {who}, entra {other}." : $"Troca no {team}: sai {who}.";
                case MatchEventKind.CountdownViolation: return $"{who} demorou demais na reposição.";
                case MatchEventKind.ThrowInReversed: return $"Lateral revertido: {who} cobra para o {team}.";
                case MatchEventKind.StaffCard:
                    return $"Cartão {(e.Detail == 0 ? "amarelo" : "vermelho")} para a comissão técnica do {team}.";
                case MatchEventKind.AssistantInCharge: return $"O auxiliar assume o comando do {team}.";
                case MatchEventKind.ApproachChanged: return Change((Approach)e.Detail, team);
                case MatchEventKind.Walkover: return $"Jogo encerrado: {team} vence por W.O.";
                case MatchEventKind.DecisionReviewed: return "VAR: " + Decision((VarDecision)e.Detail, who);
                case MatchEventKind.ExtraTimeStarted: return "Empate! Vem aí a prorrogação.";
                case MatchEventKind.ShootoutKick:
                    switch ((ShootoutOutcome)e.Detail)
                    {
                        case ShootoutOutcome.Scored: return $"Pênalti convertido por {who} ({team}).";
                        case ShootoutOutcome.Saved: return $"{other} defende a cobrança de {who}!";
                        default: return $"{who} manda para fora.";
                    }
                case MatchEventKind.ShootoutEnded: return $"Fim da disputa: {team} leva a melhor nos pênaltis.";
                case MatchEventKind.TeamTalkHeard:
                    switch ((TalkReaction)e.Detail)
                    {
                        case TalkReaction.Inspired: return $"{who} voltou animado do vestiário.";
                        case TalkReaction.Shaken: return $"{who} sentiu a cobrança no vestiário.";
                        default: return $"{who} ouviu a preleção sem se abalar.";
                    }
                default: return e.Kind.ToString();
            }
        }

        /// <summary>What the crowd sees when a side changes how it plays.</summary>
        public static string Change(Approach approach, string team)
        {
            switch (approach)
            {
                case Approach.ShortPassing: return $"O {team} passa a tocar a bola de pé em pé.";
                case Approach.HighPress: return $"O {team} adianta as linhas e aperta a saída de bola.";
                case Approach.CounterAttack: return $"O {team} recua e espera o contra-ataque.";
                case Approach.LongBall: return $"O {team} começa a lançar bola longa.";
                default: return $"O {team} abre o jogo pelas pontas.";
            }
        }

        /// <summary>The assistant's banner for the same change.</summary>
        public static string Assistant(Approach approach, bool ours) => ours
            ? $"Tião: combinado, chefe. Agora é {ApproachUi.Name(approach).ToLowerInvariant()}."
            : $"Tião: chefe, eles mudaram para {ApproachUi.Name(approach).ToLowerInvariant()}!";

        /// <summary>After a career match: how the duel went and what the approach gained in rehearsal.</summary>
        public static string Duel(RoundReport report)
        {
            string duel = report.Duel == DuelResult.Won ? "Duelo de jeitos ganho"
                : report.Duel == DuelResult.Lost ? "Duelo de jeitos perdido" : "Duelo de jeitos empatado";
            return $"{duel}. Ensaio de {ApproachUi.Name(report.Approach).ToLowerInvariant()}: "
                + $"{report.RehearsalBefore} → {report.RehearsalAfter}.";
        }

        private static string Decision(VarDecision decision, string who)
        {
            switch (decision)
            {
                case VarDecision.Goal: return "gol confirmado.";
                case VarDecision.Offside: return $"impedimento de {who}, gol anulado.";
                case VarDecision.NoOffside: return "não houve impedimento.";
                case VarDecision.BallOut: return "a bola tinha saído.";
                case VarDecision.AttackingFoul: return $"falta no ataque, de {who}.";
                case VarDecision.Penalty: return "é pênalti!";
                case VarDecision.NoPenalty: return "não foi pênalti.";
                case VarDecision.Corner: return "é escanteio.";
                case VarDecision.GoalKick: return "é tiro de meta.";
                case VarDecision.NoCard: return $"cartão retirado de {who}.";
                case VarDecision.YellowCard: return $"o lance de {who} vale cartão amarelo.";
                case VarDecision.RedCard: return $"o lance de {who} vale cartão vermelho.";
                default: return "a marcação muda.";
            }
        }

        public static string Phase(MatchPhase phase)
        {
            switch (phase)
            {
                case MatchPhase.FirstHalf: return "1º tempo";
                case MatchPhase.HalfTime: return "Intervalo";
                case MatchPhase.SecondHalf: return "2º tempo";
                case MatchPhase.ExtraFirstHalf: return "1º tempo da prorrogação";
                case MatchPhase.ExtraHalfTime: return "Intervalo da prorrogação";
                case MatchPhase.ExtraSecondHalf: return "2º tempo da prorrogação";
                case MatchPhase.PenaltyShootout: return "Pênaltis";
                default: return "Fim de jogo";
            }
        }
    }
}

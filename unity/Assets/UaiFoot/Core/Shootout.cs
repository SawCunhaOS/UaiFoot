// From crates/core/src/match_sim/shootout.rs: extra time or penalties, one kick per step.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    /// <summary>Someone who can take a kick of the shootout, as the order screen lists them.</summary>
    public readonly struct ShootoutTaker
    {
        internal ShootoutTaker(int playerId, Position position, int ability, int finishing, int condition)
        {
            PlayerId = playerId;
            Position = position;
            Ability = ability;
            Finishing = finishing;
            Condition = condition;
        }

        public int PlayerId { get; }
        public Position Position { get; }
        /// <summary>The penalty rating the kick is decided with, 0..100 before the keeper.</summary>
        public int Ability { get; }
        public int Finishing { get; }
        public int Condition { get; }
    }

    public sealed partial class FriendlyMatch
    {
        /// <summary>The user's side may still say who takes the kicks: the shootout is on and nobody has kicked.</summary>
        public bool CanOrderShootout =>
            _live.State.UserSide >= 0 && _live.State.Phase == MatchPhase.PenaltyShootout && _live.State.Shootout == null;

        /// <summary>The user's players who can kick, in the order they would without a command.</summary>
        public IReadOnlyList<ShootoutTaker> ShootoutTakers() => _live.State.ShootoutTakers();

        /// <summary>The first kickers first; whoever is left out follows in the default order.</summary>
        public CommandResult OrderShootout(IReadOnlyList<int> takers) => Command(() => _live.State.OrderShootout(takers));
    }

    internal sealed class Shootout
    {
        /// <summary>Home and away.</summary>
        public readonly int[] Score = new int[2];
        public readonly int[] KicksBySide = new int[2];
        public int Kicks;
        /// <summary>The order of the takers of each side, repeated when it ends.</summary>
        public readonly List<int>[] Queues = new List<int>[2];
        /// <summary>The side that kicks first.</summary>
        public int First;
    }

    internal sealed partial class MatchState
    {
        private const uint TraitBonus = 11000;
        private const int MinKickChance = 500;
        private const int MaxKickChance = 9500;

        /// <summary>The user's order of kickers; null: the tactic's, then best to worst.</summary>
        private List<int> _userShootoutOrder;

        /// <summary>Who is on the pitch, and who comes back to it for the shootout.</summary>
        private static List<FieldPlayer> Kickers(Team team)
        {
            var kickers = new List<FieldPlayer>(team.Players);
            foreach ((FieldPlayer player, int _) in team.Outside)
            {
                kickers.Add(player);
            }
            return kickers;
        }

        public IReadOnlyList<ShootoutTaker> ShootoutTakers()
        {
            var result = new List<ShootoutTaker>();
            if (UserSide < 0)
            {
                return result;
            }
            Team team = Teams[UserSide];
            List<FieldPlayer> kickers = Kickers(team);
            foreach (int id in TakerQueue(kickers, team.Tactic.Penalties, kickers.Count))
            {
                FieldPlayer j = kickers.Find(k => k.Id == id);
                result.Add(new ShootoutTaker(id, j.Position, (int)(TakerScore(j) / 100), (int)(j.Finishing / 100),
                    ConditionNow(id)));
            }
            return result;
        }

        public string OrderShootout(IReadOnlyList<int> takers)
        {
            if (UserSide < 0)
            {
                return "Não há time do usuário nesta partida.";
            }
            if (Phase != MatchPhase.PenaltyShootout || Shootout != null)
            {
                return "A ordem só se escolhe antes da primeira cobrança.";
            }
            if (takers == null || takers.Count == 0)
            {
                return "Escolha quem bate.";
            }
            List<FieldPlayer> kickers = Kickers(Teams[UserSide]);
            var order = new List<int>(takers.Count);
            foreach (int id in takers)
            {
                if (!kickers.Exists(j => j.Id == id))
                {
                    return "Só quem está em campo pode bater.";
                }
                if (order.Contains(id))
                {
                    return "Cada jogador entra uma vez na ordem.";
                }
                order.Add(id);
            }
            _userShootoutOrder = order;
            return null;
        }

        /// <summary>The side ahead on aggregate; null = level.</summary>
        private int? Leader()
        {
            (int home, int away) = Input.PriorAggregate ?? (0, 0);
            int a = Teams[0].Goals + home, b = Teams[1].Goals + away;
            return a > b ? 0 : a < b ? 1 : (int?)null;
        }

        /// <summary>End of the second half, regulation or extra: final whistle, extra time or penalties.</summary>
        private void DecideTie(List<EngineEvent> events)
        {
            bool extra = Phase == MatchPhase.ExtraSecondHalf;
            int? leader = Leader();
            if (Input.Tiebreak == TiebreakMode.None)
            {
                Phase = MatchPhase.Finished;
            }
            else if (leader.HasValue)
            {
                if (extra)
                {
                    TiebreakWinner = Teams[leader.Value].Club;
                }
                Phase = MatchPhase.Finished;
            }
            else if (Input.Tiebreak == TiebreakMode.ExtraTimeThenPenalties && !extra)
            {
                events.Add(new EngineEvent(MatchEventKind.ExtraTimeStarted));
                WentToExtra = true;
                Phase = MatchPhase.ExtraFirstHalf;
            }
            else
            {
                Phase = MatchPhase.PenaltyShootout;
            }
        }

        /// <summary>Draws who starts and lines up who is on the pitch; the larger team drops its worst takers.</summary>
        private Shootout OpenShootout()
        {
            ComeBack(true);
            int size = Math.Min(Teams[0].Players.Count, Teams[1].Players.Count);
            var shootout = new Shootout();
            for (int side = 0; side < 2; side++)
            {
                List<int> order = side == UserSide && _userShootoutOrder != null ? _userShootoutOrder : Teams[side].Tactic.Penalties;
                shootout.Queues[side] = TakerQueue(Teams[side].Players, order, size);
            }
            shootout.First = (int)Stream(ShootoutStream, 0).Below(2);
            return shootout;
        }

        /// <summary>
        /// Designated takers in order, then from best to worst (ties: lowest id), the goalkeeper last; only `size`,
        /// cutting from the end without ever dropping the goalkeeper.
        /// </summary>
        private List<int> TakerQueue(List<FieldPlayer> players, List<int> designated, int size)
        {
            var queue = new List<(int Order, bool Keeper, uint Score, int Id)>(players.Count);
            foreach (FieldPlayer j in players)
            {
                int order = designated.IndexOf(j.Id);
                queue.Add((order < 0 ? int.MaxValue : order, j.Position == Position.Gol, TakerScore(j), j.Id));
            }
            queue.Sort((a, b) =>
            {
                int c = a.Order.CompareTo(b.Order);
                if (c == 0) c = a.Keeper.CompareTo(b.Keeper);
                if (c == 0) c = b.Score.CompareTo(a.Score);
                return c == 0 ? a.Id.CompareTo(b.Id) : c;
            });
            while (queue.Count > size)
            {
                int cut = queue.FindLastIndex(q => !q.Keeper);
                if (cut < 0)
                {
                    break;
                }
                queue.RemoveAt(cut);
            }
            return queue.ConvertAll(q => q.Id);
        }

        private uint TakerScore(FieldPlayer j)
        {
            Player p = Data.GetPlayer(j.Id);
            uint Mental(Attr a) => j.Adjust((uint)p.Attributes[(int)a] * 100);
            uint score = (2 * j.Finishing + Mental(Attr.Decisao) + Mental(Attr.Temperamento)) / 4;
            return p.FreeKickTrait ? Sectors.Scale(score, TraitBonus) : score;
        }

        private uint KeeperScore(Team team, FieldPlayer j)
        {
            Player p = Data.GetPlayer(j.Id);
            uint baseScore = (uint)(p.Attributes[(int)Attr.Reflexo] + p.Attributes[(int)Attr.PosicionamentoGoleiro]) * 50;
            uint score = Sectors.Scale(j.Adjust(baseScore), team.KeeperDay);
            return p.PenaltyStopperTrait ? Sectors.Scale(score, TraitBonus) : score;
        }

        /// <summary>The next kick; the decisive one ends the match.</summary>
        private void ShootoutKick(List<EngineEvent> events)
        {
            if (Shootout == null)
            {
                Shootout = OpenShootout();
            }
            Shootout s = Shootout;
            int done = s.Kicks;
            int side = (s.First + done) % 2;
            Team attack = Teams[side], defence = Teams[1 - side];
            List<int> queue = s.Queues[side];
            // the two queues alternate: this side's turn is half the total
            int taker = queue[done / 2 % queue.Count];
            int keeper = Keeper(defence);
            uint takerScore = TakerScore(attack.Find(taker) ?? throw new InvalidOperationException("Taker not on the pitch."));
            uint keeperScore = KeeperScore(defence, defence.Find(keeper));
            int chance = Math.Max(MinKickChance, Math.Min(Scale(PenaltyBase, takerScore, keeperScore), MaxKickChance));
            int order = done + 1;
            ChaCha8Rng rng = Stream(ShootoutStream, order);
            ShootoutOutcome outcome;
            if (rng.Chance(chance))
            {
                s.Score[side]++;
                outcome = ShootoutOutcome.Scored;
            }
            else
            {
                outcome = rng.Chance(PenaltySaved) ? ShootoutOutcome.Saved : ShootoutOutcome.Missed;
            }
            s.Kicks++;
            s.KicksBySide[side]++;
            events.Add(new EngineEvent(MatchEventKind.ShootoutKick, club: attack.Club, player: taker)
            {
                Other = keeper,
                Detail = (int)outcome,
                A = Math.Min(order, 255),
                B = s.Score[0],
                C = s.Score[1],
            });
            int? winner = ShootoutWinner(s.Score, s.KicksBySide, Laws.ShootoutKicks);
            if (winner.HasValue)
            {
                int club = Teams[winner.Value].Club;
                TiebreakWinner = club;
                Phase = MatchPhase.Finished;
                events.Add(new EngineEvent(MatchEventKind.ShootoutEnded, club: club) { B = s.Score[0], C = s.Score[1] });
            }
        }

        /// <summary>
        /// In the first series who can no longer be reached wins; in sudden death, who leads after the same number
        /// of kicks.
        /// </summary>
        private static int? ShootoutWinner(int[] score, int[] kicks, int series)
        {
            bool suddenDeath = kicks[0] > series || kicks[1] > series;
            if (suddenDeath && kicks[0] != kicks[1])
            {
                return null;
            }
            for (int side = 0; side < 2; side++)
            {
                int left = suddenDeath ? 0 : series - kicks[1 - side];
                if (score[side] > score[1 - side] + left)
                {
                    return side;
                }
            }
            return null;
        }
    }
}

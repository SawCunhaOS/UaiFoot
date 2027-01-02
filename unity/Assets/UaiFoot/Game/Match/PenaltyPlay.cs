using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UaiFoot.Core;
using UnityEngine;

// The penalty scene without its drawing: which kick to show, where everybody goes and when.
// Presentation only; the engine has already decided, and nothing here calls it.
namespace UaiFoot.Game
{
    public enum PenaltyOutcome { Scored, Saved, Missed, Woodwork }

    public enum PenaltyResult { Goal, Saved, Post, Bar, Wide, Over }

    public enum KeeperMove { DiveLeftLow, DiveLeftHigh, DiveRightLow, DiveRightHigh, StayCentre }

    /// <summary>One kick to be shown, as the engine's events tell it.</summary>
    public sealed class PenaltyCall
    {
        public int Side, TakerId, KeeperId;
        public PenaltyOutcome Outcome;
        public bool Shootout;
        /// <summary>1 for the first kick of the shootout; the minute for a penalty in the match.</summary>
        public int Kick;
        /// <summary>The side that won the shootout with this kick; -1 otherwise.</summary>
        public int Winner = -1;

        /// <summary>The first penalty among the events from that index on; null when there is none.</summary>
        public static PenaltyCall Find(IReadOnlyList<MatchEvent> events, int from, int homeClubId, Func<int, int> keeperOf)
        {
            for (int i = from; i < events.Count; i++)
            {
                MatchEvent e = events[i];
                int side = e.ClubId == homeClubId ? 0 : 1;
                if (e.Kind == MatchEventKind.ShootoutKick)
                {
                    var call = new PenaltyCall
                    {
                        Side = side, TakerId = e.PlayerId, KeeperId = e.OtherPlayerId, Shootout = true,
                        Outcome = e.Detail == (int)ShootoutOutcome.Scored ? PenaltyOutcome.Scored
                            : e.Detail == (int)ShootoutOutcome.Saved ? PenaltyOutcome.Saved : PenaltyOutcome.Missed,
                    };
                    for (int j = 0; j <= i; j++)
                        if (events[j].Kind == MatchEventKind.ShootoutKick)
                            call.Kick++;
                    call.Winner = WinnerOf(events, homeClubId, i + 1);
                    return call;
                }
                if (e.Kind != MatchEventKind.PenaltyAwarded)
                    continue;
                for (int j = i + 1; j < events.Count; j++)
                {
                    MatchEvent shot = events[j];
                    if (shot.Kind != MatchEventKind.Shot || shot.Shot.Origin != ShotOrigin.Penalty)
                        continue;
                    var call = new PenaltyCall
                    {
                        Side = side, TakerId = e.PlayerId, Kick = e.Minute, KeeperId = -1, Outcome = Of(shot.Shot.Outcome),
                    };
                    for (int k = j + 1; k < events.Count; k++)
                        if (events[k].Kind == MatchEventKind.DifficultSave)
                            call.KeeperId = events[k].PlayerId;
                    if (call.KeeperId < 0)
                        call.KeeperId = keeperOf(1 - side);
                    return call;
                }
            }
            return null;
        }

        /// <summary>The side the shootout went to; -1 while it goes on.</summary>
        public static int WinnerOf(IReadOnlyList<MatchEvent> events, int homeClubId, int from = 0)
        {
            for (int i = from; i < events.Count; i++)
                if (events[i].Kind == MatchEventKind.ShootoutEnded)
                    return events[i].ClubId == homeClubId ? 0 : 1;
            return -1;
        }

        private static PenaltyOutcome Of(ShotOutcome outcome) =>
            outcome == ShotOutcome.Goal ? PenaltyOutcome.Scored
            : outcome == ShotOutcome.Saved || outcome == ShotOutcome.HardSave ? PenaltyOutcome.Saved
            : outcome == ShotOutcome.Woodwork ? PenaltyOutcome.Woodwork
            : PenaltyOutcome.Missed;
    }

    /// <summary>Where the ball goes and what the keeper does, drawn from a seed.</summary>
    public sealed class PenaltyChoreography
    {
        private static readonly string[] Inside =
        {
            "leftLow", "leftLow", "rightLow", "rightLow", "leftHigh", "leftHigh", "rightHigh", "rightHigh",
            "centreLow", "centreHigh",
        };
        private static readonly string[] Frame = { "postLeft", "postRight", "bar" };
        private static readonly string[] Outside = { "wideLeft", "wideRight", "over", "postLeft", "postRight", "bar" };

        /// <summary>A key of the targets in the goal's layout.</summary>
        public string Target;
        public PenaltyResult Result;
        public KeeperMove Keeper;
        /// <summary>The right way, but after the ball.</summary>
        public bool Late;

        /// <summary>-1 left of the picture, 0 centre, 1 right.</summary>
        public int Side => SideOf(Target);
        public bool High => Target.EndsWith("High", StringComparison.Ordinal);

        private static int SideOf(string target) =>
            target.IndexOf("eft", StringComparison.Ordinal) >= 0 ? -1
            : target.IndexOf("ight", StringComparison.Ordinal) >= 0 ? 1 : 0;

        public static uint Seed(ulong match, int taker, int kick)
        {
            unchecked
            {
                uint h = 2166136261;
                foreach (uint v in new[] { (uint)match, (uint)(match >> 32), (uint)taker, (uint)kick })
                    h = (h ^ v) * 16777619;
                return h;
            }
        }

        /// <summary>One match in three is played under the lamps, and every shootout.</summary>
        public static bool Night(ulong match, bool shootout) => shootout || Seed(match, 0, 0) % 3 == 0;

        public static PenaltyChoreography For(PenaltyOutcome outcome, uint seed)
        {
            uint state = seed;
            int Next(int count)
            {
                unchecked
                {
                    state = state * 1664525 + 1013904223;
                    return (int)((state >> 16) % (uint)count);
                }
            }

            var plan = new PenaltyChoreography();
            string[] targets = outcome == PenaltyOutcome.Missed ? Outside : outcome == PenaltyOutcome.Woodwork ? Frame : Inside;
            plan.Target = targets[Next(targets.Length)];
            int side = plan.Side;
            bool low = Next(2) == 0;
            switch (outcome)
            {
                case PenaltyOutcome.Saved:
                    plan.Result = PenaltyResult.Saved;
                    plan.Keeper = side == 0 ? KeeperMove.StayCentre : Dive(side, !plan.High);
                    break;
                case PenaltyOutcome.Scored:
                    plan.Result = PenaltyResult.Goal;
                    // wrong way, or one time in four the right one too late
                    if (side == 0)
                        plan.Keeper = Dive(Next(2) == 0 ? -1 : 1, low);
                    else if (Next(4) == 0)
                    {
                        plan.Keeper = Dive(side, !plan.High);
                        plan.Late = true;
                    }
                    else
                        plan.Keeper = Dive(-side, low);
                    break;
                default:
                    plan.Result = plan.Target == "bar" ? PenaltyResult.Bar
                        : plan.Target == "over" ? PenaltyResult.Over
                        : plan.Target.StartsWith("post", StringComparison.Ordinal) ? PenaltyResult.Post
                        : PenaltyResult.Wide;
                    plan.Keeper = side == 0 ? KeeperMove.StayCentre : Dive(Next(3) == 0 ? -side : side, low);
                    break;
            }
            return plan;
        }

        private static KeeperMove Dive(int side, bool low) =>
            side < 0 ? (low ? KeeperMove.DiveLeftLow : KeeperMove.DiveLeftHigh)
            : low ? KeeperMove.DiveRightLow : KeeperMove.DiveRightHigh;

        public string KeeperClip =>
            Keeper == KeeperMove.DiveLeftLow ? "keeper-dive-left-low"
            : Keeper == KeeperMove.DiveLeftHigh ? "keeper-dive-left-high"
            : Keeper == KeeperMove.DiveRightLow ? "keeper-dive-right-low"
            : Keeper == KeeperMove.DiveRightHigh ? "keeper-dive-right-high"
            : "keeper-stay-centre";

        public string Word =>
            Result == PenaltyResult.Goal ? "GOL!"
            : Result == PenaltyResult.Saved ? "DEFENDEU!"
            : Result == PenaltyResult.Post ? "NA TRAVE!"
            : Result == PenaltyResult.Bar ? "NO TRAVESSÃO!"
            : Result == PenaltyResult.Over ? "POR CIMA!"
            : "PRA FORA!";
    }

    /// <summary>The positions of the goal picture, in art pixels from its top left corner.</summary>
    public sealed class PenaltyLayout
    {
        // the contract of art/ui/extra/manifest.py; the json of the goal has the last word
        public Vector2 Keeper = new Vector2(240, 164), Spot = new Vector2(240, 226);
        public Vector2 KickerWait = new Vector2(196, 266), KickerStrike = new Vector2(222, 240);
        /// <summary>Where the taker steps to after the kick, clear of the keeper.</summary>
        public Vector2 KickerReact = new Vector2(190, 252);
        public Vector2 Referee = new Vector2(452, 250);
        public float Line = 164f;
        private readonly Dictionary<string, Vector2> targets = new Dictionary<string, Vector2>
        {
            { "leftLow", new Vector2(120, 148) }, { "leftHigh", new Vector2(118, 82) },
            { "centreLow", new Vector2(240, 148) }, { "centreHigh", new Vector2(240, 84) },
            { "rightLow", new Vector2(360, 148) }, { "rightHigh", new Vector2(362, 82) },
            { "postLeft", new Vector2(88, 110) }, { "postRight", new Vector2(392, 110) }, { "bar", new Vector2(240, 59) },
            { "wideLeft", new Vector2(56, 130) }, { "wideRight", new Vector2(424, 130) }, { "over", new Vector2(240, 30) },
        };

        public Vector2 Target(string name) => targets[name];

        public static PenaltyLayout Parse(JObject layout)
        {
            var result = new PenaltyLayout();
            if (layout == null)
                return result;
            Read(layout["keeper"], ref result.Keeper);
            Read(layout["spot"], ref result.Spot);
            Read(layout["kickerWait"], ref result.KickerWait);
            Read(layout["kickerStrike"], ref result.KickerStrike);
            Read(layout["kickerReact"], ref result.KickerReact);
            Read(layout["referee"], ref result.Referee);
            result.Line = (float?)layout["line"] ?? result.Line;
            if (layout["targets"] is JObject at)
                foreach (KeyValuePair<string, JToken> item in at)
                {
                    Vector2 point = default;
                    Read(item.Value, ref point);
                    result.targets[item.Key] = point;
                }
            return result;
        }

        private static void Read(JToken token, ref Vector2 into)
        {
            if (token is JArray pair && pair.Count == 2)
                into = new Vector2((float)pair[0], (float)pair[1]);
        }
    }

    /// <summary>The moments of one kick, in seconds from the cut.</summary>
    public sealed class PenaltyTimeline
    {
        public float Cut, Placed, Whistle, RunUp, Strike, Launch, Impact, Word, End;
        public bool Full, Still;

        /// <param name="full">The slow staging, for the user's own kicks at 1x.</param>
        /// <param name="still">Reduced motion: the player ready, then a cut to how it ended.</param>
        public static PenaltyTimeline For(bool full, bool still)
        {
            PenaltyTimeline t = full
                ? new PenaltyTimeline
                {
                    Cut = 0.35f, Placed = 1.35f, Whistle = 2.45f, RunUp = 3.05f, Strike = 3.72f, Launch = 3.89f,
                    Impact = 4.33f, Word = 4.5f, End = 6.2f,
                }
                : new PenaltyTimeline
                {
                    Cut = 0.15f, Placed = 0.15f, Whistle = 0.2f, RunUp = 0.45f, Strike = 0.9f, Launch = 1f,
                    Impact = 1.35f, Word = 1.4f, End = 2.5f,
                };
            if (still)
            {
                t.Cut = t.Placed = t.Whistle = 0f;
                t.RunUp = t.Strike = t.Launch = t.Impact = t.Word = full ? 1.2f : 0.5f;
                t.End = full ? 3.2f : 1.8f;
            }
            t.Full = full;
            t.Still = still;
            return t;
        }

        /// <summary>Where a key takes the scene: first to the result, held a moment, then to the end.</summary>
        public float Skip(float now)
        {
            float hold = End - 0.7f;
            return now < hold ? Mathf.Max(hold, Impact) : End;
        }
    }

    /// <summary>The ball along one kick.</summary>
    public struct PenaltyBall
    {
        public Vector2 Position;
        /// <summary>Height of the ground under it, for the shadow.</summary>
        public float Ground;
        /// <summary>1 at the spot to 5 far away.</summary>
        public int Size;
        public bool Visible, InFlight;

        public static PenaltyBall At(PenaltyChoreography plan, PenaltyLayout layout, PenaltyTimeline times, float t)
        {
            Vector2 spot = layout.Spot, target = layout.Target(plan.Target);
            int far = plan.High || plan.Result == PenaltyResult.Bar || plan.Result == PenaltyResult.Over ? 5 : 4;
            var ball = new PenaltyBall { Position = spot, Ground = spot.y + 9f, Size = 1, Visible = true };
            if (t < times.Placed)
            {
                // out of the kicker's hands and down to the spot
                float k = Mathf.Clamp01((t - times.Cut) / Mathf.Max(0.01f, times.Placed - 0.25f - times.Cut));
                Vector2 hands = layout.KickerWait + new Vector2(14f, -56f);
                ball.Position = new Vector2(Mathf.Lerp(hands.x, spot.x, k), Mathf.Lerp(hands.y, spot.y, k * k));
                ball.Ground = Mathf.Lerp(layout.KickerWait.y, spot.y + 9f, k);
            }
            else if (t >= times.Impact)
            {
                float k = times.Still ? 1f : Mathf.Clamp01((t - times.Impact) / 0.4f);
                ball.Size = far;
                ball.Ground = layout.Line;
                switch (plan.Result)
                {
                    case PenaltyResult.Goal:
                        ball.Position = Vector2.Lerp(target, new Vector2(target.x, layout.Line - 6f), k * k);
                        break;
                    case PenaltyResult.Saved:
                        // held in the middle; pushed away from a dive
                        ball.Visible = plan.Side != 0;
                        ball.Size = 3;
                        ball.Position = Arc(target, new Vector2(target.x + plan.Side * 50f, 196f), 20f, k);
                        ball.Ground = Mathf.Lerp(layout.Line, 205f, k);
                        break;
                    case PenaltyResult.Post:
                    case PenaltyResult.Bar:
                        ball.Size = 2;
                        ball.Position = Arc(target, new Vector2(spot.x + plan.Side * 70f, 210f), 30f, k);
                        ball.Ground = Mathf.Lerp(layout.Line, 218f, k);
                        break;
                    default:
                        ball.Position = target + (target - spot) * (0.25f * k);
                        ball.Visible = k < 1f;
                        break;
                }
            }
            else if (t >= times.Launch)
            {
                float k = Mathf.Clamp01((t - times.Launch) / (times.Impact - times.Launch));
                ball.InFlight = true;
                ball.Position = Arc(spot, target, 18f, k);
                ball.Ground = Mathf.Lerp(spot.y + 9f, layout.Line, k);
                ball.Size = 1 + Mathf.RoundToInt(k * (far - 1));
            }
            return ball;
        }

        private static Vector2 Arc(Vector2 from, Vector2 to, float height, float k)
        {
            Vector2 at = Vector2.Lerp(from, to, k);
            at.y -= height * 4f * k * (1f - k);
            return at;
        }
    }

    /// <summary>At most three flashes in any second, however fast the keys skip from kick to kick.</summary>
    public sealed class FlashLimit
    {
        private readonly float[] last = { -1f, -1f, -1f };
        private int oldest;

        public bool Allow(float now)
        {
            // a time ahead of the clock is from an earlier Play without a domain reload
            if (now >= last[oldest] && now - last[oldest] < 1f)
                return false;
            last[oldest] = now;
            oldest = (oldest + 1) % last.Length;
            return true;
        }
    }

    /// <summary>The referee of the picture is drawn in yellow, so the keeper next to him never is.</summary>
    public static class PenaltyKeeper
    {
        // only the home keeper's half of KitPainter's list has yellows: none of these is in the other half
        private static readonly string[] Others = { "#e8702a", "#d9452b", "#2f6fd0", "#8f96a3" };

        public static bool Yellow(Color32 c) => c.r > 180 && c.g > 140 && c.b < 110;

        public static KitColors Dress(KitColors colors, Color32 homeShirt, Color32 awayShirt)
        {
            if (!Yellow(colors.Shirt))
                return colors;
            string pick = Others[0];
            foreach (string shirt in Others)
            {
                Color32 c = KitPainter.Hex(shirt);
                if (KitPainter.Distance(c, homeShirt) > 160 && KitPainter.Distance(c, awayShirt) > 160)
                {
                    pick = shirt;
                    break;
                }
            }
            KitColors other = KitPainter.Team(pick, "#2a2438", pick);
            other.Skin = colors.Skin;
            other.Hair = colors.Hair;
            return other;
        }
    }

    /// <summary>The five marks and the score of each side on the shootout board.</summary>
    public sealed class ShootoutBoard
    {
        public const int Slots = 5, Pending = 0, Scored = 1, Missed = 2;

        public readonly int[][] Marks = { new int[Slots], new int[Slots] };
        public readonly int[] Score = new int[2];
        public bool SuddenDeath;

        /// <summary>After the first <paramref name="kicks"/> kicks; past five both columns slide together.</summary>
        public static ShootoutBoard After(IReadOnlyList<MatchEvent> events, int homeClubId, int kicks)
        {
            var board = new ShootoutBoard();
            var taken = new[] { new List<int>(), new List<int>() };
            foreach (MatchEvent e in events)
            {
                if (kicks <= 0)
                    break;
                if (e.Kind != MatchEventKind.ShootoutKick)
                    continue;
                kicks--;
                int side = e.ClubId == homeClubId ? 0 : 1;
                bool scored = e.Detail == (int)ShootoutOutcome.Scored;
                taken[side].Add(scored ? Scored : Missed);
                if (scored)
                    board.Score[side]++;
            }
            int most = Math.Max(taken[0].Count, taken[1].Count);
            board.SuddenDeath = most > Slots;
            int start = Math.Max(0, most - Slots);
            for (int side = 0; side < 2; side++)
                for (int i = 0; i < Slots && start + i < taken[side].Count; i++)
                    board.Marks[side][i] = taken[side][start + i];
            return board;
        }
    }
}

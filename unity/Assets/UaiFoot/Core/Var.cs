// From crates/core/src/match_sim/var.rs: the truth of a play, the field whistle (which may err) and the VAR
// protocol over it. Whistle and review have their own streams.
using System.Collections.Generic;

namespace UaiFoot.Core
{
    // same order as the Rust PlayCall and as the public VarDecision
    internal enum Call { Goal, Offside, NoOffside, BallOut, AttackingFoul, Penalty, NoPenalty, Corner, GoalKick, NoCard, Yellow, Red }

    internal readonly struct PlayCall
    {
        public PlayCall(Call kind, int player = -1)
        {
            Kind = kind;
            Player = player;
        }

        public readonly Call Kind;
        /// <summary>Who gets the card; -1 otherwise.</summary>
        public readonly int Player;

        public bool Is(PlayCall other) => Kind == other.Kind && Player == other.Player;

        private bool IsOffsideCall => Kind == Call.Offside || Kind == Call.NoOffside;

        /// <summary>Line, ball out and corner are not a matter of interpretation.</summary>
        public bool Factual => IsOffsideCall || Kind == Call.BallOut || Kind == Call.Corner || Kind == Call.GoalKick;

        public bool AboutOffside => IsOffsideCall;

        public int Carded => Kind == Call.Yellow || Kind == Call.Red ? Player : -1;
    }

    internal enum Bias { None, Punish, Ease }

    internal enum ReviewMode { SilentConfirm, FactualOverride, OnFieldMonitor }

    /// <summary>The whistle of one minute: judges on the field, goes through the VAR and adds the time spent.</summary>
    internal sealed class Whistle
    {
        private const int MinError = 100;
        private const int ErrorPerPoint = 10;
        private const int TiredError = 600;

        private readonly Referee _referee;
        private readonly VarSwitches _var;
        private readonly int _minute;
        private readonly ChaCha8Rng _review;

        /// <summary>Draws of the play that only exist because of the refereeing.</summary>
        public readonly ChaCha8Rng Field;
        public int Seconds;

        public Whistle(MatchState state)
        {
            _referee = state.Input.Referee;
            _var = state.Input.Var;
            _minute = System.Math.Min(255, state.MinuteOfHalf + state.MinutesBefore);
            Field = state.WhistleRng();
            _review = state.ReviewRng();
        }

        /// <summary>Without a referee the whistle is the truth and nothing is drawn.</summary>
        public bool Active => _referee != null;

        private int ErrorChance(Bias bias)
        {
            int Missing(int attribute) => System.Math.Max(0, 100 - attribute);
            int tiredness = TiredError * Missing(_referee.Fitness) * System.Math.Min(_minute, 90) / 9000;
            int baseBps = MinError + ErrorPerPoint * Missing(_referee.Precision) + tiredness;
            int strictness = System.Math.Min(_referee.Strictness, 100);
            int weight = bias == Bias.None ? 100 : bias == Bias.Punish ? 50 + strictness : 150 - strictness;
            return System.Math.Min(baseBps * weight / 100, 10000);
        }

        /// <summary>The field decision: the truth or, if the referee errs, `mistake`.</summary>
        public PlayCall Blow(PlayCall truth, PlayCall mistake, Bias bias)
        {
            if (_referee == null)
            {
                return truth;
            }
            return Field.Chance(ErrorChance(bias)) ? mistake : truth;
        }

        /// <summary>
        /// Takes the whistle through the VAR and, if it changes, emits the event (built on `about`).
        /// Returns the decision that stands.
        /// </summary>
        public PlayCall Review(Laws laws, ReviewablePlay play, PlayCall truth, PlayCall field, EngineEvent about, List<EngineEvent> events)
        {
            if (!Active || _var == null || !laws.Reviewable[(int)play] || (play == ReviewablePlay.Escanteio && !_var.Corners))
            {
                return field;
            }
            PlayCall final = field;
            ReviewMode mode;
            SecondsRange range;
            if (truth.Is(field))
            {
                mode = ReviewMode.SilentConfirm;
                range = laws.Silent;
            }
            else if (truth.Factual || field.Factual)
            {
                mode = ReviewMode.FactualOverride;
                bool offside = truth.AboutOffside || field.AboutOffside;
                range = offside && _var.SemiAutomatic ? laws.SemiAutomatic
                    : play == ReviewablePlay.Escanteio ? laws.Corner
                    : laws.Factual;
            }
            // a mistaken identity is always a clear error
            else if (play == ReviewablePlay.IdentidadeErrada || _review.Chance(laws.ClearErrorBps))
            {
                mode = ReviewMode.OnFieldMonitor;
                range = laws.Monitor;
            }
            else
            {
                mode = ReviewMode.SilentConfirm;
                range = laws.Silent;
            }
            if (mode != ReviewMode.SilentConfirm)
            {
                final = truth;
            }
            int width = System.Math.Max(0, range.Max - range.Min) + 1;
            int seconds = System.Math.Min(ushort.MaxValue, range.Min + (int)_review.Below((uint)width));
            Seconds = System.Math.Min(ushort.MaxValue, Seconds + seconds);
            if (mode != ReviewMode.SilentConfirm)
            {
                about.Detail = (int)final.Kind;
                about.Other = final.Player;
                about.A = (int)play;
                about.B = (int)mode;
                about.C = seconds;
                about.D = (int)field.Kind;
                about.E = field.Player;
                events.Add(about);
            }
            return final;
        }
    }

    internal sealed partial class MatchState
    {
        public ChaCha8Rng WhistleRng() => Stream(WhistleStream, Tick);
        public ChaCha8Rng ReviewRng() => Stream(ReviewStream, Tick);
    }
}

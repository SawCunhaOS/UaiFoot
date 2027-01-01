using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>
    /// Turns engine events into football on the pitch. Presentation only: it has its own seeded
    /// randomness and never calls the engine. This file holds the state, the ball and the bodies;
    /// Brain is how everyone plays off the ball; Plays stages the events.
    /// </summary>
    public sealed partial class MatchDirector
    {
        public const int PlayersPerSide = 11;
        public const int RefereeIndex = PlayersPerSide * 2;
        private const int Leavers = 12;

        private const float Walk = 45f;
        private const float Jog = 78f;
        private const float Sprint = 132f;
        private const float Acceleration = 520f;
        private const float PassSpeed = 265f;
        private const float ShotSpeed = 470f;
        private const float FetchSpeed = 300f;
        private const float MaxBend = 40f;
        // frame 2 of the clip is the contact (12 fps kick, 10 fps header)
        private const float KickContact = 2f / 12f;
        private const float HeaderContact = 2f / 10f;

        private sealed class Beat
        {
            public Action Start;
            public Func<bool> Done;
            public Action End;
            public float Min, Max;
        }

        private readonly Actor[] actors = new Actor[RefereeIndex + 1 + Leavers];
        private readonly Queue<Beat> beats = new Queue<Beat>();
        private readonly System.Random random;
        private readonly int[] clubIds = new int[2];
        private readonly int[] posture = { 2, 2 };

        private Beat current;
        private float elapsed;
        private float time;

        // The ball is either held by a carrier, in flight, or lying where it is.
        private int carrier = -1;
        private int possession;
        private bool flying;
        private Vector2 flightFrom, flightTo;
        private float flightDelay, flightTime, flightDuration, flightArc;
        private int flightReceiver = -1;

        private bool swapped;
        private bool shootout;
        private bool restarting;
        // after a goal: nobody plays on while the scorer's side celebrates
        private bool celebrating;
        private int kickingSide;
        private int setPieceTaker = -1;
        private int nextLeaver;

        public IReadOnlyList<Actor> Actors => actors;
        public Ball Ball { get; } = new Ball();
        public bool Busy => current != null || beats.Count > 0;
        /// <summary>0 none, 1 yellow, 2 red: card the referee is holding up.</summary>
        public int Card { get; private set; }
        public MatchPhase Phase { get; private set; } = MatchPhase.FirstHalf;
        /// <summary>Side whose move is on screen.</summary>
        public int Possession => possession;
        public int Carrier => carrier;

        /// <summary>Raised when the play reaches the moment of an event.</summary>
        public event Action<MatchEvent> Cue;

        public MatchDirector(int seed, int homeClubId, int awayClubId)
        {
            random = new System.Random(seed);
            clubIds[0] = homeClubId;
            clubIds[1] = awayClubId;
            for (int i = 0; i < actors.Length; i++)
                actors[i] = new Actor { Side = i < PlayersPerSide ? 0 : 1 };
            actors[RefereeIndex].Side = Actor.Referee;
            actors[RefereeIndex].Visible = true;
        }

        /// <summary>True when that side shoots at the goal on the right.</summary>
        public bool AttacksRight(int side) => shootout || ((side == 0) != swapped);

        public int SideOfClub(int clubId) => clubId == clubIds[1] ? 1 : 0;

        public void SetPosture(int side, Posture value) => posture[side] = (int)value;

        public void SetLineups(IReadOnlyList<PitchPlayer> home, IReadOnlyList<PitchPlayer> away)
        {
            Clear();
            Sync(0, home);
            Sync(1, away);
            ResetToKickoff(0);
            actors[RefereeIndex].Pos = new Vector2(PitchSpec.MidX - 30f, PitchSpec.MidY + 60f);
        }

        /// <summary>Reconciles a side with the engine. Only meaningful while not busy.</summary>
        public void Sync(int side, IReadOnlyList<PitchPlayer> onPitch)
        {
            int first = side * PlayersPerSide;
            for (int i = first; i < first + PlayersPerSide; i++)
            {
                Actor actor = actors[i];
                bool stays = false;
                for (int p = 0; p < onPitch.Count; p++)
                {
                    if (onPitch[p].PlayerId != actor.PlayerId)
                        continue;
                    Assign(actor, onPitch[p]);
                    actor.Visible = true;
                    stays = true;
                    break;
                }
                if (!stays)
                    actor.Visible = false;
            }

            for (int p = 0; p < onPitch.Count; p++)
            {
                if (Find(onPitch[p].PlayerId) >= 0)
                    continue;
                for (int i = first; i < first + PlayersPerSide; i++)
                {
                    if (actors[i].Visible)
                        continue;
                    Actor actor = actors[i];
                    actor.Rest();
                    actor.PlayerId = onPitch[p].PlayerId;
                    actor.Visible = true;
                    actor.Pos = Bench(side);
                    Assign(actor, onPitch[p]);
                    break;
                }
            }

            if (carrier >= 0 && !actors[carrier].Visible)
                carrier = -1;
        }

        private static void Assign(Actor actor, PitchPlayer player)
        {
            actor.Position = player.Position;
            actor.Row = player.Row;
            actor.Col = player.Col;
            actor.Keeper = player.Position == Position.Gol;
        }

        /// <summary>Must be set to the phase the next events were played in.</summary>
        public void SetPhase(MatchPhase phase)
        {
            if (phase == Phase)
                return;
            Phase = phase;
            swapped = phase == MatchPhase.SecondHalf || phase == MatchPhase.ExtraSecondHalf;
            shootout = phase == MatchPhase.PenaltyShootout;
            if (phase == MatchPhase.SecondHalf || phase == MatchPhase.ExtraFirstHalf || phase == MatchPhase.ExtraSecondHalf)
                ResetToKickoff(phase == MatchPhase.ExtraFirstHalf ? 0 : 1);
            if (shootout)
            {
                carrier = -1;
                flying = false;
            }
        }

        public void Clear()
        {
            beats.Clear();
            current = null;
            flying = false;
            flightReceiver = -1;
            carrier = -1;
            setPieceTaker = -1;
            restarting = false;
            celebrating = false;
            Card = 0;
            for (int i = 0; i < actors.Length; i++)
            {
                actors[i].Rest();
                if (i > RefereeIndex)
                    actors[i].Visible = false;
            }
        }

        public void Update(float dt)
        {
            if (dt <= 0f)
                return;
            // big steps (4x on a slow frame) are split so nobody overshoots
            while (dt > 0.05f)
            {
                Tick(0.05f);
                dt -= 0.05f;
            }
            Tick(dt);
        }

        private void Tick(float dt)
        {
            time += dt;
            if (current == null && beats.Count > 0)
            {
                current = beats.Dequeue();
                elapsed = 0f;
                current.Start?.Invoke();
            }

            Think(dt);
            for (int i = 0; i < actors.Length; i++)
                MoveActor(i, dt);
            MoveBall(dt);

            if (current == null)
                return;
            elapsed += dt;
            if (elapsed < current.Min)
                return;
            // Max bounds every beat, so a play can never get stuck.
            if (elapsed < current.Max && current.Done != null && !current.Done())
                return;
            Action end = current.End;
            current = null;
            end?.Invoke();
        }

        // ---- ball ----

        private void MoveBall(float dt)
        {
            Ball.Hidden = false;
            if (flying)
            {
                if (flightDelay > 0f)
                {
                    flightDelay -= dt;
                    return;
                }
                flightTime += dt;
                float k = Mathf.Clamp01(flightTime / flightDuration);
                // a pass bends a little towards where the receiver actually got to; a receiver further off
                // gets the rest of the way after it lands, so the ball never leaps across the pitch
                Vector2 to = flightReceiver >= 0
                    ? flightTo + Vector2.ClampMagnitude(Feet(flightReceiver) - flightTo, MaxBend * k)
                    : flightTo;
                Ball.Pos = Vector2.Lerp(flightFrom, to, k);
                Ball.Height = flightArc * 4f * k * (1f - k);
                Ball.Spin += dt * 16f;
                if (k >= 1f)
                    Land();
            }
            else if (carrier >= 0)
            {
                Actor a = actors[carrier];
                float speed = a.Velocity.magnitude;
                Vector2 feet = Feet(carrier);
                // dribbling: the ball runs a little ahead and comes back with each touch
                if (speed > 20f)
                {
                    feet += a.Velocity / speed * (3f + 3f * Mathf.Abs(Mathf.Sin(time * 11f)));
                    Ball.Spin += dt * speed * 0.12f;
                }
                Ball.Pos = Vector2.MoveTowards(Ball.Pos, feet, 420f * dt);
                Ball.Height = 0f;
                Ball.Hidden = a.Keeper && a.Clip == "gk_hold";
            }
        }

        private void Fly(Vector2 target, float speed, float arc, int receiver, float delay)
        {
            flightFrom = Ball.Pos;
            flightTo = target;
            flightTime = 0f;
            flightDelay = delay;
            flightArc = arc;
            flightReceiver = receiver;
            flightDuration = Mathf.Max(0.12f, (target - Ball.Pos).magnitude / speed);
            flying = true;
            carrier = -1;
        }

        private void Land()
        {
            flying = false;
            Ball.Height = 0f;
            if (flightReceiver >= 0 && actors[flightReceiver].Visible)
                Take(flightReceiver); // carrying brings the ball to the feet
            flightReceiver = -1;
        }

        private Vector2 Feet(int index)
        {
            Actor a = actors[index];
            var offset = a.Facing == Facing.Side ? new Vector2(a.FlipX ? -8f : 8f, 1f)
                : new Vector2(0f, a.Facing == Facing.Down ? 5f : -5f);
            return a.Pos + offset;
        }

        private void Take(int index)
        {
            if (index < 0)
                return;
            carrier = index;
            possession = actors[index].Side;
        }

        private void DropBall(Vector2 at)
        {
            carrier = -1;
            flying = false;
            Ball.Pos = at;
            Ball.Height = 0f;
        }

        // ---- bodies ----

        private void MoveActor(int index, float dt)
        {
            Actor a = actors[index];
            if (!a.Visible)
                return;
            a.ClipTime += dt;
            if (a.OrderTime > 0f)
                a.OrderTime -= dt;

            if (a.Lock > 0f)
            {
                // sliding, diving or falling: the body carries on and loses speed
                a.Lock -= dt;
                a.Pos = Keep(index, a.Pos + a.Velocity * dt);
                a.Velocity = Vector2.MoveTowards(a.Velocity, Vector2.zero, 260f * dt);
                return;
            }
            if (a.Down)
            {
                a.Velocity = Vector2.zero;
                a.SetClip("hurt");
                return;
            }

            Vector2 target;
            float speed;
            if (a.OrderTime > 0f)
            {
                target = a.OrderTo;
                speed = a.OrderSpeed;
            }
            else if (index > RefereeIndex)
            {
                a.Visible = false;
                return;
            }
            else
            {
                target = targets[index];
                speed = speeds[index];
            }

            Vector2 delta = target - a.Pos;
            float distance = delta.magnitude;
            Vector2 wanted = distance > 2f ? delta / distance * Mathf.Min(speed, distance * 6f) : Vector2.zero;
            a.Velocity = Vector2.MoveTowards(a.Velocity, wanted, Acceleration * dt);
            a.Pos = Keep(index, a.Pos + a.Velocity * dt);
            Animate(index, a);
        }

        private void Animate(int index, Actor a)
        {
            float speed = a.Velocity.magnitude;
            // two thresholds, so a slow player does not flicker between poses
            if (speed > 16f || (a.Clip == "run" && speed > 7f))
            {
                a.SetClip("run");
                Face(a, a.Velocity);
                return;
            }
            bool holding = a.Keeper && carrier == index;
            a.SetClip(holding ? "gk_hold" : a.Keeper ? "gk_idle" : "idle");
            if (a.Keeper)
            {
                a.Facing = Facing.Side;
                a.FlipX = !AttacksRight(a.Side);
            }
            else
            {
                Face(a, Ball.Pos - a.Pos);
            }
        }

        private static void Face(Actor a, Vector2 delta)
        {
            float bias = a.Facing == Facing.Side ? 0.65f : 1.15f;
            if (Mathf.Abs(delta.x) >= Mathf.Abs(delta.y) * bias)
            {
                a.Facing = Facing.Side;
                if (Mathf.Abs(delta.x) > 0.5f)
                    a.FlipX = delta.x < 0f;
            }
            else
            {
                a.Facing = delta.y > 0f ? Facing.Down : Facing.Up;
                a.FlipX = false;
            }
        }

        private static Vector2 Clamp(Vector2 p) => new Vector2(
            Mathf.Clamp(p.x, PitchSpec.Left + 4f, PitchSpec.Right - 4f),
            Mathf.Clamp(p.y, PitchSpec.Top + 6f, PitchSpec.Bottom - 3f));

        // Players coming on or off use the strip below the touchline.
        private static Vector2 Keep(int index, Vector2 p)
        {
            float bottom = PitchSpec.Bottom + 28f;
            return new Vector2(Mathf.Clamp(p.x, PitchSpec.Left + 2f, PitchSpec.Right - 2f),
                Mathf.Clamp(p.y, PitchSpec.Top + 4f, bottom));
        }

        private void Order(int index, Vector2 to, float seconds, float speed = Sprint)
        {
            if (index < 0)
                return;
            Actor a = actors[index];
            a.OrderTo = to;
            a.OrderSpeed = speed;
            a.OrderTime = seconds;
            a.BurstTime = 0f;
        }

        private void Release(int index)
        {
            if (index >= 0)
                actors[index].OrderTime = 0f;
        }

        private bool Arrived(int index, float distance = 7f) =>
            index < 0 || (actors[index].Pos - actors[index].OrderTo).sqrMagnitude <= distance * distance;

        // A pose that takes over the body for a moment, optionally lunging that way.
        private void Pose(int index, string clip, float seconds, Vector2 velocity = default)
        {
            if (index < 0)
                return;
            Actor a = actors[index];
            if (Mathf.Abs(velocity.x) > 1f)
            {
                a.Facing = Facing.Side;
                a.FlipX = velocity.x < 0f;
            }
            a.Velocity = velocity;
            a.OrderTime = 0f;
            a.Clip = clip;
            a.ClipTime = 0f;
            a.Lock = seconds;
        }

        private void Kick(int index, Vector2 towards)
        {
            if (index < 0)
                return;
            Actor a = actors[index];
            Vector2 keep = a.Velocity * 0.25f;
            Face(a, towards - a.Pos);
            a.Velocity = keep;
            a.Clip = "kick";
            a.ClipTime = 0f;
            a.Lock = 0.3f;
        }

        private Vector2 Bench(int side) => new Vector2(PitchSpec.MidX - 60f + side * 120f, PitchSpec.Bottom + 22f);

        private void ResetToKickoff(int side)
        {
            kickingSide = side;
            DropBall(new Vector2(PitchSpec.MidX, PitchSpec.MidY));
            for (int i = 0; i < RefereeIndex; i++)
            {
                Actor a = actors[i];
                a.Rest();
                if (a.Visible)
                    a.Pos = KickoffSpot(i, side);
                a.SetClip(a.Keeper ? "gk_idle" : "idle");
                a.Facing = Facing.Side;
                a.FlipX = !AttacksRight(a.Side);
            }
            int striker = Forward(side);
            if (striker >= 0)
            {
                actors[striker].Pos = KickoffMark(side);
                Take(striker);
            }
        }

        private Vector2 KickoffMark(int side) =>
            new Vector2(PitchSpec.MidX - (AttacksRight(side) ? 9f : -9f), PitchSpec.MidY);

        private Vector2 KickoffSpot(int index, int side)
        {
            Actor a = actors[index];
            if (a.Keeper || a.Row < 0)
                return At(a.Side, 0.03f, 0.5f);
            float depth = 0.1f + a.Row / 5f * 0.36f;
            if (a.Side != side)
                depth = Mathf.Min(depth, 0.37f);
            return At(a.Side, depth, 0.1f + a.Col * 0.2f);
        }

        // ---- geometry and lookups ----

        // depth: 0 own goal line, 1 rival goal line. lane: 0 attacker's left, 1 right.
        private Vector2 At(int side, float depth, float lane)
        {
            bool right = AttacksRight(side);
            float w = PitchSpec.Right - PitchSpec.Left, h = PitchSpec.Bottom - PitchSpec.Top;
            return new Vector2(
                right ? PitchSpec.Left + depth * w : PitchSpec.Right - depth * w,
                right ? PitchSpec.Top + lane * h : PitchSpec.Bottom - lane * h);
        }

        private float DepthOf(int side, Vector2 p)
        {
            float d = (p.x - PitchSpec.Left) / (PitchSpec.Right - PitchSpec.Left);
            return AttacksRight(side) ? d : 1f - d;
        }

        private float LaneOf(int side, Vector2 p)
        {
            float l = (p.y - PitchSpec.Top) / (PitchSpec.Bottom - PitchSpec.Top);
            return AttacksRight(side) ? l : 1f - l;
        }

        private Vector2 Forwards(int side) => new Vector2(AttacksRight(side) ? 1f : -1f, 0f);

        private Vector2 OwnGoalCentre(int side) =>
            new Vector2(PitchSpec.GoalLine(!AttacksRight(side)), PitchSpec.MidY);

        private int Find(int playerId)
        {
            if (playerId < 0)
                return -1;
            for (int i = 0; i < RefereeIndex; i++)
                if (actors[i].Visible && actors[i].PlayerId == playerId)
                    return i;
            return -1;
        }

        private int Nearest(int side, Vector2 point, int except = -1, bool keeper = false, int except2 = -1)
        {
            int best = -1;
            float bestDistance = float.MaxValue;
            int first = side * PlayersPerSide;
            for (int i = first; i < first + PlayersPerSide; i++)
            {
                Actor a = actors[i];
                // a substitute still walking on from the bench is not in the play yet
                if (!a.Visible || i == except || i == except2 || a.Down || (a.Keeper && !keeper) || a.Pos.y > PitchSpec.Bottom)
                    continue;
                float d = (a.Pos - point).sqrMagnitude;
                if (d < bestDistance)
                {
                    bestDistance = d;
                    best = i;
                }
            }
            return best;
        }

        private int KeeperOf(int side)
        {
            int first = side * PlayersPerSide;
            for (int i = first; i < first + PlayersPerSide; i++)
                if (actors[i].Visible && actors[i].Keeper)
                    return i;
            return Nearest(side, OwnGoalCentre(side), keeper: true);
        }

        private int Forward(int side)
        {
            int best = -1;
            int first = side * PlayersPerSide;
            for (int i = first; i < first + PlayersPerSide; i++)
                if (actors[i].Visible && !actors[i].Keeper && (best < 0 || actors[i].Row > actors[best].Row))
                    best = i;
            return best;
        }

        // The most advanced of the wide players on the side of the pitch where the ball is.
        private int Winger(int side, int except)
        {
            int best = -1;
            float bestScore = float.MinValue;
            float ballLane = LaneOf(side, Ball.Pos);
            int first = side * PlayersPerSide;
            for (int i = first; i < first + PlayersPerSide; i++)
            {
                Actor a = actors[i];
                if (!a.Visible || a.Keeper || i == except)
                    continue;
                float wide = Mathf.Abs(a.Col - 2) * 1.5f;
                float near = 1f - Mathf.Abs(LaneOf(side, a.Pos) - ballLane);
                float score = wide + a.Row * 0.6f + near;
                if (score > bestScore)
                {
                    bestScore = score;
                    best = i;
                }
            }
            return best;
        }

        private float Range(float min, float max) => min + (float)random.NextDouble() * (max - min);
        private bool Chance(int percent) => random.Next(100) < percent;
    }
}

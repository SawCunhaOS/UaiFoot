using UnityEngine;

namespace UaiFoot.Game
{
    // Where everyone wants to be while nothing is scripted for them: the shape moves with the ball
    // and the posture, forwards run in behind, mates offer a pass, the defence presses, covers and
    // marks, keepers stay between the ball and the goal.
    public sealed partial class MatchDirector
    {
        private readonly Vector2[] targets = new Vector2[RefereeIndex + 1];
        private readonly float[] speeds = new float[RefereeIndex + 1];
        private float nextBurst;

        private void Think(float dt)
        {
            Vector2 ball = flying ? flightTo : Ball.Pos;
            int attack = possession, defend = 1 - possession;

            for (int i = 0; i < RefereeIndex; i++)
            {
                Actor a = actors[i];
                if (!a.Visible)
                    continue;
                if (a.BurstTime > 0f)
                    a.BurstTime -= dt;
                targets[i] = celebrating ? a.Pos : Shape(i, ball);
                speeds[i] = (targets[i] - a.Pos).sqrMagnitude > 75f * 75f ? Sprint : Jog;
            }

            targets[RefereeIndex] = Clamp(Ball.Pos + new Vector2(-70f, Ball.Pos.y < PitchSpec.MidY ? 60f : -60f));
            speeds[RefereeIndex] = Jog;

            if (shootout || restarting || celebrating || Halted)
                return;

            nextBurst -= dt;
            if (nextBurst <= 0f)
            {
                nextBurst = Range(0.45f, 1f);
                StartRun(attack);
            }

            Support(attack, ball);
            Defend(defend, ball);
            Keepers(ball);
            Chase();
            Spread();
        }

        // Nobody stands on top of anybody, and nobody harries a keeper holding the ball.
        private void Spread()
        {
            for (int i = 0; i < RefereeIndex; i++)
            {
                if (!actors[i].Visible)
                    continue;
                for (int j = i + 1; j < RefereeIndex; j++)
                {
                    if (!actors[j].Visible)
                        continue;
                    Vector2 apart = targets[i] - targets[j];
                    float distance = apart.magnitude;
                    if (distance >= 24f)
                        continue;
                    Vector2 push = distance > 0.5f ? apart / distance : new Vector2(0f, 1f);
                    push *= (24f - distance) * 0.5f;
                    targets[i] = Clamp(targets[i] + push);
                    targets[j] = Clamp(targets[j] - push);
                }
            }

            if (carrier < 0 || !actors[carrier].Keeper)
                return;
            Vector2 keeper = actors[carrier].Pos;
            int rivals = (1 - actors[carrier].Side) * PlayersPerSide;
            for (int i = rivals; i < rivals + PlayersPerSide; i++)
            {
                Vector2 away = targets[i] - keeper;
                float distance = away.magnitude;
                if (distance < 175f)
                    targets[i] = Clamp(keeper + (distance > 1f ? away / distance : Forwards(actors[carrier].Side)) * 175f);
            }
        }

        private bool Halted =>
            Phase == UaiFoot.Core.MatchPhase.HalfTime || Phase == UaiFoot.Core.MatchPhase.ExtraHalfTime
            || Phase == UaiFoot.Core.MatchPhase.Finished;

        private Vector2 Shape(int index, Vector2 ball)
        {
            Actor a = actors[index];
            int side = a.Side;
            if (shootout)
            {
                // everyone but the taker and the keepers waits at the centre circle
                int n = index % PlayersPerSide;
                return a.Keeper
                    ? new Vector2(PitchSpec.Right - 10f, side == 0 ? PitchSpec.Top + 70f : PitchSpec.Bottom - 70f)
                    : new Vector2(PitchSpec.MidX - 18f + side * 36f, PitchSpec.MidY - 70f + n * 14f);
            }
            if (Halted)
                return Bench(side) + new Vector2((index % PlayersPerSide - 5) * 15f, -4f);
            if (restarting)
                return index == Forward(kickingSide) ? KickoffMark(kickingSide) : KickoffSpot(index, kickingSide);

            bool attacking = side == possession;
            float ballDepth = DepthOf(side, ball);
            float ballLane = LaneOf(side, ball);
            if (a.Keeper || a.Row < 0)
                return At(side, 0.035f, 0.5f);

            float depth = 0.16f + a.Row / 5f * 0.52f
                + (ballDepth - 0.5f) * 0.58f
                + (posture[side] - 2) * 0.045f
                + (attacking ? 0.07f : -0.05f);
            float lane = 0.1f + a.Col * 0.2f;
            // wide and stretched with the ball, narrow and shifted to its side without it
            lane = attacking
                ? 0.5f + (lane - 0.5f) * 1.12f + (ballLane - 0.5f) * 0.08f
                : 0.5f + (lane - 0.5f) * 0.76f + (ballLane - 0.5f) * 0.34f;
            depth = Mathf.Clamp(depth, 0.08f + a.Row * 0.025f, 0.8f + a.Row * 0.03f);
            Vector2 p = At(side, depth, lane);
            p.x += Mathf.Sin(time * 1.1f + index * 1.7f) * 5f;
            p.y += Mathf.Cos(time * 0.8f + index * 2.3f) * 6f;
            if (a.BurstTime > 0f)
                p = a.BurstTo;
            return Clamp(p);
        }

        // A forward or midfielder breaks beyond the line, asking for the through ball.
        private void StartRun(int side)
        {
            int first = side * PlayersPerSide;
            int pick = first + random.Next(PlayersPerSide);
            Actor a = actors[pick];
            if (!a.Visible || a.Keeper || a.Row < 3 || pick == carrier || a.OrderTime > 0f)
                return;
            float depth = Mathf.Min(0.9f, DepthOf(side, a.Pos) + Range(0.12f, 0.24f));
            float lane = Mathf.Clamp(LaneOf(side, a.Pos) + Range(-0.18f, 0.18f), 0.06f, 0.94f);
            a.BurstTo = At(side, depth, lane);
            a.BurstTime = Range(0.9f, 1.5f);
        }

        private void Support(int side, Vector2 ball)
        {
            if (carrier < 0 || actors[carrier].Side != side)
                return;
            // two mates come short, one to each side of the carrier
            int one = Nearest(side, ball, carrier);
            int two = Nearest(side, ball, carrier, false, one);
            Offer(one, ball, 1f);
            Offer(two, ball, -1f);
        }

        private void Offer(int index, Vector2 ball, float wing)
        {
            if (index < 0 || actors[index].BurstTime > 0f)
                return;
            Vector2 forward = Forwards(actors[index].Side);
            Vector2 spot = ball + forward * (wing > 0f ? 45f : -40f) + new Vector2(0f, wing * forward.x * 80f);
            targets[index] = Clamp(Vector2.Lerp(targets[index], spot, 0.7f));
            speeds[index] = Jog;
        }

        private void Defend(int side, Vector2 ball)
        {
            Vector2 goal = OwnGoalCentre(side);
            Vector2 goalSide = (goal - ball).normalized;

            int press = Nearest(side, ball);
            if (press >= 0)
            {
                // closes the carrier down from the goal side, harder when the team plays high
                bool holder = carrier >= 0 && actors[carrier].Side != side;
                targets[press] = Clamp(ball + goalSide * (holder ? 17f : 4f));
                speeds[press] = Sprint * (0.75f + posture[side] * 0.06f);
            }
            int cover = Nearest(side, ball, press);
            if (cover >= 0)
            {
                targets[cover] = Clamp(ball + goalSide * 58f);
                speeds[cover] = Jog;
            }

            // The others pick up the attacker closest to their zone, staying goal side of them.
            int marked = 0;
            int rivals = (1 - side) * PlayersPerSide;
            int first = side * PlayersPerSide;
            for (int i = first; i < first + PlayersPerSide; i++)
            {
                Actor a = actors[i];
                if (!a.Visible || a.Keeper || i == press || i == cover || a.Row > 3)
                    continue;
                int man = -1;
                float best = 105f * 105f;
                for (int r = rivals; r < rivals + PlayersPerSide; r++)
                {
                    Actor rival = actors[r];
                    if (!rival.Visible || rival.Keeper || r == carrier || (marked & (1 << (r - rivals))) != 0)
                        continue;
                    float d = (rival.Pos - targets[i]).sqrMagnitude;
                    if (d < best)
                    {
                        best = d;
                        man = r;
                    }
                }
                if (man < 0)
                    continue;
                marked |= 1 << (man - rivals);
                Vector2 tight = actors[man].Pos + (goal - actors[man].Pos).normalized * 24f;
                targets[i] = Clamp(Vector2.Lerp(targets[i], tight, 0.75f));
                speeds[i] = Sprint * 0.85f;
            }
        }

        private void Keepers(Vector2 ball)
        {
            for (int side = 0; side < 2; side++)
            {
                int keeper = KeeperOf(side);
                if (keeper < 0)
                    continue;
                Vector2 goal = OwnGoalCentre(side);
                Vector2 toBall = ball - goal;
                float distance = toBall.magnitude;
                // comes off the line to narrow the angle as the ball gets close
                float off = Mathf.Lerp(34f, 12f, Mathf.Clamp01((distance - 90f) / 300f));
                Vector2 spot = goal + (distance > 1f ? toBall / distance * off : Forwards(side) * off);
                spot.y = Mathf.Clamp(spot.y, PitchSpec.MidY - 34f, PitchSpec.MidY + 34f);
                targets[keeper] = Clamp(spot);
                speeds[keeper] = Jog;
            }
        }

        // A ball nobody holds draws the closest player of each side.
        private void Chase()
        {
            // a ball out behind or in the net is dead: nobody runs into the goal after it
            if (carrier >= 0 || flying || Ball.Pos.x < PitchSpec.Left || Ball.Pos.x > PitchSpec.Right)
                return;
            for (int side = 0; side < 2; side++)
            {
                int near = Nearest(side, Ball.Pos);
                if (near < 0)
                    continue;
                targets[near] = Clamp(Ball.Pos);
                speeds[near] = Sprint;
            }
        }
    }
}

using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;

namespace UaiFoot.Game
{
    // Staging: each event becomes a short list of beats on top of the positional play.
    public sealed partial class MatchDirector
    {
        private PlayHints hints;

        /// <summary>Queues one engine step.</summary>
        public void Play(IReadOnlyList<MatchEvent> events, PlayHints known = default)
        {
            hints = known;
            bool live = Phase != MatchPhase.HalfTime && Phase != MatchPhase.ExtraHalfTime
                && Phase != MatchPhase.PenaltyShootout && Phase != MatchPhase.Finished;
            bool ballPlay = false;
            for (int i = 0; i < events.Count; i++)
                ballPlay |= IsBallPlay(events[i].Kind);

            if (live && !ballPlay)
                OpenPlay(known.Possession ?? (Chance(72) ? possession : 1 - possession), events.Count == 0);

            for (int i = 0; i < events.Count; i++)
                Stage(events, i);

            // a goal ruled out for offside restarts there; for anything else, from the box
            for (int i = 0; i < events.Count; i++)
                if (events[i].Kind == MatchEventKind.Shot && events[i].Shot.Outcome == ShotOutcome.Disallowed
                    && Next(events, i, MatchEventKind.Offside) < 0)
                    RestartFromBox(1 - SideOfClub(events[i].ClubId));

            if (!live && events.Count == 0)
                Wait(0.8f);
        }

        /// <summary>Events of a user command: staged after what is already queued.</summary>
        public void PlayCommand(IReadOnlyList<MatchEvent> events)
        {
            for (int i = 0; i < events.Count; i++)
                Stage(events, i);
        }

        private static bool IsBallPlay(MatchEventKind kind) =>
            kind == MatchEventKind.Goal || kind == MatchEventKind.OwnGoal || kind == MatchEventKind.Shot
            || kind == MatchEventKind.Tackle || kind == MatchEventKind.Foul || kind == MatchEventKind.PenaltyAwarded
            || kind == MatchEventKind.Offside || kind == MatchEventKind.Corner || kind == MatchEventKind.DifficultSave;

        private void Stage(IReadOnlyList<MatchEvent> events, int i)
        {
            MatchEvent e = events[i];
            switch (e.Kind)
            {
                case MatchEventKind.Shot: Shot(events, i); break;
                case MatchEventKind.Goal: Goal(e); break;
                case MatchEventKind.OwnGoal: OwnGoal(e); break;
                case MatchEventKind.DifficultSave: Save(events, i); break;
                case MatchEventKind.Corner: Corner(e); break;
                case MatchEventKind.PenaltyAwarded: Penalty(e); break;
                case MatchEventKind.Foul: Foul(events, i); break;
                case MatchEventKind.Tackle: Tackle(e); break;
                case MatchEventKind.Offside: Offside(e); break;
                case MatchEventKind.YellowCard: Booking(e, 1); break;
                case MatchEventKind.RedCard: Booking(e, 2); break;
                case MatchEventKind.StaffCard: StaffCard(e); break;
                case MatchEventKind.MedicalAttention: Medical(e, 1.2f); break;
                case MatchEventKind.Injury: Medical(e, 1.5f); break;
                case MatchEventKind.PlaysThroughInjury: GetUp(e); break;
                case MatchEventKind.Substitution: Substitution(e); break;
                case MatchEventKind.CountdownViolation: Announce(e, 0.6f); Turnover(1 - SideOfClub(e.ClubId)); break;
                case MatchEventKind.ThrowInReversed: Announce(e, 0.3f); ThrowIn(SideOfClub(e.ClubId), e.PlayerId); break;
                case MatchEventKind.DecisionReviewed: Announce(e, 2f); break;
                case MatchEventKind.ShootoutKick: ShootoutKick(e); break;
                case MatchEventKind.ShootoutEnded: ShootoutEnd(e); break;
                case MatchEventKind.Walkover:
                case MatchEventKind.ExtraTimeStarted: Announce(e, 1.5f); break;
                // Assist, Advantage, AssistantInCharge, TeamTalkHeard: narration only.
                default: Announce(e, 0.1f); break;
            }
        }

        // ---- beats ----

        private void Add(Action start, float min, float max, Func<bool> done = null, Action end = null) =>
            beats.Enqueue(new Beat { Start = start, Min = min, Max = Mathf.Max(min, max), Done = done, End = end });

        private void Do(Action action) => Add(action, 0f, 0f);

        private void Wait(float seconds) => Add(null, seconds, seconds);

        private void Announce(MatchEvent e, float seconds) => Add(() => Cue?.Invoke(e), seconds, seconds);

        // Ends when the ball has landed, and forces the landing if the beat times out.
        private void Flight(Action launch) =>
            Add(launch, 0f, 6f, () => !flying, () => { if (flying) Land(); });

        private void Move(Func<int> who, Func<Vector2> where, float max, float speed = Sprint)
        {
            int index = -1;
            Add(() =>
            {
                index = who();
                Order(index, Clamp(where()), max + 0.3f, speed);
            }, 0f, max, () => Arrived(index));
        }

        /// <summary>Launches a pass now: wind-up, then the ball runs to where the receiver is heading.</summary>
        private void PassNow(int to, float arc = 0f, float speed = PassSpeed)
        {
            if (to < 0 || to == carrier)
                return;
            Actor receiver = actors[to];
            Vector2 lead = Clamp(receiver.Pos + receiver.Velocity * 0.35f);
            Order(to, lead, 1.2f);
            Kick(carrier, lead);
            Fly(lead + Forwards(receiver.Side) * 6f, speed, arc, to, carrier >= 0 ? KickContact : 0f);
        }

        private void Pass(Func<int> receiver, float arc = 0f, float speed = PassSpeed) =>
            Flight(() => PassNow(receiver(), arc, speed));

        // The best option: ahead, not too far, with room around and a clear lane.
        private int PassOption(int side)
        {
            if (carrier < 0 || actors[carrier].Side != side)
                return Nearest(side, Ball.Pos);
            Vector2 from = actors[carrier].Pos;
            Vector2 forward = Forwards(side);
            int first = side * PlayersPerSide;
            int best = -1;
            float bestScore = float.MinValue;
            for (int i = first; i < first + PlayersPerSide; i++)
            {
                Actor mate = actors[i];
                if (!mate.Visible || mate.Keeper || mate.Down || i == carrier || mate.Pos.y > PitchSpec.Bottom)
                    continue;
                Vector2 delta = mate.Pos - from;
                float distance = delta.magnitude;
                if (distance < 35f)
                    continue;
                float score = delta.x * forward.x * 0.35f - Mathf.Abs(distance - 130f) * 0.5f
                    + Mathf.Min(70f, Room(1 - side, mate.Pos)) * 0.6f
                    + Mathf.Min(40f, Room(1 - side, from + delta * 0.5f)) * 0.8f
                    + (mate.BurstTime > 0f ? 30f : 0f) + Range(0f, 55f);
                if (score > bestScore)
                {
                    bestScore = score;
                    best = i;
                }
            }
            return best;
        }

        // Distance from a point to the closest player of a side.
        private float Room(int side, Vector2 point)
        {
            int near = Nearest(side, point);
            return near < 0 ? 200f : (actors[near].Pos - point).magnitude;
        }

        // The carrier takes the ball on, swerving away from whoever is closest.
        private void Dribble(float seconds)
        {
            int runner = -1;
            Add(() =>
            {
                runner = carrier;
                if (runner < 0)
                    return;
                Actor a = actors[runner];
                int marker = Nearest(1 - a.Side, a.Pos);
                float swerve = marker >= 0 && actors[marker].Pos.y > a.Pos.y ? -1f : 1f;
                Order(runner, Clamp(a.Pos + Forwards(a.Side) * Range(45f, 90f) + new Vector2(0f, swerve * Range(18f, 45f))),
                    seconds, Jog * 1.25f);
            }, seconds, seconds, null, () => Release(runner));
        }

        // The ball changes sides, either cut out on the way or won with a tackle.
        private void Turnover(int side)
        {
            Add(() =>
            {
                if (carrier < 0 || actors[carrier].Side == side)
                {
                    if (carrier < 0)
                        Order(Nearest(side, Ball.Pos), Ball.Pos, 1f);
                    return;
                }
                if (actors[carrier].Keeper)
                {
                    // nobody tackles a keeper: his long kick is what gets won
                    Vector2 drop = At(side, Range(0.4f, 0.55f), Range(0.2f, 0.8f));
                    int winner = Nearest(side, drop);
                    if (winner < 0)
                        return;
                    Order(winner, drop, 2f);
                    Kick(carrier, drop);
                    Fly(drop, PassSpeed * 1.3f, 55f, winner, KickContact);
                }
                else if (Chance(55))
                {
                    // a pass is read: a rival steps into the lane
                    Vector2 aim = Clamp(actors[carrier].Pos + Forwards(1 - side) * Range(60f, 120f) + new Vector2(0f, Range(-70f, 70f)));
                    Vector2 lane = (actors[carrier].Pos + aim) / 2f;
                    int thief = Nearest(side, lane);
                    if (thief < 0)
                        return;
                    Order(thief, lane, 1.2f);
                    Kick(carrier, lane);
                    Fly(lane, PassSpeed, 0f, thief, KickContact);
                }
                else
                {
                    Order(Nearest(side, actors[carrier].Pos), actors[carrier].Pos, 0.8f);
                }
            }, 0f, 1.6f, () =>
            {
                if (flying)
                    return false;
                if (carrier < 0)
                {
                    int chaser = Nearest(side, Ball.Pos);
                    return chaser < 0 || (actors[chaser].Pos - Ball.Pos).sqrMagnitude < 100f;
                }
                if (actors[carrier].Side == side)
                    return true;
                int tackler = Nearest(side, actors[carrier].Pos);
                return tackler < 0 || (actors[tackler].Pos - actors[carrier].Pos).sqrMagnitude < 22f * 22f;
            }, () =>
            {
                if (flying)
                    Land();
                else if (carrier < 0)
                {
                    int chaser = Nearest(side, Ball.Pos);
                    if (chaser >= 0)
                        Take(chaser);
                }
                else if (actors[carrier].Side != side)
                {
                    WinBall(Nearest(side, actors[carrier].Pos));
                }
            });
        }

        // Slide, the carrier stumbles, the ball comes out on the tackler's foot.
        private void WinBall(int tackler)
        {
            if (tackler < 0)
                return;
            Actor a = actors[tackler];
            int loser = carrier;
            Vector2 lunge = (Ball.Pos - a.Pos).normalized * 110f;
            Pose(tackler, "slide", 0.35f, lunge);
            if (loser >= 0 && loser != tackler)
                Pose(loser, "hurt", 0.4f, lunge * 0.3f);
            Take(tackler);
        }

        private void OpenPlay(int side, bool quiet)
        {
            Turnover(side);
            int flavour = quiet ? random.Next(100) : 0;
            if (flavour >= 90)
            {
                // out of play off the other side: our throw
                Flight(() =>
                {
                    var over = new Vector2(Mathf.Clamp(Ball.Pos.x + Forwards(side).x * Range(-20f, 60f), PitchSpec.Left + 30f, PitchSpec.Right - 30f),
                        Ball.Pos.y < PitchSpec.MidY ? PitchSpec.Top - 14f : PitchSpec.Bottom + 14f);
                    Kick(carrier, over);
                    Fly(over, PassSpeed, 12f, -1, KickContact);
                });
                ThrowIn(side, -1);
                return;
            }
            if (flavour >= 82)
            {
                GoalKick(side);
                return;
            }
            if (flavour >= 60)
            {
                Dribble(0.6f);
                Pass(() => PassOption(side));
                Wait(0.2f);
                return;
            }
            Pass(() => PassOption(side));
            Wait(0.25f);
            Pass(() => PassOption(side));
            Wait(0.25f);
        }

        private void ThrowIn(int side, int playerId)
        {
            Vector2 spot = default;
            int taker = -1;
            Add(() =>
            {
                spot = new Vector2(Mathf.Clamp(Ball.Pos.x, PitchSpec.Left + 12f, PitchSpec.Right - 12f),
                    Ball.Pos.y < PitchSpec.MidY ? PitchSpec.Top + 6f : PitchSpec.Bottom - 3f);
                Send(spot);
                taker = Find(playerId);
                if (taker < 0)
                    taker = Nearest(side, spot);
                Order(taker, spot, 2.5f);
            }, 0f, 3f, () => !flying && Arrived(taker), () =>
            {
                if (flying)
                    Land();
            });
            // ball over the head, mates coming to receive
            Add(() =>
            {
                if (taker >= 0)
                    Take(taker);
                Order(Nearest(side, spot, taker), Clamp(spot + new Vector2(Forwards(side).x * 30f, spot.y < PitchSpec.MidY ? 60f : -60f)), 1f);
            }, 0.45f, 0.45f);
            Flight(() =>
            {
                int to = Nearest(side, spot, taker);
                if (to < 0)
                    return;
                Vector2 target = actors[to].Pos;
                Release(taker);
                Fly(target, PassSpeed * 0.7f, 26f, to, 0f);
            });
        }

        // A dead ball is sent back to where play restarts: it travels, it never jumps.
        private void Send(Vector2 spot) =>
            Fly(spot, FetchSpeed, Mathf.Min(40f, (spot - Ball.Pos).magnitude * 0.15f), -1, 0f);

        private void RestartFromBox(int side)
        {
            int taker = -1;
            Add(() =>
            {
                Vector2 spot = InFront(AttacksRight(1 - side), 80f, PitchSpec.MidY);
                Send(spot);
                taker = Nearest(side, spot, -1, true);
                Order(taker, spot, 3f);
            }, 0.3f, 3f, () => !flying && Arrived(taker, 12f), () =>
            {
                if (flying)
                    Land();
                Take(taker);
            });
        }

        // Ball out behind: the keeper sets it down and it is theirs; the next step plays it out.
        private void KeeperCollects(int side)
        {
            int keeper = -1;
            Add(() =>
            {
                keeper = KeeperOf(side);
                Vector2 spot = new Vector2(PitchSpec.GoalLine(!AttacksRight(side)) + Forwards(side).x * 46f,
                    PitchSpec.MidY + (Chance(50) ? -30f : 30f));
                Send(spot);
                Order(keeper, spot - Forwards(side) * 10f, 2f);
            }, 0.2f, 3f, () => !flying && Arrived(keeper, 14f), () =>
            {
                if (flying)
                    Land();
                Take(keeper);
            });
        }

        private void GoalKick(int side)
        {
            int keeper = -1;
            Vector2 spot = default;
            Add(() =>
            {
                keeper = KeeperOf(side);
                spot = new Vector2(PitchSpec.GoalLine(!AttacksRight(side)) + Forwards(side).x * 46f,
                    PitchSpec.MidY + (Chance(50) ? -30f : 30f));
                Send(spot);
                Order(keeper, spot - Forwards(side) * 16f, 2f);
            }, 0.3f, 3f, () => !flying && Arrived(keeper), () =>
            {
                if (flying)
                    Land();
            });
            Flight(() =>
            {
                Vector2 far = At(side, Range(0.46f, 0.62f), Range(0.2f, 0.8f));
                int to = Nearest(side, far);
                if (to < 0)
                    return;
                Kick(keeper, far);
                Order(to, far, 2f);
                Fly(far, PassSpeed * 1.25f, 60f, to, KickContact);
            });
        }

        // ---- shots and their endings ----

        private Vector2 InNet(bool right) => new Vector2(
            PitchSpec.GoalLine(right) + (right ? 1f : -1f) * Range(9f, PitchSpec.GoalDepth - 8f),
            PitchSpec.MidY + Range(-PitchSpec.GoalHalfMouth + 7f, PitchSpec.GoalHalfMouth - 7f));

        private Vector2 Wide(bool right) => new Vector2(
            PitchSpec.GoalLine(right) + (right ? 18f : -18f),
            PitchSpec.MidY + (Chance(50) ? -1f : 1f) * Range(PitchSpec.GoalHalfMouth + 16f, PitchSpec.GoalHalfMouth + 85f));

        private static Vector2 InFront(bool right, float distance, float y) =>
            new Vector2(PitchSpec.GoalLine(right) + (right ? -distance : distance), y);

        private static int Next(IReadOnlyList<MatchEvent> events, int from, MatchEventKind kind)
        {
            for (int i = from + 1; i < events.Count; i++)
            {
                if (events[i].Kind == kind)
                    return i;
                if (events[i].Kind == MatchEventKind.Shot)
                    break;
            }
            return -1;
        }

        private void Dive(int keeper, Vector2 at)
        {
            if (keeper < 0)
                return;
            Actor a = actors[keeper];
            float reach = Mathf.Clamp(at.y - a.Pos.y, -34f, 34f);
            Pose(keeper, "gk_dive", 0.75f, new Vector2(0f, reach * 3.2f));
            a.Facing = Facing.Side;
            a.FlipX = !AttacksRight(a.Side);
        }

        private void Shot(IReadOnlyList<MatchEvent> events, int i)
        {
            MatchEvent e = events[i];
            ShotInfo shot = e.Shot;
            ShotOutcome outcome = shot.Outcome;
            int side = SideOfClub(e.ClubId);
            bool right = AttacksRight(side);
            bool intoNet = outcome == ShotOutcome.Goal || outcome == ShotOutcome.Disallowed;
            bool routineSave = outcome == ShotOutcome.Saved;
            bool blocked = outcome == ShotOutcome.Blocked;
            // a defender gets a touch: on the way to wherever it ends up
            bool touched = blocked || shot.Deflected;
            bool corner = Next(events, i, MatchEventKind.Corner) >= 0;
            int assistAt = Next(events, i, MatchEventKind.Assist);
            int assistId = assistAt >= 0 ? events[assistAt].PlayerId : -1;

            // the id is looked up when the beat runs: a substitution may still be on its way
            var shooter = -1;
            bool setPiece = false;
            bool header = false;
            Vector2 target = default;
            Do(() =>
            {
                shooter = Find(e.PlayerId);
                if (shooter < 0)
                    shooter = Nearest(side, InFront(right, 100f, PitchSpec.MidY));
                setPiece = shooter >= 0 && shooter == setPieceTaker;
                setPieceTaker = -1;
            });
            Action strike = () =>
            {
                Cue?.Invoke(e);
                target = intoNet ? InNet(right)
                    : outcome == ShotOutcome.Saved || outcome == ShotOutcome.HardSave
                        ? InFront(right, 13f, PitchSpec.MidY + Range(-32f, 32f))
                    : outcome == ShotOutcome.Woodwork ? Post(right)
                    : blocked ? new Vector2(PitchSpec.GoalLine(right) + Forwards(side).x * 16f,
                        PitchSpec.MidY + (Chance(50) ? -1f : 1f) * Range(70f, 150f))
                    : Wide(right);
                if (shooter >= 0)
                {
                    if (header)
                        Pose(shooter, "header", 0.4f, Forwards(side) * 30f);
                    else
                        Kick(shooter, target);
                }
                // a beaten keeper goes the wrong way
                if (!blocked)
                    Dive(KeeperOf(1 - side), intoNet ? new Vector2(target.x, 2f * PitchSpec.MidY - target.y) : target);
                Vector2 first = target;
                if (touched)
                {
                    Vector2 goal = new Vector2(PitchSpec.GoalLine(right), PitchSpec.MidY);
                    first = Vector2.Lerp(Ball.Pos, goal, 0.45f);
                    int defender = Nearest(1 - side, first);
                    Order(defender, first, 1f);
                    Pose(defender, "slide", 0.4f, (first - Ball.Pos).normalized * -40f);
                    if (defender >= 0)
                        first = actors[defender].Pos;
                }
                Fly(first, ShotSpeed, header ? 12f : 7f, -1, header ? HeaderContact * 0.5f : KickContact);
            };

            ChanceKind kind = hints.Chance != ChanceKind.Unknown ? hints.Chance
                : (ChanceKind)(1 + random.Next(assistId >= 0 ? 2 : 4));
            // a penalty or a direct free kick needs no build-up
            if (shot.Origin != ShotOrigin.Penalty && shot.Origin != ShotOrigin.DirectFreeKick)
                BuildUp(side, kind, assistId, () => shooter, () => setPiece, () => header = true);
            Flight(strike);
            if (touched)
                Flight(() => Fly(target, blocked ? PassSpeed : ShotSpeed * 0.8f, blocked ? 18f : 5f, -1, 0f));

            if (outcome == ShotOutcome.Woodwork)
            {
                // off the post and out behind
                Flight(() => Fly(new Vector2(PitchSpec.GoalLine(right) + Forwards(side).x * 20f,
                    target.y + Mathf.Sign(target.y - PitchSpec.MidY) * Range(30f, 90f)), PassSpeed, 24f, -1, 0f));
            }
            if (routineSave)
            {
                KeeperSave(1 - side, corner);
            }
            else if (!intoNet && outcome != ShotOutcome.HardSave && !corner)
            {
                Wait(0.3f);
                KeeperCollects(1 - side);
            }
        }

        private Vector2 Post(bool right) => new Vector2(PitchSpec.GoalLine(right),
            PitchSpec.MidY + (Chance(50) ? -PitchSpec.GoalHalfMouth : PitchSpec.GoalHalfMouth));

        // A save nothing else comes out of: held and thrown out, or turned behind for the corner that follows.
        private void KeeperSave(int side, bool behind)
        {
            int keeper = -1;
            bool right = AttacksRight(1 - side);
            Add(() =>
            {
                keeper = KeeperOf(side);
                if (behind)
                    Fly(new Vector2(PitchSpec.GoalLine(right) + (right ? 16f : -16f),
                        PitchSpec.MidY + (Ball.Pos.y < PitchSpec.MidY ? -1f : 1f) * Range(60f, 130f)), PassSpeed, 20f, -1, 0f);
                else
                    Take(keeper);
            }, 0.6f, 2f, () => !flying);
            if (behind)
                return;
            Wait(0.4f);
            Pass(() => carrier >= 0 ? Nearest(side, At(side, 0.3f, Range(0.15f, 0.85f))) : -1, 18f, PassSpeed * 0.8f);
        }

        // How the shooter gets the ball: through ball, cross, dribble or a strike from range.
        private void BuildUp(int side, ChanceKind kind, int assistId,
            Func<int> shooter, Func<bool> setPiece, Action headed)
        {
            bool right = AttacksRight(side);
            Vector2 spot = default;
            int creator = -1;
            Turnover(side);
            Do(() =>
            {
                float distance = kind == ChanceKind.LongShot ? Range(175f, 235f) : Range(65f, 130f);
                spot = InFront(right, distance, PitchSpec.MidY + Range(-85f, 85f));
                creator = Find(assistId);
                if (creator < 0 || creator == shooter())
                    creator = kind == ChanceKind.Cross ? Winger(side, shooter()) : Nearest(side, At(side, 0.62f, Range(0.25f, 0.75f)), shooter());
            });
            // from deep, the move goes through midfield first
            Pass(() => carrier >= 0 && DepthOf(side, actors[carrier].Pos) < 0.4f
                ? Nearest(side, At(side, 0.5f, 0.5f), shooter(), false, creator) : -1);

            if (kind == ChanceKind.Cross)
            {
                Vector2 flank = default;
                Do(() =>
                {
                    bool top = creator >= 0 && actors[creator].Pos.y < PitchSpec.MidY;
                    flank = InFront(right, Range(45f, 90f), top ? PitchSpec.Top + 55f : PitchSpec.Bottom - 55f);
                    Order(creator, flank, 3f);
                });
                Pass(() => creator);
                Do(() => Order(creator, flank, 1.5f, Jog * 1.3f));
                // the shooter arrives in the box as the cross is hit
                Do(() =>
                {
                    Order(shooter(), spot, 2.4f);
                    CrowdBox(side, shooter(), creator);
                });
                Wait(0.55f);
                Flight(() =>
                {
                    int to = shooter();
                    if (to < 0)
                        return;
                    headed();
                    Kick(carrier, spot);
                    Fly(spot, PassSpeed, 42f, to, KickContact);
                });
                return;
            }

            Pass(() => creator);
            if (kind == ChanceKind.ThroughBall)
            {
                Do(() => Order(shooter(), spot, 2f));
                Wait(0.25f);
                Flight(() =>
                {
                    int to = shooter();
                    if (to < 0)
                        return;
                    Kick(carrier, spot);
                    Fly(spot, PassSpeed * 1.1f, 0f, to, KickContact);
                });
                Move(shooter, () => spot, 0.5f);
            }
            else
            {
                Pass(shooter);
                Move(shooter, () => spot, kind == ChanceKind.Dribble ? 1.4f : 0.9f,
                    kind == ChanceKind.Dribble ? Jog * 1.3f : Sprint);
                if (kind == ChanceKind.Dribble)
                    Do(() =>
                    {
                        // the last defender commits and is left on the floor
                        int beaten = shooter() >= 0 ? Nearest(1 - side, actors[shooter()].Pos) : -1;
                        if (beaten >= 0 && (actors[beaten].Pos - actors[shooter()].Pos).sqrMagnitude < 70f * 70f)
                            Pose(beaten, "slide", 0.5f, (actors[shooter()].Pos - actors[beaten].Pos).normalized * 70f);
                    });
            }
        }

        private void Goal(MatchEvent e)
        {
            int side = SideOfClub(e.ClubId);
            bool right = AttacksRight(side);
            Add(() =>
            {
                // a goal with no shot before it still needs the ball in the net
                if (!flying && PitchSpec.Goal(right).Contains(Ball.Pos))
                    return;
                Kick(Find(e.PlayerId), InFront(right, 0f, PitchSpec.MidY));
                Fly(InNet(right), ShotSpeed, 6f, -1, KickContact);
            }, 0f, 5f, () => !flying, () => { if (flying) Land(); });
            Celebrate(e, side, e.PlayerId);
        }

        private void OwnGoal(MatchEvent e)
        {
            // ClubId is the side that put it into its own net
            int loser = SideOfClub(e.ClubId);
            int side = 1 - loser;
            bool right = AttacksRight(side);
            int victim = -1, crosser = -1;
            Vector2 spot = default, flank = default;
            Turnover(side);
            Do(() =>
            {
                victim = Find(e.PlayerId);
                spot = InFront(right, Range(28f, 55f), PitchSpec.MidY + Range(-26f, 26f));
                flank = InFront(right, 45f, Chance(50) ? PitchSpec.Top + 70f : PitchSpec.Bottom - 70f);
                crosser = Nearest(side, flank);
                Order(crosser, flank, 2.5f);
            });
            Pass(() => crosser);
            Do(() =>
            {
                Order(victim, spot, 2f);
                CrowdBox(side, -1, crosser);
            });
            Wait(0.5f);
            Flight(() =>
            {
                Kick(carrier, spot);
                if (victim >= 0)
                    Fly(spot, PassSpeed, 20f, victim, KickContact);
            });
            Flight(() =>
            {
                Vector2 net = InNet(right);
                Kick(victim, net);
                Dive(KeeperOf(loser), new Vector2(net.x, 2f * PitchSpec.MidY - net.y));
                Fly(net, ShotSpeed * 0.65f, 4f, -1, KickContact);
            });
            Celebrate(e, side, -1);
        }

        private void Celebrate(MatchEvent e, int side, int scorerId)
        {
            // where the mates stand around the scorer, x towards the attacked goal, y into the pitch
            var ring = new[] { new Vector2(-28f, 0f), new Vector2(0f, 30f), new Vector2(-24f, 26f), new Vector2(18f, 24f) };
            var party = new List<int>(ring.Length + 1);
            Add(() =>
            {
                Cue?.Invoke(e);
                celebrating = true;
                bool right = AttacksRight(side);
                bool top = Ball.Pos.y < PitchSpec.MidY;
                // towards the corner flag, well clear of the goal mouth
                Vector2 spot = InFront(right, 75f, top ? PitchSpec.Top + 55f : PitchSpec.Bottom - 55f);
                int leader = Find(scorerId);
                if (leader < 0)
                    leader = Nearest(side, spot);
                if (leader < 0)
                    return;
                party.Add(leader);
                Order(leader, spot, 6f);
                for (int n = 0; n < ring.Length; n++)
                {
                    int mate = -1;
                    float best = float.MaxValue;
                    int first = side * PlayersPerSide;
                    for (int i = first; i < first + PlayersPerSide; i++)
                    {
                        Actor a = actors[i];
                        float d = (a.Pos - spot).sqrMagnitude;
                        if (!a.Visible || a.Keeper || a.Down || party.Contains(i) || d >= best)
                            continue;
                        best = d;
                        mate = i;
                    }
                    if (mate < 0)
                        break;
                    party.Add(mate);
                    Order(mate, spot + new Vector2(right ? ring[n].x : -ring[n].x, top ? ring[n].y : -ring[n].y), 6f);
                }
            }, 0.5f, 2.6f, () =>
            {
                for (int i = 0; i < party.Count; i++)
                    if (!Arrived(party[i], 10f))
                        return false;
                return true;
            });
            // the huddle jumps, the others raise their arms where they are
            Add(() =>
            {
                // the huddle first; whoever would jump on top of another just stands
                var jumping = new List<Vector2>(PlayersPerSide);
                int first = side * PlayersPerSide;
                for (int n = 0; n < party.Count + PlayersPerSide; n++)
                {
                    int i = n < party.Count ? party[n] : first + n - party.Count;
                    Actor a = actors[i];
                    if (!a.Visible || a.Keeper || a.Down || jumping.Exists(p => (p - a.Pos).sqrMagnitude < 14f * 14f))
                        continue;
                    jumping.Add(a.Pos);
                    Pose(i, "celebrate", 1.4f);
                }
            }, 1.5f, 1.5f);
            // only then the ball goes back to the centre and everyone walks to the restart
            int kicking = 1 - side;
            Add(() =>
            {
                celebrating = false;
                restarting = true;
                kickingSide = kicking;
                Send(new Vector2(PitchSpec.MidX, PitchSpec.MidY));
                for (int i = 0; i < RefereeIndex; i++)
                    Release(i);
            }, 1.2f, 3.5f, () => !flying && AllBack(), () =>
            {
                if (flying)
                    Land();
                restarting = false;
                int striker = Forward(kicking);
                if (striker >= 0)
                    Take(striker);
            });
            Pass(() => PassOption(kicking));
        }

        private bool AllBack()
        {
            for (int i = 0; i < RefereeIndex; i++)
                if (actors[i].Visible && (actors[i].Pos - targets[i]).sqrMagnitude > 30f * 30f)
                    return false;
            return true;
        }

        private void Save(IReadOnlyList<MatchEvent> events, int i)
        {
            MatchEvent e = events[i];
            int side = SideOfClub(e.ClubId);
            bool right = AttacksRight(1 - side);
            bool parried = Next(events, i, MatchEventKind.Corner) >= 0;
            int keeper = -1;
            Add(() =>
            {
                Cue?.Invoke(e);
                keeper = Find(e.PlayerId);
                if (keeper < 0)
                    keeper = KeeperOf(side);
                if (keeper < 0)
                    return;
                if (parried)
                {
                    // palmed round the post
                    Fly(new Vector2(PitchSpec.GoalLine(right) + (right ? 16f : -16f),
                        PitchSpec.MidY + (Ball.Pos.y < PitchSpec.MidY ? -1f : 1f) * Range(60f, 130f)), PassSpeed, 20f, -1, 0f);
                }
                else
                {
                    Take(keeper);
                }
            }, 0.9f, 2f, () => !flying);
            if (parried)
                return;
            // held, then thrown out to start again
            Wait(0.5f);
            Pass(() => carrier >= 0 ? Nearest(side, At(side, 0.3f, Range(0.15f, 0.85f))) : -1, 18f, PassSpeed * 0.8f);
        }

        // ---- set pieces ----

        // Attackers flood the box, each picked up by a defender on the goal side.
        private void CrowdBox(int side, int except, int except2)
        {
            bool right = AttacksRight(side);
            int defenders = 0;
            int first = side * PlayersPerSide;
            int n = 0;
            for (int i = first; i < first + PlayersPerSide && n < 4; i++)
            {
                Actor a = actors[i];
                if (!a.Visible || a.Keeper || i == except || i == except2 || (a.Row < 3 && a.Position != Position.Zag))
                    continue;
                Vector2 spot = InFront(right, Range(40f, 125f), PitchSpec.MidY - 75f + n * 45f + Range(-14f, 14f));
                Order(i, spot, 2.4f);
                int marker = -1;
                float best = float.MaxValue;
                int rivals = (1 - side) * PlayersPerSide;
                for (int r = rivals; r < rivals + PlayersPerSide; r++)
                {
                    if (!actors[r].Visible || actors[r].Keeper || (defenders & (1 << (r - rivals))) != 0)
                        continue;
                    float d = (actors[r].Pos - spot).sqrMagnitude;
                    if (d < best)
                    {
                        best = d;
                        marker = r;
                    }
                }
                if (marker >= 0)
                {
                    defenders |= 1 << (marker - rivals);
                    Order(marker, spot + Forwards(side) * 12f + new Vector2(0f, Range(-8f, 8f)), 2.4f);
                }
                n++;
            }
        }

        private void Corner(MatchEvent e)
        {
            int side = SideOfClub(e.ClubId);
            bool right = AttacksRight(side);
            Vector2 flag = default, box = default;
            int taker = -1;
            int defence = random.Next(100);
            Add(() =>
            {
                bool top = Ball.Pos.y < PitchSpec.MidY;
                flag = new Vector2(PitchSpec.GoalLine(right) + (right ? -5f : 5f), top ? PitchSpec.Top + 7f : PitchSpec.Bottom - 4f);
                taker = Find(e.PlayerId);
                if (taker < 0)
                    taker = Nearest(side, flag);
                Send(flag);
                Order(taker, flag - Forwards(side) * -2f, 4f);
                CrowdBox(side, taker, -1);
                Cue?.Invoke(e);
            }, 0.7f, 3f, () => !flying && Arrived(taker), () =>
            {
                if (flying)
                    Land();
            });
            Flight(() =>
            {
                Take(taker);
                box = InFront(right, Range(45f, 95f), PitchSpec.MidY + Range(-55f, 55f));
                Release(taker);
                Kick(taker, box);
                Fly(box, PassSpeed, 55f, -1, KickContact);
            });
            // first to the cross: cleared upfield, or flicked behind by an attacker
            bool cleared = defence < 75;
            Add(() =>
            {
                int winner = Nearest(cleared ? 1 - side : side, Ball.Pos);
                if (winner < 0)
                    return;
                Pose(winner, "header", 0.45f, (Ball.Pos - actors[winner].Pos) * 2f);
                Vector2 away;
                int to = -1;
                if (cleared)
                {
                    away = At(1 - side, Range(0.28f, 0.45f), Range(0.15f, 0.85f));
                    to = Nearest(1 - side, away, winner);
                }
                else
                {
                    away = new Vector2(PitchSpec.GoalLine(right) + Forwards(side).x * 14f,
                        PitchSpec.MidY + (Ball.Pos.y < PitchSpec.MidY ? -1f : 1f) * Range(45f, 110f));
                }
                Fly(away, PassSpeed, 34f, to, HeaderContact * 0.5f);
            }, 0.2f, 4f, () => !flying, () => { if (flying) Land(); });
            if (!cleared)
            {
                Wait(0.5f);
                GoalKick(1 - side);
            }
        }

        private void Penalty(MatchEvent e)
        {
            int side = SideOfClub(e.ClubId);
            bool right = AttacksRight(side);
            Vector2 mark = InFront(right, PitchSpec.PenaltySpot, PitchSpec.MidY);
            int taker = -1;
            Add(() =>
            {
                Cue?.Invoke(e);
                taker = Find(e.PlayerId);
                setPieceTaker = taker;
                Fly(mark, 110f, 14f, -1, 0f);
                // everyone else waits outside the box
                for (int i = 0; i < RefereeIndex; i++)
                {
                    if (!actors[i].Visible || i == taker || actors[i].Keeper)
                        continue;
                    Order(i, InFront(right, PitchSpec.BoxDepth + Range(10f, 75f), PitchSpec.MidY + Range(-140f, 140f)), 6f);
                }
                Order(KeeperOf(1 - side), InFront(right, 5f, PitchSpec.MidY), 5f);
                Order(taker, mark - Forwards(side) * 38f, 4f);
                Order(RefereeIndex, mark + new Vector2(0f, 70f), 4f);
            }, 1.2f, 3f, () => Arrived(taker));
            Wait(0.5f);
            Add(() => Order(taker, mark - Forwards(side) * 10f, 1f, Jog), 0f, 1f, () => Arrived(taker), () => Take(taker));
        }

        private void Foul(IReadOnlyList<MatchEvent> events, int at)
        {
            MatchEvent e = events[at];
            int side = SideOfClub(e.ClubId);
            int fouled = 1 - side;
            int shotAt = Next(events, at, MatchEventKind.Shot);
            int penaltyAt = Next(events, at, MatchEventKind.PenaltyAwarded);
            bool right = AttacksRight(fouled);
            int takerId = shotAt >= 0 ? events[shotAt].PlayerId : -1;

            int fouler = -1, victim = -1;
            Turnover(fouled);
            if (penaltyAt >= 0 || shotAt >= 0)
            {
                // brought down inside the box for a penalty, within shooting range for a free kick
                Vector2 spot = default;
                Do(() =>
                {
                    spot = penaltyAt >= 0
                        ? InFront(right, Range(55f, 115f), PitchSpec.MidY + Range(-90f, 90f))
                        : InFront(right, Range(165f, 215f), PitchSpec.MidY + Range(-90f, 90f));
                    victim = carrier >= 0 && Chance(30) ? carrier : Forward(fouled);
                    Order(victim, spot, 3f);
                });
                Pass(() => victim);
                Move(() => victim, () => spot, 1.2f);
            }
            else
            {
                Dribble(0.45f);
            }
            Add(() =>
            {
                victim = carrier;
                fouler = Find(e.PlayerId);
                if (victim >= 0)
                    Order(fouler, actors[victim].Pos, 1.6f);
            }, 0f, 1.4f, () => fouler < 0 || victim < 0 || (actors[fouler].Pos - actors[victim].Pos).sqrMagnitude < 20f * 20f);
            Add(() =>
            {
                Cue?.Invoke(e);
                Vector2 lunge = fouler >= 0 && victim >= 0 ? (actors[victim].Pos - actors[fouler].Pos).normalized * 90f : Vector2.zero;
                Pose(fouler, "slide", 0.6f, lunge);
                Pose(victim, "hurt", 0.9f, lunge * 0.4f);
                Vector2 spot = Clamp(Ball.Pos);
                DropBall(spot);
                Order(RefereeIndex, Clamp(spot + new Vector2(22f, 16f)), 1.4f);
            }, 0.8f, 0.8f);

            if (shotAt >= 0 && penaltyAt < 0)
                FreeKick(fouled, takerId);
            else if (penaltyAt < 0)
                Add(() => { if (victim >= 0) Take(victim); }, 0.15f, 0.15f);
        }

        // Ball moved to shooting range, a wall in front of it, the taker runs up.
        private void FreeKick(int side, int takerId)
        {
            bool right = AttacksRight(side);
            Vector2 spot = default;
            int taker = -1;
            Add(() =>
            {
                taker = Find(takerId);
                setPieceTaker = taker;
                spot = Ball.Pos;
                Vector2 toGoal = (new Vector2(PitchSpec.GoalLine(right), PitchSpec.MidY) - spot).normalized;
                var across = new Vector2(-toGoal.y, toGoal.x);
                int a = Nearest(1 - side, spot);
                int b = Nearest(1 - side, spot, a);
                int c = Nearest(1 - side, spot, a, false, b);
                Order(a, spot + toGoal * 70f - across * 12f, 5f);
                Order(b, spot + toGoal * 70f, 5f);
                Order(c, spot + toGoal * 70f + across * 12f, 5f);
                Order(taker, spot - toGoal * 30f, 4f);
            }, 1f, 2.4f, () => Arrived(taker));
            Add(() => Order(taker, spot - Forwards(side) * 10f, 1f, Jog), 0.2f, 1f, () => Arrived(taker), () => Take(taker));
        }

        private void Tackle(MatchEvent e)
        {
            int side = SideOfClub(e.ClubId);
            int tackler = -1;
            Turnover(1 - side);
            Dribble(0.5f);
            Add(() =>
            {
                tackler = Find(e.PlayerId);
                if (carrier >= 0)
                    Order(tackler, actors[carrier].Pos, 1.3f);
            }, 0f, 1.2f, () => tackler < 0 || carrier < 0 || (actors[tackler].Pos - actors[carrier].Pos).sqrMagnitude < 24f * 24f);
            Add(() =>
            {
                Cue?.Invoke(e);
                WinBall(tackler);
            }, 0.5f, 0.5f);
        }

        private void Offside(MatchEvent e)
        {
            int side = SideOfClub(e.ClubId);
            bool right = AttacksRight(side);
            int runner = -1;
            bool inNet = false;
            Vector2 spot = default;
            Add(() =>
            {
                inNet = !flying && PitchSpec.Goal(right).Contains(Ball.Pos);
                if (inNet)
                    return;
                runner = Find(e.PlayerId);
                // one step beyond the second last defender
                float last = float.MinValue, second = float.MinValue;
                int rivals = (1 - side) * PlayersPerSide;
                for (int r = rivals; r < rivals + PlayersPerSide; r++)
                {
                    if (!actors[r].Visible)
                        continue;
                    float d = DepthOf(side, actors[r].Pos);
                    if (d > last)
                    {
                        second = last;
                        last = d;
                    }
                    else if (d > second)
                    {
                        second = d;
                    }
                }
                float lane = runner >= 0 ? LaneOf(side, actors[runner].Pos) : 0.5f;
                spot = At(side, Mathf.Clamp(second + 0.07f, 0.55f, 0.9f), lane);
                Order(runner, spot, 2f);
                if (carrier < 0 || actors[carrier].Side != side)
                {
                    int passer = Nearest(side, At(side, 0.5f, 0.5f), runner);
                    if (passer >= 0)
                        Take(passer);
                }
            }, 0f, 1.2f, () => inNet || Arrived(runner, 20f));
            Flight(() =>
            {
                if (inNet || runner < 0 || carrier == runner)
                    return;
                Kick(carrier, spot);
                Fly(spot, PassSpeed, 0f, runner, KickContact);
            });
            // flag up, free kick to the defence
            Add(() =>
            {
                Cue?.Invoke(e);
                Release(runner);
                Vector2 restart = inNet ? InFront(right, 80f, PitchSpec.MidY) : Clamp(Ball.Pos);
                if (inNet)
                    Send(restart);
                else
                    DropBall(restart);
                Order(RefereeIndex, Clamp(restart + new Vector2(0f, 24f)), 1f);
            }, 0.9f, 3f, () => !flying, () =>
            {
                if (flying)
                    Land();
            });
            Add(() =>
            {
                int taker = Nearest(1 - side, Ball.Pos, -1, inNet);
                if (taker >= 0)
                    Take(taker);
            }, 0.2f, 0.2f);
        }

        // ---- discipline, injuries, changes ----

        private void Booking(MatchEvent e, int card)
        {
            int player = -1;
            Add(() =>
            {
                player = Find(e.PlayerId);
                if (player >= 0)
                    Order(RefereeIndex, Clamp(actors[player].Pos + new Vector2(-18f, 4f)), 3f);
            }, 0f, 1.4f, () => player < 0 || Arrived(RefereeIndex));
            Add(() =>
            {
                Cue?.Invoke(e);
                Card = card;
                Pose(RefereeIndex, "idle", 1.1f);
                actors[RefereeIndex].Facing = Facing.Down;
                Order(player, player >= 0 ? actors[player].Pos : Vector2.zero, 1.1f);
            }, 1.1f, 1.1f, null, () =>
            {
                Card = 0;
                if (card == 2)
                    Leave(player);
            });
        }

        private void StaffCard(MatchEvent e)
        {
            Move(() => RefereeIndex, () => new Vector2(Bench(SideOfClub(e.ClubId)).x, PitchSpec.Bottom - 8f), 1.6f);
            Add(() => { Cue?.Invoke(e); Card = e.Detail == 0 ? 1 : 2; Pose(RefereeIndex, "idle", 1f); }, 1f, 1f, null, () => Card = 0);
        }

        private void Medical(MatchEvent e, float seconds) => Add(() =>
        {
            Cue?.Invoke(e);
            int player = Find(e.PlayerId);
            if (player < 0)
                return;
            actors[player].Rest();
            actors[player].Down = true;
            actors[player].Facing = Facing.Side;
            actors[player].SetClip("hurt");
            Order(RefereeIndex, Clamp(actors[player].Pos + new Vector2(-20f, 6f)), seconds);
            if (carrier == player)
                PassNow(Nearest(actors[player].Side, actors[player].Pos, player));
        }, seconds, seconds);

        private void GetUp(MatchEvent e) => Add(() =>
        {
            Cue?.Invoke(e);
            int player = Find(e.PlayerId);
            if (player >= 0)
                actors[player].Down = false;
        }, 0.6f, 0.6f);

        // Whoever leaves walks off as an extra figure, so the slot is free for the one coming in.
        private void Leave(int index)
        {
            if (index < 0)
                return;
            Actor from = actors[index];
            int slot = RefereeIndex + 1 + nextLeaver;
            nextLeaver = (nextLeaver + 1) % Leavers;
            Actor ghost = actors[slot];
            ghost.Rest();
            ghost.PlayerId = from.PlayerId;
            ghost.Side = from.Side;
            ghost.Keeper = from.Keeper;
            ghost.Visible = true;
            ghost.Pos = from.Pos;
            Vector2 bench = Bench(from.Side);
            Order(slot, bench, (bench - from.Pos).magnitude / Jog + 0.5f, Jog);
            from.Visible = false;
            from.Down = false;
            if (carrier == index)
            {
                carrier = -1;
                int next = Nearest(from.Side, from.Pos, index);
                if (next >= 0)
                    Fly(actors[next].Pos, PassSpeed, 0f, next, 0f);
            }
        }

        private void Substitution(MatchEvent e) => Add(() =>
        {
            Cue?.Invoke(e);
            int outgoing = Find(e.PlayerId);
            if (outgoing < 0 || e.OtherPlayerId < 0)
                return;
            Actor slot = actors[outgoing];
            Leave(outgoing);
            slot.Rest();
            slot.PlayerId = e.OtherPlayerId;
            slot.Visible = true;
            slot.Pos = Bench(slot.Side) + new Vector2(0f, -6f);
        }, 1f, 1f);

        // ---- shootout ----

        private void ShootoutKick(MatchEvent e)
        {
            int side = SideOfClub(e.ClubId);
            var outcome = (ShootoutOutcome)e.Detail;
            Vector2 mark = InFront(true, PitchSpec.PenaltySpot, PitchSpec.MidY);
            int taker = -1, keeper = -1;
            Add(() =>
            {
                taker = Find(e.PlayerId);
                keeper = Find(e.OtherPlayerId);
                if (keeper < 0)
                    keeper = KeeperOf(1 - side);
                Send(mark);
                Order(keeper, InFront(true, 5f, PitchSpec.MidY), 12f);
                Order(taker, mark - new Vector2(36f, 0f), 12f);
            }, 0.4f, 4.5f, () => !flying && Arrived(taker) && Arrived(keeper), () =>
            {
                if (flying)
                    Land();
            });
            Wait(0.5f);
            Add(() => Order(taker, mark - new Vector2(10f, 0f), 1f, Jog), 0f, 1f, () => Arrived(taker));
            Flight(() =>
            {
                Vector2 target = outcome == ShootoutOutcome.Scored ? InNet(true)
                    : outcome == ShootoutOutcome.Saved ? InFront(true, 10f, PitchSpec.MidY + Range(-30f, 30f))
                    : Wide(true);
                Release(taker);
                Kick(taker, target);
                Release(keeper);
                Dive(keeper, outcome == ShootoutOutcome.Scored ? new Vector2(target.x, 2f * PitchSpec.MidY - target.y) : target);
                Fly(target, ShotSpeed, 6f, -1, KickContact);
            });
            Add(() =>
            {
                Cue?.Invoke(e);
                if (outcome == ShootoutOutcome.Scored)
                    Pose(taker, "celebrate", 1f);
            }, 1.2f, 1.2f);
        }

        private void ShootoutEnd(MatchEvent e) => Add(() =>
        {
            Cue?.Invoke(e);
            int first = SideOfClub(e.ClubId) * PlayersPerSide;
            for (int i = first; i < first + PlayersPerSide; i++)
                Pose(i, "celebrate", 3f);
        }, 2.5f, 2.5f);
    }
}

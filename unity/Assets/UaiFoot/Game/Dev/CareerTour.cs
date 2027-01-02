#if UNITY_STANDALONE && !UNITY_EDITOR
using System.Collections;
using System.IO;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The career half of the tour: a new career, every page, a whole season through the real buttons
    /// (one match live, one quick and taken over, the rest by result), save, reload and continue.
    /// </summary>
    public sealed partial class ScreenTour
    {
        private const ulong Seed = 7;
        // 19 rounds with their decisions, and room for a sacking
        private const int MaxSteps = 200;

        private int matches;

        private void UseTemporarySaves()
        {
            string saves = // one folder per window size: the sizes may run side by side
            Path.Combine(Application.temporaryCachePath, "tour-saves-" + Screen.width + "x" + Screen.height);
            if (Directory.Exists(saves))
                Directory.Delete(saves, true);
            app.Saves = new SaveStore(saves);
            app.CareerSeed = Seed;
        }

        private IEnumerator CareerTour()
        {
            if (app.Content == null)
            {
                Debug.LogError("ScreenTour: no season data, no career tour");
                yield break;
            }
            yield return StartCareer();
            if (app.Career == null)
                yield break;
            yield return Pages();
            yield return Season();
            if (app.Career.State.Phase != CareerPhase.SeasonOver)
            {
                Debug.LogError("ScreenTour: the season did not end");
                yield break;
            }
            yield return YearEnd();
        }

        private IEnumerator StartCareer()
        {
            app.Show(new HomeView(app));
            yield return Arrive<HomeView>();
            yield return Press("new-career");
            yield return Arrive<CareerStartView>();
            yield return Shot("career-slots");
            yield return Press("slot-new-1");
            TextField name = document.rootVisualElement.Q<TextField>("coach-name");
            if (name != null)
                name.value = "Bartolomeu Assunção Neto";
            yield return Shot("career-name");
            yield return Press("name-next");
            yield return Shot("career-offers");
            yield return Press("other-club");
            yield return Shot("career-club-list");
            yield return Press("back");
            yield return PressFirst("offer");
            yield return Arrive<CareerHomeView>();
        }

        private IEnumerator Pages()
        {
            yield return Shot("career-home-entering", 0.3f);
            yield return Shot("career-home", 2f);
            yield return Press("mascot");
            yield return Shot("mascot-in-shell", 0.6f);
            yield return Press("nav-inbox");
            yield return Arrive<InboxView>();
            yield return Shot("inbox-talking", 0.6f);
            yield return Shot("inbox", 3f);

            yield return Press("nav-squad");
            yield return Arrive<SquadView>();
            yield return Shot("squad");
            LineupChoice lineup = app.Career.State.Lineup;
            yield return Press("pitch-" + lineup.Starters[5].PlayerId);
            yield return Press("bench-" + OutfieldOnBench(lineup));
            yield return Shot("squad-swapped", 0.5f);
            yield return Press("formation-4-4-2");
            yield return Press("confirm");
            yield return Shot("squad-confirmed");

            // a starter who cannot play: the warning and the one-tap swap
            PlayerState starter = app.Career.Player(app.Career.State.Lineup.Starters[4].PlayerId);
            starter.Suspended = 1;
            app.Show(new SquadView(app));
            yield return Arrive<SquadView>();
            yield return Shot("squad-suspended");
            yield return Press("suggest");
            yield return Shot("squad-suggested", 0.5f);
            yield return Press("confirm");
            starter.Suspended = 0;

            yield return Press("nav-league");
            yield return Arrive<LeagueView>();
            yield return Shot("league-table-before");
            yield return Press("tab-1");
            yield return Shot("league-rounds");
            yield return Press("tab-2");
            yield return Shot("league-scorers-before");
            yield return Press("nav-home");
            yield return Arrive<CareerHomeView>();

            yield return Press("advance-day");
            yield return Shot("day-strip", 0.1f);
            yield return DaysDone();
        }

        private int OutfieldOnBench(LineupChoice lineup)
        {
            foreach (int id in lineup.Bench)
            {
                if (app.Data.GetPlayer(id).NaturalPosition != Core.Position.Gol && app.Career.IsAvailable(id))
                    return id;
            }
            return lineup.Bench[0];
        }

        private IEnumerator Season()
        {
            bool reduced = Settings.ReducedMotion, answered = false;
            for (int step = 0; step < MaxSteps && app.Career.State.Phase != CareerPhase.SeasonOver; step++)
            {
                yield return Arrive<ScreenView>();
                if (app.Current is OffersView)
                {
                    yield return Shot("sacked");
                    if (app.Career.Offers.Count == 0)
                        break;
                    yield return PressFirst("offer");
                    yield return Arrive<CareerHomeView>();
                }
                else if (app.Current is SeasonEndView)
                {
                    break;
                }
                else if (app.Career.OpenDecisions.Count > 0)
                {
                    yield return Answer(!answered);
                    answered = true;
                }
                else if (Visible("fix-lineup") != null)
                {
                    yield return Press("fix-lineup");
                    yield return Arrive<SquadView>();
                    yield return Press("best");
                    yield return Press("confirm");
                    yield return Press("nav-home");
                    yield return Arrive<CareerHomeView>();
                }
                else if (Visible("match-quick") != null)
                {
                    matches++;
                    yield return Match();
                }
                else
                {
                    yield return Press("advance-match");
                    yield return DaysDone();
                }
            }
            Settings.ReducedMotion = reduced;
            app.ApplyMotionSetting();
        }

        private IEnumerator DaysDone()
        {
            yield return null;
            for (float t = 0f; t < StepTimeout && app.Current is CareerHomeView home && home.Advancing; t += Time.unscaledDeltaTime)
                yield return null;
            yield return null;
        }

        // the default option of the first open decision
        private IEnumerator Answer(bool photograph)
        {
            InboxItem item = app.Career.OpenDecisions[0];
            int option = app.Career.Describe(item).Default;
            yield return Press("nav-inbox");
            yield return Arrive<InboxView>();
            yield return Press("item-" + item.Id);
            if (photograph)
                yield return Shot("inbox-decision", 3f);
            yield return Press("option-" + Mathf.Max(0, option));
            if (photograph)
                yield return Shot("inbox-answer", 3f);
            yield return Press("nav-home");
            yield return Arrive<CareerHomeView>();
        }

        private IEnumerator Match()
        {
            if (matches == 1)
            {
                yield return Shot("match-day", 1.5f);
                yield return Press("match-live");
                yield return Arrive<PreMatchView>();
                yield return Shot("career-tunnel", 1f);
                yield return Shot("career-pre-match", 3f);
                yield return Press("start");
                yield return Arrive<MatchScreen>();
                yield return Shot("career-match", 3f);
                yield return Press("skip");
            }
            else
            {
                yield return Press("match-quick");
                yield return Arrive<QuickMatchView>();
                if (matches == 2)
                {
                    yield return Shot("quick-match", 4f);
                    // a hurt player stops the game before half time does
                    for (float t = 0f; t < HalfTimeout && Visible("talk-0") == null; t += Time.unscaledDeltaTime)
                    {
                        if (Visible("take-over-hurt") != null)
                            yield return Press("resume");
                        yield return null;
                    }
                    yield return Shot("quick-half-time", 0.5f);
                    yield return Press("resume");
                    yield return Press("take-over");
                    yield return Arrive<MatchScreen>();
                    yield return Shot("taken-over", 2f);
                    yield return Press("skip");
                }
                else
                {
                    yield return Press("result");
                }
            }
            yield return Arrive<FullTimeView>();
            for (float t = 0f; t < StepTimeout && !(Visible("career-continue")?.enabledSelf ?? false); t += Time.unscaledDeltaTime)
                yield return null;
            if (matches <= 2)
            {
                yield return Shot("round-results-arriving", 0.4f);
                yield return Shot("round-results", 3f);
            }
            yield return Press("career-continue");
            yield return ScreenGone<FullTimeView>();

            if (matches == 3)
                yield return SaveAndContinue();
            if (matches == 2)
            {
                // the rest of the season goes by without the animations, to keep the tour short
                Settings.ReducedMotion = true;
                app.ApplyMotionSetting();
            }
            if (matches == 12 && app.Current is CareerHomeView)
                yield return LateSeason();
        }

        private IEnumerator LateSeason()
        {
            yield return Shot("career-home-late", 1f);
            yield return Press("nav-league");
            yield return Arrive<LeagueView>();
            yield return Shot("league-table", 1f);
            yield return Press("tab-2");
            yield return Shot("league-scorers", 0.5f);
            yield return Press("nav-inbox");
            yield return Arrive<InboxView>();
            yield return Shot("inbox-full", 0.5f);
            yield return Press("nav-home");
            yield return Arrive<CareerHomeView>();
        }

        // out to the title screen and back in from the file
        private IEnumerator SaveAndContinue()
        {
            if (!(app.Current is CareerHomeView))
                yield break;
            CareerState before = app.Career.State;
            int date = before.Date, club = before.ClubId, board = before.Board;
            yield return Press("nav-exit");
            yield return Arrive<HomeView>();
            yield return Shot("home-continue", 1f);
            yield return Press("continue");
            yield return Arrive<CareerHomeView>();
            if (app.Career == null || app.Career.State.Date != date || app.Career.State.ClubId != club || app.Career.State.Board != board)
                Debug.LogError("ScreenTour: the career did not continue where it was saved");
            yield return Shot("continued", 1f);
        }

        private IEnumerator YearEnd()
        {
            yield return Arrive<SeasonEndView>();
            yield return Shot("season-end", 1.5f);
            yield return Press("next");
            yield return Shot("season-tables", 1f);
            yield return Press("next");
            yield return Shot("season-prizes", 1.5f);
            yield return Press("next");
            yield return Shot("season-board", 1f);

            // the champion's party, whatever the season gave
            SeasonRecord record = app.Career.State.History[app.Career.State.History.Count - 1];
            bool champion = record.Champion;
            record.Champion = true;
            app.Show(new SeasonEndView(app));
            yield return Arrive<SeasonEndView>();
            yield return Shot("champion", 1.5f);
            record.Champion = champion;
            app.Show(new SeasonEndView(app));
            yield return Arrive<SeasonEndView>();

            for (int i = 0; i < 4 && app.Current is SeasonEndView; i++)
            {
                yield return Press("next");
                yield return Arrive<ScreenView>();
            }
            if (app.Current is OffersView)
            {
                yield return Shot("offers-year-end", 1f);
                yield return Press(Visible("stay") != null ? "stay" : "offer-" + app.Career.Offers[0].ClubId);
            }
            yield return Arrive<CareerHomeView>();
            yield return Shot("new-season", 1.5f);
            yield return Sacked();
            yield return Press("nav-exit");
            yield return Arrive<HomeView>();
        }

        // a sacking prepared by hand, then undone
        private IEnumerator Sacked()
        {
            CareerState state = app.Career.State;
            CareerPhase phase = state.Phase;
            int[] offers = state.OfferClubIds;
            state.Phase = CareerPhase.Unemployed;
            int[] bottom = state.Divisions[state.Divisions.Length - 1].ClubIds;
            state.OfferClubIds = new[] { bottom[0], bottom[1], bottom[2] };
            app.Show(new OffersView(app));
            yield return Arrive<OffersView>();
            yield return Shot("offers", 1.5f);
            state.Phase = phase;
            state.OfferClubIds = offers;
            app.ShowCareer();
            yield return Arrive<CareerHomeView>();
        }

        private IEnumerator Arrive<T>() where T : ScreenView
        {
            // a press takes a frame to raise the curtain
            yield return null;
            for (float t = 0f; t < StepTimeout && (app.Changing || !(app.Current is T)); t += Time.unscaledDeltaTime)
                yield return null;
            yield return WaitForView<T>();
        }

        private IEnumerator ScreenGone<T>() where T : ScreenView
        {
            for (float t = 0f; t < StepTimeout && (app.Current is T || app.Changing); t += Time.unscaledDeltaTime)
                yield return null;
        }
    }
}
#endif

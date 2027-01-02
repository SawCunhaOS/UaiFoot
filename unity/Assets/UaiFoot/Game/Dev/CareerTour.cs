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
        private const int MaxSteps = 300;

        private int matches;
        // the cup pictures already taken: each is wanted once
        private readonly System.Collections.Generic.HashSet<string> cupShots = new System.Collections.Generic.HashSet<string>();

        private void UseTemporarySaves()
        {
            string saves = // one folder per window size: the sizes may run side by side
            Path.Combine(Application.temporaryCachePath, "tour-saves-" + Screen.width + "x" + Screen.height);
            if (Directory.Exists(saves))
                Directory.Delete(saves, true);
            app.Saves = new SaveStore(saves);
            // a file that does not open, for the card that says so
            Directory.CreateDirectory(saves);
            File.WriteAllText(Path.Combine(saves, "slot3.sav"), "not a save");
            app.CareerSeed = Seed;
            Settings.Newspaper = 0;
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
            foreach (string name in new[] { "cup-draw", "cup-list", "cup-bracket", "cup-night", "cup-through", "cup-out" })
                if (!cupShots.Contains(name))
                    Debug.Log("ScreenTour: this season gave no picture of " + name);
        }

        private IEnumerator StartCareer()
        {
            app.Show(new HomeView(app));
            yield return Arrive<HomeView>();
            yield return Press("new-career");
            yield return Arrive<CareerStartView>();
            yield return Shot("career-slots");
            yield return Press("slot-why-3");
            yield return Arrive<ErrorView>();
            yield return Shot("error-damaged-save");
            app.Pop();
            yield return Arrive<CareerStartView>();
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
            yield return Arrive<PresentationView>();
            yield return Shot("presentation-shirt", 1.5f);
            yield return Press("presentation-next");
            yield return Shot("presentation-question", 0.5f);
            yield return Press("speech-0");
            yield return Shot("presentation-answer", 0.5f);
            yield return Press("presentation-done");
            yield return Arrive<NewspaperView>();
            yield return Shot("paper-spinning", 0.3f);
            yield return Shot("paper-presentation", 3f);
            yield return Press("paper-next");
            yield return Arrive<CareerHomeView>();
        }

        // whatever story is on the way to the next page is gone through
        private IEnumerator PassStory()
        {
            yield return Arrive<ScreenView>();
            for (int i = 0; i < 20; i++)
            {
                if (app.Current is NewspaperView)
                    yield return Press("paper-next");
                else if (app.Current is RecapView)
                    yield return Press("recap-skip");
                else if (app.Current is FarewellView)
                    yield return Press("farewell-next");
                else if (app.Current is YearChangesView)
                    yield return Press("year-done");
                else if (app.Current is DrawView)
                {
                    yield return WaitFor("draw-next", StepTimeout);
                    yield return CupShot("cup-draw", 0.5f);
                    yield return Press("draw-next");
                }
                else if (app.Current is CeremonyView)
                {
                    yield return WaitFor("ceremony-next", StepTimeout);
                    yield return CupShot("cup-won", 0.5f);
                    yield return Press("ceremony-next");
                }
                else if (app.Current is PresentationView)
                    yield return Press(Visible("presentation-next") != null ? "presentation-next"
                        : Visible("speech-0") != null ? "speech-0" : "presentation-done");
                else if (app.Current is TrialView)
                {
                    // the real peneira: the first one stays
                    app.Current.Skip();
                    if (app.Career.Trial.Count > 0)
                        yield return Press("keep-" + app.Career.Trial[0].PlayerId);
                    yield return CupShot("trial-real", 0.5f);
                    yield return Press("trial-confirm");
                }
                else if (app.Current is OpeningScene)
                {
                    app.Current.Skip();
                    yield return Press("opening-next");
                }
                else
                    yield break;
                yield return Arrive<ScreenView>();
            }
        }

        private IEnumerator CupShot(string name, float delay)
        {
            if (cupShots.Add(name))
                yield return Shot(name, delay);
        }

        // the national cup's page once as a long list and once as a bracket
        private IEnumerator CupPages()
        {
            CupState cup = app.Career.FindCup(Cup.National);
            if (cup == null || cup.Phase == 0 || !(app.Current is CareerHomeView))
                yield break;
            string name = (64 >> cup.Phase) > 8 ? "cup-list" : "cup-bracket";
            if (cupShots.Contains(name))
                yield break;
            yield return Press("nav-league");
            yield return Arrive<LeagueView>();
            yield return Press("cup-tab-national");
            yield return Arrive<CupView>();
            yield return CupShot(name, 1.5f);
            yield return Press("nav-home");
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
            // a lineup that did not save would leave its question over every page after this one
            if (app.Career.CheckLineup(app.Career.State.Lineup).Ok == false)
                Debug.LogError("ScreenTour: the suggested lineup was not confirmed");

            yield return Press("tab-approach");
            yield return Arrive<ApproachView>();
            yield return Shot("approach");
            // one way that beats their main one and one that loses to it
            Approach theirs = app.Career.Scout(NextOpponent()).Main;
            yield return Press("approach-" + (int)Approaches.LosesTo(theirs)[0]);
            yield return Shot("approach-won", 0.5f);
            yield return Press("approach-" + (int)Approaches.Beats(theirs)[0]);
            yield return Shot("approach-lost", 0.5f);
            yield return Press("tab-locker");
            yield return Press("confirm-yes");
            yield return Arrive<LockerRoomView>();
            yield return Shot("locker-room", 1.5f);
            yield return PressFirst("locker-man");
            yield return Shot("player-card", 0.5f);
            yield return Press("card-close");
            yield return Press("tab-team");
            yield return Arrive<SquadView>();

            yield return Press("nav-league");
            if (Visible("confirm-yes") != null)
            {
                Debug.LogError("ScreenTour: the squad page had unsaved changes");
                yield return Press("confirm-yes");
            }
            yield return Arrive<LeagueView>();
            yield return Shot("league-table-before");
            yield return Press("tab-1");
            yield return Shot("league-rounds");
            yield return Press("tab-2");
            yield return Shot("league-scorers-before");
            yield return Press("cup-tab-state");
            yield return Arrive<CupView>();
            yield return Shot("state-cup", 1.5f);
            yield return Press("cup-tab-national");
            yield return Arrive<CupView>();
            yield return Shot("cup-empty", 1f);
            yield return Press("nav-home");
            yield return Arrive<CareerHomeView>();

            yield return Press("advance-day");
            yield return Shot("day-strip", 0.1f);
            yield return DaysDone();
            yield return Tip();
            if (MarketUi.Ready)
                yield return Market();
            if (ClubView.Exists(app))
                yield return ClubPages();
        }

        // E06: the club empty, with work going on and full, its windows and scenes, written by hand and undone
        private IEnumerator ClubPages()
        {
            CareerState state = app.Career.State;
            ClubBook book = app.Career.Book;
            bool added = book == null;
            if (added)
                state.Books.Add(book = new ClubBook { ClubId = state.ClubId, Levels = new int[5] });
            int[] levels = book.Levels;
            int building = book.Building, left = book.RoundsLeft, owed = book.Owed;
            var plaques = new System.Collections.Generic.List<Plaque>(book.Plaques);
            var house = new System.Collections.Generic.List<Youngster>(state.House);
            var offers = new System.Collections.Generic.List<SponsorDeal>(state.SponsorOffers);
            SponsorDeal sponsor = state.Sponsor;

            book.Levels = new int[5];
            book.Building = 0;
            book.Plaques.Clear();
            state.House.Clear();
            state.SponsorOffers.Clear();
            state.Sponsor = null;
            yield return ClubPage("club-empty");

            for (int i = 0; i < 3; i++)
                state.SponsorOffers.Add(new SponsorDeal { Brand = i, PerRound = 4000 + 2000 * i, LastYear = state.Year });
            yield return ClubPage(null);
            yield return Press("club-offers");
            yield return Shot("sponsor", 0.5f);
            yield return Press("sponsor-later");

            book.Building = (int)Work.Stands + 1;
            book.RoundsLeft = 2;
            book.Owed = 20000;
            yield return ClubPage("club-work");

            book.Building = 0;
            book.Levels = new[] { 3, 3, 3, 3, 3 };
            foreach (Work work in new[] { Work.Stands, Work.Pitch, Work.Lockers })
                book.Plaques.Add(new Plaque { Work = work, Level = 3, Year = state.Year });
            state.Sponsor = state.SponsorOffers[2];
            state.SponsorOffers.Clear();
            var kids = TourKids(app.Content.ClubRules.HouseMax);
            state.House.AddRange(kids);
            yield return ClubPage("club-full");
            yield return Press("club-plaques");
            yield return Shot("plaques", 0.5f);
            yield return Press("plaque-close");

            app.Show(new OpeningScene(app, Work.Stands, app.ShowCareer));
            yield return Arrive<OpeningScene>();
            yield return Shot("opening", 4.5f);

            state.House.Clear();
            var trial = TourKids(app.Content.ClubRules.TrialKids);
            app.Show(new TrialView(app, app.ShowCareer, trial));
            yield return Arrive<TrialView>();
            yield return Shot("trial-entering", 1.2f);
            app.Current.Skip();
            yield return Shot("trial", 0.5f);
            state.House.AddRange(kids);
            app.Show(new TrialView(app, app.ShowCareer, trial));
            yield return Arrive<TrialView>();
            app.Current.Skip();
            yield return Press("keep-" + trial[0].PlayerId);
            yield return Shot("trial-full", 0.5f);

            book.Levels = levels;
            book.Building = building;
            book.RoundsLeft = left;
            book.Owed = owed;
            book.Plaques.Clear();
            book.Plaques.AddRange(plaques);
            if (added)
                state.Books.Remove(book);
            state.House.Clear();
            state.House.AddRange(house);
            state.SponsorOffers.Clear();
            state.SponsorOffers.AddRange(offers);
            state.Sponsor = sponsor;

            app.Show(new CareerHomeView(app));
            yield return Arrive<CareerHomeView>();
            DebutBanner.Show(app, app.Current.Root, state.Lineup.Starters[9].PlayerId);
            yield return Shot("debut", 0.4f);
        }

        private IEnumerator ClubPage(string shot)
        {
            app.Show(new ClubView(app));
            yield return Arrive<ClubView>();
            if (shot != null)
                yield return Shot(shot, 1.5f);
        }

        // kids borrow the players of the bench, as the real ones borrow an id of the data
        private System.Collections.Generic.List<Youngster> TourKids(int count)
        {
            var kids = new System.Collections.Generic.List<Youngster>();
            var bench = app.Career.State.Lineup.Bench;
            string[] names = { "Juninho Tampinha", "Lucas Canhoto", "Biel da Várzea", "Marquinhos Paçoca", "Rafa Trovão", "Duda Sete" };
            for (int i = 0; i < count && i < bench.Length; i++)
                kids.Add(new Youngster
                {
                    PlayerId = bench[i], Name = names[i % names.Length], BornYear = app.Career.State.Year - 16 - i % 3, Hint = i % 3,
                });
            return kids;
        }

        // the clubs that bid are of a division; a cup opponent may not be
        private int NextLeagueOpponent()
        {
            foreach (Fixture next in app.Career.NextFixtures(int.MaxValue))
                if (next.Cup == Cup.None)
                    return next.Home == app.Career.State.ClubId ? next.Away : next.Home;
            return NextOpponent();
        }

        private int NextOpponent()
        {
            Fixture next = app.Career.NextFixtures(1)[0];
            return next.Home == app.Career.State.ClubId ? next.Away : next.Home;
        }

        private IEnumerator Market()
        {
            yield return Press("nav-market");
            yield return Arrive<MarketView>();
            yield return Shot(app.Career.Search(new MarketFilter()).Count > 0 ? "market" : "market-empty", 1f);
            yield return Press("market-tab-deals");
            yield return Arrive<MarketView>();
            yield return Shot("market-deals", 1f);
            yield return Press("market-tab-contracts");
            yield return Arrive<ContractsView>();
            yield return Shot("contracts", 1f);
            yield return MarketWindows();
        }

        private IEnumerator Tip()
        {
            PlayerPrefs.DeleteKey("tipsSeen");
            TipsLayer.Enabled = true;
            app.TipsInTour = true;
            app.Show(new CareerHomeView(app));
            yield return Arrive<CareerHomeView>();
            yield return Shot("tip", 2f);
            // turned off for a frame, the bubble goes away
            TipsLayer.Enabled = false;
            yield return null;
            TipsLayer.Enabled = true;
            app.TipsInTour = false;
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
                yield return PassStory();
                if (app.Current is OffersView)
                {
                    yield return Shot("sacked");
                    if (app.Career.Offers.Count == 0)
                        break;
                    yield return PressFirst("offer");
                    yield return PassStory();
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
                else if (app.Current is CareerHomeView && NationalPageWanted())
                {
                    yield return CupPages();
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

        private bool NationalPageWanted()
        {
            CupState cup = app.Career.FindCup(Cup.National);
            return cup != null && cup.Phase > 0 && !cupShots.Contains((64 >> cup.Phase) > 8 ? "cup-list" : "cup-bracket");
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
            bool cup = app.Career.NextFixture.Cup != Cup.None;
            if (matches == 1)
            {
                yield return Shot("match-day", 1.5f);
                yield return Press("match-live");
                yield return Arrive<PreMatchView>();
                yield return Shot("career-tunnel", 1f);
                yield return Shot("career-pre-match", 3f);
                if (cup)
                    yield return CupShot("cup-night", 0.2f);
                yield return Meetings();
                yield return Press("change-approach");
                yield return Shot("prematch-approach", 0.5f);
                yield return Press("quick-approach-" + (int)app.Career.State.Lineup.Approach);
                yield return Press("start");
                yield return Arrive<MatchScreen>();
                yield return Shot("career-match", 3f);
                yield return Press("tab-way");
                yield return Shot("match-approach", 0.5f);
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
                    yield return Press("quick-approach-" + (int)Approach.LongBall);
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
            if (cup)
            {
                bool through = app.Current.Root.Q("cup-through") != null;
                yield return CupShot(through ? "cup-through" : "cup-out", 3f);
                // a season that goes out in its first tie never shows the other banner: it is put up by hand
                if (!through && !cupShots.Contains("cup-through"))
                {
                    app.Current.Root.Q("cup-out")?.parent.RemoveFromHierarchy();
                    ((FullTimeView)app.Current).ShowVerdict(new RoundReport { Through = true });
                    yield return CupShot("cup-through", 1f);
                }
            }
            if (matches <= 2)
            {
                yield return Shot("round-results-arriving", 0.4f);
                yield return Shot("round-results", 3f);
            }
            yield return Press("career-continue");
            yield return ScreenGone<FullTimeView>();
            yield return Arrive<ScreenView>();
            if (matches == 1 && app.Current is NewspaperView)
                yield return Shot("paper-round", 2.5f);
            yield return PassStory();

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
            yield return Press("nav-squad");
            yield return Arrive<SquadView>();
            yield return Press("tab-locker");
            yield return Arrive<LockerRoomView>();
            yield return Shot("locker-promises", 1.5f);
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
            yield return PassStory();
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
            // a sacked coach says goodbye first
            yield return PassStory();
            if (app.Current is OffersView)
            {
                yield return Shot("offers-year-end", 1f);
                yield return Press(Visible("stay") != null ? "stay" : "offer-" + app.Career.Offers[0].ClubId);
            }
            yield return PassStory();
            yield return Arrive<CareerHomeView>();
            yield return Shot("new-season", 1.5f);
            yield return Gallery();
            yield return CupGallery();
            yield return Ceremonies();
            yield return QuickCupTimes();
            yield return Sacked();
            yield return Condor();
            yield return Albums();
            yield return Halls();
            yield return Press("nav-exit");
            yield return Arrive<HomeView>();
        }

        private IEnumerator Gallery()
        {
            yield return Press("nav-gallery");
            yield return Arrive<GalleryView>();
            yield return Shot("gallery-coach", 1.5f);
            yield return Press("medal-first-win");
            yield return Shot("gallery-medal", 0.5f);
            yield return Press("gallery-club");
            yield return Shot("gallery-club", 1f);
            yield return Press("gallery-cuttings");
            yield return Shot("gallery-cuttings", 1f);
            int kept = app.Career.State.Clippings.Count;
            if (kept > 0)
            {
                yield return Press("cutting-" + (kept - 1));
                yield return Arrive<NewspaperView>();
                yield return Shot("gallery-cutting-open", 2f);
                yield return Press("paper-next");
                yield return Arrive<GalleryView>();
            }
            yield return Press("gallery-back");
            yield return Arrive<CareerHomeView>();
        }

        // two cups written into the save by hand, photographed on the shelves and taken out again
        private IEnumerator CupGallery()
        {
            CareerState state = app.Career.State;
            var won = new[] { Cup.National, Cup.State };
            var records = new System.Collections.Generic.List<CupRecord>();
            foreach (Cup kind in won)
                records.Add(new CupRecord
                {
                    Cup = kind, Year = app.Career.Spell?.ToYear ?? state.Year, ClubId = state.ClubId, Won = true,
                    State = app.Data.GetClub(state.ClubId).State,
                });
            state.CupHistory.AddRange(records);
            yield return Press("nav-gallery");
            yield return Arrive<GalleryView>();
            yield return Shot("gallery-cups", 1.5f);
            yield return Press("gallery-numbers");
            yield return Shot("gallery-cups-list", 1f);
            yield return Press("gallery-club");
            yield return Shot("gallery-cups-club", 1f);
            yield return Press("gallery-back");
            yield return Arrive<CareerHomeView>();
            state.CupHistory.RemoveAll(records.Contains);
        }

        // the party of each cup, whatever the season gave
        private IEnumerator Ceremonies()
        {
            foreach (Cup kind in new[] { Cup.National, Cup.State })
            {
                app.Show(new CeremonyView(app, kind, app.ShowCareer));
                yield return Arrive<CeremonyView>();
                yield return WaitFor("ceremony-next", StepTimeout);
                yield return Shot(kind == Cup.State ? "state-title" : "cup-title", 0.5f);
                yield return Press("ceremony-next");
                yield return ScreenGone<CeremonyView>();
                yield return PassStory();
                yield return Arrive<CareerHomeView>();
            }
        }

        // five quick knockout matches at their real pace, the first one with a shootout (acceptance: 3 minutes on average)
        private IEnumerator QuickCupTimes()
        {
            int home = app.Career.State.Divisions[0].ClubIds[0], away = app.Career.State.Divisions[0].ClubIds[1];
            ulong shootout = 0;
            for (ulong candidate = 1; candidate <= 2000 && shootout == 0; candidate++)
            {
                var trial = new FriendlyMatch(app.Data, home, away, candidate, 0, true);
                while (!trial.Finished)
                    trial.Step();
                if (trial.ShootoutScore != null)
                    shootout = candidate;
            }
            if (shootout == 0)
            {
                Debug.LogError("ScreenTour: no seed goes to penalties");
                yield break;
            }
            float total = 0f;
            const int count = 5;
            for (int i = 0; i < count; i++)
            {
                app.Choice.CareerMatch = null;
                app.Choice.Home = home;
                app.Choice.Away = away;
                app.Choice.UserSide = 0;
                app.Choice.Knockout = true;
                app.Choice.Seed = shootout + (ulong)i;
                var match = new FriendlyMatch(app.Data, home, away, shootout + (ulong)i, 0, true);
                app.Show(new QuickMatchView(app, match));
                yield return Arrive<QuickMatchView>();
                float start = Time.realtimeSinceStartup;
                bool shot = i > 0;
                for (float t = 0f; t < HalfTimeout && !(app.Current is FullTimeView); t += Time.unscaledDeltaTime)
                {
                    if (!shot && match.Phase == MatchPhase.PenaltyShootout)
                    {
                        shot = true;
                        yield return Shot("quick-shootout", 2f);
                    }
                    // half time and a hurt player both wait for this button
                    if (Visible("resume") != null)
                        yield return Press("resume");
                    yield return null;
                }
                if (!(app.Current is FullTimeView))
                {
                    Debug.LogError("ScreenTour: the quick cup match did not end");
                    yield break;
                }
                float seconds = Time.realtimeSinceStartup - start;
                total += seconds;
                Debug.Log($"ScreenTour: quick cup match {i + 1}: {seconds:0} s{(match.ShootoutScore == null ? "" : ", penalties")}");
            }
            Debug.Log($"ScreenTour: quick cup match average: {total / count:0} s (limit 180 s)");
            app.ShowCareer();
            yield return PassStory();
            yield return Arrive<CareerHomeView>();
        }

        // a sacking prepared by hand, then undone
        private IEnumerator Sacked()
        {
            CareerState state = app.Career.State;
            CareerPhase phase = state.Phase;
            int[] offers = state.OfferClubIds;
            bool presentation = state.PresentationDue;
            state.Phase = CareerPhase.Unemployed;
            int[] bottom = state.Divisions[state.Divisions.Length - 1].ClubIds;
            state.OfferClubIds = new[] { bottom[0], bottom[1], bottom[2] };
            state.FarewellDue = true;
            if (state.History.Count > 0 && app.Career.Spell != null)
            {
                app.Show(new FarewellView(app));
                yield return Arrive<FarewellView>();
                string[] steps = { "office", "captain", "ze", "walk", "summary", "letter" };
                for (int i = 0; i < steps.Length; i++)
                {
                    yield return Shot("farewell-" + steps[i], 2f);
                    yield return Press("farewell-next");
                }
                yield return PassStory();
            }
            state.FarewellDue = false;
            app.Show(new OffersView(app));
            yield return Arrive<OffersView>();
            yield return Shot("offers", 1.5f);
            state.Phase = phase;
            state.OfferClubIds = offers;
            state.PresentationDue = presentation;
            app.ShowCareer();
            yield return PassStory();
            yield return Arrive<CareerHomeView>();
        }

        // E07-05 and 06: the two balloons of the day, whatever this match has to tell
        private IEnumerator Meetings()
        {
            var view = (PreMatchView)app.Current;
            CareerState state = app.Career.State;
            view.Meet(new Meeting { Kind = MeetingKind.Sacked, ClubId = state.ClubId, Year = state.Year }, null);
            yield return Shot("meeting", 0.8f);
            view.Meet(null, new ExCoach
            {
                ClubId = NextOpponent(), PlayerId = state.Lineup.Bench[0], Name = "Rafa Trovão",
            });
            yield return Shot("meeting-ex-coach", 0.8f);
        }

        // the continental cup written by hand over whatever the year drew, and taken out again
        private IEnumerator Condor()
        {
            CareerState state = app.Career.State;
            var real = state.Cups.FindAll(c => c.Cup == Cup.Continental);
            state.Cups.RemoveAll(real.Contains);
            bool drawDue = state.DrawDue;

            var home = new System.Collections.Generic.List<int> { state.ClubId };
            foreach (int id in state.Divisions[0].ClubIds)
                if (id != state.ClubId && home.Count < ContinentalRules.Groups)
                    home.Add(id);
            var abroad = new System.Collections.Generic.List<int>();
            foreach (Club club in app.Career.Data.Clubs)
                if (app.Career.IsForeign(club.Id) && abroad.Count < 3 * ContinentalRules.Groups)
                    abroad.Add(club.Id);
            if (abroad.Count < 3 * ContinentalRules.Groups)
            {
                Debug.LogError("ScreenTour: not enough clubs from abroad for the continental pictures");
                state.Cups.AddRange(real);
                yield break;
            }
            var groups = new int[ContinentalRules.Groups * 4];
            for (int g = 0; g < ContinentalRules.Groups; g++)
            {
                groups[g * 4] = home[g];
                for (int i = 1; i < 4; i++)
                    groups[g * 4 + i] = abroad[g * 3 + i - 1];
            }

            var ties = new System.Collections.Generic.List<Fixture>();
            void Tie(int phase, int a, int b, bool played)
            {
                ties.Add(new Fixture
                {
                    Id = 900000 + ties.Count, Cup = Cup.Continental, Round = phase, Date = state.Date + phase, Home = a, Away = b,
                    HomeGoals = played ? 1 + ties.Count % 3 : -1, AwayGoals = played ? ties.Count % 2 : -1,
                });
            }
            int[][] pairs = { new[] { 0, 1, 2, 3 }, new[] { 2, 0, 3, 1 }, new[] { 0, 3, 1, 2 } };
            for (int round = 1; round <= pairs.Length; round++)
                for (int g = 0; g < ContinentalRules.Groups; g++)
                    for (int i = 0; i < 4; i += 2)
                        Tie(round, groups[g * 4 + pairs[round - 1][i]], groups[g * 4 + pairs[round - 1][i + 1]], round == 1);
            var cup = new CupState
            {
                Cup = Cup.Continental, State = "", Phase = 2, Groups = groups, Alive = (int[])groups.Clone(),
                Ties = ties.FindAll(f => f.Round <= 2).ToArray(),
            };
            System.Array.Sort(cup.Alive);
            state.Cups.Add(cup);

            app.Show(new DrawView(app, cup.Ties[0], app.ShowCareer));
            yield return Arrive<DrawView>();
            yield return WaitFor("draw-next", StepTimeout);
            yield return Shot("condor-draw", 0.5f);
            app.Show(new CupView(app, Cup.Continental));
            yield return Arrive<CupView>();
            yield return Shot("condor-groups", 1.5f);

            foreach (Fixture tie in ties)
            {
                tie.HomeGoals = 2;
                tie.AwayGoals = tie.Id % 2;
            }
            Tie(4, groups[0], groups[4], true);
            Tie(4, groups[8], groups[12], true);
            Tie(5, groups[0], groups[8], false);
            cup.Phase = 5;
            cup.Ties = ties.ToArray();
            cup.Alive = new[] { groups[0], groups[8] };
            System.Array.Sort(cup.Alive);
            app.Show(new CupView(app, Cup.Continental));
            yield return Arrive<CupView>();
            yield return Shot("condor-bracket", 1.5f);

            app.Show(new TripView(app, home[1], app.ShowCareer));
            yield return Arrive<TripView>();
            yield return Shot("condor-bus", 1.5f);
            app.Show(new TripView(app, abroad[0], app.ShowCareer));
            yield return Arrive<TripView>();
            yield return Shot("condor-plane", 1.5f);

            app.Show(new CeremonyView(app, Cup.Continental, app.ShowCareer));
            yield return Arrive<CeremonyView>();
            yield return WaitFor("ceremony-next", StepTimeout);
            yield return Shot("condor-title", 0.5f);

            state.Cups.Remove(cup);
            state.Cups.AddRange(real);
            state.DrawDue = drawDue;
            yield return Home();
        }

        private IEnumerator Home()
        {
            app.ShowCareer();
            yield return PassStory();
            yield return Arrive<CareerHomeView>();
        }

        // E07-01 and 07: the album with one, three and six photos, the book of the end and the locker left behind
        private IEnumerator Albums()
        {
            CareerState state = app.Career.State;
            RecapPage Page(RecapKind kind) => new RecapPage
            {
                Kind = kind, Year = state.Year, Date = state.Date, ClubId = state.ClubId, OpponentId = NextOpponent(),
                GoalsFor = 3, GoalsAgainst = 1, Goals = 17, Apps = 31, Price = 250000, Name = "Juninho Tampinha",
                Level = 1, Position = 2, Seasons = 10, Games = 380, Wins = 190, Titles = 4,
            };
            var album = new[]
            {
                Page(RecapKind.Win), Page(RecapKind.Worst), Page(RecapKind.Scorer), Page(RecapKind.Deal),
                Page(RecapKind.Newcomer), Page(RecapKind.BiaGood),
            };
            foreach (int count in new[] { 6, 3, 1 })
            {
                app.Show(new RecapView(app, app.ShowCareer, app.ShowCareer, new System.ArraySegment<RecapPage>(album, 0, count)));
                yield return Arrive<RecapView>();
                yield return Shot("recap-" + count, 1.5f);
            }

            app.Show(new RetireView(app, new[] { Page(RecapKind.First), Page(RecapKind.Numbers), Page(RecapKind.Close) }));
            yield return Arrive<RetireView>();
            yield return Shot("retire-book", 3f);
            app.Current.Skip();
            yield return Shot("retire-field", 1.5f);

            // the second slot is empty in the tour; the career stays as it was
            CareerPhase phase = state.Phase;
            state.Phase = CareerPhase.Retired;
            app.Saves.Save(2, app.Career);
            state.Phase = phase;
            app.Show(new CareerStartView(app));
            yield return Arrive<CareerStartView>();
            yield return Shot("locker-retired", 1f);
            app.Saves.Delete(2);
            yield return Home();
        }

        // E07-02 and 03: the records of 1, 10 and 30 years and the wall with 0, 1, 7 and 11 frames
        private IEnumerator Halls()
        {
            CareerState state = app.Career.State;
            var history = new System.Collections.Generic.List<SeasonRecord>(state.History);
            var spells = new System.Collections.Generic.List<Spell>(state.Spells);
            var leagues = new System.Collections.Generic.List<LeagueSummary>(state.Leagues);
            var legends = new System.Collections.Generic.List<Legend>(state.Legends);
            int club = state.ClubId, rival = NextOpponent();

            foreach (int years in new[] { 1, 10, 30 })
            {
                state.History.Clear();
                state.Spells.Clear();
                state.Leagues.Clear();
                int first = state.Year - years, last = state.Year - 1;
                for (int year = first; year <= last; year++)
                {
                    state.History.Add(new SeasonRecord
                    {
                        Year = year, Level = 1, ClubId = club, Position = 1 + (last - year) % 5, Champion = year % 5 == 0,
                    });
                    state.Leagues.Add(new LeagueSummary
                    {
                        Year = year, Level = 1, ChampionId = year % 2 == 0 ? club : rival, Points = 40 + year % 7,
                        ScorerClubId = club, ScorerGoals = 15 + year % 9, ScorerName = "Juninho Tampinha",
                    });
                }
                state.Spells.Add(new Spell
                {
                    ClubId = club, FromYear = first, ToYear = last, Games = 38 * years, Wins = 19 * years, Draws = 9 * years,
                    Losses = 10 * years, BestWinRun = 9, BestUnbeaten = 17,
                    BestWin = new MatchMark { OpponentId = rival, Year = last, GoalsFor = 6 },
                    WorstLoss = new MatchMark { OpponentId = rival, Year = first, GoalsAgainst = 4 },
                    ScorerId = state.Lineup.Starters[9].PlayerId, ScorerGoals = 28, ScorerYear = last, ScorerName = "Lucas Canhoto",
                });
                app.Show(new GalleryView(app, app.Career, app.ShowCareer, GalleryTab.Records));
                yield return Arrive<GalleryView>();
                yield return Shot("records-" + years, 1f);
            }
            yield return Press("records-career");
            yield return Shot("records-career", 0.5f);
            yield return Press("records-series");
            yield return Shot("records-series", 0.5f);
            // the button that ends the career sits with the coach
            yield return Press("gallery-coach");
            yield return Shot("gallery-retire", 1f);

            string[] names =
            {
                "Juninho Tampinha", "Lucas Canhoto", "Biel da Várzea", "Marquinhos Paçoca", "Rafa Trovão", "Duda Sete",
                "Zé Carretel", "Neném Barriga", "Tonho Foguete", "Carlão Muralha", "Serginho Maravilha",
            };
            foreach (int count in new[] { 0, 1, 7, 11 })
            {
                state.Legends.Clear();
                for (int i = 0; i < count; i++)
                    state.Legends.Add(new Legend
                    {
                        PlayerId = i + 1, ClubId = club, FromYear = state.Year - 8, ToYear = state.Year - 1 - i % 3,
                        Apps = 200 - 9 * i, Goals = 60 - 5 * i, Name = names[i],
                    });
                app.Show(new GalleryView(app, app.Career, app.ShowCareer, GalleryTab.Legends));
                yield return Arrive<GalleryView>();
                yield return Shot("hall-" + count, 1f);
            }
            yield return Press("legend-0");
            yield return Shot("hall-open", 0.5f);

            state.History.Clear();
            state.History.AddRange(history);
            state.Spells.Clear();
            state.Spells.AddRange(spells);
            state.Leagues.Clear();
            state.Leagues.AddRange(leagues);
            state.Legends.Clear();
            state.Legends.AddRange(legends);
            yield return Home();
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

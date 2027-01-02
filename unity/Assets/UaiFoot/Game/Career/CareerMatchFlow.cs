using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>The career's match day.</summary>
    public static class CareerMatchFlow
    {
        /// <summary>Creates the user's match and shows it, live or quick.</summary>
        public static void Open(App app, bool live)
        {
            Career career = app.Career;
            Fixture fixture = career.NextFixture;
            if (fixture == null || fixture.Date != career.State.Date || !career.CheckLineup(career.State.Lineup).Ok)
                return;
            FriendlyMatch match = career.CreateUserMatch();
            MatchChoice choice = app.Choice;
            choice.Home = fixture.Home;
            choice.Away = fixture.Away;
            choice.UserSide = fixture.Home == career.State.ClubId ? 0 : 1;
            choice.Knockout = fixture.Cup != Cup.None && !Career.IsGroupPhase(fixture.Cup, fixture.Round);
            choice.CareerMatch = match;
            void Arrive()
            {
                if (live)
                    app.Show(new PreMatchView(app));
                else
                    app.Show(new QuickMatchView(app, match));
            }
            // only the trips of the continent are long enough to be told
            if (fixture.Cup == Cup.Continental && fixture.Away == career.State.ClubId)
                app.Show(new TripView(app, fixture.Home, Arrive));
            else
                Arrive();
        }

        /// <summary>Back to the week with the match still to play: it starts again from the kick-off.</summary>
        public static void Leave(App app)
        {
            app.Choice.CareerMatch = null;
            app.ShowCareer();
        }
    }
}

// The long career (docs/technical/career.md): the album of the year, the story, who the user meets again, the former
// players who coach and the end. T028-P1: neutral answers; P3 fills them.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        /// <summary>Empty unless Phase is SeasonOver; else 1 to 6 pages.</summary>
        public IReadOnlyList<RecapPage> Recap() => Array.Empty<RecapPage>();

        /// <summary>First to Close; at any time.</summary>
        public IReadOnlyList<RecapPage> Story() => Array.Empty<RecapPage>();

        /// <summary>Null = nothing to say.</summary>
        public Meeting MeetingFor(Fixture next) => null;

        /// <summary>Null = nobody known.</summary>
        public ExCoach CoachOf(int clubId) => null;

        public bool CanRetire => false;

        public void Retire() => throw new InvalidOperationException("The career cannot end now.");

        /// <summary>At the start of a retirement, while the file is still his.</summary>
        internal void NoteRetired(PlayerState p)
        {
        }

        /// <summary>In StartNextSeason, after the season is built.</summary>
        internal void AppointCoaches()
        {
        }
    }
}

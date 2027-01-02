// The messages that recall something of a past year (docs/technical/career.md, "Lembrança nas mensagens"): a whole
// event of its own, or a line of Bia's notebook under an ordinary decision. Without career.json none of this draws.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int LongTag = 46;
        private const uint RecallDraw = 2;
        private const string NotebookEvent = "caderno-";
        private const int LineTimesPerSeason = 2;

        // what each trigger of an event asks of the memory
        private static readonly Dictionary<string, MemoryKind> PastTriggers = new Dictionary<string, MemoryKind>
        {
            { "PastTitle", MemoryKind.Title }, { "PastCup", MemoryKind.CupTitle }, { "PastUp", MemoryKind.Promotion },
            { "PastDown", MemoryKind.Relegation }, { "PastSack", MemoryKind.Sacking },
            { "PastGiant", MemoryKind.GiantKilled }, { "PastDerby", MemoryKind.DerbyWin },
            { "PastWin", MemoryKind.BigWin }, { "PastLoss", MemoryKind.BigLoss }, { "PastSale", MemoryKind.Sold },
            { "PastKid", MemoryKind.YouthDebut }, { "PastPromise", MemoryKind.PromiseBroken },
        };

        // the draw of the day of whether this one looks back; null = it does not
        private ChaCha8Rng Recalls()
        {
            CareerRules rules = Content.CareerRules;
            if (rules == null)
            {
                return null;
            }
            int season = Math.Max(0, Math.Min(rules.RecallPercent.Length - 1, State.Year - Content.SeasonYear));
            ChaCha8Rng rng = SeedTree.Stream(State.Seed, LongTag, RecallDraw, State.Date, 0, null);
            return rng.Below(100) < rules.RecallPercent[season] ? rng : null;
        }

        // a whole event about something that happened; false when none can be told
        private bool DrawPastEvent(ChaCha8Rng rng, List<int> matchDays)
        {
            if (rng.Below(100) >= Content.CareerRules.RecallEventPercent)
            {
                return false;
            }
            var fresh = new List<(EventDef Def, List<Memory> Memories)>();
            var again = new List<(EventDef Def, List<Memory> Memories)>();
            foreach (EventDef def in Content.Events)
            {
                if (def.Notice || def.Weight <= 0 || !PastTriggers.TryGetValue(def.When, out MemoryKind kind)
                    || (def.NeedsTactics && Data.Plan == null) || (def.NeedsMarket && Market == null)
                    || State.Inbox.Exists(i => i.Chosen == Unanswered && i.EventId == def.Id))
                {
                    continue;
                }
                List<Memory> memories = Tellable(m => m.Kind == kind);
                if (memories.Count == 0)
                {
                    continue;
                }
                Seen seen = State.Seen.Find(s => s.EventId == def.Id);
                if (seen == null || seen.Date < State.SeasonStart)
                {
                    fresh.Add((def, memories));
                }
                else if (State.Date - seen.Date >= Content.Tuning.RepeatMinDays)
                {
                    again.Add((def, memories));
                }
            }
            List<(EventDef Def, List<Memory> Memories)> pool = fresh.Count > 0 ? fresh : again;
            if (pool.Count == 0)
            {
                return false;
            }
            int total = 0;
            foreach ((EventDef def, _) in pool)
            {
                total += def.Weight;
            }
            int roll = (int)rng.Below((uint)total);
            int pick = 0;
            while (roll >= pool[pick].Def.Weight)
            {
                roll -= pool[pick].Def.Weight;
                pick++;
            }
            InboxItem item = Deliver(pool[pick].Def, -1, matchDays);
            item.Past = PickMemory(rng, pool[pick].Memories);
            return true;
        }

        /// <summary>Puts a memory and a line of the notebook in the item; false when there is none to tell.</summary>
        internal bool Recall(InboxItem item, ChaCha8Rng rng)
        {
            List<Memory> memories = Tellable(m => FreshLines(m.Kind).Count > 0);
            if (memories.Count == 0)
            {
                return false;
            }
            item.Past = PickMemory(rng, memories);
            List<int> lines = FreshLines(item.Past.Kind);
            item.PastLine = lines[(int)rng.Below((uint)lines.Count)];
            // what was read this season is kept with the events seen: one entry per time
            string id = NotebookId(item.Past.Kind, item.PastLine);
            State.Seen.RemoveAll(s => s.EventId == id && s.Date < State.SeasonStart);
            State.Seen.Add(new Seen { EventId = id, Date = State.Date });
            return true;
        }

        // of a past year, with a club to name, and not told by a message still in the box
        private List<Memory> Tellable(Predicate<Memory> wanted) => State.Memories.FindAll(m =>
            m.Year < State.Year && m.ClubId >= 0 && wanted(m)
            && !State.Inbox.Exists(i => i.Past != null && SameMemory(i.Past, m)));

        private static bool SameMemory(Memory a, Memory b) =>
            a.Kind == b.Kind && a.Date == b.Date && a.ClubId == b.ClubId && a.OtherClubId == b.OtherClubId
            && a.PlayerId == b.PlayerId;

        // those of the club of today count twice
        private Memory PickMemory(ChaCha8Rng rng, List<Memory> memories)
        {
            int total = 0;
            foreach (Memory m in memories)
            {
                total += m.ClubId == State.ClubId ? 2 : 1;
            }
            int roll = (int)rng.Below((uint)total);
            foreach (Memory m in memories)
            {
                roll -= m.ClubId == State.ClubId ? 2 : 1;
                if (roll < 0)
                {
                    return m;
                }
            }
            throw new InvalidOperationException("No memory to pick.");
        }

        private static string NotebookId(MemoryKind kind, int line) =>
            NotebookEvent + kind.ToString().ToLowerInvariant() + "-" + (line + 1);

        // the lines of a kind not yet read twice this season
        private List<int> FreshLines(MemoryKind kind)
        {
            var lines = new List<int>();
            for (int line = 0; Content.FindEvent(NotebookId(kind, line)) != null; line++)
            {
                string id = NotebookId(kind, line);
                if (State.Seen.FindAll(s => s.EventId == id && s.Date >= State.SeasonStart).Count < LineTimesPerSeason)
                {
                    lines.Add(line);
                }
            }
            return lines;
        }

        private string NotebookLine(InboxItem item)
        {
            if (item.Past == null || item.PastLine < 0)
            {
                return null;
            }
            EventDef line = Content.FindEvent(NotebookId(item.Past.Kind, item.PastLine));
            return line == null ? null : Fill(line.Body, item);
        }
    }
}

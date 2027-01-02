using System;
using System.Collections.Generic;

namespace UaiFoot.Game
{
    /// <summary>
    /// The clock and the tweens of the interface. Sequences and staggers are just delays, so
    /// <see cref="Finish"/> can take any of them to its end at once. Tick allocates nothing.
    /// </summary>
    public sealed class Motion
    {
        private struct Track
        {
            public float Start, Duration;
            public Action<float> Step;
            public Action Done;
            public bool Finished;
        }

        private readonly List<Track> tracks = new List<Track>(64);
        private int generation;

        /// <summary>Movement is cut: tweens jump to their end. Waits (<see cref="After"/>) still wait.</summary>
        public bool Reduced;
        public float Time { get; private set; }
        public bool Busy => tracks.Count > 0;

        /// <summary>Calls step with 0..1 over the duration; step(0) runs now, so the start pose shows during the delay.</summary>
        public void Tween(float duration, Action<float> step, float delay = 0f, Action done = null)
        {
            if (Reduced)
            {
                step?.Invoke(1f);
                done?.Invoke();
                return;
            }
            step?.Invoke(0f);
            tracks.Add(new Track { Start = Time + delay, Duration = duration, Step = step, Done = done });
        }

        public void After(float delay, Action action) =>
            tracks.Add(new Track { Start = Time + delay, Done = action });

        public void Tick(float dt)
        {
            Time += dt;
            int count = tracks.Count;
            int started = generation;
            for (int i = 0; i < count; i++)
            {
                Track track = tracks[i];
                float elapsed = Time - track.Start;
                if (elapsed < 0f)
                    continue;
                float t = track.Duration > 0f ? Math.Min(1f, elapsed / track.Duration) : 1f;
                if (t >= 1f)
                {
                    track.Finished = true;
                    tracks[i] = track;
                }
                track.Step?.Invoke(t);
                if (t >= 1f)
                    track.Done?.Invoke();
                // a callback left the screen
                if (generation != started)
                    return;
            }
            int kept = 0;
            for (int i = 0; i < count; i++)
            {
                if (!tracks[i].Finished)
                    tracks[kept++] = tracks[i];
            }
            tracks.RemoveRange(kept, count - kept);
        }

        /// <summary>Everything pending ends now, including what those endings start.</summary>
        public void Finish()
        {
            int started = generation;
            // a loop that keeps rescheduling itself must not hang the game
            for (int pass = 0; pass < 16 && tracks.Count > 0; pass++)
            {
                Track[] pending = tracks.ToArray();
                tracks.Clear();
                foreach (Track track in pending)
                {
                    if (track.Finished)
                        continue;
                    track.Step?.Invoke(1f);
                    track.Done?.Invoke();
                    if (generation != started)
                        return;
                }
            }
        }

        /// <summary>Drops everything without calling it: the screen is gone.</summary>
        public void Clear()
        {
            tracks.Clear();
            generation++;
        }

        // ---- shapes ----

        /// <summary>Pixel steps: interface positions move 4 px at a time.</summary>
        public static float Snap(float value, float step = 4f) => (float)Math.Round(value / step, MidpointRounding.AwayFromZero) * step;

        /// <summary>A tween cut into a number of jumps.</summary>
        public static float Quantize(float t, int steps) => t >= 1f ? 1f : (float)Math.Floor(t * steps) / steps;

        public static float EaseOut(float t) => 1f - (1f - t) * (1f - t);

        /// <summary>Delay of the n-th of a staggered group.</summary>
        public static float Stagger(int index, float gap = 0.04f) => index * gap;

        public static int CountUp(int from, int to, float t) => t >= 1f ? to : from + (int)((to - from) * t);
    }
}

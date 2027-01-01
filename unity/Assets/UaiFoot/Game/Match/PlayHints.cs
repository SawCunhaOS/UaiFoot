namespace UaiFoot.Game
{
    public enum ChanceKind { Unknown, ThroughBall, Cross, Dribble, LongShot }

    /// <summary>
    /// What is known about an engine step besides its events. Whatever is left unset is made up by
    /// the director with its own randomness.
    /// </summary>
    public struct PlayHints
    {
        /// <summary>Side that had the ball in the step.</summary>
        public int? Possession;
        /// <summary>How the chance of the step was built.</summary>
        public ChanceKind Chance;
    }
}

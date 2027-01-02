using UnityEngine;

namespace UaiFoot.Game
{
    // All pitch coordinates are pixels of pitch.png, origin top-left, y down (sprite contract).
    public static class PitchSpec
    {
        public const float Width = 960f, Height = 600f;
        public const float Left = 48f, Right = 912f, Top = 60f, Bottom = 552f;
        public const float MidX = (Left + Right) / 2f, MidY = (Top + Bottom) / 2f;
        public const float GoalHalfMouth = 26f;
        public const float GoalDepth = 28f;
        public const float BoxDepth = 136f;
        public const float PenaltySpot = 90f;

        public static float GoalLine(bool rightGoal) => rightGoal ? Right : Left;

        public static Rect Goal(bool rightGoal) =>
            new Rect(rightGoal ? Right : Left - GoalDepth, MidY - GoalHalfMouth, GoalDepth, GoalHalfMouth * 2f);
    }
}

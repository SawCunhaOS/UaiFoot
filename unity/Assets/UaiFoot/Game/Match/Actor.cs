using UaiFoot.Core;
using UnityEngine;

namespace UaiFoot.Game
{
    public enum Facing { Side, Down, Up }

    public sealed class Actor
    {
        public const int Referee = -1;

        public int PlayerId = -1;
        public int Side;
        public bool Visible;
        public bool Keeper;
        public Position Position;
        public int Row = -1, Col = -1;

        public Vector2 Pos;
        public Vector2 Velocity;
        public Facing Facing;
        public bool FlipX;
        public string Clip = "idle";
        public float ClipTime;

        // A scripted order overrides the positional play until it runs out.
        internal Vector2 OrderTo;
        internal float OrderSpeed, OrderTime;
        // A run off the ball.
        internal Vector2 BurstTo;
        internal float BurstTime;
        internal float Lock;
        internal bool Down;

        internal void SetClip(string clip)
        {
            if (Clip == clip)
                return;
            Clip = clip;
            ClipTime = 0f;
        }

        internal void Rest()
        {
            Velocity = Vector2.zero;
            OrderTime = 0f;
            BurstTime = 0f;
            Lock = 0f;
            Down = false;
        }
    }

    public sealed class Ball
    {
        public Vector2 Pos;
        public float Height;
        public float Spin;
        /// <summary>The keeper's own sprite already shows it.</summary>
        public bool Hidden;
    }
}

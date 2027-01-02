using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// Ventania the tortoise, slipping out of the home scene as slowly as only it can. Pressed, it goes
    /// into the shell, and comes out again once it thinks nobody is looking.
    /// </summary>
    public sealed class Mascot : Button
    {
        private const float Speed = 6f, InShell = 3f;
        private const int Scale = Art.Pixel;

        // where it got to, kept between visits: it does not start over each time the page is opened
        private static float x = 40f;

        private readonly SeasonStrip walk, blink, hide;
        private float since = -1f, time;

        public static Mascot Create()
        {
            SeasonStrip walk = SeasonArt.Picture("mascot/ventania-walk", Scale),
                blink = SeasonArt.Picture("mascot/ventania-blink", Scale),
                hide = SeasonArt.Picture("mascot/ventania-hide", Scale);
            return walk == null || blink == null || hide == null ? null : new Mascot(walk, blink, hide);
        }

        private Mascot(SeasonStrip walk, SeasonStrip blink, SeasonStrip hide)
        {
            this.walk = walk;
            this.blink = blink;
            this.hide = hide;
            name = "mascot";
            AddToClassList("mascot");
            foreach (SeasonStrip strip in new[] { walk, blink, hide })
            {
                strip.style.position = Position.Absolute;
                Add(strip);
            }
            style.width = walk.style.width;
            style.height = walk.style.height;
            Show(walk);
            clicked += () =>
            {
                if (since < 0f)
                    since = 0f;
            };
        }

        private void Show(SeasonStrip shown)
        {
            walk.style.visibility = shown == walk ? Visibility.Visible : Visibility.Hidden;
            blink.style.visibility = shown == blink ? Visibility.Visible : Visibility.Hidden;
            hide.style.visibility = shown == hide ? Visibility.Visible : Visibility.Hidden;
        }

        public void Tick(float dt, bool still)
        {
            time += dt;
            if (since >= 0f)
            {
                since += dt;
                // in, wait, and the same frames backwards to come out
                float going = hide.Duration, left = 2f * going + InShell - since;
                Show(hide);
                hide.Play(Mathf.Clamp01(since < going ? since / going : left / going));
                if (left <= 0f)
                    since = -1f;
            }
            else if (still)
            {
                Show(walk);
                walk.Frame(0);
            }
            else if (time % 7f > 5.5f)
            {
                // it stops to look back
                Show(blink);
                blink.Loop(time);
            }
            else
            {
                Show(walk);
                walk.Loop(time);
                x += Speed * dt;
            }
            float width = parent?.resolvedStyle.width ?? 0f;
            if (width > 0f && x > width)
                x = -walk.Count * Scale * 6f;
            style.left = Motion.Snap(x);
        }
    }
}

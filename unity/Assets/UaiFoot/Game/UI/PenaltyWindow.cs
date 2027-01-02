using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// Penalties for a screen that steps the engine without a pitch: the short staging in a small
    /// window. The screen's whole part is one line, first in its Update:
    /// <c>if (PenaltyWindow.Holds(app, match, Root, dt)) return;</c>
    /// </summary>
    public sealed class PenaltyWindow : VisualElement
    {
        private readonly App app;
        private readonly FriendlyMatch match;
        private readonly Club[] clubs = new Club[2];
        private readonly Kit[] kits = new Kit[2];
        private PenaltyScene scene;
        private VisualElement top;
        private Label title;
        private int seen;

        /// <summary>Shows a penalty the last step brought; true while it is on screen and the match should wait.</summary>
        public static bool Holds(App app, FriendlyMatch match, VisualElement host, float dt)
        {
            PenaltyWindow window = host.Q<PenaltyWindow>();
            if (window == null)
                host.Add(window = new PenaltyWindow(app, match));
            return window.Tick(dt);
        }

        private PenaltyWindow(App app, FriendlyMatch match)
        {
            this.app = app;
            this.match = match;
            seen = match.Events.Count;
            clubs[0] = app.Data.GetClub(app.Choice.Home);
            clubs[1] = app.Data.GetClub(app.Choice.Away);
            KitChoice.Picked picked = KitChoice.Pick(clubs[0].Kits, clubs[1].Kits);
            kits[0] = clubs[0].Kits[picked.Home];
            kits[1] = clubs[1].Kits[picked.Away];
            AddToClassList("pk-window");
            pickingMode = PickingMode.Ignore;
            var sheet = Resources.Load<StyleSheet>("UI/PenaltyStyle");
            if (sheet != null)
                styleSheets.Add(sheet);
            // any key or a click on the window moves the kick on; leaving the screen frees the textures
            RegisterCallback<AttachToPanelEvent>(e =>
            {
                top = panel.visualTree;
                top.RegisterCallback<KeyDownEvent>(OnKey, TrickleDown.TrickleDown);
            });
            RegisterCallback<DetachFromPanelEvent>(e =>
            {
                top?.UnregisterCallback<KeyDownEvent>(OnKey, TrickleDown.TrickleDown);
                scene?.Release();
                scene = null;
            });
            RegisterCallback<PointerDownEvent>(e => scene?.Complete());
        }

        private void OnKey(KeyDownEvent e) => scene?.Complete();

        private bool Tick(float dt)
        {
            if (scene == null)
            {
                if (match.Events.Count == seen)
                    return false;
                PenaltyCall call = PenaltyCall.Find(match.Events, seen, clubs[0].Id, KeeperOf);
                seen = match.Events.Count;
                if (call == null)
                    return false;
                Open(call);
                return true;
            }
            scene.Tick(Mathf.Min(dt, 0.1f));
            if (!scene.Done)
                return true;
            PenaltyCall done = scene.Call;
            if (done != null && done.Winner >= 0)
            {
                int side = done.Winner;
                title.text = clubs[side].Name;
                scene.PlayWinner(side, match.Events, match.OnPitch(side), match.OnPitch(1 - side), match.ShootoutScore,
                    false, app.Still);
                return true;
            }
            Close();
            return false;
        }

        private void Open(PenaltyCall call)
        {
            Clear();
            scene = new PenaltyScene(app, clubs, kits, id => app.Data.GetPlayer(id).Name, app.Choice.UserSide);
            ulong seed = PenaltyScene.MatchSeed(app, clubs);
            title = Ui.Text(app.Data.GetPlayer(call.TakerId).ShirtNumber + " " + app.Data.GetPlayer(call.TakerId).Name
                + " · " + clubs[call.Side].Name, "bold t24");
            var frame = new VisualElement();
            frame.AddToClassList("pk-frame");
            scene.ShowSmall();
            frame.Add(scene.Root);
            var box = Ui.Element("panel pk-window-panel", title, frame);
            Add(box);
            scene.Play(call, PenaltyChoreography.Seed(seed, call.TakerId, call.Kick), match.Events, false, app.Still,
                PenaltyChoreography.Night(seed, call.Shootout));
        }

        private void Close()
        {
            if (scene == null)
                return;
            scene.Dispose();
            scene = null;
            Clear();
        }

        private int KeeperOf(int side)
        {
            foreach (PitchPlayer player in match.OnPitch(side))
                if (player.Position == UaiFoot.Core.Position.Gol)
                    return player.PlayerId;
            return match.OnPitch(side)[0].PlayerId;
        }
    }
}

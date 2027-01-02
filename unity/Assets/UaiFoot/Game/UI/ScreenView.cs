using System;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>One screen: a layout from Resources/UI plus its behaviour.</summary>
    public abstract class ScreenView
    {
        protected readonly App app;

        public VisualElement Root { get; }
        public virtual VisualElement FirstFocus => null;
        protected Motion Motion => app.Motion;

        protected ScreenView(App app, string layout)
        {
            this.app = app;
            var asset = Resources.Load<VisualTreeAsset>("UI/" + layout);
            if (asset == null)
                Debug.LogError("UaiFoot: missing layout Resources/UI/" + layout);
            Root = asset != null ? asset.Instantiate() : new VisualElement();
            Root.style.flexGrow = 1f;
            PixelType.WatchAll(Root);
            Ui.AdaptToTouch(Root);
            // lists only scroll up and down; a line sliding in must not bring a sideways bar
            Root.Query<ScrollView>().ForEach(view => view.horizontalScrollerVisibility = ScrollerVisibility.Hidden);
        }

        /// <summary>The screen has just been mounted: its arrival animations start here.</summary>
        public virtual void Enter() { }

        /// <summary>A key or a click: whatever is moving ends now.</summary>
        public virtual void Skip() => app.Motion.Finish();

        /// <summary>Back on top, or the window changed: show what may be stale.</summary>
        public virtual void Resume() { }

        /// <summary>A scene covers the screen: a key only ends it and presses nothing behind.</summary>
        public virtual bool Cutscene => false;

        /// <summary>The match keeps its own sounds.</summary>
        public virtual bool InMatch => false;

        /// <summary>The smallest panel height this screen holds on a phone: less of it makes everything bigger.</summary>
        public virtual int PhoneHeight => UiScale.MinHeight;

        public virtual void Update(float dt) { }

        /// <summary>True when the key was used.</summary>
        public virtual bool Key(KeyCode key) => false;

        public virtual void Dispose() { }

        protected T Get<T>(string name) where T : VisualElement => Root.Q<T>(name);

        protected Button Bind(string name, Action click)
        {
            Button button = Get<Button>(name);
            button.clicked += () =>
            {
                app.Play("clique");
                click();
            };
            return button;
        }
    }
}

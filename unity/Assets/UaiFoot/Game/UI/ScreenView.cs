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

        protected ScreenView(App app, string layout)
        {
            this.app = app;
            var asset = Resources.Load<VisualTreeAsset>("UI/" + layout);
            if (asset == null)
                Debug.LogError("UaiFoot: missing layout Resources/UI/" + layout);
            Root = asset != null ? asset.Instantiate() : new VisualElement();
            Root.style.flexGrow = 1f;
        }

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

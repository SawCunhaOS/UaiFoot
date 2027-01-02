using System.Collections.Generic;
using System.IO;
using UnityEngine;
using UnityEngine.UIElements;
using UnityEngine.Video;

namespace UaiFoot.Game
{
    /// <summary>
    /// The opening films, from StreamingAssets/Video. Anything wrong with them (no file, an error,
    /// four seconds without a picture) just leads to Home.
    /// </summary>
    public sealed class IntroView : ScreenView
    {
        private const float SkipAfter = 0.5f, FirstFrameTimeout = 4f;
        // a browser downloads the film first
        private const float WebFirstFrameTimeout = 12f;

        private readonly Queue<string> films = new Queue<string>();
        private readonly Queue<string> formats = new Queue<string>();
        private readonly Button tap;
        private readonly Label hint;
        private readonly Image screen;
        private VideoPlayer player;
        private RenderTexture picture;
        private readonly bool replay;
        private string film;
        private float elapsed;
        private bool waiting, frameSeen, failed, ended;
        // a film was seen or passed by hand: otherwise a replay says why nothing showed
        private bool played;

        public override VisualElement FirstFocus => waiting ? tap : null;

        /// <summary>The film on screen; null before the first and after the last.</summary>
        public string Film => ended ? null : film;

        /// <summary>The film has put a picture on screen.</summary>
        public bool Playing => frameSeen && !ended;

        /// <param name="askTap">Browsers only play sound after a gesture.</param>
        /// <param name="replay">Opened from a menu: return there at the end, not to a new Home.</param>
        public IntroView(App app, bool askTap, bool replay) : base(app, "Intro")
        {
            this.replay = replay;
            films.Enqueue("vinheta");
            films.Enqueue("abertura");
            screen = new Image { scaleMode = ScaleMode.ScaleToFit, pickingMode = PickingMode.Ignore };
            screen.AddToClassList("fill");
            Get<VisualElement>("film").Add(screen);
            hint = Get<Label>("hint");
            tap = Bind("tap", Begin);
            waiting = askTap;
            tap.EnableInClassList("hidden", !askTap);
            hint.AddToClassList("hidden");
            Root.RegisterCallback<PointerDownEvent>(_ => Press());
        }

        public override void Enter()
        {
            if (!waiting)
                Next();
        }

        // the films are not interface motion: a key does not "finish" them
        public override void Skip() { }

        public override bool Key(KeyCode key)
        {
            Press();
            return true;
        }

        private void Press()
        {
            if (waiting)
                Begin();
            else if (elapsed >= SkipAfter)
                SkipFilm();
        }

        /// <summary>On to the next film, or out of the opening.</summary>
        public void SkipFilm()
        {
            if (ended || waiting)
                return;
            played = true;
            Next();
        }

        private void Begin()
        {
            if (!waiting)
                return;
            waiting = false;
            tap.AddToClassList("hidden");
            Next();
        }

        private void Next()
        {
            if (films.Count == 0)
            {
                // the picture stays: it dissolves into Home
                bool shown = frameSeen;
                StopPlayer();
                Leave(shown);
                return;
            }
            Stop();
            film = films.Dequeue();
            formats.Clear();
            bool linux = Application.platform == RuntimePlatform.LinuxPlayer || Application.platform == RuntimePlatform.LinuxEditor;
            formats.Enqueue(linux ? "webm" : "mp4");
            formats.Enqueue(linux ? "mp4" : "webm");
            Open();
        }

        private void Open()
        {
            elapsed = 0f;
            frameSeen = failed = false;
            hint.AddToClassList("hidden");
            string url = null;
            while (url == null && formats.Count > 0)
            {
                // a URL in the browser, a folder everywhere else
                string path = Application.streamingAssetsPath + "/Video/" + film + "." + formats.Dequeue();
                if (Application.platform == RuntimePlatform.WebGLPlayer || File.Exists(path))
                    url = path;
            }
            if (url == null)
            {
                // this one cannot play: the next one still may
                Next();
                return;
            }

            if (picture == null)
            {
                picture = new RenderTexture(1920, 1080, 0) { filterMode = FilterMode.Point };
                picture.Create();
            }
            player = new GameObject("IntroPlayer").AddComponent<VideoPlayer>();
            player.playOnAwake = false;
            player.source = VideoSource.Url;
            player.url = url;
            player.renderMode = VideoRenderMode.RenderTexture;
            player.targetTexture = picture;
            player.audioOutputMode = VideoAudioOutputMode.Direct;
            player.isLooping = false;
            player.waitForFirstFrame = true;
            player.sendFrameReadyEvents = true;
            player.frameReady += OnFrame;
            player.prepareCompleted += OnPrepared;
            player.loopPointReached += OnEnd;
            player.errorReceived += OnError;
            player.Prepare();
        }

        private void OnPrepared(VideoPlayer source)
        {
            source.SetDirectAudioVolume(0, Settings.Volume(Settings.MaxVolume));
            source.Play();
        }

        private void OnFrame(VideoPlayer source, long frame)
        {
            frameSeen = true;
            played = true;
            screen.image = picture;
            screen.MarkDirtyRepaint();
            // only needed to know that it started
            source.sendFrameReadyEvents = false;
        }

        // the player is not destroyed from inside its own callbacks
        // only if it is still the one playing: a key in the same frame may already have moved on
        private void OnEnd(VideoPlayer source) => Root.schedule.Execute(() =>
        {
            if (player == source)
                Next();
        });

        private void OnError(VideoPlayer source, string message)
        {
            Debug.LogWarning("UaiFoot: video " + source.url + ": " + message);
            failed = true;
        }

        private void Stop()
        {
            screen.image = null;
            StopPlayer();
        }

        private void StopPlayer()
        {
            if (player != null)
            {
                player.Stop();
                Object.Destroy(player.gameObject);
                player = null;
            }
        }

        private void Leave(bool keepPicture)
        {
            if (ended)
                return;
            ended = true;
            // not from inside Enter: the app is still mounting this screen
            Root.schedule.Execute(() =>
            {
                if (replay)
                {
                    if (played)
                        app.Pop();
                    else
                        app.PopThen(ErrorView.FilmMissing(app));
                    return;
                }
                RenderTexture last = keepPicture ? picture : null;
                if (last != null)
                    picture = null;
                app.EndIntro(last);
            });
        }

        public override void Update(float dt)
        {
            if (player == null || ended)
                return;
            // a long first frame must not count as the whole wait
            elapsed += Mathf.Min(dt, 0.1f);
            if (failed)
            {
                Stop();
                Open();
            }
            else if (!frameSeen && player.isPrepared && (player.frame > 0 || player.time > 0d))
            {
                // some platforms play without ever reporting a frame
                OnFrame(player, player.frame);
            }
            else if (!frameSeen && elapsed > (Display.IsWeb ? WebFirstFrameTimeout : FirstFrameTimeout))
            {
                Next();
            }
            else if (frameSeen)
            {
                if (elapsed >= SkipAfter)
                    hint.RemoveFromClassList("hidden");
                // the picture lives in a texture: ask the panel to draw it again
                screen.MarkDirtyRepaint();
            }
        }

        public override void Dispose()
        {
            Stop();
            if (picture != null)
            {
                picture.Release();
                Object.Destroy(picture);
                picture = null;
            }
        }
    }
}

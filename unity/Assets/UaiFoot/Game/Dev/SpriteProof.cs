#if UNITY_STANDALONE && !UNITY_EDITOR
using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// Puts every frame of every clip on screen and reads the pixels back: each must be the
    /// recoloured sheet's own crop. Only a real player can tell, so the screen tour runs it.
    /// </summary>
    public static class SpriteProof
    {
        private const int Zoom = Art.Pixel, Side = SpriteActor.Cell * Zoom, Tolerance = 4, ReportLimit = 10;

        /// <param name="shot">Takes the tour's picture of the page.</param>
        public static IEnumerator Run(VisualElement root, Core.Kit kit, System.Func<string, IEnumerator> shot)
        {
            using (var stage = new ActorStage())
            {
                var frames = new List<(string Name, Facing Facing, SpriteSheet.Clip Clip, int Frame)>();
                foreach ((string name, Facing facing, SpriteSheet.Clip clip) in stage.Sheet.All())
                {
                    for (int f = 0; f < clip.Count; f++)
                        frames.Add((name, facing, clip, f));
                }
                if (frames.Count == 0)
                {
                    Debug.LogError("ScreenTour: sprite proof: the sheet has no clips");
                    yield break;
                }

                KitColors colors = ActorStage.Colors(kit, 1);
                Color32[] expected = stage.Painter.Pixels(colors);
                int width = stage.Painter.Width, height = stage.Painter.Height;
                var ground = new VisualElement();
                ground.style.position = Position.Absolute;
                ground.style.left = ground.style.top = ground.style.right = ground.style.bottom = 0f;
                ground.style.backgroundColor = Color.black;
                root.Add(ground);
                yield return null;

                int columns = Mathf.Max(1, (int)(root.resolvedStyle.width / Side));
                int rows = Mathf.Max(1, (int)(root.resolvedStyle.height / Side));
                int wrong = 0, page = 0;
                for (int first = 0; first < frames.Count; first += columns * rows)
                {
                    ground.Clear();
                    int count = Mathf.Min(columns * rows, frames.Count - first);
                    var actors = new SpriteActor[count];
                    for (int i = 0; i < count; i++)
                    {
                        actors[i] = stage.Add(ground, colors, Zoom);
                        actors[i].style.position = Position.Absolute;
                        actors[i].style.left = i % columns * Side;
                        actors[i].style.top = i / columns * Side;
                    }
                    // drawn once before the frame changes: a crop that does not repaint shows here
                    yield return new WaitForSecondsRealtime(0.3f);
                    for (int i = 0; i < count; i++)
                    {
                        var (name, facing, clip, frame) = frames[first + i];
                        actors[i].Play(name, false, facing);
                        actors[i].Show(0f, false);
                        actors[i].Show((frame + 0.5f) / clip.Fps, false);
                    }
                    yield return new WaitForSecondsRealtime(0.3f);
                    yield return new WaitForEndOfFrame();

                    Texture2D screen = ScreenCapture.CaptureScreenshotAsTexture();
                    Color32[] seen = screen.GetPixels32();
                    float scale = screen.width / root.resolvedStyle.width;
                    for (int i = 0; i < count; i++)
                    {
                        var (name, facing, clip, frame) = frames[first + i];
                        int differ = 0;
                        for (int y = 0; y < SpriteActor.Cell; y++)
                        {
                            for (int x = 0; x < SpriteActor.Cell; x++)
                            {
                                // both pixel arrays have the bottom row first
                                Color32 want = expected[(height - 1 - (clip.Row * SpriteActor.Cell + y)) * width + frame * SpriteActor.Cell + x];
                                if (want.a != 0 && want.a != 255)
                                    continue;
                                if (want.a == 0)
                                    want = new Color32(0, 0, 0, 255);
                                int sx = (int)((i % columns * Side + x * Zoom + Zoom / 2f) * scale);
                                int sy = screen.height - 1 - (int)((i / columns * Side + y * Zoom + Zoom / 2f) * scale);
                                if (KitPainter.Distance(seen[sy * screen.width + sx], want) > Tolerance)
                                    differ++;
                            }
                        }
                        if (differ > 0 && ++wrong <= ReportLimit)
                            Debug.LogError($"ScreenTour: sprite proof: {name} {facing} frame {frame}: {differ} art pixels differ");
                    }
                    Object.Destroy(screen);
                    yield return shot("sprites-" + ++page);
                }
                if (wrong > ReportLimit)
                    Debug.LogError($"ScreenTour: sprite proof: {wrong} frames differ in all");
                Debug.Log($"ScreenTour: sprite proof: {frames.Count} frames, {wrong} wrong");
                ground.RemoveFromHierarchy();
            }
        }
    }
}
#endif

using System.IO;
using UnityEditor;
using UnityEditorInternal;
using UnityEngine;

namespace SawCunha.PlaytestNotes
{
    /// <summary>Shows what was noted in this session and brings in notes from another computer.</summary>
    public class PlaytestNotesWindow : EditorWindow
    {
        Vector2 scroll;

        static string Say(string pt, string en) => Application.systemLanguage == SystemLanguage.Portuguese ? pt : en;

        [MenuItem("Tools/Playtest Notes")]
        static void Open()
        {
            GetWindow<PlaytestNotesWindow>("Playtest Notes").minSize = new Vector2(280, 160);
        }

        void OnInspectorUpdate()
        {
            Repaint();
        }

        void OnGUI()
        {
            EditorGUILayout.HelpBox(Say("Com o jogo rodando, aqui ou em um Development Build, aperte F8 e escreva o que aconteceu. Cada anotação vira uma correção em docs/.",
                "While the game runs, here or in a Development Build, press F8 and write what happened. Each note becomes a fix in docs/."), MessageType.Info);
            if (NotesInbox.Problem == "docs/STATUS.md")
                EditorGUILayout.HelpBox(Say("Não achei docs/STATUS.md. As anotações ficam guardadas até o projeto ter docs/ (skill game-maestro ou game-adopt).",
                    "docs/STATUS.md was not found. Notes are kept until the project has docs/ (skill game-maestro or game-adopt)."), MessageType.Warning);
            else if (NotesInbox.Problem.Length > 0)
                EditorGUILayout.HelpBox(NotesInbox.Problem, MessageType.Error);

            scroll = EditorGUILayout.BeginScrollView(scroll);
            GUILayout.Label(Say("Nesta sessão", "In this session"), EditorStyles.boldLabel);
            if (NotesInbox.Created.Count == 0)
                GUILayout.Label(Say("Nada ainda.", "Nothing yet."));
            foreach (string file in NotesInbox.Created)
                if (GUILayout.Button(Path.GetFileNameWithoutExtension(file), EditorStyles.linkLabel) && File.Exists(file))
                    InternalEditorUtility.OpenFileAtLineExternal(file, 1);
            EditorGUILayout.EndScrollView();

            if (GUILayout.Button(Say("Trazer de outro computador...", "Bring from another computer...")))
            {
                string folder = EditorUtility.OpenFolderPanel(Say("Pasta playtest-notes do outro computador", "playtest-notes folder of the other computer"), "", "");
                if (!string.IsNullOrEmpty(folder))
                    ShowNotification(new GUIContent(NotesInbox.Import(folder) + Say(" trazida(s)", " brought in")));
            }
            if (GUILayout.Button(Say("Abrir a pasta das anotações", "Open the notes folder")))
            {
                Directory.CreateDirectory(PlaytestOverlay.InboxFolder);
                EditorUtility.RevealInFinder(PlaytestOverlay.InboxFolder);
            }
        }
    }
}

using System;

namespace SawCunha.PlaytestNotes
{
    /// <summary>One problem written down while playing. Serialized to JSON, so fields are public and lowercase.</summary>
    [Serializable]
    public class PlaytestNote
    {
        public string text = "";
        public string severity = "medium";
        public string date = "";
        public string image = "";
        public bool fromBuild;
        public string buildGuid = "";
        public string version = "";
        public string unity = "";
        public string platform = "";
        public string device = "";
        public string graphics = "";
        public string screen = "";
        public string scenes = "";
        public string camera = "";
        public float gameTime;
        public int frame;
        public string[] errors = new string[0];
    }
}

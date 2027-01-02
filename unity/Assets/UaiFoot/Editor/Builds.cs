using UnityEditor;
using UnityEditor.Build;
using UnityEditor.Build.Reporting;

namespace UaiFoot.EditorTools
{
    /// <summary>Menu items, also callable with -executeMethod UaiFoot.EditorTools.Builds.Web and friends.</summary>
    public static class Builds
    {
        [MenuItem("UaiFoot/Build Windows")]
        public static void Windows() => Build(BuildTarget.StandaloneWindows64, "Builds/Windows/UaiFoot.exe");

        [MenuItem("UaiFoot/Build Linux")]
        public static void Linux() => Build(BuildTarget.StandaloneLinux64, "Builds/Linux/UaiFoot.x86_64");

        [MenuItem("UaiFoot/Build Web")]
        public static void Web() => Build(BuildTarget.WebGL, "Builds/Web");

        private static void Build(BuildTarget target, string output)
        {
            ProjectSetup.Apply();
            var report = BuildPipeline.BuildPlayer(new BuildPlayerOptions
            {
                scenes = new[] { ProjectSetup.ScenePath },
                locationPathName = output,
                target = target,
                options = BuildOptions.None,
            });
            // the exception makes a batch mode run exit with an error code
            if (report.summary.result != BuildResult.Succeeded)
                throw new BuildFailedException($"{target} build failed with {report.summary.totalErrors} errors.");
        }
    }
}

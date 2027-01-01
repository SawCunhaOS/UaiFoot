// Runs a match through the director and writes what is on the pitch as JSON, so the staging can be
// drawn with the real sprites without the Unity editor. Positions are pitch.png pixels.
//
// dotnet run --project FrameDump -- [--home 0] [--away 1] [--seed 1] [--from 60] [--to 75]
//   [--fps 10] [--event Goal] [--out frames.json]
// --event starts the window 6 s before the first time that event kind happens.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Text;
using UaiFoot.Core;
using UaiFoot.Game;

var options = new Dictionary<string, string>
{
    ["home"] = "0", ["away"] = "1", ["seed"] = "1", ["from"] = "20", ["to"] = "35",
    ["fps"] = "10", ["event"] = "", ["out"] = "frames.json",
};
for (int i = 0; i + 1 < args.Length; i++)
    if (args[i].StartsWith("--"))
        options[args[i].Substring(2)] = args[++i];

string Number(float v) => v.ToString("0.##", CultureInfo.InvariantCulture);
string Text(string s) => "\"" + s.Replace("\\", "\\\\").Replace("\"", "\\\"") + "\"";

var folder = new DirectoryInfo(Directory.GetCurrentDirectory());
while (folder != null && !File.Exists(Path.Combine(folder.FullName, "Assets/UaiFoot/Resources/Data/friendly.json")))
    folder = folder.Parent;
if (folder == null)
    throw new FileNotFoundException("run from inside the unity folder");
var data = FriendlyData.Parse(File.ReadAllText(Path.Combine(folder.FullName, "Assets/UaiFoot/Resources/Data/friendly.json")));

int home = data.Clubs[int.Parse(options["home"])].Id, away = data.Clubs[int.Parse(options["away"])].Id;
ulong seed = ulong.Parse(options["seed"]);
const float Step = 1f / 60f;

(MatchSession, List<(float, MatchEvent)>) NewSession(Func<float> clock)
{
    var match = new FriendlyMatch(data, home, away, seed, -1, false);
    var session = new MatchSession(data, home, away, match, -1, (int)seed);
    var cues = new List<(float, MatchEvent)>();
    session.Director.Cue += e => cues.Add((clock(), e));
    return (session, cues);
}

float from = float.Parse(options["from"], CultureInfo.InvariantCulture);
float to = float.Parse(options["to"], CultureInfo.InvariantCulture);
if (options["event"].Length > 0)
{
    var kind = Enum.Parse<MatchEventKind>(options["event"], true);
    float t = 0f;
    var (probe, found) = NewSession(() => t);
    for (; !probe.Over; t += Step)
        probe.Update(Step);
    int at = found.FindIndex(c => c.Item2.Kind == kind);
    if (at < 0)
    {
        Console.Error.WriteLine("that match has no " + kind);
        return 1;
    }
    from = Math.Max(0f, found[at].Item1 - 6f);
    to = found[at].Item1 + 3f;
}

float now = 0f;
var (game, events) = NewSession(() => now);
float every = 1f / float.Parse(options["fps"], CultureInfo.InvariantCulture);
float next = from;
var json = new StringBuilder();
Club h = data.GetClub(home), a = data.GetClub(away);
string KitJson(Club club, int side)
{
    Kit kit = club.Kits[game.Match.KitIndex(side)];
    KitColors keeper = KitPainter.Keeper(side, KitPainter.Hex(h.Kits[game.Match.KitIndex(0)].Shirt), KitPainter.Hex(a.Kits[game.Match.KitIndex(1)].Shirt));
    return $"{{\"name\":{Text(club.Name)},\"camisa\":\"{kit.Shirt}\",\"calcao\":\"{kit.Shorts}\",\"meiao\":\"{kit.Socks}\"," +
        $"\"goleiro\":\"#{keeper.Shirt.r:x2}{keeper.Shirt.g:x2}{keeper.Shirt.b:x2}\"}}";
}
json.Append($"{{\"home\":{KitJson(h, 0)},\"away\":{KitJson(a, 1)},\"frames\":[");
bool first = true;
int cursor = 0;
while (!game.Over && now <= to)
{
    game.Update(Step);
    now += Step;
    if (now < next)
        continue;
    next += every;
    MatchDirector director = game.Director;
    if (!first)
        json.Append(',');
    first = false;
    json.Append($"\n{{\"t\":{Number(now)},\"minute\":{game.Minute},\"phase\":{Text(game.Phase.ToString())},\"card\":{director.Card},");
    json.Append($"\"possession\":{director.Possession},\"carrier\":{director.Carrier},");
    json.Append($"\"ball\":{{\"x\":{Number(director.Ball.Pos.x)},\"y\":{Number(director.Ball.Pos.y)},\"h\":{Number(director.Ball.Height)}," +
        $"\"frame\":{(int)director.Ball.Spin % 4},\"hidden\":{(director.Ball.Hidden ? "true" : "false")}}},\"actors\":[");
    bool firstActor = true;
    for (int i = 0; i < director.Actors.Count; i++)
    {
        Actor actor = director.Actors[i];
        if (!actor.Visible)
            continue;
        if (!firstActor)
            json.Append(',');
        firstActor = false;
        json.Append($"{{\"i\":{i},\"side\":{actor.Side},\"id\":{actor.PlayerId},\"gk\":{(actor.Keeper ? "true" : "false")}," +
            $"\"x\":{Number(actor.Pos.x)},\"y\":{Number(actor.Pos.y)},\"clip\":\"{actor.Clip}\",\"dir\":\"{actor.Facing.ToString().ToLowerInvariant()}\"," +
            $"\"flip\":{(actor.FlipX && actor.Facing == Facing.Side ? "true" : "false")},\"time\":{Number(actor.ClipTime)}}}");
    }
    json.Append("],\"cues\":[");
    for (bool firstCue = true; cursor < events.Count; cursor++, firstCue = false)
    {
        if (!firstCue)
            json.Append(',');
        json.Append(Text(events[cursor].Item2.ToString()));
    }
    json.Append("]}");
}
json.Append("\n]}\n");
File.WriteAllText(options["out"], json.ToString());
Console.WriteLine($"{options["out"]}: seconds {Number(from)} to {Number(now)} of {h.Name} x {a.Name}");
return 0;

// Locked scale for UaiFoot, pixels on a 1920x1080 reference (edited after typo.py build).
public static class TypeScale
{
    public const float Small = 20f; // IBMPlexSans.ttf 400, line height 1.3: smallest text: tables, hints, labels (artboard 15)
    public const float Body = 24f; // IBMPlexSans.ttf 700, line height 1.3: player names, decision titles (artboard 18)
    public const float Button = 28f; // Jersey15.ttf 400, line height 1.15: buttons, score chips (artboard 21)
    public const float Heading = 36f; // Jersey15.ttf 400, line height 1.15: panel titles, club names (artboard 27)
    public const float Numbers = 48f; // Jersey10.ttf 400, line height 1.05: balance, confidence, stats; tnum on (artboard 36)
    public const float Title = 72f; // Jersey10.ttf 400, line height 1.05: screen titles, clock, score (artboard 54)
    public const float Goal = 144f; // Jersey10.ttf 400, line height 1.0: goal celebration only (artboard 108)
}

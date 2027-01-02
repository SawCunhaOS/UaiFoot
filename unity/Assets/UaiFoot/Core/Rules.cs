// From crates/rules (laws.rs, player_rules.rs, lib.rs): only what the match, tactics and ratings read.
using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core
{
    // same order as the Rust enums
    internal enum ReviewablePlay { Gol, Penalti, VermelhoDireto, SegundoAmareloErrado, IdentidadeErrada, Escanteio }

    internal enum PlayStyle { MarcacaoAlta, MarcacaoMedia, MarcacaoBaixa, ToqueCurto, BolaLonga, ContraAtaque, AtacarPeloMeio, AtacarPelasLaterais }

    internal enum Role { Padrao, Marcador, Armador, Finalizador }

    internal enum Attr
    {
        Finalizacao, Passe, Drible, Cruzamento, Desarme, Cabeceio, Velocidade, Resistencia, Forca,
        Posicionamento, Decisao, Lideranca, Temperamento, Reflexo, PosicionamentoGoleiro, SaidaDoGol
    }

    internal static class Json
    {
        public static int Int(this JToken token, string name) => (int)Need(token, name);

        public static JToken Need(this JToken token, string name) =>
            token[name] ?? throw new FormatException("Missing field: " + name);

        public static int[] Ints(this JToken array)
        {
            var list = (JArray)array;
            var result = new int[list.Count];
            for (int i = 0; i < result.Length; i++)
            {
                result[i] = (int)list[i];
            }
            return result;
        }

        public static T Name<T>(string text) where T : struct, Enum
        {
            if (Enum.TryParse(text, true, out T value))
            {
                return value;
            }
            throw new FormatException("Unknown " + typeof(T).Name + ": " + text);
        }
    }

    internal readonly struct SecondsRange
    {
        public SecondsRange(JToken t)
        {
            Min = t.Int("min");
            Max = t.Int("max");
        }

        public readonly int Min;
        public readonly int Max;
    }

    internal sealed class Laws
    {
        public int PlayersOnPitch, MinOnPitch;
        public int Substitutions, Windows, ExtraSubstitutions, ExtraWindows, FriendlySubstitutions, AgreedSubstitutions;
        public bool HalfTimeCountsWindow;
        public int RestartSeconds, KeeperSeconds, ExitSeconds, MinutesOut;
        public int ExtraTimeMinutes, ShootoutKicks;
        public bool[] Reviewable = new bool[6];
        public int ClearErrorBps;
        public SecondsRange Silent, Factual, SemiAutomatic, Monitor, Corner;

        public static Laws Parse(JToken t)
        {
            JToken subs = t.Need("substituicoes"), counts = t.Need("contagens"), tie = t.Need("desempate"), var = t.Need("var");
            var laws = new Laws
            {
                PlayersOnPitch = t.Int("jogadores_em_campo"),
                MinOnPitch = t.Int("min_jogadores_em_campo"),
                Substitutions = subs.Int("trocas_oficiais"),
                Windows = subs.Int("paradas_oficiais"),
                HalfTimeCountsWindow = (bool)subs.Need("intervalo_conta_parada"),
                ExtraSubstitutions = subs.Int("prorrogacao_trocas_extra"),
                ExtraWindows = subs.Int("prorrogacao_paradas_extra"),
                FriendlySubstitutions = subs.Int("trocas_amistoso_selecao"),
                AgreedSubstitutions = subs.Int("trocas_amistoso_selecao_com_acordo"),
                RestartSeconds = counts.Int("reposicao_s"),
                KeeperSeconds = counts.Int("goleiro_maos_s"),
                ExitSeconds = counts.Int("saida_troca_s"),
                MinutesOut = counts.Int("minutos_fora_atendimento"),
                ExtraTimeMinutes = tie.Int("prorrogacao_minutos"),
                ShootoutKicks = tie.Int("penaltis_cobrancas"),
                ClearErrorBps = var.Int("erro_claro_bps"),
                Silent = new SecondsRange(var.Need("checagem_silenciosa_s")),
                Factual = new SecondsRange(var.Need("correcao_factual_s")),
                SemiAutomatic = new SecondsRange(var.Need("semiautomatico_s")),
                Monitor = new SecondsRange(var.Need("monitor_s")),
                Corner = new SecondsRange(var.Need("escanteio_s")),
            };
            foreach (JToken play in var.Need("lances_revisaveis"))
            {
                laws.Reviewable[(int)Json.Name<ReviewablePlay>((string)play)] = true;
            }
            return laws;
        }
    }

    internal readonly struct Sectors
    {
        public const uint Neutral = 10000;

        public Sectors(uint midfield, uint attack, uint defence)
        {
            Midfield = midfield;
            Attack = attack;
            Defence = defence;
        }

        public readonly uint Midfield;
        public readonly uint Attack;
        public readonly uint Defence;

        public static Sectors One => new Sectors(Neutral, Neutral, Neutral);

        public static uint Scale(uint a, uint bps) => (uint)((ulong)a * bps / Neutral);

        public Sectors Times(Sectors w) => new Sectors(Scale(Midfield, w.Midfield), Scale(Attack, w.Attack), Scale(Defence, w.Defence));

        public static Sectors Parse(JToken t) => new Sectors((uint)t.Int("meio"), (uint)t.Int("ataque"), (uint)t.Int("defesa"));
    }

    internal readonly struct Cell : IEquatable<Cell>
    {
        public Cell(int col, int row)
        {
            Col = col;
            Row = row;
        }

        public readonly int Col;
        public readonly int Row;

        public bool Equals(Cell other) => Col == other.Col && Row == other.Row;
        public override bool Equals(object obj) => obj is Cell c && Equals(c);
        public override int GetHashCode() => Row * 31 + Col;
    }

    internal sealed class Formation
    {
        public string Id;
        public Cell[] Cells;
    }

    internal sealed class TacticRules
    {
        public Position[][] Grid;
        public readonly List<Formation> Formations = new List<Formation>();
        public readonly Dictionary<string, Dictionary<string, int>> Matchups = new Dictionary<string, Dictionary<string, int>>();
        public int BpsPerTacticsPoint, MarkingBps, ConcentrationBps, CaptainBps, RotationCondition;
        /// <summary>Indexed by the enum; null where the ruleset has no entry.</summary>
        public Sectors?[] Postures = new Sectors?[5];
        public Sectors?[] Styles = new Sectors?[8];
        public Sectors?[] Roles = new Sectors?[4];
        public Sectors GoForward, StayBack, Marker;

        /// <summary>The position of a cell; null cell = the goalkeeper; null result = off the grid.</summary>
        public Position? PositionAt(Cell? cell)
        {
            if (!cell.HasValue)
            {
                return Position.Gol;
            }
            Cell c = cell.Value;
            if (c.Row < 0 || c.Row >= Grid.Length || c.Col < 0 || c.Col >= Grid[c.Row].Length)
            {
                return null;
            }
            return Grid[c.Row][c.Col];
        }

        public static TacticRules Parse(JToken t)
        {
            var rules = new TacticRules
            {
                BpsPerTacticsPoint = t.Int("tatica_bps_por_ponto"),
                MarkingBps = t.Int("marcacao_bps"),
                ConcentrationBps = t.Int("concentracao_bps"),
                CaptainBps = t.Int("capitao_bps"),
                RotationCondition = t.Int("condicao_rodizio"),
                GoForward = Sectors.Parse(t.Need("subir_ao_ataque")),
                StayBack = Sectors.Parse(t.Need("ficar_na_defesa")),
                Marker = Sectors.Parse(t.Need("marcador")),
            };
            var grid = (JArray)t.Need("grade");
            rules.Grid = new Position[grid.Count][];
            for (int row = 0; row < grid.Count; row++)
            {
                var line = (JArray)grid[row];
                rules.Grid[row] = new Position[line.Count];
                for (int col = 0; col < line.Count; col++)
                {
                    rules.Grid[row][col] = Json.Name<Position>((string)line[col]);
                }
            }
            foreach (JToken f in t.Need("formacoes"))
            {
                var cells = (JArray)f.Need("celulas");
                var formation = new Formation { Id = (string)f.Need("id"), Cells = new Cell[cells.Count] };
                for (int i = 0; i < cells.Count; i++)
                {
                    formation.Cells[i] = new Cell(cells[i].Int("col"), cells[i].Int("row"));
                }
                rules.Formations.Add(formation);
            }
            foreach (JProperty from in ((JObject)t.Need("encaixes")).Properties())
            {
                var against = new Dictionary<string, int>();
                foreach (JProperty to in ((JObject)from.Value).Properties())
                {
                    against[to.Name] = (int)to.Value;
                }
                rules.Matchups[from.Name] = against;
            }
            foreach (JProperty p in ((JObject)t.Need("posturas")).Properties())
            {
                rules.Postures[(int)Json.Name<Posture>(p.Name)] = Sectors.Parse(p.Value);
            }
            foreach (JProperty p in ((JObject)t.Need("estilos")).Properties())
            {
                rules.Styles[(int)Json.Name<PlayStyle>(p.Name)] = Sectors.Parse(p.Value);
            }
            foreach (JProperty p in ((JObject)t.Need("funcoes")).Properties())
            {
                rules.Roles[(int)Json.Name<Role>(p.Name)] = Sectors.Parse(p.Value);
            }
            return rules;
        }
    }

    internal sealed class RatingTable
    {
        public int Base, ReferenceStrength, StrengthStep, AdjustmentPerStep, MinMinutes, LowConditionLimit;
        public int Goal, Assist, PenaltyWon, ShotOnTarget, Tackle, Clearance, KeyPass, Cross, FoulWon, Save;
        public int ConcededKeeper, ConcededDefender, PenaltyMissed, FoulMade, Yellow, SentOff, OwnGoal, Win, Defeat, LowCondition;
        public int Minimum, Maximum;

        public static RatingTable Parse(JToken t) => new RatingTable
        {
            Base = t.Int("base"),
            ReferenceStrength = t.Int("forca_referencia"),
            StrengthStep = t.Int("passo_forca"),
            AdjustmentPerStep = t.Int("ajuste_por_passo_forca"),
            MinMinutes = t.Int("min_minutos_avaliacao"),
            LowConditionLimit = t.Int("limiar_condicao_baixa"),
            Goal = t.Int("gol"),
            Assist = t.Int("assistencia"),
            PenaltyWon = t.Int("penalti_sofrido"),
            ShotOnTarget = t.Int("finalizacao_no_alvo"),
            Tackle = t.Int("desarme"),
            Clearance = t.Int("corte"),
            KeyPass = t.Int("passe_chave"),
            Cross = t.Int("cruzamento"),
            FoulWon = t.Int("falta_sofrida"),
            Save = t.Int("defesa_goleiro"),
            ConcededKeeper = t.Int("gol_sofrido_goleiro"),
            ConcededDefender = t.Int("gol_sofrido_defensor"),
            PenaltyMissed = t.Int("penalti_perdido"),
            FoulMade = t.Int("falta_cometida"),
            Yellow = t.Int("cartao_amarelo"),
            SentOff = t.Int("expulsao"),
            OwnGoal = t.Int("gol_contra"),
            Win = t.Int("vitoria"),
            Defeat = t.Int("derrota"),
            LowCondition = t.Int("condicao_baixa"),
            Minimum = t.Int("nota_minima"),
            Maximum = t.Int("nota_maxima"),
        };
    }

    internal sealed class PlayerRules
    {
        public int NaturalLoss, AdaptedLoss, ImprovisedLoss, EmergencyLoss;
        /// <summary>Per position, the weight of each attribute; null where the rules have none.</summary>
        public int[][] Weights = new int[12][];
        /// <summary>[natural, played] loss; -1 = pair absent.</summary>
        public int[,] Compatibility = new int[12, 12];
        public bool HasCompatibility;
        public int StreakBps, StreakCap;

        public static PlayerRules Parse(JToken t)
        {
            JToken losses = t.Need("perdas_bps"), injury = t.Need("recuperacao").Need("lesao");
            var rules = new PlayerRules
            {
                NaturalLoss = losses.Int("natural"),
                AdaptedLoss = losses.Int("adaptado"),
                ImprovisedLoss = losses.Int("improvisado"),
                EmergencyLoss = t.Int("perda_emergencia_bps"),
                StreakBps = injury.Int("acrescimo_por_jogo_bps"),
                StreakCap = injury.Int("teto_jogos"),
            };
            foreach (JProperty p in ((JObject)t.Need("pesos")).Properties())
            {
                var weights = new int[16];
                foreach (JProperty a in ((JObject)p.Value).Properties())
                {
                    weights[(int)Json.Name<Attr>(a.Name)] = (int)a.Value;
                }
                rules.Weights[(int)Json.Name<Position>(p.Name)] = weights;
            }
            for (int i = 0; i < 12; i++)
            {
                for (int j = 0; j < 12; j++)
                {
                    rules.Compatibility[i, j] = -1;
                }
            }
            foreach (JProperty from in ((JObject)t.Need("compatibilidade")).Properties())
            {
                rules.HasCompatibility = true;
                foreach (JProperty to in ((JObject)from.Value).Properties())
                {
                    rules.Compatibility[(int)Json.Name<Position>(from.Name), (int)Json.Name<Position>(to.Name)] = (int)to.Value;
                }
            }
            return rules;
        }
    }
}

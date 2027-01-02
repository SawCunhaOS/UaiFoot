using Newtonsoft.Json.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public sealed class RngTests
    {
        private static ChaCha8Rng Stream(JToken v)
        {
            int minute = (int)v["minute"];
            return SeedTree.Stream(ulong.Parse((string)v["seed"]), (int)v["tag"], (uint)v["purpose"], (int)v["days"],
                (uint)v["id"], minute < 0 ? (int?)null : minute);
        }

        [Test]
        public void Vectors_from_the_rust_engine_are_reproduced()
        {
            JArray vectors = TestFiles.Golden("rng.json");
            Assert.That(vectors.Count, Is.GreaterThan(0));
            for (int n = 0; n < vectors.Count; n++)
            {
                JToken v = vectors[n];
                ChaCha8Rng rng = Stream(v);
                int i = 0;
                foreach (JToken word in v["words"])
                {
                    Assert.That(rng.NextU32(), Is.EqualTo((uint)word), $"vector {n}, word {i++}");
                }
                rng = Stream(v);
                rng.NextU32();
                i = 0;
                foreach (JToken value in v["longs"])
                {
                    Assert.That(rng.NextU64(), Is.EqualTo(ulong.Parse((string)value)), $"vector {n}, u64 {i++}");
                }
                rng = Stream(v);
                i = 0;
                foreach (JToken t in v["below"])
                {
                    Assert.That(rng.Below((uint)t[0]), Is.EqualTo((uint)t[1]), $"vector {n}, below {i++}");
                }
                i = 0;
                foreach (JToken t in v["ranges"])
                {
                    Assert.That(rng.RangeInclusive((int)t[0], (int)t[1]), Is.EqualTo((int)t[2]), $"vector {n}, range {i++}");
                }
                i = 0;
                foreach (JToken t in v["chances"])
                {
                    Assert.That(rng.Chance((int)t[0]), Is.EqualTo((bool)t[1]), $"vector {n}, chance {i++}");
                }
            }
        }
    }
}

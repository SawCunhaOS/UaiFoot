// From crates/core/src/rng.rs (SeedTree, Sampling) and rand_chacha 0.10 (ChaCha8Rng).
using System;

namespace UaiFoot.Core
{
    /// <summary>ChaCha with 8 rounds, 64-bit block counter and stream 0, as `rand_chacha::ChaCha8Rng`.</summary>
    internal sealed class ChaCha8Rng
    {
        private readonly uint[] _state = new uint[16];
        private readonly uint[] _block = new uint[16];
        private int _index = 16;

        /// <summary>The 32-byte key as eight little-endian words.</summary>
        public ChaCha8Rng(uint[] key)
        {
            _state[0] = 0x61707865;
            _state[1] = 0x3320646e;
            _state[2] = 0x79622d32;
            _state[3] = 0x6b206574;
            Array.Copy(key, 0, _state, 4, 8);
        }

        public uint NextU32()
        {
            if (_index == 16)
            {
                Refill();
            }
            return _block[_index++];
        }

        /// <summary>Two words, low first; the same across the block buffer of rand_chacha.</summary>
        public ulong NextU64()
        {
            ulong low = NextU32();
            ulong high = NextU32();
            return low | (high << 32);
        }

        /// <summary>Uniform in 0..n.</summary>
        public uint Below(uint n)
        {
            if (n == 0)
            {
                throw new InvalidOperationException("Empty draw range.");
            }
            // rejects the 2^32 mod n smallest values so the remainder is not biased
            uint reject = unchecked(0u - n) % n;
            while (true)
            {
                uint x = NextU32();
                if (x >= reject)
                {
                    return x % n;
                }
            }
        }

        public int RangeInclusive(int min, int max)
        {
            if (min > max)
            {
                throw new InvalidOperationException("Empty draw range.");
            }
            uint width = unchecked((uint)(max - min));
            uint offset = width == uint.MaxValue ? NextU32() : Below(width + 1);
            return unchecked(min + (int)offset);
        }

        /// <summary>Probability in basis points; always consumes the stream.</summary>
        public bool Chance(int bps)
        {
            if (bps < 0 || bps > 10000)
            {
                throw new InvalidOperationException("Chance out of range.");
            }
            return Below(10000) < (uint)bps;
        }

        private void Refill()
        {
            uint x0 = _state[0], x1 = _state[1], x2 = _state[2], x3 = _state[3];
            uint x4 = _state[4], x5 = _state[5], x6 = _state[6], x7 = _state[7];
            uint x8 = _state[8], x9 = _state[9], x10 = _state[10], x11 = _state[11];
            uint x12 = _state[12], x13 = _state[13], x14 = _state[14], x15 = _state[15];
            for (int round = 0; round < 4; round++)
            {
                Quarter(ref x0, ref x4, ref x8, ref x12);
                Quarter(ref x1, ref x5, ref x9, ref x13);
                Quarter(ref x2, ref x6, ref x10, ref x14);
                Quarter(ref x3, ref x7, ref x11, ref x15);
                Quarter(ref x0, ref x5, ref x10, ref x15);
                Quarter(ref x1, ref x6, ref x11, ref x12);
                Quarter(ref x2, ref x7, ref x8, ref x13);
                Quarter(ref x3, ref x4, ref x9, ref x14);
            }
            unchecked
            {
                _block[0] = x0 + _state[0];
                _block[1] = x1 + _state[1];
                _block[2] = x2 + _state[2];
                _block[3] = x3 + _state[3];
                _block[4] = x4 + _state[4];
                _block[5] = x5 + _state[5];
                _block[6] = x6 + _state[6];
                _block[7] = x7 + _state[7];
                _block[8] = x8 + _state[8];
                _block[9] = x9 + _state[9];
                _block[10] = x10 + _state[10];
                _block[11] = x11 + _state[11];
                _block[12] = x12 + _state[12];
                _block[13] = x13 + _state[13];
                _block[14] = x14 + _state[14];
                _block[15] = x15 + _state[15];
                if (++_state[12] == 0)
                {
                    _state[13]++;
                }
            }
            _index = 0;
        }

        private static void Quarter(ref uint a, ref uint b, ref uint c, ref uint d)
        {
            unchecked
            {
                a += b; d ^= a; d = (d << 16) | (d >> 16);
                c += d; b ^= c; b = (b << 12) | (b >> 20);
                a += b; d ^= a; d = (d << 8) | (d >> 24);
                c += d; b ^= c; b = (b << 7) | (b >> 25);
            }
        }
    }

    internal static class SeedTree
    {
        // SystemTag discriminant of the Rust
        public const int MatchTag = 3;

        private const ulong Gamma = 0x9E3779B97F4A7C15UL;

        private static ulong SplitMix64(ulong x)
        {
            unchecked
            {
                ulong z = x + Gamma;
                z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9UL;
                z = (z ^ (z >> 27)) * 0x94D049BB133111EBUL;
                return z ^ (z >> 31);
            }
        }

        /// <summary>The same path always gives the same stream; `minute` null differs from 0.</summary>
        public static ChaCha8Rng Stream(ulong seed, int tag, uint purpose, int days, uint id, int? minute)
        {
            ulong state = SplitMix64(seed);
            state = SplitMix64(state ^ (ulong)tag);
            state = SplitMix64(state ^ purpose);
            state = SplitMix64(state ^ unchecked((uint)days));
            state = SplitMix64(state ^ id);
            state = SplitMix64(state ^ (minute.HasValue ? (ulong)minute.Value + 1 : 0UL));
            var key = new uint[8];
            ulong next = state;
            for (int i = 0; i < 4; i++)
            {
                ulong word = SplitMix64(next);
                key[2 * i] = unchecked((uint)word);
                key[2 * i + 1] = (uint)(word >> 32);
                next = unchecked(next + Gamma);
            }
            return new ChaCha8Rng(key);
        }
    }
}

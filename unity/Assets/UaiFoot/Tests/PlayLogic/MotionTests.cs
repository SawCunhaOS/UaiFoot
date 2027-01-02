using System;
using System.Collections.Generic;
using NUnit.Framework;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class MotionTests
    {
        [Test]
        public void TweenHoldsTheStartDuringTheDelayAndEndsAtOne()
        {
            var motion = new Motion();
            var seen = new List<float>();
            bool done = false;
            motion.Tween(1f, seen.Add, 0.5f, () => done = true);
            motion.Tick(0.25f);
            Assert.AreEqual(new[] { 0f }, seen.ToArray(), "only the start pose during the delay");
            motion.Tick(0.75f);
            Assert.AreEqual(0.5f, seen[seen.Count - 1], 1e-4f);
            motion.Tick(2f);
            Assert.AreEqual(1f, seen[seen.Count - 1]);
            Assert.IsTrue(done);
            Assert.IsFalse(motion.Busy);
        }

        [Test]
        public void FinishEndsTheWholeSequence()
        {
            var motion = new Motion();
            float first = 0f, second = 0f;
            bool last = false;
            motion.Tween(1f, t => first = t, 0f, () => motion.Tween(1f, t => second = t, 0f, () => motion.After(5f, () => last = true)));
            motion.Finish();
            Assert.AreEqual(1f, first);
            Assert.AreEqual(1f, second);
            Assert.IsTrue(last);
            Assert.IsFalse(motion.Busy);
        }

        [Test]
        public void FinishStopsAtALoopThatReschedulesItself()
        {
            var motion = new Motion();
            int runs = 0;
            void Again()
            {
                runs++;
                motion.After(1f, Again);
            }
            motion.After(1f, Again);
            motion.Finish();
            Assert.LessOrEqual(runs, 16);
        }

        [Test]
        public void ReducedMotionCutsTweensButKeepsWaits()
        {
            var motion = new Motion { Reduced = true };
            float at = 0f;
            bool waited = false;
            motion.Tween(1f, t => at = t, 2f);
            motion.After(1f, () => waited = true);
            Assert.AreEqual(1f, at);
            Assert.IsFalse(waited);
            motion.Tick(1.5f);
            Assert.IsTrue(waited);
        }

        [Test]
        public void ClearFromACallbackDropsTheRest()
        {
            var motion = new Motion();
            bool other = false;
            motion.After(1f, motion.Clear);
            motion.After(1f, () => other = true);
            motion.Tick(2f);
            Assert.IsFalse(other);
            Assert.IsFalse(motion.Busy);
        }

        [Test]
        public void TickDoesNotAllocate()
        {
            var motion = new Motion();
            float sink = 0f;
            for (int i = 0; i < 20; i++)
                motion.Tween(100f, t => sink += t, Motion.Stagger(i));

            long Allocated(int frames)
            {
                long before = GC.GetAllocatedBytesForCurrentThread();
                for (int i = 0; i < frames; i++)
                    motion.Tick(0.001f);
                return GC.GetAllocatedBytesForCurrentThread() - before;
            }

            // the runtime may allocate once while it warms up: one allocation per frame would not hide here
            Allocated(100);
            Assert.Less(Allocated(1000), 1000L);
        }

        [Test]
        public void ShapesMoveInSteps()
        {
            Assert.AreEqual(8f, Motion.Snap(6f));
            Assert.AreEqual(-8f, Motion.Snap(-6f));
            Assert.AreEqual(0.4f, Motion.Quantize(0.5f, 5), 1e-4f);
            Assert.AreEqual(1f, Motion.Quantize(1f, 5));
            Assert.AreEqual(5, Motion.CountUp(0, 10, 0.5f));
            Assert.AreEqual(10, Motion.CountUp(0, 10, 1f));
            Assert.AreEqual(0.08f, Motion.Stagger(2), 1e-4f);
        }
    }
}

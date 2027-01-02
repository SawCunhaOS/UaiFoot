// The messages that recall something of a past year (docs/technical/career.md). T028-P1: neutral; T029 fills it and
// calls it from the draw.
namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        /// <summary>Puts a memory in the item; false when there is none to tell.</summary>
        internal bool Recall(InboxItem item) => false;
    }
}

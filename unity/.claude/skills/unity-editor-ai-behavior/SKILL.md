---
name: unity-editor-ai-behavior
description: "Builds enemy and character behavior as a graph in the Unity 6 Editor"
# full-description: Builds enemy and character behavior as a graph in the Unity 6 Editor with the Behavior package, using Behavior Graph, Blackboard, priorities, interruption and debugging in Play. Use when the user mentions Unity Behavior, Behavior Graph, behavior trees in Unity, Behavior Agent, an enemy that patrols, chases and flees, or Observer Abort. Not for the navigation mesh (partner unity-navmesh) or choosing the AI technique (partner game-ai).
---

# Graph behavior in Unity

**Single goal:** make the character decide what to do in a way the player can read and the designer can change without code.

**Team:** one `game-programmer` (Sonnet) builds, only one at a time in the editor. Scripts the scene uses can go to another, at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **Version** of `com.unity.behavior` in `Packages/manifest.json`. Observer Abort exists only from a recent version on: if the option does not appear, see the package's changelog.
2. **How it works and is applied:** `references/research.md`.
3. **What is expected:** write in one sentence what the player should *notice*: "it heard me", "it is afraid". AI the player does not notice looks like a defect.

## Steps

1. **Write the priority list** before opening the editor, from most to least urgent: flee at low health, attack in range, chase if seen, investigate sound, patrol.
2. **Install** `com.unity.behavior` through the Package Manager (*Add package by name*).
3. **Create the graph:** Project window, *Create > Behavior > Behavior Graph*.
4. **Create the variables on the Blackboard:** target, health, range, patrol point. If several graphs share them, create an asset with *Create > Behavior > Blackboard*.
5. **Build the priorities** with **Try In Order**: it runs branches in order until one succeeds. **The left has higher priority.**
6. **Let the urgent interrupt:** *Add > Flow > Abort > Abort and Restart Parent* on the upper branch, **Abort Target** on **Lower Priority**, and the condition in **Assign Condition**.
7. **Each branch is a Sequence:** warn, act, wait. The warning (sound, pose, short stop) is what makes the AI fair.
8. **Attach it to the character:** the **Behavior Agent** component, with the graph and that instance's values. Fast and slow enemies use the same graph with different numbers.
9. **Reuse** with **Run Subgraph** what repeats, such as "go to and look".
10. **If a node is missing**, request a new Action with a single job. Example: "Find cover" with a target as input and a position as output.

## Check

- In Play, use the graph's **Debug** button, choose the agent and see which node runs. Trigger every branch.
- Between noticing and attacking there is time for the player to react. Measure it.
- At the edge of the range it does not flip between two states. If it does, use different distances to enter and leave.
- With the target destroyed mid-action, it returns to patrol.
- 20 agents together on the target machine.

## Pitfalls

- **Observer works only under Try In Order and Sequence.** Under another composite node it turns off and the branch becomes an ordinary sequence.
- **Run In Parallel is not truly parallel:** it runs left to right, one after another.
- **Renaming or deleting a node's class** breaks the reference inside the graph. Commit first.
- **An agent that must start disabled:** disable the component at creation.
- **Too smart.** An enemy that always makes the best move is frustrating. Give it habits the player can learn.

## Code skills to combine

`unity-navmesh`, `game-ai`, `ai-behavior-trees-utility-ai`, `unity-csharp-scripting` (custom nodes).

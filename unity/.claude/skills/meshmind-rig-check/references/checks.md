# Checks, in order

The first items explain many of the others, so do not start from the weights.

**1. Transforms**

- Armature and mesh with scale 1 and rotation 0. Applying it after the binding needs care: apply to both, then test the pose.
- Armature at the origin, facing -Y in Blender.

**2. Bones**

- One root, at the origin. No deform bone outside its hierarchy.
- Only deform bones have **Deform** on. Common prefixes: `DEF-` deform, `ORG-` original, `MCH-` mechanism. Control names vary with each rig.
- Sides end in `.L` and `.R`, and match: same number, same length, mirrored roll.
- Bone Collections (`armature.collections`) replaced the old layers and groups.

**3. Weights**

- Every vertex has weight. In Edit Mode: Select > Select All by Trait > Ungrouped Vertices.
- At most 4 influences, normalized: Weights > Limit Total, then Normalize All.
- Each vertex group matches a bone. A group without a bone is left over from a rename.

**4. Constraints, IK and drivers**

- No constraint in red (missing target).
- The IK chain has a slight bend in the rest pose, in the right direction.
- Pole target far from the joint, with an angle that keeps the limb still when IK goes from 0 to 1.
- Drivers without an error in the Drivers Editor.

**5. Actions**

- In 4.4 and later, an Action has slots, and each object uses one. An Action without the right slot looks empty.
- Frame range set, first and last frame equal in a loop.
- Root motion only on the root bone.

**6. Shape keys**

- The mesh has a Basis, and the keys have a range from 0 to 1.
- No modifier is applied on export, because that drops them. MeshMind takes care of it and warns.

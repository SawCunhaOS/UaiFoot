# Vehicles

## Contents
- Three technologies
- On a route
- With freedom, without wheels
- Real wheels: Unity
- Real wheels: Unreal
- What sells the weight
- Traffic
- Test

## Three technologies

| Who moves it | Technology | Good for | Cost |
|---|---|---|---|
| The rule: position on a route | **On a route:** no physics | Tower defense, traffic, chase in the background | Lowest. Hundreds |
| The AI or the player, simple driving | **With freedom, without wheels:** one body that slides, and a picture that turns the wheels | Arcade, seen from above | Low. Dozens |
| The player, and driving is the game | **Real wheels:** suspension, grip, engine | Racing, off-road | High. Few, and weeks of tuning |

Go up a line only if the player notices the difference. A crash or an explosion may become physics **at that instant**: the car leaves the route, becomes a loose body, and then a still wreck.

## On a route

- The rule keeps **one number per car: how many meters it has traveled**. Position and direction come out of the route. It is precise, easy to save, equal at every frame rate, and "who is closest to the end" is a comparison.
- Route: *Splines* package in Unity, *Spline Component* in Unreal. Convert to points at equal distances: the parameter of the curve does not advance at constant speed.
- **Lane:** a sideways distance per car, that changes slowly. It gives life and prevents the single line.
- **Ground:** height and inclination by a ray down, or read from the terrain. Only the picture inclines, and smoothed.
- **Curves:** the car looks at a point a little ahead, and not at the tangent. The front wheels turn toward it.
- **Queue:** each one keeps a distance from the one ahead in the same lane, measured in meters of route. Without it, they go through each other. With too little of it, the queue never starts again.
- **Blocked road:** wreck, barrier or tower. Decide: stops, attacks what blocks, changes lane, or takes another route. Several routes are a graph: junctions and stretches.

## With freedom, without wheels

- One body with a simple collision (box or capsule), speed ahead, and lateral speed that dies quickly: that is the "grip". A little that remains is the skid.
- Turning depends on speed: a still car does not turn on its axis.
- Four rays, one per wheel, give height and inclination.
- To find the way: `unity-navmesh` or `ue-ai-navigation`. The agent is a circle and turns on its axis: a car needs a larger turning radius. Use the path as a direction to follow, and not as the movement.

## Real wheels: Unity

- **WheelCollider:** suspension, grip by slipping, motor, brake and steering per wheel. One Rigidbody, simple boxes for the body, and the visible wheel is a separate object, that receives the position from the collider.
- The common causes of rolling over: center of mass too high, spring too weak, scale different from 1, real mass wrong.
- Move it at the fixed step of the physics, and with interpolation on.
- Unity has a tutorial for creating a car with it, in the manual.

## Real wheels: Unreal

- **Chaos Vehicles**, a plugin that has to be turned on. In the 5.9 pages it still lives in the engine's *Experimental* folder: read its state before depending on it.
- It asks for: a skeletal mesh with one bone per wheel, a physics asset, an animation blueprint with the wheel controller, a vehicle blueprint, one wheel blueprint per kind of wheel, and an engine torque curve.
- Start from the engine's vehicle template and change one thing at a time.

## What sells the weight

On any of the three: the body leans on braking and turning, the wheels turn according to the distance traveled, dust and tire marks at the skid, sound of the engine by speed, and a delay to start. For whoever sees it from above, that is worth more than suspension.

## Traffic

- Vary the start, speed (a little) and lane.
- In a queue, brake lights: they show the reason for stopping.
- Destroyed: disappears, becomes a wreck that blocks, or a wreck that does not block. It is a rule of the game: ask `gd-core-loop`, and not physics.

## Test

1. The fullest wave, on the tightest curve and on the steepest slope: does anyone go through another, float or sink?
2. At 30 and at 120 frames: does the car arrive at the same time?
3. At double speed, if the game has it.
4. Block the road and unblock it: does the queue start again?

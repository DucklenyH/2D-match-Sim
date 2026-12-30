# Crystal Caverns

Crystal Caverns is a fictional game for two alliances of three robots. Each
robot can hold one crystal. The field starts with 16 staged crystals and
48 crystals in each mine. A match has 15 seconds of autonomous play, a
three-second transition, 120 seconds of teleoperated play, and a 15-second
endgame.

Leaving the starting area in autonomous earns two points. Direct placement on
cave poles earns three or four points in autonomous or two or three in
teleoperated play, plus one for a matching color. The classifier earns one
point and recycles the crystal to the mine. Its leader at endgame unlocks the
30-point gemstone. A completed cave exit climb earns 20 points. Protected
area and pinning fouls credit the opposing alliance. Qualification ranking
points are tracked separately.

The engine validates the project, routes around field solids, updates motion
and possession, and records snapshots. The policy chooses from available
teleoperated activities. Alliance plans assign jobs and control when partners
enter or leave the classifier race. The traffic adapter sizes service and
waiting positions to each robot's bumpers.

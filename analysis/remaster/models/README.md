# Nine rebuilt street props

The gallery shows a bollard, street bin, flexible post, steel drum, crash barrel, construction drum, two smaller bins and a fire hydrant. The local generator builds all nine models from original profiles with three levels of detail and embedded 256 × 256 coating maps. The files total 1.91 MiB.

## Baseline

![Original street props on a neutral floor](baseline.png)

## Rebuilt

![New street props in the same positions on the test floor](rebuilt.png)

Both 1920 × 640 captures used the engine's Balanced setting, the same nine poses and an identical camera matrix. The day clock ran during loading, placing the first capture at approximately 15:32 and the second at 15:34. Both submitted ten draws including the floor. The visible triangle count rose from 686 to 5,220 at this inspection distance.

This gallery verifies shape, scale and material appearance at close range. The [citywide dashboard](../coverage/index.html) counts eligible placements. The [model guide](../../../crates/rockport-assets/examples/environment_coverage/README.md) explains how to reproduce these views and add local models.

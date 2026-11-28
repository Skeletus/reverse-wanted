# Original BMW impact comparisons

The supplied original-game recording shows four recognizable sidewalk prop families moving during one BMW pass. A separate toll-facility impact shows multiple pieces and bright particles. Eight targeted reconstruction runs exercised the likely sidewalk placements. The recording provides qualitative evidence for release, tipping and displacement. A frame-matched trajectory, isolated audio, particle attribution and restoration remain unresolved.

## Downtown sidewalk

At 63.0 s the BMW approaches a 35 mph sign, two black bags, a brown bin, three colored newspaper boxes and a green mailbox. Among the 86 original `XS_Speed35_1b_00` registrations, only section 165, scene 125, placement 95 has the six neighboring model families within 15 m. Their original origins are 2.0–6.6 m from the sign. This identifies a strong placement candidate from the arrangement. The original recording supplies neither world coordinates nor a camera matrix. [Original approach](sidewalk-impact.jpg), [box detail](sidewalk-boxes-detail.jpg), [departure](sidewalk-departure.jpg)

| Original object | What the recording shows | Separate reconstructed direct impact at 38 km/h |
| --- | --- | --- |
| 35 mph sign | Starts upright, tips at approximately 63.6–63.8 s and rotates across the roof by 64.1 s. | Releases and rotates. Maximum displacement 3.32 m. |
| Red newspaper box | Its top moves toward screen-left. The box tips from nearly upright at 63.2 s to nearly sideways by 63.6 s. | Tips, reaching 75° from vertical 0.817 s after first contact. Maximum displacement 8.63 m. |
| Blue newspaper box | Remains broadly upright while visible next to the falling red box. Its final state is out of frame. | Tips under direct contact. Maximum displacement 9.64 m. |
| Cream newspaper box | Remains upright as the BMW passes. | Tips under direct contact. Maximum displacement 4.60 m. |
| Brown trash bin | Remains upright during the visible pass. Camera motion prevents measuring its ground translation. | Slides 11.79 m with at most 3.5° of tilt. |
| Green mailbox | Travels beside the front-left of the BMW, then falls behind toward screen-left by 64.8 s. Bright sparks appear nearby. | Moves 3.70 m, with at most 18.2° of tilt. |
| Black garbage bags | One travels beside the front-right of the BMW and separates toward screen-right by 65.067 s. Both placements use the same original resources. | Both registrations receive contact. Maximum displacements are 12.11 m and 11.04 m. The video cannot distinguish their registration IDs. |

The reconstruction uses the installed BMW, original section and placements, a close approach chosen independently for each target, 360 fixed ticks and no subsequent driver input. The original footage shows a glancing, steered pass involving several objects. Its speedometer is visible, but pedal input, heading at contact, collision normal and metric prop motion are unknown. The red box appears to tip sooner in the recording. The different approach and possible neighbor contacts prevent assigning that difference to a specific solver parameter. The fixture displacements are maxima from initial position. All eight first contacts occur on tick 2 or 3. [Per-placement identities, approach velocities and outputs](comparisons.json)

## Other inspected events

- At 220.9–221.7 s the BMW enters a toll facility. A striped arm crosses the rear of the car, a burst of bright particles appears and large structural sections move through the air. The installation contains 39 `XO_TollboothTwoWay_2b_E` and 28 `XO_TollboothTwoWayB_2b_` registrations, with separate arms, lights and stop signs. The clip does not identify which booth variant or material produced each piece, particle or sound. [Original toll contact](toll-contact.jpg)
- The 93.4–94.5 s merge-warning sign and pylons, and the 99.2–100.8 s highway sign structure and striped drums, appear close to the car. The sampled views do not establish individual contact and displacement in those intervals. [Merge approach](merge-impact-candidate.jpg), [highway approach](highway-sign-candidate.jpg)

## Evidence and live-client limitation

The source is `video-gameplay/gameplay-video.mp4`, 1280 × 720, 30 fps, SHA-256 `04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a`. The investigation reviewed all 12 existing one-second gameplay contact sheets and extracted the intervals above using Windows MediaComposition with nearest-frame precision. Filmstrip labels give the requested video frame index and corresponding recording time. The detailed sidewalk strip crops the original 1280 × 720 frames. [Original recording provenance](../../../m5/gameplay-video/README.md)

The normal installed client launched and exposed the window **Need for Speed™ Most Wanted**. The installed `speed.exe` SHA-256 was `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. The Windows capture API returned `FrameArrived timed out`, then reported the window minimized. The restore guard reported user input in the window and required a fresh observation. The client subsequently exited. No driving input was sent or fresh live impact recorded. The supplied footage has independent provenance and does not establish a matching executable hash. No original files or profile settings were edited by this investigation.

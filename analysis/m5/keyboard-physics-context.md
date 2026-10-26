# Keyboard input packet to physics steering context

Target executable SHA256:
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
This bounded pass closes the driver packet-to-physics boundary. It does not
invent a keyboard ramp or establish the upstream device/action-event filter.

## InputPlayer binding and packet

`input-player-constructor.txt` retains constructor `006b6790`. It constructs
the input base via `0069cad0`, installs primary vtable `008ac6bc`, registers
the `+74` callback object with `006b55a0`, installs `IInput` at object `+48`
with vtable `008ac670`, and initializes the device/action object at `+84`.
`ghidra-input-transfer/0x69cad0.txt` independently retains the base packet
initialization at object `+50..71`.

The executable vtable `008ac670` contains:

| IInput slot | Entry | Recovered operation |
|---|---|---|
| `04` | `0068cf90` | Reset packet and player action state |
| `08` | `0069cbb0` | Return `this+8`, the input packet |
| `14` | `0069cb80` | Store supplied float at `this+0c` |
| `18` | `0069cb90` | Store supplied float at `this+1c` |
| `1c` | `0069cba0` | Store supplied float at `this+20` |

Since the interface is object `+48`, packet `this+8` is object `+50`, and
steering setter `this+0c` writes object `+54` or packet `+4`.
`ghidra-input-transfer/0x69cbb0.txt` and `input-packet-accessors.txt` retain
the getter and direct setters. The setter contains no interpolation, dt,
speed-dependent response or normalization.

## Physics context construction

`ghidra-components/0x69d4d0.txt` records the suspension update context builder.
It calls `IInput` through suspension `+58`, virtual `+8`, reads packet `+4`,
clamps it between `008aac20=-1` and `0089096c=1`, and stores context `+8c`.
This stage contains no steering-rate filter. Throttle/brake are read from
packet `+14/+18` and clamped to `[0,1]`; handbrake is copied from `+1c`.

`ghidra-wheel-corrected/0x69e9e0.txt` then selects either player steering
`0069e820` or the explicit nonplayer fallback. It does not sample keyboard
state or apply a separate upstream input ramp. The player filter and its
rate/maximum units are covered in `steering-units-audit.md`.

Thus the verified chain is:

```text
IInput steering setter(69cb80)
    -> object+54 == packet+4
    -> IInput packet getter(69cbb0)
    -> suspension context builder(69d4d0), clamp[-1,1]
    -> context+8c
    -> player steering selection(69e9e0)
    -> player target/rate filter(69e820)
```

## Common update is a disable/reset gate, not a ramp

`ghidra-input-transfer/0x68cfe0.txt` recovers the common input physics update.
It queries owner interface at InputPlayer `+7c`, virtual `+74`. If zero, it
returns without modifying the packet. When nonzero, it resets `IInput` via
virtual `+4` and writes a full brake value through virtual `+1c`. If bit 2
is also present, body virtual `+64/+60` receive the zero vector (angular and
linear stop side effects). There is no ordinary steering filter here.

`input-common-reset.txt` retains the complete bounded assembly for
`0068cee0..0068d043`: the base reset copies a zero packet, the derived
`0068cf90` also clears player action state and resets action bookkeeping
through `00642d70`. `0068cfd0` is another action-reset thunk. Neither supplies
an ordinary held-key steering interpolation law.

## Remaining evidence requirement

The driver callback/action-event producer before `0069cb80` must still be
traced to the actual keyboard value construction, including opposite-key,
release, repeat and device-mode handling. The downstream facts above do not
prove that an OS held key becomes an immediate normalized +/-1, and they do
not justify adding an arbitrary ramp to slow the reconstructed car's first
100 milliseconds of steering. No active input, tire or suspension behavior
was changed by this investigation pass.

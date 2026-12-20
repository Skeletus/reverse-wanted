// REA spawn-only steering replay on the documented retail speed.exe.
const image = Process.mainModule;
if (Process.arch !== "ia32" || image.name.toLowerCase() !== "speed.exe") {
    throw new Error("Expected 32-bit speed.exe");
}
const va = address => image.base.add(address - 0x400000);
const native = (address, ret, args) => new NativeFunction(va(address), ret,
    ["pointer", ...args], "thiscall");
const update = native(0x653e20, "void", ["float", "float", "int", "int"]);
const adapt = native(0x423730, "void", ["float", "float", "float", "float"]);
// The original x86 routines return their float in x87 ST(0). Copy it
// into caller-owned memory before the Frida FFI crosses back into JS.
const bridge = new CModule(`
    void get(void *fn, void *owner, float *out) {
        __asm__ volatile("call *%1; fstps (%0)" ::
            "S"(out), "D"(fn), "c"(owner) : "eax", "edx", "memory");
    }
    void lookup(void *fn, void *owner, float x, float *out) {
        __asm__ volatile("pushl %2; call *%1; fstps (%0)" ::
            "S"(out), "D"(fn), "m"(x), "c"(owner) : "eax", "edx", "memory");
    }
`);
const get = new NativeFunction(bridge.get, "void", ["pointer", "pointer", "pointer"]);
const lookup = new NativeFunction(bridge.lookup, "void", ["pointer", "pointer", "float", "pointer"]);
const slot = Memory.alloc(4);
function result(address, owner, arg) {
    if (arg === undefined) get(va(address), owner, slot);
    else lookup(va(address), owner, arg, slot);
    return slot.readFloat();
}
const allocations = [];
function alloc(size) {
    const result = Memory.alloc(size);
    allocations.push(result);
    return result;
}
const heading = alloc(0x84);
for (let i = 0; i < 3; i++) {
    const ring = heading.add(0x28 * i);
    ring.add(5).writeU8(5);
    ring.add(0x10).writePointer(alloc(20));
}
heading.add(0x78).writeFloat(30);
const owner = alloc(0xb8);
owner.writePointer(va(0x890df4));
owner.add(0x20).writeFloat(.1);
const bounds = [[.4, 1], [.01, .1], [.1, .4]];
for (let i = 0; i < 4; i++) {
    const window = i === 3 ? owner.add(0x74) : alloc(0x38);
    window.add(5).writeU8(5);
    window.add(0x10).writePointer(alloc(20));
    window.add(0x28).writeFloat(.1);
    window.add(0x30).writePointer(alloc(20));
    if (i === 3) continue;
    owner.add(0x64 + i * 4).writePointer(window);
    owner.add(4 + i * 8).writeFloat(-99999);
    owner.add(8 + i * 8).writeFloat(99999);
    owner.add(0x24 + i * 8).writeFloat(bounds[i][0]);
    owner.add(0x28 + i * 8).writeFloat(bounds[i][1]);
    owner.add(0x3c + i * 4).writeFloat(.01);
    owner.add(0x48 + i * 4).writeFloat(1e-5);
}
const knots = alloc(8);
knots.writePointer(va(0x8eb510));
knots.add(4).writeU32(10);
const clock = va(0x925ae8);
const saved = clock.readS32();
const rows = [];
try {
    for (let i = 0; i < 36; i++) {
        const dt = .025;
        clock.writeS32(100 * (i + 1));
        const angle = [.05, .1, .2, .25, .15, -.10, -.2, -.15, .05][i % 9];
        const speed = i < 5 ? i * 2 : 15;
        update(heading, angle, dt, 0, 0);
        const d = Math.max(-10, Math.min(10, heading.add(0x5c).readFloat()));
        owner.add(0xac).writeFloat(angle);
        owner.add(0xb0).writeFloat(Math.max(-.5, Math.min(.5, result(0x403f40, heading))));
        owner.add(0xb4).writeFloat(d);
        const reference = result(0x653790, knots, Math.abs(angle * 57.295776));
        const rate = (d * angle < 0 ? -Math.abs(d) : Math.abs(d)) * 57.295776;
        adapt(owner, reference, rate, dt, -99999);
        if (speed < 10) {
            [0x8eb5a8, 0x8eb5d0, 0x8eb5bc].forEach((table, j) =>
                owner.add(0x58 + j * 4).writeFloat(result(0x6533b0, va(table), speed)));
        }
        const gains = [0, 1, 2].map(j => owner.add(0x58 + 4 * j).readFloat());
        rows.push([i, speed, angle, ...gains, result(0x409b40, owner)]);
    }
    send({ columns: ["i", "speed", "angle", "kp", "ki", "kd", "steer_radians"] });
    for (let start = 0; start < rows.length; start += 4) send({ rows: rows.slice(start, start + 4) });
} finally {
    clock.writeS32(saved);
}

// Run through REA in the speed.exe build identified in POLICE-AI-NATIVE.md.
const image = Process.mainModule;
if (Process.arch !== "ia32" || image.name.toLowerCase() !== "speed.exe") {
    throw new Error("Expected the documented 32-bit speed.exe build");
}
const update = new NativeFunction(image.base.add(0x253e20), "void",
    ["pointer", "float", "float", "int", "int"], "thiscall");
const filter = Memory.alloc(0x84);
const storage = Memory.alloc(3 * 4 * 4);
for (let ring = 0; ring < 3; ring++) {
    const field = filter.add(ring * 0x28);
    field.add(5).writeU8(4);
    field.add(0x10).writePointer(storage.add(ring * 16));
}
filter.add(0x78).writeFloat(30);
const rows = [];
for (const [error, dt] of [[-5, .125], [-1, .125], [-.25, .125], [0, .125],
    [.5, .0625], [.75, .1875], [.25, .125], [0, .125], [-.25, .125]]) {
    update(filter, error, dt, 0, 0);
    rows.push([error, dt, filter.add(0x2e).readU8(), filter.add(0x8).readFloat(),
        filter.add(0x30).readFloat(), filter.add(0x5c).readFloat()]);
}
send({columns: ["speed_minus_request", "dt", "count", "elapsed_sum",
    "integral_sum", "derivative_mean"], rows});

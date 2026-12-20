// Frida probe for the x86 speed.exe build identified in POLICE-AI-NATIVE.md.
const image = Process.mainModule;
if (Process.arch !== "ia32" || image.name.toLowerCase() !== "speed.exe") {
    throw new Error("Expected the documented 32-bit speed.exe build");
}
const step = new NativeFunction(
    image.base.add(0xa5e0), "void", ["pointer", "float", "float", "float", "float"], "thiscall",
);
const request = Memory.alloc(4);
const cases = [
    [0, 10, 50, 4, 0.125],
    [25, 10, 70, 4, 0.125],
    [41, 16, 70, 4, 0.125],
    [40, 22, 21, 4, 0.125],
    [12, 12, 12, 4, 0.125],
    [8, -4, 40, 3, 0.125],
    [-7, -4, 40, 3, 0.125],
    [0, 0, 30, 4, 0.125],
    [45, 15, 80, 1, 0.25],
];
const results = cases.map(([initial, speed, cap, acceleration, dt]) => {
    request.writeFloat(initial);
    step(request, speed, cap, acceleration, dt);
    return { args: [initial, speed, cap, acceleration, dt], out: request.readFloat() };
});
send({
    image: image.name,
    base: image.base.toString(),
    k: image.base.add(0x490e0c).readFloat(),
    results,
});

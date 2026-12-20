// Sample one moving vehicle per command table. Addresses are for the documented 32-bit image.
const game = Process.mainModule;
if (game.name.toLowerCase() !== "speed.exe" || Process.arch !== "ia32") throw Error("Expected x86 speed.exe");
const started = Date.now();
const units = new Map();
const active = new Map();
Interceptor.attach(game.base.add(0x2a0b0), {
    onEnter() { this.car = this.context.ecx; },
    onLeave() {
        const key = this.car.toString();
        const frame = active.get(key);
        if (!frame) return;
        frame.after = this.car.add(0x750).readFloat();
        send(frame);
        active.delete(key);
    }
});
Interceptor.attach(game.base.add(0x2a17e), function () {
    const { edi: car, esp: stack, ebx } = this.context;
    const classRva = car.add(0x4c).readPointer().sub(game.base).toUInt32();
    const speed = stack.add(0x10).readFloat();
    if (!units.has(classRva)) {
        if (speed < 3) return;
        units.set(classRva, { key: car.toString(), frames: 0 });
    }
    const unit = units.get(classRva);
    if (unit.key !== car.toString() || unit.frames >= 24) return;
    active.set(unit.key, {
        ms: Date.now() - started, classRva, frame: unit.frames++, dt: stack.add(0x20).readFloat(),
        speed, request: car.add(0x84).readFloat(), before: car.add(0x750).readFloat(),
        alternate: ebx.toUInt32() & 255
    });
});

// Observe the documented 32-bit build. Verify its SHA-256 before attaching.
const game = Process.mainModule;
if (game.name.toLowerCase() !== "speed.exe" || Process.arch !== "ia32") throw Error("Unexpected process");
const va = address => game.base.add(address - 0x400000);
const vec = p => [p.readFloat(), p.add(4).readFloat(), p.add(8).readFloat()];
const records = new Map();
let road = 0, offroad = 0, ram = 0, think = 0, pedals = 0;
function unit(p) {
    const key = p.toString();
    if (!records.has(key)) records.set(key, { id: records.size, n: 0 });
    return records.get(key);
}
Interceptor.attach(va(0x42ac90), {onEnter() { if (this.context.ecx.add(0x4c).readPointer().equals(va(0x892480))) think++; }});
Interceptor.attach(va(0x42a17e), function () {
    const car = this.context.edi;
    if (!car.add(0x4c).readPointer().equals(va(0x892480))) return;
    const row = unit(car);
    row.pedalAt = Date.now() - start;
    row.speed = this.context.esp.add(0x10).readFloat();
    row.request = car.add(0x84).readFloat();
    row.dt = this.context.esp.add(0x20).readFloat();
    row.pedal = car.add(0x750).readFloat(); // previous completed signed output
    row.aim = vec(car.add(0x88));
    row.n++;
    pedals++;
});
Interceptor.attach(va(0x4142b0), function () {
    const command = this.context.esi.add(0x40).readPointer();
    if (!command.readPointer().equals(va(0x892480))) return;
    const row = unit(command.sub(0x4c));
    row.position = vec(this.context.eax);
    row.target = vec(this.context.edi);
    row.destination = vec(this.context.esi.add(0x68));
    row.poseAt = Date.now() - start;
    road++;
});
// Optional road-mode fields for new captures. The original CSV predates these.
// Save the controller at entry; ESI is reused by one of the strategy branches.
const activePace = new Map();
Interceptor.attach(va(0x4141d0), {
    onEnter() {
        const action = this.context.ecx;
        const command = action.add(0x40).readPointer();
        if (!command.readPointer().equals(va(0x892480))) return;
        const row = unit(command.sub(0x4c));
        activePace.set(this.threadId, row);
        row.roadAt = Date.now() - start;
        row.ownerModeOne = this.context.esp.add(12).readU8();
        row.targetMatches = action.add(0x64).readU8();
        row.flee = action.add(0x66).readU8();
        row.cornerBase = action.add(0x98).readFloat();
        row.cornerAtSpeed = action.add(0x9c).readFloat();
        row.cornerTopSpeed = action.add(0xa0).readFloat();
        row.curvature = this.context.esp.add(4).readFloat();
    },
    onLeave() {
        activePace.delete(this.threadId);
    }
});
Interceptor.attach(va(0x414747), function () {
    const row = activePace.get(this.threadId);
    if (!row) return;
    row.effectiveGain = this.context.esp.add(0x64).readFloat();
    row.preGainSpeed = this.context.esp.add(0x10).readFloat();
    row.targetCeiling = this.context.esp.add(0x14).readFloat();
});
Interceptor.attach(va(0x427040), {onEnter() { offroad++; }});
Interceptor.attach(va(0x427c40), {onEnter() { ram++; }});
const start = Date.now();
let last = 0, batches = 0;
setInterval(() => {
    const stamp = Date.now() - start;
    if (pedals !== last && batches < 48) {
        batches++;
        send({ms: stamp, think, pedals, road, offroad, ram, units: Array.from(records.values()).slice(-12)});
        last = pedals;
    }
}, 500);

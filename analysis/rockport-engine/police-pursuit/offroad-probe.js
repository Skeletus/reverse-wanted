// AIActionPursuitOffRoad. Samples original values at verified instruction boundaries.
const image = Process.mainModule;
if (image.name.toLowerCase() !== "speed.exe" || Process.arch !== "ia32") throw Error("Unexpected process");
const va = a => image.base.add(a - 0x400000);
const v = p => [p.readFloat(), p.add(4).readFloat(), p.add(8).readFloat()];
const rows = new Map();
const selection = new Map();
const pedals = new Map();
const pedalCounts = new Map();
const events = [];
const start = Date.now();
const elapsed = () => Date.now() - start;
function action(p) {
    if (p.isNull()) return null;
    const name = p.add(0x34).readPointer();
    return {
        object: p.toString(),
        table: p.readPointer().sub(image.base).toString(),
        name: name.compare(image.base) >= 0 && name.compare(image.base.add(image.size)) < 0
            ? name.readCString() : null,
        priority: p.add(0x44).readFloat(),
    };
}
// 0x43b800 installs the pursuit goal's table and its owner at +0x14.
Interceptor.attach(va(0x42b070), {
    onEnter() {
        const goal = this.context.ecx;
        if (!goal.readPointer().equals(va(0x892b30))) return;
        const key = this.threadId;
        const frame = {
            kind: "selection", ms: elapsed(), goal: goal.toString(),
            owner: goal.add(0x14).readPointer().toString(),
            incumbent: action(goal.add(4).readPointer()), exit: null, candidates: [],
        };
        this.goal = goal;
        this.previous = selection.get(key);
        selection.set(key, frame);
    },
    onLeave() {
        if (!this.goal) return;
        const frame = selection.get(this.threadId);
        frame.selected = action(this.goal.add(4).readPointer());
        events.push(frame);
        if (this.previous) selection.set(this.threadId, this.previous);
        else selection.delete(this.threadId);
    },
});
Interceptor.attach(va(0x42b091), function () {
    const frame = selection.get(this.threadId);
    if (frame && frame.goal === this.context.edi.toString())
        frame.exit = (this.context.eax.toUInt32() & 0xff) !== 0;
});
Interceptor.attach(va(0x42b0c4), function () {
    const frame = selection.get(this.threadId);
    if (frame && frame.goal === this.context.edi.toString())
        frame.candidates.push({ ...action(this.context.esi), eligible: (this.context.eax.toUInt32() & 0xff) !== 0 });
});
function cop(command) {
    return !command.isNull() && command.readPointer().equals(va(0x892480));
}
Interceptor.attach(va(0x428720), {
    onEnter() {
        const road = this.context.ecx;
        const command = road.add(0x40).readPointer();
        if (!cop(command)) return;
        this.road = road;
        this.command = command;
    },
    onLeave() {
        if (!this.command) return;
        events.push({ kind: "roadCommand", ms: elapsed(), action: this.road.toString(),
            command: this.command.toString(), goal: v(this.road.add(0x68)),
            request: this.command.add(0x38).readFloat(), aim: v(this.command.add(0x3c)) });
    },
});
Interceptor.attach(va(0x4086e0), {
    onEnter() {
        const command = this.context.ecx;
        if (!cop(command)) return;
        events.push({ kind: "recoveryRequest", ms: elapsed(), command: command.toString(),
            duration: this.context.esp.add(4).readFloat() });
    },
});
Interceptor.attach(va(0x42a0b0), {
    onEnter() { this.car = this.context.ecx; },
    onLeave() {
        const frame = pedals.get(this.threadId);
        if (!frame || frame.command !== this.car.add(0x4c).toString()) return;
        frame.after = this.car.add(0x750).readFloat();
        events.push(frame);
        pedals.delete(this.threadId);
    },
});
Interceptor.attach(va(0x42a17e), function () {
    const car = this.context.edi;
    const command = car.add(0x4c);
    if (!cop(command)) return;
    const key = command.toString();
    const count = (pedalCounts.get(key) ?? 0) + 1;
    pedalCounts.set(key, count);
    const reversing = (this.context.ebx.toUInt32() & 0xff) !== 0;
    if (!reversing && count % 8 !== 0) return;
    pedals.set(this.threadId, { kind: "pedal", ms: elapsed(), command: key, count, reversing,
        speed: this.context.esp.add(0x10).readFloat(), dt: this.context.esp.add(0x20).readFloat(),
        request: car.add(0x84).readFloat(), before: car.add(0x750).readFloat(), aim: v(car.add(0x88)) });
});
function row(p) {
    const key = p.toString();
    if (!rows.has(key)) rows.set(key,{id:rows.size, commandTable:p.readPointer().sub(image.base).toString(), n:0});
    return rows.get(key);
}
Interceptor.attach(va(0x420473), function () {
    const c=this.context, r=row(c.edi.add(0x48).readPointer());
    r.action=c.edi.toString();
    r.pos=v(c.esp.add(0x60)); r.target=v(c.esi.add(0x10)); r.targetVelocity=v(c.eax);
    r.request=c.edi.add(0x48).readPointer().add(0x38).readFloat(); r.aim=v(c.edi.add(0x48).readPointer().add(0x3c)); r.t=Date.now()-start; r.n++;
});
// Additional fields for repeat captures. Both pointers are live at 0x420533.
Interceptor.attach(va(0x420533), function () {
    const c = this.context;
    const r = row(c.edi.add(0x48).readPointer());
    const nav = p => p.add(0x50).readU8() ? v(p.add(0x98)) : null;
    r.primaryRoad = nav(c.ebx);
    r.secondaryRoad = nav(c.eax);
});
Interceptor.attach(va(0x420611), function () {
    const c = this.context;
    row(c.edi.add(0x48).readPointer()).assignedOffset = v(c.eax);
});
Interceptor.attach(va(0x427134), function () {
    const c = this.context;
    const r = row(c.esi.add(0x48).readPointer());
    r.roadCommand = v(c.esp.add(0x30));
});
Interceptor.attach(va(0x427373), function () {
    const c = this.context;
    const r = row(c.esi.add(0x48).readPointer());
    r.clippedCommand = v(c.esp.add(0x2c));
    r.neighbourAvoidance = v(c.esp.add(0x38));
    r.wallAvoidance = v(c.esp.add(0x44));
    r.edgeAvoidance = v(c.esp.add(0x50));
});
Interceptor.attach(va(0x42752d),function () { row(this.context.esi.add(0x48).readPointer()).velocity=v(this.context.eax); });
Interceptor.attach(va(0x4276e4), function () {
    const command = this.context.esi.add(0x48).readPointer();
    const r = row(command);
    r.currentRequest = command.add(0x38).readFloat();
    r.currentAim = v(command.add(0x3c));
    r.currentCommandPoseMs = r.t;
    events.push({ kind: "closeCommand", ms: elapsed(), command: command.toString(), ...r });
});
let prior=-1;
setInterval(() => {
    while (events.length > 0) send({ ms: elapsed(), events: events.splice(0, 16) });
    const count = Array.from(rows.values()).reduce((a, r) => a + r.n, 0);
    if (count !== prior) {
        send({ ms: elapsed(), units: Array.from(rows.values()).slice(-12) });
        prior = count;
    }
}, 500);

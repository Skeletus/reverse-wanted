// Read-only sampling of the original build's speed request at entry and return.
const game = Process.mainModule;
if (game.name.toLowerCase() !== "speed.exe" || Process.arch !== "ia32") throw Error("Expected x86 speed.exe");
const started = Date.now();
const calls = new Map();
Interceptor.attach(game.base.add(0xa5e0), {
    onEnter() {
        const caller = this.returnAddress.sub(game.base).toUInt32();
        const now = Date.now();
        const prior = calls.get(caller);
        if (prior && (now - prior.time < 125 || prior.count >= 32)) return;
        calls.set(caller, { time: now, count: (prior?.count ?? 0) + 1 });
        this.request = this.context.ecx;
        const stack = this.context.esp;
        this.sample = {
            ms: now - started, callerRva: caller, initial: this.request.readFloat(),
            speed: stack.add(4).readFloat(), cap: stack.add(8).readFloat(),
            acceleration: stack.add(12).readFloat(), dt: stack.add(16).readFloat()
        };
    },
    onLeave() {
        if (this.sample) send({...this.sample, out: this.request.readFloat()});
    }
});

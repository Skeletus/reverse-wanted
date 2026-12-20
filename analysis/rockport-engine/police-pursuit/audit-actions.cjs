// Check the executable selector and close-command arithmetic against REA evidence.
const fs = require('node:fs');
const assert = require('node:assert/strict');

const bundle = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const dot = (a, b) => a.reduce((sum, value, i) => sum + value * b[i], 0);
const add = (a, b) => a.map((value, i) => value + b[i]);
const scale = (a, factor) => a.map(value => value * factor);
const length = a => Math.hypot(...a);
const records = bundle.records.filter(record =>
    ['instrument_with_frida', 'frida_session_status'].includes(record.operation));
let checked = 0;

for (const record of records) {
    const messages = record.normalized_result.messages;
    const events = messages.flatMap(message => message.payload?.events ?? []);
    if (events.length === 0) continue;
    assert.equal(record.normalized_result.messages_truncated, false);
    assert.equal(messages.some(message => message.type === 'error'), false);

    const counts = {};
    let speedError = 0;
    let aimError = 0;
    let floorRequests = 0;
    for (const event of events) {
        counts[event.kind] = (counts[event.kind] ?? 0) + 1;
        if (event.kind === 'selection') {
            let selected = event.incumbent;
            let mayExit = event.exit === true;
            for (const candidate of event.candidates) {
                if (candidate.eligible && (mayExit || (selected?.priority ?? 0) <= candidate.priority)) {
                    selected = candidate;
                    mayExit = false;
                }
            }
            assert.equal(selected?.object, event.selected?.object, `goal ${event.goal} at ${event.ms} ms`);
        }
        if (event.kind !== 'closeCommand') continue;

        const command = event.clippedCommand;
        const avoidance = add(add(event.wallAvoidance, event.edgeAvoidance), event.neighbourAvoidance);
        const opposed = -dot(avoidance, command) / length(command);
        let corrected = add(command, avoidance);
        if (opposed > 0.0001) {
            const retained = Math.max(0, Math.min(1, (9.722222 - opposed) * 0.144));
            corrected = add(corrected, scale(avoidance,
                -dot(command, avoidance) / dot(avoidance, avoidance) * (1 - retained)));
        }
        const speed = length(event.velocity);
        const magnitude = length(corrected);
        let request = magnitude;
        if (speed > 0.1 && magnitude > 0.1) {
            const cosine = dot(event.velocity, corrected) / (speed * magnitude);
            request = Math.min(magnitude, Math.max(11.111112,
                125.00001 - (1 - cosine) * speed * 263.88892 / magnitude));
        }
        if (request === 11.111112) floorRequests++;
        speedError = Math.max(speedError, Math.abs(request - event.currentRequest));
        const actual = event.currentAim.map((value, i) => value - event.pos[i]);
        if (magnitude > 0.1 && length(actual) > 0.1) {
            const cosine = dot(actual, corrected) / (length(actual) * magnitude);
            aimError = Math.max(aimError, Math.acos(Math.min(1, Math.max(-1, cosine))) * 180 / Math.PI);
        }
    }
    console.log(JSON.stringify({ evidence: record.evidence_id, counts, floorRequests, speedError, aimError }));
    assert.ok(speedError < 0.001, 'Close speed request diverged');
    assert.ok(aimError < 0.01, 'Close aim direction diverged');
    checked += events.length;
}
assert.ok(checked > 0, 'No pursuit events in the evidence bundle');

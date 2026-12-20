// Convert installed_matrix JSON Lines to a deterministic per-start report.
// Usage: node tools/race-matrix.mjs INPUT.jsonl [OUTPUT.csv]
import { readFileSync, writeFileSync } from 'node:fs';

const [, , source, destination] = process.argv;
if (!source) throw new Error('Provide the M9_MATRIX output path');
const levels = ['Easy', 'Normal', 'Hard'];
const rows = readFileSync(source, 'utf8').trim().split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line));
rows.sort((a, b) => a.id.localeCompare(b.id, 'en') || levels.indexOf(a.level) - levels.indexOf(b.level));
const ids = new Set(rows.map(row => row.id));
const unique = new Set(rows.map(row => row.id + '/' + row.level));
if (unique.size !== rows.length || rows.some(row => !levels.includes(row.level)))
    throw new Error('Invalid or repeated event and difficulty pair');
for (const row of rows.filter(r => r.stop === 'result')) {
    const cars = row.cars;
    const ranks = new Set(cars.map(p => p.rank));
    if (ranks.size !== cars.length || cars.some((p, i) => p.slot !== i || p.rank < 1 || p.rank > cars.length)
        || (cars[0].finish == null && !cars[0].retired) || (row.phase === 'Victory' && cars[0].rank !== 1)
        || row.progress < 0 || row.progress > 1 || row.passed > row.cameras || row.fired > row.scripted)
        throw new Error('Inconsistent terminal result for ' + row.id + ' ' + row.level);
}

const sum = (data, key) => data.reduce((a, r) => a + (r[key] ?? 0), 0);
const tally = (data, key) => data.reduce((t, r) => {
    t[r[key]] = (t[r[key]] ?? 0) + 1;
    return t;
}, {});
const stats = data => {
    const rivals = data.flatMap(r => r.cars?.slice(1) ?? []);
    return {
        events: new Set(data.map(r => r.id)).size,
        starts: data.length,
        results: data.filter(r => r.stop === 'result').length,
        finishes: data.filter(r => r.cars?.[0].finish != null).length,
        wins: data.filter(r => r.phase === 'Victory').length,
        rivals: rivals.length,
        delays: rivals.filter(c => c.stall >= 20).length,
        pending: rivals.filter(c => c.pending >= 20).length,
        cars: sum(data, 'traffic'),
        patrols: sum(data, 'patrols'),
        pursuits: sum(data, 'pursuits'),
        seconds: Math.round(sum(data, 'elapsed')),
        worker_s: Math.round(sum(data, 'wall')),
    };
};
const grouped = key => Object.fromEntries([...new Set(rows.map(r => r[key]))]
    .map(k => [k, stats(rows.filter(r => r[key] === k))]));
console.table({ ...grouped('mode'), ...grouped('level'), total: stats(rows) });
console.log('Stops', tally(rows, 'stop'));
console.log('Results', tally(rows.filter(r => r.stop === 'result'), 'phase'));
console.log('No result', rows.filter(r => r.stop !== 'result').map(r => [r.id, r.level, r.stop, r.error]));

function flatten(r) {
    const out = {
        event: r.id, mode: r.mode, difficulty: r.level, attempt: r.start, fresh: r.fresh,
        stop: r.stop, phase: r.phase, seconds: r.elapsed?.toFixed(2),
        progress_pct: r.progress == null ? '' : (r.progress * 100).toFixed(2),
        course_m: r.length, laps: r.laps,
        gates: r.gates, cameras: r.cameras, passed: r.passed, scripted: r.scripted,
        triggered: r.fired, lane_taps: r.taps, civilians: r.traffic, patrols: r.patrols,
        pursuits: r.pursuits, ticks: r.ticks,
        simulation_wall_s: r.sim_wall?.toFixed(3), worker_s: r.wall.toFixed(3), error: r.error,
    };
    for (let slot = 0; slot < 4; slot++) {
        const p = r.cars?.[slot];
        const put = (name, value) => { out['s' + slot + '_' + name] = value; };
        put('car', p?.car);
        put('rank', p?.rank);
        put('state', p && (p.retired ?? (p.finish != null ? 'Finished' : p.action)));
        put('finish_s', p?.finish?.toFixed(2));
        put('score', p?.score?.toFixed(1));
        put('lap', p?.lap);
        put('gate', p?.gate);
        put('m', p?.m);
        put('kmh', p?.kmh);
        put('xyz', p?.at.join(' '));
        put('delay_s', p?.stall);
        put('delay_xyz', p && p.stall >= 20 ? p.near.join(' ') : '');
        put('pending_s', p?.pending);
    }
    return out;
}
function cell(value) {
    const text = String(value ?? '');
    return /[",\r\n]/.test(text) ? '"' + text.replaceAll('"', '""') + '"' : text;
}
if (destination) {
    if (rows.length === 0 || rows.length !== ids.size * levels.length)
        throw new Error('Each event requires all three difficulties');
    const sheet = rows.map(flatten);
    const records = [Object.keys(sheet[0]), ...sheet.map(Object.values)];
    writeFileSync(destination, records.map(record => record.map(cell).join(',')).join('\n') + '\n');
}

// Run with Node from the workspace root. Supply the runtime lib test log
// followed by one or more fleet logs. Use --nocapture for both test binaries.
import { readFileSync, writeFileSync } from "node:fs";

const [unitLog, ...runs] = process.argv.slice(2);
if (!unitLog || !runs.length) throw Error("Expected a unit log and fleet logs");
const read = file => readFileSync(file, "utf8").replaceAll("\r", "");
const rows = file => read(file).trim().split("\n").map(line => line.split(","));
const baseline = rows(new URL("m8-junction-comparison.csv", import.meta.url)).slice(1);
const replay = rows(unitLog).filter(row => row.length === 13);
const comparison = ["unit,pose_ms,original_mps,prior_mps,current_mps,prior_aim_error_deg,current_aim_error_deg,mode"];
const errors = [];
for (const [unit, time, original, , speed, , aim] of baseline) {
    const matches = replay.filter(r => r[0] === time && r[12] === unit);
    const first = matches[0];
    if (!first || matches.some(r => r[2] !== first[2] || r[5] !== first[5] || r[11] !== first[11]))
        throw Error(`Missing or inconsistent pose ${unit} at ${time}`);
    comparison.push([unit, time, original, speed, first[2], aim, first[5], first[11]].join(","));
    errors.push([Number(first[5]), Math.abs(original - first[2])]);
}
if (errors.length !== 75) throw Error("Unexpected pose count");
const mean = i => errors.reduce((sum, row) => sum + row[i], 0) / errors.length;
console.log({ meanDegrees: mean(0), maxDegrees: Math.max(...errors.map(r => r[0])), meanMps: mean(1) });

const summary = ["run,lane,heat,traffic_density,peak_units,within_30m_s,max_nearest_gap_m,rejoining_car_s,step_time,moving_s,moving_within_30m_s"];
for (const file of runs) {
    const text = read(file);
    const name = file.split(/[\\/]/).pop().replace(/^m8f-|\.log$/g, "");
    const results = [...text.matchAll(/^peak (\d+), within 30 m ([\d.]+) s, largest gap ([\d.]+) m, rejoining ([\d.]+) car-seconds, step time (\S+)\s+(\d+) Heat (\d+): moving above 5 m\/s ([\d.]+) s, tracked within 30 m while moving ([\d.]+) s/gm)];
    if (!results.length || results.length !== (text.match(/^peak \d+, within/gm) || []).length)
        throw Error("Missing or interleaved summaries in " + file);
    for (const [, units, close, gap, rejoin, cost, lane, heat, moving, tracking] of results) {
        // These are the fixed scenarios in installed_sustained_{fleet,traffic}.
        summary.push([name, lane, heat, {4: 0.4, 5: 0.85}[heat] ?? 0, units, close,
            gap, rejoin, cost, moving, tracking].join(","));
    }
    console.log(name, results.length, "runs,", (text.match(/support reset at/g) || []).length, "resets");
}
for (const [suffix, lines] of [["comparison", comparison], ["runs", summary]]) {
    writeFileSync(new URL(`m8-fidelity-${suffix}.csv`, import.meta.url), lines.join("\n") + "\n");
}

// Read a 640 x 360 RGB24 raw video and report paired rear lamp centroids.
// Run with node measure.cjs heat|rockport input.rgb output.csv
const fs = require('node:fs')
const [source, input, output] = process.argv.slice(2)
if (!['heat', 'rockport'].includes(source) || !input || !output) {
  throw Error('Expected heat|rockport input.rgb output.csv')
}
const file = fs.openSync(input, 'r')
const frame = Buffer.alloc(640 * 360 * 3)
const rows = ['frame,seconds,lamp_span_px,center_x_px,center_y_px,roll_deg']
const maxWidth = source === 'heat' ? 245 : 202

function lamps() {
  const mask = new Uint8Array(640 * 360)
  for (let y = 185; y < 322; y++) {
    for (let x = 143; x < 490; x++) {
      const i = y * 640 + x
      const j = i * 3
      if (frame[j] > 95 && frame[j] - Math.max(frame[j + 1], frame[j + 2]) > 45) mask[i] = 1
    }
  }
  const spots = []
  for (let i = 185 * 640; i < 322 * 640; i++) {
    if (!mask[i]) continue
    const queue = [i]
    mask[i] = 0
    let sx = 0, sy = 0
    for (const p of queue) {
      sx += p % 640
      sy += Math.floor(p / 640)
      for (const n of [p - 1, p + 1, p - 640, p + 640]) {
        if (mask[n]) {
          mask[n] = 0
          queue.push(n)
        }
      }
    }
    const size = queue.length
    if (size >= 7) spots.push({ x: sx / size, y: sy / size, size })
  }
  return spots
}

function pair(spots) {
  let best = -1, result = ['', '', '', '']
  for (const a of spots) {
    for (const b of spots) {
      const dx = b.x - a.x, dy = b.y - a.y
      const x = (a.x + b.x) / 2, y = (a.y + b.y) / 2
      if (dx < 62 || dx > maxWidth || Math.abs(dy) > dx * 0.22 || x < 218 || x > 412) continue
      const score = Math.min(a.size, b.size) / Math.max(a.size, b.size) ** 0.45
        / (1 + Math.abs(x - 320) / 70 + Math.abs(y - 260) / 80)
      if (score > best) {
        best = score
        result = [Math.hypot(dx, dy), x, y, Math.atan2(dy, dx) * 180 / Math.PI].map(v => v.toFixed(2))
      }
    }
  }
  return result
}

for (let n = 0; fs.readSync(file, frame) === frame.length; n++) {
  const t = source === 'heat' ? n * 1001 / 60000 : n / 60
  rows.push([n, t.toFixed(4), ...pair(lamps())].join(','))
}
fs.closeSync(file)
fs.writeFileSync(output, rows.join('\n') + '\n', { flag: 'wx' })

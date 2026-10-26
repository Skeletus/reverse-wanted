//! Read-only raw installed collision inspection at three retained wheel-query misses.
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
fn cross(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}
fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
    let out = Path::new("analysis/m6.1.5/map-fidelity/resumed-validation");
    let mut file = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let entries = nfsmw_formats::scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        file.metadata()?.len() as usize,
    )?;
    let queries = [
        [1648.3282f32, 92.34552, -119.71758],
        [1648.0554, 92.42383, -120.19159],
        [1648.0363, 92.421906, -120.20564],
    ];
    let mut result = File::create(out.join("sector311-query-original-collision.tsv"))?;
    writeln!(result,"query\tsection\tsection_offset\ttriangle\tinstance\tmodel\tflags\tmaterial\tcontains_xz\theight\tnearest_edge_distance_xz\tnearest_edge_height\tviewer_vertices")?;
    let mut counts = [0; 3];
    let mut raw_counts = [0; 3];
    let mut nearest = [(f32::INFINITY, 0, 0); 3];
    let mut total = 0;
    let mut errors = Vec::new();
    for e in entries {
        file.seek(SeekFrom::Start(e.stream_offset as u64))?;
        let mut bytes = vec![0; e.stream_bytes];
        file.read_exact(&mut bytes)?;
        let geometry = match nfsmw_formats::collision::parse_sector(&bytes, e.stream_offset) {
            Ok(g) => g,
            Err(err) => {
                errors.push(format!("{}:{err}", e.id));
                continue;
            }
        };
        for (index, t) in geometry.triangles.iter().enumerate() {
            total += 1;
            let p = t.vertices.map(|p| [p[2], p[1], p[0]]);
            let ab = [p[1][0] - p[0][0], p[1][2] - p[0][2]];
            let ac = [p[2][0] - p[0][0], p[2][2] - p[0][2]];
            let den = cross(ab, ac);
            if den.abs() < 1e-7 {
                continue;
            }
            for (qi, q) in queries.iter().enumerate() {
                let minx = p.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
                let maxx = p.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
                let minz = p.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
                let maxz = p.iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
                if q[0] < minx - 1. || q[0] > maxx + 1. || q[2] < minz - 1. || q[2] > maxz + 1. {
                    continue;
                }
                let delta = [q[0] - p[0][0], q[2] - p[0][2]];
                let u = cross(delta, ac) / den;
                let v = cross(ab, delta) / den;
                let contains = u >= -1e-5 && v >= -1e-5 && u + v <= 1.00001;
                let height = p[0][1] + u * (p[1][1] - p[0][1]) + v * (p[2][1] - p[0][1]);
                let mut edge = f32::INFINITY;
                let mut edge_y = 0.;
                for j in 0..3 {
                    let a = p[j];
                    let b = p[(j + 1) % 3];
                    let d = [b[0] - a[0], b[2] - a[2]];
                    let ap = [q[0] - a[0], q[2] - a[2]];
                    let n = d[0] * d[0] + d[1] * d[1];
                    let fraction = if n > 0. {
                        ((ap[0] * d[0] + ap[1] * d[1]) / n).clamp(0., 1.)
                    } else {
                        0.
                    };
                    let offset = sub(ap, [d[0] * fraction, d[1] * fraction]);
                    let distance = (offset[0] * offset[0] + offset[1] * offset[1]).sqrt();
                    if distance < edge {
                        edge = distance;
                        edge_y = a[1] + (b[1] - a[1]) * fraction;
                    }
                }
                if contains {
                    raw_counts[qi] += 1;
                    if t.flags & 8 == 0 && height <= q[1] + 1. && height >= q[1] - 750. {
                        counts[qi] += 1;
                    }
                }
                if t.flags & 8 == 0 && (edge_y - q[1]).abs() < 2. && edge < nearest[qi].0 {
                    nearest[qi] = (edge, e.id, index)
                }
                if contains || edge < 0.5 {
                    writeln!(result,"{qi}\t{}\t{}\t{index}\t{}\t{}\t{}\t{:08x}\t{contains}\t{height}\t{edge}\t{edge_y}\t{p:?}",e.id,e.stream_offset,t.instance_index,t.model_id,t.flags,t.material_key)?;
                }
            }
        }
    }
    let summary=format!("all_directory_entries_checked=true decoded_triangles={total} parse_errors={errors:?}\nqueries={queries:?}\nall_horizontal_containing_counts={raw_counts:?}\nnonflag8_containing_height_minus750_plus1_counts={counts:?}\nnearest_nonflag8_roadheight_edge=(horizontal_distance,section,triangle): {nearest:?}\nExact production barycentric tolerance copied for diagnosis; broad +1m interval is deliberately more permissive than the wheel upward extent. No query or asset mutation.\n");
    std::fs::write(out.join("sector311-query-original-summary.txt"), &summary)?;
    println!("{summary}");
    Ok(())
}

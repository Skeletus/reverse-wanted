//! Run from the workspace root with NFS_MW_ROOT set. Audit the same scenery
//! as streaming, excluding the global sky and aircraft package.
use glam::{Vec2, Vec3};
use rockport_assets::sector::SectorLoader;
use std::io::{BufWriter, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::var("NFS_MW_ROOT")?;
    let mut loader = SectorLoader::new(std::path::Path::new(&root))?;
    let sectors = loader.streaming_inventory()?;
    std::fs::create_dir_all("target")?;
    let mut out = BufWriter::new(std::fs::File::create("target/g10-inventory.tsv")?);
    writeln!(out, "sector\tname\tcx\tcy\tcz\tex\tey\tez\twidth\theight\ttriangles\tarea_m2\tvertical_fraction\thorizontal_fraction\ttexels_per_m\trole")?;
    let mut count = 0;
    for (i, sector) in sectors.iter().enumerate() {
        let (scene, _, _) = loader.load(sector.id)?;
        for mesh in scene.meshes {
            // Draws can share a vertex stream. Use indexed positions only.
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            let (mut area, mut vertical, mut horizontal, mut uv_area) = (0., 0., 0., 0.);
            for tri in mesh.indices.chunks_exact(3) {
                let vertices = [tri[0], tri[1], tri[2]].map(|j| &mesh.vertices[j as usize]);
                let [a, b, c] = vertices.map(|v| Vec3::from_array(v.position));
                lo = lo.min(a).min(b).min(c);
                hi = hi.max(a).max(b).max(c);
                let n = (b - a).cross(c - a);
                let twice_area = n.length();
                if twice_area == 0. {
                    continue;
                }
                area += twice_area;
                // Area-weighted geometric orientation, independent of winding.
                let y = n.y.abs() / twice_area;
                if y < 0.25 {
                    vertical += twice_area;
                } else if y > 0.9 {
                    horizontal += twice_area;
                }
                let [u, v, w] = vertices.map(|v| Vec2::from_array(v.uv));
                uv_area += (v - u).perp_dot(w - u).abs();
            }
            let [x, y, z] = ((lo + hi) * 0.5).to_array();
            let [ex, ey, ez] = ((hi - lo) * 0.5).to_array();
            let denominator = area.max(f32::MIN_POSITIVE);
            let width = mesh.texture.width;
            let height = mesh.texture.height;
            let density = (uv_area / denominator * width as f32 * height as f32).sqrt();
            let role = nfsmw_render::graphics::material_role(&mesh.name);
            writeln!(out, "{}\t{}\t{x:.3}\t{y:.3}\t{z:.3}\t{ex:.3}\t{ey:.3}\t{ez:.3}\t{width}\t{height}\t{}\t{:.3}\t{:.3}\t{:.3}\t{density:.2}\t{role}",
                sector.id, mesh.name, mesh.indices.len()/3, area * 0.5,
                vertical / denominator, horizontal / denominator)?;
            count += 1;
        }
        out.flush()?;
        if (i + 1) % 25 == 0 || i + 1 == sectors.len() {
            eprintln!("{}/{} sectors, {count} draws", i + 1, sectors.len());
        }
    }
    Ok(())
}

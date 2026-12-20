//! Calibrate and validate every installed civilian carrier, including aliases.
//! cargo run --offline -p rockport-assets --example civilian_lamp_inventory > lenses.csv
use glam::{Vec2, Vec3, Vec3Swizzles};
use nfsmw_render::{Mesh, Scene};
use rockport_assets::{
    civilian_lamps::{calibrate, Kind, Lens},
    vehicles::{self, Role, Source, CIVILIAN},
};
use std::{collections::BTreeSet, error::Error, path::Path};

// Measure against the source plates, independently of the clipping routine.
// Work in projection to include the step along Z used to avoid depth ties.
struct Plate<'a> {
    mesh: &'a Mesh,
    ids: [usize; 3],
    p: [Vec3; 3],
}

impl Plate<'_> {
    fn hit(&self, point: Vec3) -> Option<(f32, Vec2)> {
        let [a, b, c] = self.p;
        let (e, f) = (b - a, c - a);
        let area = e.xy().perp_dot(f.xy());
        if area.abs() < 1e-10 {
            return None;
        }
        let q = point.xy() - a.xy();
        let s = q.perp_dot(f.xy()) / area;
        let t = e.xy().perp_dot(q) / area;
        if s < -0.0001 || t < -0.0001 || s + t > 1.0001 {
            return None;
        }
        let [u, v, w] = self.ids.map(|i| Vec2::from(self.mesh.vertices[i].uv));
        Some((a.z + e.z * s + f.z * t, u * (1. - s - t) + v * s + w * t))
    }
}

fn plates<'a>(scene: &'a Scene, lens: &Lens) -> Vec<Plate<'a>> {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = -min;
    for v in &lens.mesh.vertices {
        min = min.min(v.position.into());
        max = max.max(v.position.into());
    }
    let margin = Vec3::new(0.001, 0.001, 0.01);
    let mut out = Vec::new();
    for mesh in &scene.meshes {
        if !mesh.name.ends_with("_KIT00_BODY_A::BODY_DULL_PLASTIC") {
            continue;
        }
        for tri in mesh.indices.chunks_exact(3) {
            let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let p = ids.map(|i| Vec3::from(mesh.vertices[i].position));
            let [a, b, c] = p;
            if a.min(b).min(c).cmpgt(max + margin).any()
                || a.max(b).max(c).cmplt(min - margin).any()
            {
                continue;
            }
            out.push(Plate { mesh, ids, p });
        }
    }
    out
}

fn check(scene: &Scene, lens: &Lens) -> Result<(f32, f32, u32, u32), Box<dyn Error>> {
    let source = plates(scene, lens);
    let direction = if matches!(lens.kind, Kind::Head | Kind::FrontSignal) {
        -1.
    } else {
        1.
    };
    if lens.origin.x * lens.side as f32 <= 0.
        || !lens.normal.is_normalized()
        || lens.normal.z * direction <= 0.
    {
        return Err("bad orientation".into());
    }
    let mut area = 0.;
    let mut largest = 0f32;
    let mut pixel = [0; 2];
    let mut sample = |p: Vec3| -> Result<(), Box<dyn Error>> {
        let (gap, uv, mesh) = source
            .iter()
            .filter_map(|plate| {
                let (z, uv) = plate.hit(p)?;
                Some(((p.z - z) * direction, uv, plate.mesh))
            })
            .min_by(|a, b| (a.0 - 0.0025).abs().total_cmp(&(b.0 - 0.0025).abs()))
            .ok_or_else(|| format!("no supporting body triangle at {p:?}"))?;
        if !(0.00245..0.00255).contains(&gap) {
            return Err(format!("lamp registration error at {p:?}, gap {gap} m").into());
        }
        largest = largest.max(gap);
        pixel = [
            (uv.x.rem_euclid(1.) * mesh.texture.width as f32) as u32,
            (uv.y.rem_euclid(1.) * mesh.texture.height as f32) as u32,
        ];
        Ok(())
    };
    for v in &lens.mesh.vertices {
        if !Vec3::from(v.normal).is_normalized() || !v.uv.iter().all(|t| (0. ..=1.).contains(t)) {
            return Err("invalid surface attributes".into());
        }
        sample(v.position.into())?;
    }
    for tri in lens.mesh.indices.chunks_exact(3) {
        let [a, b, c] =
            [tri[0], tri[1], tri[2]].map(|i| Vec3::from(lens.mesh.vertices[i as usize].position));
        let signed = (b - a).cross(c - a).z * direction;
        if signed <= 0. {
            return Err("inverted or degenerate aperture".into());
        }
        area += signed * 0.5;
        sample((a + b + c) / 3.)?;
    }
    sample(lens.origin)?;
    Ok((area, largest, pixel[0], pixel[1]))
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::var("NFS_MW_ROOT")?;
    let source = Source::open(Path::new(&root))?;
    let attributes = source.attributes()?;
    let mut unique = BTreeSet::new();
    let mut total = 0;
    let mut triangles = 0;
    let mut largest = 0f32;
    let mut failures = 0;
    println!("definition,carrier,circuit,side,x_m,y_m,z_m,nx,ny,nz,atlas_x,atlas_y,triangles,projected_cm2,max_axial_gap_mm");
    for &d in CIVILIAN {
        unique.insert(d.model_name);
        let model = source.model(d, &vehicles::profile(&attributes, d)?)?;
        let lenses = calibrate(d.model_name, &model.scene);
        let optics = model
            .scene
            .meshes
            .iter()
            .find(|m| m.name.ends_with("::CIVILIAN_OPTICS"))
            .ok_or_else(|| format!("{} has no optics draw", d.name))?;
        let expected: usize = lenses.iter().map(|l| l.mesh.indices.len()).sum();
        if optics.indices.len() != expected {
            return Err(format!("{} assembly count mismatch", d.name).into());
        }
        for side in [-1, 1] {
            for kind in [
                Kind::Head,
                Kind::Tail,
                Kind::FrontSignal,
                Kind::RearSignal,
                Kind::Reverse,
            ] {
                let required =
                    d.role == Role::Powered || !matches!(kind, Kind::Head | Kind::FrontSignal);
                if required != lenses.iter().any(|l| l.kind == kind && l.side == side) {
                    return Err(
                        format!("{} missing or unexpected {kind:?} side {side}", d.name).into(),
                    );
                }
            }
        }
        for lens in lenses {
            let (area, gap, u, v) = match check(&model.scene, &lens) {
                Ok(result) => result,
                Err(e) => {
                    eprintln!("{} {:?} {}: {e}", d.name, lens.kind, lens.side);
                    failures += 1;
                    continue;
                }
            };
            let n = lens.mesh.indices.len() / 3;
            let [x, y, z] = lens.origin.to_array();
            let [nx, ny, nz] = lens.normal.to_array();
            println!("{},{},{:?},{},{x:.5},{y:.5},{z:.5},{nx:.4},{ny:.4},{nz:.4},{u},{v},{n},{:.2},{:.4}",d.name,d.model_name,lens.kind,lens.side,area*10000.,gap*1000.);
            largest = largest.max(gap);
            total += 1;
            triangles += n;
        }
    }
    eprintln!("{} definitions, {} carriers, {total} lenses, {triangles} triangles, max axial gap {:.4} mm",CIVILIAN.len(),unique.len(),largest*1000.);
    if failures != 0 {
        return Err(format!("{failures} invalid lenses").into());
    }
    Ok(())
}

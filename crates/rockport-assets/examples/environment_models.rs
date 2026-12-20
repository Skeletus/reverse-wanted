//! Build original street furniture from measured envelopes and a turned profile.
//! Geometry, colors and coating are authored here. The installed assets supply
//! only stable catalog bindings. Existing custom file mappings take priority.
use glam::{Mat3, Mat4, Vec3};
use nfsmw_render::{DrivingFrame, Mesh, Options, Scene, Texture, Vertex};
use rockport_assets::sector::SectorLoader;
use serde_json::{json, Value};
use std::{
    env,
    error::Error,
    f32::consts::FRAC_PI_2,
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Ring = (f32, f32, u32); // elevation, radius, sRGB of the band ending here
const RUBBER: u32 = 0x262729;
const STEEL: u32 = 0x7a8482;
const WHITE: u32 = 0xe6e2cf;
const ORANGE: u32 = 0xe65a12;
const RED: u32 = 0x9f3024;
const YELLOW: u32 = 0xd8a22b;
const PATINA: u32 = 0x284263;

struct Design {
    disk: u32,
    solid: &'static str,
    name: &'static str,
    profile: &'static [Ring],
}

const DESIGNS: &[Design] = &[
    Design {
        disk: 126,
        solid: "XO_TRASHCAN_1B_00",
        name: "street-bin",
        profile: &[
            (0., 0., 0),
            (0., 0.31, RUBBER),
            (0.07, 0.34, RUBBER),
            (0.1, 0.32, STEEL),
            (0.83, 0.34, PATINA),
            (0.86, 0.36, STEEL),
            (0.88, 0.36, PATINA),
            (0.896, 0.265, 0x303744),
            (1.125, 0.265, 0x10141c),
            (1.128, 0.36, 0x1b222e),
            (1.175, 0.36, PATINA),
            (1.215, 0.33, 0x364c6d),
            (1.25, 0.20, PATINA),
            (1.25, 0., PATINA),
        ],
    },
    Design {
        disk: 147,
        solid: "XO_GARBAGECANA_1B_00",
        name: "galvanized-bin",
        profile: &[
            (0., 0., 0),
            (0., 0.305, 0x454747),
            (0.04, 0.31, STEEL),
            (0.055, 0.295, 0x596763),
            (0.82, 0.35, 0x929995),
            (0.845, 0.36, STEEL),
            (0.885, 0.365, RUBBER),
            (0.9, 0.37, STEEL),
            (0.95, 0.34, 0x9ba3a0),
            (0.97, 0.18, STEEL),
            (0.98, 0.09, 0x545957),
            (1.02, 0.065, STEEL),
            (1.02, 0., STEEL),
        ],
    },
    Design {
        disk: 1578,
        solid: "XO_GARBAGECANC_1B_00",
        name: "graphite-bin",
        profile: &[
            (0., 0., 0),
            (0., 0.29, RUBBER),
            (0.05, 0.30, 0x3a4146),
            (0.08, 0.29, 0x45484a),
            (0.78, 0.34, 0x333639),
            (0.8, 0.35, 0x51575b),
            (0.84, 0.35, 0x2e3032),
            (0.87, 0.36, 0x434547),
            (0.91, 0.27, 0x434547),
            (0.89, 0.25, RUBBER),
            (0.75, 0.22, 0x171719),
            (0.75, 0., 0x121313),
        ],
    },
    Design {
        disk: 143,
        solid: "XO_BOLLARDA_1B_CK_00",
        name: "stone-bollard",
        profile: &[
            (0., 0., 0),
            (0., 0.24, 0x66635c),
            (0.09, 0.24, 0x696a64),
            (0.13, 0.218, 0x93938d),
            (0.79, 0.139, 0x777871),
            (0.807, 0.118, 0x55544e),
            (0.844, 0.118, 0x333531),
            (0.858, 0.135, 0x686961),
            (0.954, 0.115, 0x8d8b82),
            (0.99, 0.093, 0x909086),
            (1.01, 0.068, STEEL),
            (1.01, 0., 0x494f50),
        ],
    },
    Design {
        disk: 152,
        solid: "XO_PILON_1B_CK_00",
        name: "flex-post",
        profile: &[
            (0., 0., 0),
            (0., 0.16, RUBBER),
            (0.044, 0.16, RUBBER),
            (0.056, 0.146, 0x45403a),
            (0.069, 0.087, RUBBER),
            (0.12, 0.061, ORANGE),
            (0.55, 0.055, ORANGE),
            (0.65, 0.054, WHITE),
            (0.72, 0.053, ORANGE),
            (0.85, 0.052, WHITE),
            (0.97, 0.052, ORANGE),
            (0.98, 0.038, 0xff7b1c),
            (0.98, 0., ORANGE),
        ],
    },
    Design {
        disk: 154,
        solid: "XO_CRASHBARRELA_1B_00",
        name: "crash-barrel",
        profile: &[
            (-0.025, 0., 0),
            (-0.025, 0.57, RUBBER),
            (0.065, 0.6, RUBBER),
            (0.10, 0.585, 0xa37125),
            (0.716, 0.6, YELLOW),
            (0.727, 0.665, 0x946826),
            (0.79, 0.694, 0xca8e28),
            (1.46, 0.724, YELLOW),
            (1.53, 0.711, 0xb68a29),
            (1.54, 0.736, RUBBER),
            (1.63, 0.741, 0x303236),
            (1.652, 0.704, 0x434245),
            (1.676, 0.708, RUBBER),
            (1.78, 0.68, 0x343537),
            (1.91, 0.41, 0x37393b),
            (1.935, 0.16, RUBBER),
            (1.96, 0.145, 0x444445),
            (1.96, 0., RUBBER),
        ],
    },
    Design {
        disk: 154,
        solid: "XS_ORANGEBUMPER_1B_00",
        name: "construction-drum",
        profile: &[
            (-0.035, 0., 0),
            (-0.035, 0.508, 0x7d3518),
            (0.037, 0.515, 0x9c431e),
            (0.063, 0.49, 0xb64d21),
            (0.09, 0.435, ORANGE),
            (0.36, 0.426, ORANGE),
            (0.57, 0.409, WHITE),
            (0.74, 0.395, ORANGE),
            (0.96, 0.38, WHITE),
            (1.09, 0.37, ORANGE),
            (1.26, 0.36, WHITE),
            (1.285, 0.36, ORANGE),
            (1.32, 0.34, 0xdc611c),
            (1.33, 0., ORANGE),
        ],
    },
    Design {
        disk: 219,
        solid: "XO_BARRELREDW_1B_WH_00",
        name: "ribbed-drum",
        profile: &[
            (0., 0., 0),
            (0., 0.46, 0x57291e),
            (0.04, 0.46, 0x87281e),
            (0.055, 0.443, 0x64251a),
            (0.47, 0.443, RED),
            (0.49, 0.464, 0x872821),
            (0.53, 0.464, RED),
            (0.55, 0.443, 0xc95944),
            (0.595, 0.443, RED),
            (0.918, 0.443, 0xcccac0),
            (0.96, 0.443, RED),
            (0.98, 0.464, 0x872821),
            (1.02, 0.464, RED),
            (1.04, 0.443, 0xc95944),
            (1.445, 0.443, RED),
            (1.46, 0.464, 0x872821),
            (1.5, 0.464, 0xab4b39),
            (1.5, 0.431, STEEL),
            (1.467, 0.421, 0x872821),
            (1.467, 0., RED),
        ],
    },
    Design {
        disk: 126,
        solid: "XO_HYDRANTA_1A_BK_00",
        name: "cast-hydrant",
        profile: &[
            (0., 0., 0),
            (0., 0.22, RUBBER),
            (0.075, 0.22, 0x782c24),
            (0.098, 0.158, RED),
            (0.2, 0.147, 0xb83729),
            (0.24, 0.174, 0x872920),
            (0.29, 0.174, RED),
            (0.31, 0.15, 0xc24130),
            (0.79, 0.15, RED),
            (0.81, 0.185, 0x85271e),
            (0.85, 0.185, RED),
            (0.87, 0.156, 0xc54c33),
            (0.916, 0.15, RED),
            (0.975, 0.108, 0xbe3928),
            (0.999, 0.063, 0xc34939),
            (1.065, 0.054, STEEL),
            (1.065, 0., STEEL),
        ],
    },
];

#[derive(Default)]
struct Geometry {
    vertices: Vec<[f32; 11]>,
    indices: Vec<u32>,
}

impl Geometry {
    fn turn(&mut self, rings: &[Ring], sides: u32, origin: Vec3, rotation: Mat3, shape: &str) {
        for edge in rings.windows(2) {
            let (y0, r0, _) = edge[0];
            let (y1, r1, color) = edge[1];
            let rgb = Vec3::new(
                ((color >> 16) & 255) as f32,
                ((color >> 8) & 255) as f32,
                (color & 255) as f32,
            );
            let rgb = (rgb / 255.).powf(2.2);
            let start = self.vertices.len() as u32;
            for i in 0..=sides {
                let u = i as f32 / sides as f32;
                let (sin, cos) = (u * std::f32::consts::TAU).sin_cos();
                let square =
                    shape == "stone-bollard" || (shape == "construction-drum" && y1 <= 0.063);
                let curve = if square {
                    (cos.powi(8) + sin.powi(8)).powf(-0.125)
                } else {
                    1.
                };
                let outward = if square {
                    Vec3::new(cos.powi(7), 0., sin.powi(7)).normalize()
                } else {
                    Vec3::new(cos, 0., sin)
                };
                let n = rotation * (outward * (y1 - y0) + Vec3::Y * (r0 - r1)).normalize();
                for (y, r) in [(y0, r0), (y1, r1)] {
                    let p = origin + rotation * Vec3::new(cos * r * curve, y, sin * r * curve);
                    let color = rgb * (0.72 + 0.28 * (p.y * 4.).clamp(0., 1.));
                    self.vertices.push([
                        p.x,
                        p.y,
                        p.z,
                        n.x,
                        n.y,
                        n.z,
                        u,
                        1. - y * 0.5,
                        color.x,
                        color.y,
                        color.z,
                    ]);
                }
                if i < sides {
                    let j = start + 2 * i;
                    if r0 > 0. {
                        self.indices.extend([j, j + 1, j + 2]);
                    }
                    if r1 > 0. {
                        self.indices.extend([j + 2, j + 1, j + 3]);
                    }
                }
            }
        }
    }
}

fn coating(name: &str) -> Result<Vec<u8>> {
    let mut seed = 0x9234_8759u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    let mut image = image::RgbImage::new(256, 256);
    for x in 0..256 {
        let mut streak = 0;
        for y in 0..256 {
            if draw() < 2 {
                streak = draw() / 6;
            }
            let height = (256 - y) as f32 / 128.;
            let mut v = 254 - draw() / 16 - streak;
            if height < 0.08 {
                v = v.saturating_sub(draw() / 6);
            }
            if name == "crash-barrel"
                && (1.14..1.42).contains(&height)
                && ((x + y / 2) % 28 < 13 || !(1.16..1.40).contains(&height))
            {
                v = v / 6;
            }
            if (name == "galvanized-bin" || name == "street-bin")
                && (0.16..0.74).contains(&height)
                && x % 8 < 2
            {
                v = v.saturating_sub(if x % 8 == 0 { 70 } else { 33 });
            }
            image.put_pixel(x, y, image::Rgb([v, v, v.saturating_sub(streak / 4)]));
            streak = streak.saturating_sub(3);
        }
    }
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageOutputFormat::Png)?;
    Ok(png.into_inner())
}

fn model(design: &Design) -> Result<Vec<u8>> {
    let coating = coating(design.name)?;
    let mut bin = Vec::new();
    let mut views = vec![];
    let mut accessors = vec![];
    let mut nodes = vec![];
    let mut meshes = vec![];
    for (lod, sides) in [24, 12, 8].into_iter().enumerate() {
        let mut g = Geometry::default();
        g.turn(
            design.profile,
            sides,
            Vec3::ZERO,
            Mat3::IDENTITY,
            design.name,
        );
        if design.name == "construction-drum" || design.name == "street-bin" {
            let drum = design.name == "construction-drum";
            let (height, radius, paint) = if drum {
                (0.16, 0.026, 0xb7441d)
            } else {
                (0.26, 0.043, PATINA)
            };
            let upright = [
                (0., radius, 0),
                (height, radius, paint),
                (height, 0., paint),
            ];
            for side in [-1., 1.] {
                let at = if drum {
                    Vec3::new(side * 0.19, 1.31, 0.)
                } else {
                    Vec3::new(side * 0.31, 0.88, 0.)
                };
                g.turn(&upright, sides.min(8), at, Mat3::IDENTITY, "");
            }
            if drum {
                g.turn(
                    &[(0., 0.026, 0), (0.4, 0.026, paint)],
                    sides.min(8),
                    Vec3::new(-0.2, 1.46, 0.),
                    Mat3::from_rotation_z(-FRAC_PI_2),
                    "",
                );
            }
        }
        if design.name == "cast-hydrant" {
            let pipe = [
                (0., 0.072, 0),
                (0.19, 0.072, RED),
                (0.21, 0.096, 0x8e231d),
                (0.24, 0.096, RED),
                (0.25, 0.086, 0x772821),
                (0.275, 0.084, STEEL),
                (0.285, 0.04, RUBBER),
                (0.306, 0.04, STEEL),
                (0.306, 0., STEEL),
            ];
            for rotation in [
                Mat3::from_rotation_x(FRAC_PI_2),
                Mat3::from_rotation_x(-FRAC_PI_2),
                Mat3::from_rotation_z(FRAC_PI_2),
            ] {
                g.turn(&pipe, sides.min(10), Vec3::Y * 0.59, rotation, "");
            }
        }
        let v = views.len();
        let a = accessors.len();
        views.push(json!({"buffer":0,"byteOffset":bin.len(),"byteLength":g.vertices.len()*44,"byteStride":44,"target":34962}));
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for vertex in &g.vertices {
            let p = Vec3::from_slice(vertex);
            lo = lo.min(p);
            hi = hi.max(p);
            for n in vertex {
                bin.extend(n.to_le_bytes());
            }
        }
        views.push(json!({"buffer":0,"byteOffset":bin.len(),"byteLength":g.indices.len()*4,"target":34963}));
        for index in &g.indices {
            bin.extend(index.to_le_bytes());
        }
        for (offset, ty) in [(0, "VEC3"), (12, "VEC3"), (24, "VEC2"), (32, "VEC3")] {
            accessors.push(json!({"bufferView":v,"byteOffset":offset,"componentType":5126,"count":g.vertices.len(),"type":ty}));
        }
        accessors[a]["min"] = json!(lo.to_array());
        accessors[a]["max"] = json!(hi.to_array());
        accessors.push(
            json!({"bufferView":v+1,"componentType":5125,"count":g.indices.len(),"type":"SCALAR"}),
        );
        meshes.push(json!({"primitives":[{"attributes":{"POSITION":a,"NORMAL":a+1,"TEXCOORD_0":a+2,"COLOR_0":a+3},"indices":a+4,"material":0}]}));
        nodes.push(json!({"name":format!("LOD{lod}"),"mesh":lod}));
    }
    views.push(json!({"buffer":0,"byteOffset":bin.len(),"byteLength":coating.len()}));
    bin.extend_from_slice(&coating);
    let doc = json!({
        "asset":{"version":"2.0","generator":"Rockport original street furniture"},
        "scenes":[{"nodes":[0]},{"nodes":[1]},{"nodes":[2]}],"scene":0,
        "nodes":nodes,"meshes":meshes,"accessors":accessors,
        "materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0},"metallicFactor":0.0}}],
        "images":[{"mimeType":"image/png","bufferView":views.len()-1}],"textures":[{"source":0}],
        "bufferViews":views,"buffers":[{"byteLength":bin.len()}],
    });
    let mut json = serde_json::to_vec(&doc)?;
    json.resize(json.len().next_multiple_of(4), b' ');
    bin.resize(bin.len().next_multiple_of(4), 0);
    let mut glb = Vec::new();
    for word in [
        0x46546c67,
        2,
        (28 + json.len() + bin.len()) as u32,
        json.len() as u32,
        0x4e4f534a,
    ] {
        glb.extend(word.to_le_bytes());
    }
    glb.extend(json);
    glb.extend((bin.len() as u32).to_le_bytes());
    glb.extend(0x004e4942u32.to_le_bytes());
    glb.extend(bin);
    Ok(glb)
}

// A neutral gallery uses the real source identity and shader path. The same
// inputs can be captured in separate processes with the remaster on and off.
fn preview(loader: &mut SectorLoader, path: PathBuf) -> Result<()> {
    let floor = Mesh {
        name: "gallery floor".into(),
        environment: None,
        transparent: false,
        tint: [1.; 4],
        texture: Texture {
            width: 1,
            height: 1,
            rgba: [113, 117, 120, 255].into(),
        },
        vertices: [
            [-30., 0., -30.],
            [-30., 0., 30.],
            [30., 0., 30.],
            [30., 0., -30.],
        ]
        .map(|position| Vertex {
            position,
            normal: Vec3::Y.to_array(),
            color: [1.; 4],
            uv: [0.; 2],
        })
        .to_vec(),
        indices: vec![0, 1, 2, 2, 3, 0],
    };
    let mut meshes = vec![floor];
    for (design, x) in DESIGNS
        .iter()
        .zip([-2.82, 2.6, 3.63, -3.64, -2.06, 0., 1.5, -1.33, 4.52])
    {
        let (scene, _, _) = loader.load(design.disk)?;
        let mut mesh = scene
            .meshes
            .into_iter()
            .find(|m| m.name.split(':').nth(2) == Some(design.solid))
            .ok_or_else(|| format!("{} unavailable", design.name))?;
        if nfsmw_render::environment_treatment(&mesh) != "replacement-model" {
            return Err(format!("unbound {}, run environment_models first", design.name).into());
        }
        let src = mesh.environment.as_mut().ok_or("missing source pose")?;
        let local = src.local_to_world.inverse();
        let rotation = Mat4::from_rotation_y(0.5);
        let pose = Mat4::from_translation(Vec3::new(x, -design.profile[0].0, 0.)) * rotation;
        let transform = pose * local;
        let normal = Mat3::from_mat4(transform).inverse().transpose();
        for v in &mut mesh.vertices {
            v.position = transform.transform_point3(v.position.into()).to_array();
            v.normal = (normal * Vec3::from(v.normal))
                .normalize_or_zero()
                .to_array();
        }
        if transform.determinant() < 0. {
            for tri in mesh.indices.chunks_exact_mut(3) {
                tri.swap(1, 2);
            }
        }
        src.local_to_world = pose;
        meshes.push(mesh);
    }
    let frame = DrivingFrame {
        camera_eye: [0.45, 3.1, 10.2],
        camera_target: [0.45, 0.85, 0.],
        camera_up: [0., 1., 0.],
        camera_vertical_fov_degrees: 18.5,
        camera_motion: None,
        camera_native_fov_turns: None,
        camera_recording_fov: false,
        brakes: vec![],
        civilian_lights: vec![],
        mesh_transforms: vec![],
        speed_kmh: 0.,
    };
    let label = if nfsmw_render::environment_enabled() {
        "rebuilt"
    } else {
        "baseline"
    };
    nfsmw_render::capture_driving_frames(
        Scene { meshes },
        Options {
            width: 1920,
            height: 640,
            capture_dir: Some(path),
            ..Default::default()
        },
        vec![(label.to_owned(), frame, Default::default())],
        None,
    )
}

fn main() -> Result<()> {
    let root = env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?;
    let mut loader = SectorLoader::new(Path::new(&root))?;
    let mut args = env::args_os().skip(1);
    let first = args.next();
    if first.as_deref() == Some(std::ffi::OsStr::new("--preview")) {
        return preview(
            &mut loader,
            PathBuf::from(
                args.next()
                    .unwrap_or_else(|| "target/rockport-props".into()),
            ),
        );
    }
    let path = PathBuf::from(first.unwrap_or_else(|| ".rockport/environment".into()));
    let file = path.join("models.json");
    let mut manifest: Value = if file.exists() {
        serde_json::from_slice(&fs::read(&file)?)?
    } else {
        json!({"version":1,"models":{}})
    };
    if manifest["version"] != 1 || !manifest["models"].is_object() {
        return Err("unsupported existing models.json".into());
    }
    let mut output = vec![];
    for design in DESIGNS {
        let (scene, _, _) = loader.load(design.disk)?;
        let source = scene
            .meshes
            .iter()
            .find(|m| m.name.split(':').nth(2) == Some(design.solid))
            .and_then(|m| m.environment.as_ref())
            .ok_or_else(|| format!("{} unavailable", design.name))?;
        let id = source.catalog_id.as_ref();
        let name = format!("street/{}.glb", design.name);
        let previous = &manifest["models"][id];
        if !previous.is_null() && previous["0"] != name {
            eprintln!("Keeping custom binding for {}", design.solid);
            continue;
        }
        manifest["models"][id]["0"] = json!(name);
        output.push((path.join(name), model(design)?));
    }
    fs::create_dir_all(path.join("street"))?;
    for (path, bytes) in output {
        fs::write(&path, bytes)?;
        println!("{}", path.display());
    }
    fs::write(file, serde_json::to_vec_pretty(&manifest)?)?;
    Ok(())
}

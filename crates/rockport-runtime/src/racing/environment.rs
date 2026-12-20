//! Session-local race furniture. Share the scene and immutable collider path
//! with authored props. World coordinates never affect vehicle controls.
use super::Course;
use glam::Vec3;
use nfsmw_formats::race_barriers;
use nfsmw_render::{InstanceTransform, Mesh, Scene, Texture, Vertex};
use nfsmw_vehicle::{static_collision::CollisionTriangle, CollisionWorld};
use rockport_assets::sector::barriers::Bank;
use std::{
    collections::{BTreeSet, HashMap},
    path::Path,
    sync::Arc,
};

#[derive(Default)]
pub(super) struct Scenery {
    pub(super) catalog: Arc<race_barriers::Catalog>,
    pub(super) groups: BTreeSet<u16>,
    switches: HashMap<u32, bool>,
    bank: Option<Arc<Bank>>,
}
impl Scenery {
    pub(super) fn load(root: &Path, switches: HashMap<u32, bool>) -> Result<Self, String> {
        let catalog = race_barriers::catalog(root)?;
        let groups = catalog
            .parts
            .iter()
            .filter(|p| switches.contains_key(&p.key))
            .map(|p| p.group)
            .collect();
        let bank = Some(Bank::load(root, &catalog)?);
        Ok(Self {
            catalog,
            groups,
            switches,
            bank,
        })
    }

    fn activate(&self, scene: &mut Scene, faces: &mut Vec<CollisionTriangle>) {
        if let Some(bank) = &self.bank {
            scene
                .meshes
                .extend(bank.meshes(&self.catalog, &self.switches));
        }
        for group in &self.groups {
            if let Some(panels) = self.catalog.walls.get(group) {
                for panel in panels {
                    faces.extend(rockport_world::ground_world::wall_faces(
                        &panel.wall,
                        panel.disk,
                        panel.index,
                    ));
                }
            }
        }
    }
}

fn group_key(name: &str) -> u32 {
    name.bytes().fold(u32::MAX, |hash, byte| {
        hash.wrapping_mul(33).wrapping_add(u32::from(byte))
    })
}

/// Positions for the map come from the active physical road closures.
/// Keep neighboring panels at one junction together at city scale.
pub fn closed_roads(root: &Path, names: &[String]) -> Result<Vec<Vec3>, String> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let catalog = race_barriers::catalog(root)?;
    let keys: BTreeSet<_> = names.iter().map(|s| group_key(s)).collect();
    let groups: BTreeSet<_> = catalog.parts.iter()
        .filter(|p| p.solid == race_barriers::LOCKED && keys.contains(&p.key))
        .map(|p| p.group).collect();
    let mut locations = Vec::new();
    for group in groups {
        for panel in catalog.walls.get(&group).into_iter().flatten() {
            let point = panel.wall.vertices.map(|[z,y,x]| Vec3::new(x,y,z))
                .into_iter().sum::<Vec3>() * 0.25;
            if !locations.iter().any(|p|point.distance(*p) < 65.) {
                locations.push(point);
            }
        }
    }
    Ok(locations)
}

/// Use the same locked models, texture layers and CARP wall stream as M9.
/// Reject arbitrary event switch names in an editable project.
pub(crate) fn career_barriers(
    root: &Path,
    names: &[String],
    scene: &mut Scene,
    faces: &mut Vec<CollisionTriangle>,
) -> Result<(), String> {
    if names.is_empty() {
        return Ok(());
    }
    let switches: HashMap<_, _> = names.iter().map(|name| (group_key(name), false)).collect();
    let scenery = Scenery::load(root, switches)?;
    if scenery.groups.len() != names.len()
        || names.iter().any(|s| !s.starts_with("BARRIER_LOCKED_"))
        || scenery
            .groups
            .iter()
            .any(|g| !scenery.catalog.walls.contains_key(g))
        || scenery
            .catalog
            .parts
            .iter()
            .any(|p| scenery.switches.contains_key(&p.key) && p.solid != race_barriers::LOCKED)
    {
        return Err("Invalid career barrier group".into());
    }
    scenery.activate(scene, faces);
    Ok(())
}

/// The bridge access road uses a normal scenery group. Keep its placements
/// in the regular visibility stream while switching their collision together.
pub(crate) struct BridgeDoor {
    members: Vec<(u32, u32, usize)>,
    collision: Arc<CollisionWorld>,
    pub(crate) open: bool,
    pub(crate) dirty: bool,
}

impl BridgeDoor {
    pub(crate) fn load(root: &Path) -> Result<Self, String> {
        let catalog = race_barriers::catalog(root)?;
        let key = group_key("SCENERY_GROUP_DOOR");
        let mut members = Vec::new();
        let mut groups = BTreeSet::new();
        for part in catalog.parts.iter().filter(|p| p.key == key) {
            groups.insert(part.group);
            members.push((part.disk, part.scene, part.index));
        }
        let mut geometry = Vec::new();
        for group in groups {
            let panels = catalog
                .walls
                .get(&group)
                .ok_or("Missing bridge door walls")?;
            // The group ID also gates other doors around Rockport. Only the
            // two disks with actual bridge group placements belong here.
            for panel in panels
                .iter()
                .filter(|p| members.iter().any(|m| m.0 == p.disk))
            {
                geometry.extend(rockport_world::ground_world::wall_faces(
                    &panel.wall,
                    panel.disk,
                    panel.index,
                ));
            }
        }
        if geometry.is_empty() {
            return Err("Missing bridge door collision".into());
        }
        let mut collision = CollisionWorld::unloaded();
        collision.set_static_geometry(geometry)?;
        Ok(Self {
            members,
            collision: Arc::new(collision),
            open: false,
            dirty: false,
        })
    }

    pub(crate) fn placements(&self) -> impl Iterator<Item = (u32, usize)> + '_ {
        self.members.iter().map(|&(_, scene, index)| (scene, index))
    }

    pub(crate) fn closed_collision(&self) -> Option<Arc<CollisionWorld>> {
        (!self.open).then(|| Arc::clone(&self.collision))
    }

    pub(crate) fn transforms(&self) -> impl Iterator<Item = (u32, InstanceTransform)> + '_ {
        self.members.iter().map(|&(disk, scene, instance)| {
            (
                disk,
                InstanceTransform {
                    scene,
                    instance,
                    matrix: glam::Mat4::IDENTITY.to_cols_array_2d(),
                    visible: !self.open,
                },
            )
        })
    }
}

const INK: [f32; 4] = [0.028, 0.034, 0.042, 1.];
const AMBER: [f32; 4] = [1., 0.61, 0.055, 1.];
const CYAN: [f32; 4] = [0.07, 0.86, 1., 1.];
const WHITE: [f32; 4] = [1.; 4];
struct Batch(Mesh);
impl Batch {
    fn quad(&mut self, p: [Vec3; 4], color: [f32; 4]) {
        let first = self.0.vertices.len() as u32;
        let normal = (p[1] - p[0])
            .cross(p[2] - p[0])
            .normalize_or_zero()
            .to_array();
        self.0.vertices.extend(p.map(|v| Vertex {
            position: v.to_array(),
            normal,
            uv: [0.; 2],
            color,
        }));
        self.0
            .indices
            .extend([0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0].map(|i| i + first));
    }
    fn stripe(&mut self, a: Vec3, b: Vec3, height: f32, color: [f32; 4]) {
        let up = Vec3::Y * height;
        self.quad([a, b, b + up, a + up], color);
    }
}
impl Course {
    pub(crate) fn furniture(
        &self,
        scene: &mut Scene,
        faces: &mut Vec<CollisionTriangle>,
        players: usize,
    ) {
        let mut batch = Batch(Mesh {
            name: "Race | timing lines".into(),
            environment: None,
            vertices: Vec::new(),
            indices: Vec::new(),
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            tint: WHITE,
            transparent: false,
        });
        for i in 0..players {
            let (p, yaw) = self.grid(i);
            let f = nfsmw_vehicle::forward(yaw);
            let r = nfsmw_vehicle::right(yaw);
            let p = p + Vec3::Y * 0.07 + f * 2.7;
            batch.quad(
                [
                    p - r * 1.3,
                    p + r * 1.3,
                    p + r * 1.3 + f * 0.17,
                    p - r * 1.3 + f * 0.17,
                ],
                WHITE,
            );
        }
        for (i, gate) in self
            .gates
            .iter()
            .enumerate()
            .chain(self.cameras.iter().map(|g| (usize::MAX, g)))
        {
            let p = self.route.sample(gate.distance);
            let side = gate.forward.cross(Vec3::Y);
            let half = self.route.width(gate.distance);
            let finish = i == self.gates.len() - 1;
            let color = if finish {
                WHITE
            } else if gate.bonus > 0. || i == usize::MAX {
                CYAN
            } else {
                AMBER
            };
            for sign in [-1., 1.] {
                let a = p + side * (half * sign) - Vec3::Y * 0.7;
                let b = a + side * (0.56 * sign);
                batch.stripe(a, b, 4.7, INK);
                batch.stripe(
                    a + Vec3::Y * 1.4 + side * (0.12 * sign) - gate.forward * 0.03,
                    b + Vec3::Y * 1.4 - gate.forward * 0.03,
                    2.6,
                    color,
                );
            }
            if finish || i == usize::MAX || gate.bonus > 0. {
                let cells = if finish { 28 } else { 1 };
                for col in 0..cells {
                    let offset = side * (half * 2. / cells as f32);
                    for row in 0..2 {
                        let a = p - side * half
                            + offset * col as f32
                            + Vec3::Y * (4. - 0.52 * row as f32);
                        batch.stripe(
                            a,
                            a + offset,
                            0.52,
                            if finish && (row + col) % 2 == 0 {
                                INK
                            } else {
                                color
                            },
                        );
                    }
                }
            }
        }
        self.scenery.activate(scene, faces);
        scene.meshes.push(batch.0);
    }
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT track and gameplay"]
fn installed_career_gates() {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let data = nfsmw_formats::event_barriers::career::catalog(
        &std::fs::read(root.join("GLOBAL/gameplay.bin")).unwrap(),
        &std::fs::read(root.join("GLOBAL/GLOBALB.BUN")).unwrap(),
    )
    .unwrap();
    for (rank, panels) in [(15, 26), (12, 15), (8, 0)] {
        let names = &data.ranks.iter().find(|r| r.rank == rank).unwrap().barriers;
        let mut scene = Scene { meshes: Vec::new() };
        let mut faces = Vec::new();
        career_barriers(&root, names, &mut scene, &mut faces).unwrap();
        assert_eq!(faces.len(), panels * 2);
        assert_eq!(scene.meshes.is_empty(), panels == 0);
        assert!(scene
            .meshes
            .iter()
            .all(|mesh| !mesh.vertices.is_empty() && mesh.transparent));
    }
    let mut door = BridgeDoor::load(&root).unwrap();
    assert_eq!(door.placements().count(), 5);
    let p = crate::career::point(data.finale.barrier);
    let radius = Vec3::splat(data.finale.barrier.width);
    let world = door.closed_collision().unwrap();
    let panels = world.static_triangles_near(p - radius, p + radius);
    assert_eq!(panels.len(), 40);
    assert!(panels.iter().all(|face| face.sector == 902));
    let mut loader = rockport_assets::sector::SectorLoader::new(&root).unwrap();
    let mut initial = loader.load(135).unwrap().0;
    loader.switchable_placements(&mut initial, door.placements());
    let mut observed = BTreeSet::new();
    for scene in [
        initial,
        loader.load(902).unwrap().0,
        loader.load(135).unwrap().0,
    ] {
        for mesh in &scene.meshes {
            if let Some(source) = &mesh.environment {
                let id = (source.scene, source.placement);
                if door.placements().any(|part| part == id) {
                    assert!(mesh.name.ends_with(":m63"));
                    observed.insert(id);
                }
            }
        }
    }
    assert_eq!(observed, door.placements().collect());
    door.open = true;
    assert!(door.closed_collision().is_none());
    assert!(door.transforms().all(|(_, t)| !t.visible));
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT track and gameplay"]
fn installed_barriers() {
    use rockport_world::navigation::{EventBarrier, Network};
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let network = Network::load_installed(&root).unwrap();
    let catalog = race_barriers::catalog(&root).unwrap();
    let mut hits = Vec::new();
    let mut visual_hits = Vec::new();
    let mut coverage = BTreeSet::new();
    let mut solids = BTreeSet::new();
    let mut walls = 0;
    let mut mirrored = 0;
    let mut draws = 0;
    let mut arrows = 0;
    let mut events = 0;
    for event in super::read(&root).unwrap() {
        let name = event.name.clone();
        let c = Course::build(&root, event, &network).unwrap();
        let sc = &c.scenery;
        events += 1;
        let mut expected = 0;
        assert!(
            sc.switches
                .keys()
                .all(|key| catalog.spans.contains_key(key)),
            "{name}"
        );
        for part in &catalog.parts {
            if let Some(flip) = sc.switches.get(&part.key) {
                solids.insert(part.solid);
                draws += 1;
                if matches!(part.solid, race_barriers::PLAYER | race_barriers::TRAFFIC) {
                    expected += 1;
                    mirrored += usize::from(*flip && part.placement.flags & 0x0080_0000 != 0);
                }
                coverage.insert(part.key);
            }
        }
        arrows += expected;
        let meshes = sc.bank.as_ref().unwrap().meshes(&catalog, &sc.switches);
        let mut layers = [0; 2];
        for m in meshes {
            assert!(
                m.transparent
                    && m.indices.len() % 6 == 0
                    && m.texture.width == 256
                    && m.texture.height == 256,
                "{name}"
            );
            assert!(m
                .vertices
                .iter()
                .all(|v| Vec3::from_array(v.position).is_finite()
                    && Vec3::from_array(v.normal).is_normalized()
                    && v.uv.iter().all(|s| s.is_finite())));
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
            // These are the two actual texture descriptors in the PC track.
            let layer = match m.tint {
                [-0.15625, 0., 0.296875, 2.] => 0,
                [0., 0., 0.296875, 0.] => 1,
                _ => panic!("unexpected race UV program in {name}: {:?}", m.tint),
            };
            layers[layer] += m.indices.len() / 6;
            // Test the actual transformed visual as well as the CARP proxy.
            // The two parallel quads have slightly different endpoints.
            for quad in m.indices.chunks_exact(6) {
                let vertex = |i: u32| Vec3::from_array(m.vertices[i as usize].position);
                let a = vertex(quad[0]);
                let mut b = a;
                let mut span = [a.y, a.y];
                for &i in quad {
                    let v = vertex(i);
                    if (v - a).with_y(0.).length_squared() > (b - a).with_y(0.).length_squared() {
                        b = v;
                    }
                    span = [span[0].min(v.y), span[1].max(v.y)];
                }
                let edge = EventBarrier {
                    start: [a.x, a.z],
                    end: [b.x, b.z],
                    height_span: Some(span),
                    ..Default::default()
                };
                if let Some(seg) = c
                    .route
                    .points
                    .windows(2)
                    .find(|v| edge.crosses_road(v[0], v[1]))
                {
                    visual_hits.push(format!("{name}: {} at {seg:?}", m.name));
                }
            }
        }
        assert_eq!(layers, [expected; 2], "{name}");
        for &group in &sc.groups {
            for panel in &catalog.walls[&group] {
                walls += 1;
                let [a, b, _, d] = panel.wall.vertices;
                let edge = EventBarrier {
                    start: [a[2], a[0]],
                    end: [b[2], b[0]],
                    height_span: Some([d[1].min(a[1]), d[1].max(a[1])]),
                    ..Default::default()
                };
                if let Some(seg) = c
                    .route
                    .points
                    .windows(2)
                    .find(|v| edge.crosses_road(v[0], v[1]))
                {
                    hits.push(format!(
                        "{name}: group {group}, wall {a:?}->{b:?} base {} path {seg:?}",
                        d[1]
                    ));
                }
            }
        }
    }
    println!("{events} events, {} keys, solids {solids:x?}, {draws} placements, {arrows} arrows ({mirrored} mirrored), {walls} walls, {} intersections", coverage.len(),hits.len());
    assert_eq!(events, 217);
    assert_eq!(catalog.parts.len(), 6955);
    assert_eq!(catalog.walls.len(), 751);
    assert!(visual_hits.is_empty(), "{}", visual_hits.join("\n"));
    assert!(hits.is_empty(), "{}", hits.join("\n"));
}

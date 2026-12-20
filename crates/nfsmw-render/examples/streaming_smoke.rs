//! GPU lifecycle check: cargo run --offline -p nfsmw-render --example streaming_smoke -- <capture-dir>
//! Uses synthetic triangles; original asset integration is validated by nfsmw-drive.
use nfsmw_render::*;
fn scene(x: f32) -> Scene {
    Scene {
        meshes: vec![Mesh {
            environment: None,
            name: "streaming-test-triangle".into(),
            vertices: [[x - 0.4, 0., 0.], [x + 0.4, 0., 0.], [x, 0.8, 0.]]
                .map(|position| Vertex {
                    position,
                    normal: [0., 0., 1.],
                    uv: [0.; 2],
                    color: [1.; 4],
                })
                .to_vec(),
            indices: vec![0, 1, 2],
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255, 100, 0, 255].into(),
            },
            tint: [1.; 4],
            transparent: false,
        }],
    }
}
struct Smoke {
    ticks: u32,
    updates: Vec<SceneUpdate>,
}
impl Driver for Smoke {
    fn reset(&mut self) {
        self.ticks = 0;
        self.updates.extend([
            SceneUpdate::Unload { id: 3 },
            SceneUpdate::Load {
                id: 1,
                scene: scene(-1.),
            },
        ]);
    }
    fn step(&mut self, _: DrivingInput, _: f32) {
        self.ticks += 1;
        match self.ticks {
            120 => self.updates.extend([
                SceneUpdate::Load {
                    id: 3,
                    scene: scene(1.),
                },
                SceneUpdate::Unload { id: 1 },
            ]),
            240 => self.updates.push(SceneUpdate::Load {
                id: 3,
                scene: scene(-1.),
            }),
            600 => self.updates.push(SceneUpdate::Unload { id: 3 }),
            960 => self.updates.push(SceneUpdate::Load {
                id: 3,
                scene: scene(1.),
            }),
            _ => {}
        }
    }
    fn frame(&self) -> DrivingFrame {
        DrivingFrame {
            brakes: Vec::new(),
            civilian_lights: Vec::new(),
            camera_vertical_fov_degrees: 50.,
            camera_up: [0., 1., 0.],
            camera_native_fov_turns: None,
            camera_recording_fov: false,
            camera_motion: None,
            mesh_transforms: vec![MeshTransform {
                mesh_index: 0,
                matrix: glam::Mat4::IDENTITY.to_cols_array_2d(),
            }],
            camera_eye: [0., 1., 4.],
            camera_target: [0., 0.4, 0.],
            speed_kmh: 0.,
        }
    }
    fn take_scene_updates(&mut self) -> Vec<SceneUpdate> {
        std::mem::take(&mut self.updates)
    }
}
fn main() -> Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("supply capture directory")?;
    run_driving(
        scene(0.),
        Options {
            width: 480,
            height: 300,
            capture_dir: Some(path.into()),
            title: "Sector resource lifecycle smoke test".into(),
            ..Options::default()
        },
        Smoke {
            ticks: 0,
            updates: vec![SceneUpdate::Load {
                id: 1,
                scene: scene(-1.),
            }],
        },
        true,
    )
}

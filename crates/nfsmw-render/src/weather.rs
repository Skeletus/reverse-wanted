//! Shared presentation weather. No input here feeds back into simulation.
use super::*;
use glam::{Vec2, Vec3Swizzles};
use graphics::{GraphicsSettings, Quality};
use nfsmw_formats::weather::{WeatherMap, WeatherSample as Region};
mod cover;
pub(crate) use cover::{faces, Face};

// Per-draw substrate in material.stream.z. This is independent of the scan
// pack so the same surface dries and reflects consistently at every LOD.
const ASPHALT: f32 = 1.;
const CONCRETE: f32 = 2.;
pub(crate) const STONE: f32 = 3.;
const SOIL: f32 = 4.;
const METAL: f32 = 5.;

// Limit the stored water *before* testing the common basin height. A
// draining slab needs a deeper depression than the adjacent sealed lane.
pub(super) fn retention(surface: Surface, substrate: f32) -> f32 {
    match surface {
        Surface::Asphalt | Surface::Marking => 1.,
        Surface::Base if substrate == ASPHALT => 1.,
        Surface::Concrete if substrate == STONE => 0.76,
        Surface::Concrete => 0.58,
        _ => 0.,
    }
}

pub(super) fn substrate(mesh: &Mesh, surface: Surface) -> f32 {
    use architecture::Cladding;
    match surface {
        Surface::Asphalt | Surface::Marking => ASPHALT,
        Surface::Concrete => {
            let atlas = mesh.environment.as_ref().map_or(mesh.name.as_str(), |s| &s.atlas);
            let name = atlas.to_ascii_uppercase();
            if name.contains("COBBLE") || name.contains("PAVER") {
                STONE
            } else {
                CONCRETE
            }
        }
        Surface::Wall(Cladding::Cement) => CONCRETE,
        Surface::Rock | Surface::Wall(Cladding::Stone) => STONE,
        Surface::Wall(Cladding::Alloy) => METAL,
        Surface::Metal if !mesh.name.contains("::") => METAL,
        Surface::Base if mesh.environment.is_some() => match environment_treatment(mesh) {
            "asphalt" => ASPHALT,
            "concrete" => CONCRETE,
            "rock" | "stone" => STONE,
            "gravel" | "soil" | "industrial-ground" | "rail-bed" => SOIL,
            "metal" | "siding" => METAL,
            _ => 0.,
        },
        Surface::Base if mesh.name.contains(":TRN_") => {
            let name = mesh.name.to_ascii_uppercase();
            if ["GRAVEL", "DIRT", "SOIL", "SAND", "MULCH", "FORESTFLOOR"]
                .iter()
                .any(|s| name.contains(s))
            {
                SOIL
            } else {
                0.
            }
        }
        _ => 0.,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WeatherSettings {
    /// None follows the weather cycle. Some(0) is a dry forecast.
    pub rain: Option<f32>,
    pub transition_seconds: f32,
    pub wind_mps: f32,
    pub wind_degrees: f32,
    /// Hold film and standing water at GraphicsSettings::wetness.
    pub lock_wetness: bool,
    pub rain_quality: Quality,
    pub reflection_quality: Quality,
    pub particle_quality: Quality,
}

impl Default for WeatherSettings {
    fn default() -> Self {
        Self {
            rain: None,
            transition_seconds: 4.6,
            wind_mps: 3.5,
            wind_degrees: 24.,
            lock_wetness: false,
            rain_quality: Quality::Balanced,
            reflection_quality: Quality::Balanced,
            particle_quality: Quality::Balanced,
        }
    }
}
fn finite(x: f32, default: f32) -> f32 {
    if x.is_finite() {
        x
    } else {
        default
    }
}
impl WeatherSettings {
    pub(super) fn bounded(mut self) -> Self {
        self.rain = self.rain.map(|x| finite(x, 0.).clamp(0., 1.));
        self.transition_seconds = finite(self.transition_seconds, 4.6).clamp(0., 180.);
        self.wind_mps = finite(self.wind_mps, 0.).clamp(0., 20.);
        self.wind_degrees = finite(self.wind_degrees, 0.).rem_euclid(360.);
        self
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct WeatherSample {
    pub intensity: f32,
    /// Precipitation wind, independent of driving speed.
    pub wind_mps: f32,
    /// Open sky above the camera and above the vehicle respectively.
    pub exposure: f32,
    pub vehicle_exposure: f32,
    pub wetness: f32,
    pub puddle: f32,
    pub speed_mps: f32,
    /// Stereo gains for nearby vehicles' exposed tire contacts.
    pub passing_tires: [f32; 2],
}

#[derive(Default)]
struct Climate {
    elapsed: f64,
    rain: f32,
    cloud: f32,
    film: f32,
    pools: f32,
    lens: f32,
    body: f32,
    run: f32,
    drift: Vec2,
    fog: Option<Vec4>,
    outdoors: Option<f32>,
    dry_grade_exposure: Option<f32>,
}

fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn follow(x: &mut f32, goal: f32, rate: f32, dt: f32) {
    *x += (goal - *x) * (1. - (-rate * dt).exp());
    if (*x - goal).abs() < 0.0001 {
        *x = goal;
    }
}

// The periodic branch at 0x73c980 / 0x7539d0. Choose a reproducible dry
// epoch for a new world. Standalone scenes use typical L2RA field values.
fn forecast(t: f64, x: f32, region: Option<Region>) -> (f32, f32) {
    let (rain, gate, clouds, cloud_gate) = region.map_or((0.8, 0.05, 1., 0.05), |s| {
        (s.rain, s.rain_gate, s.clouds, s.cloud_gate)
    });
    let seconds = ((t + 288.) % 503.) as f32;
    let (s, c) = (seconds * (5. / 7.) + x * 0.02).to_radians().sin_cos();
    let signal = (1. - c.max(0.)).powi(2);
    if signal <= gate && rain > 0. {
        // Feather both edges of the native rain interval. The regional
        // target still determines the peak and the time gate is unchanged.
        let amount = rain * ease(1. - signal / gate.max(0.0001));
        (amount, rain)
    } else if 1. - s.abs() <= cloud_gate {
        (0., clouds)
    } else {
        (0., 0.)
    }
}

impl Climate {
    fn step(
        &mut self,
        cfg: GraphicsSettings,
        dt: f32,
        sun: f32,
        capture: Option<(f32, f32)>,
        region: Option<Region>,
        x: f32,
    ) -> Vec2 {
        let w = cfg.weather;
        self.elapsed += f64::from(dt);
        let (target, clouds) = if let Some(fixed) = capture {
            fixed
        } else if let Some(manual) = w.rain {
            (manual, manual)
        } else {
            forecast(self.elapsed, x, region)
        };
        let instant = capture.is_some() || w.transition_seconds == 0.;
        if instant {
            self.rain = target;
            self.cloud = clouds;
        } else {
            let rate = 4.6 / w.transition_seconds;
            // Retail 0x758100. 99% response in 4.6 s for rain and 46 s for clouds.
            follow(&mut self.cloud, clouds, rate * 0.1, dt);
            follow(&mut self.rain, target, rate, dt);
            if target == 0. && self.rain < 0.01 {
                self.rain = 0.;
            }
            if clouds == 0. && self.cloud < 0.01 {
                self.cloud = 0.;
            }
        }
        let (s, c) = w.wind_degrees.to_radians().sin_cos();
        let wind = Vec2::new(c, s) * w.wind_mps;
        self.drift += wind * dt;
        // Keep the native RGB ratios and visibility distance. Ease between
        // adjacent quadtree leaves instead of popping at a region boundary.
        let fog = region.map_or(Vec4::new(111., 128., 137., 74.), |s| {
            let mix = if self.rain > 0. {
                self.rain
            } else {
                self.cloud / 3.
            };
            let row = |r: [f32; 8]| Vec4::new(r[2], r[3], r[4], r[1]);
            row(s.normal_fog).lerp(row(s.rain_fog), mix)
        });
        self.fog = Some(
            self.fog
                .map_or(fog, |prev| prev.lerp(fog, 1. - (-dt * 2.).exp())),
        );
        let floor = cfg.wetness;
        if w.lock_wetness || capture.is_some() {
            self.film = floor;
            self.pools = floor;
        } else {
            // Surface saturation is fast. Only excess water fills low spots.
            // Wind and sun accelerate evaporation after precipitation stops.
            let drying = 0.005 + 0.007 * sun.max(0.) * (1. - self.cloud) + 0.00035 * w.wind_mps;
            let saturation = (self.rain * 1.45).min(1.);
            if saturation > self.film {
                // Original 0.005 per update at a nominal 60 Hz.
                follow(&mut self.film, saturation, -60. * 0.995f32.ln(), dt);
            } else {
                self.film = (self.film - dt * drying).max(saturation);
            }
            self.film = self.film.max(floor);
            let inflow = 0.047 * self.rain * ease((self.film - 0.54) / 0.46);
            self.pools = (self.pools + dt * (inflow - 0.011 * (1. - self.rain)))
                .clamp(floor * floor, 1.)
                .min(self.film);
        }
        wind
    }
}

// Same integer hash and smooth interpolation as the road shader. Stable at
// sector seams and independent of world streaming order.
fn basin(p: Vec2) -> f32 {
    let cell = p.floor().as_ivec2();
    let f = p - p.floor();
    let h = |x: i32, y: i32| {
        let mut a = ((cell.x + x) as u32).wrapping_mul(1597334677)
            ^ ((cell.y + y) as u32).wrapping_mul(3812015801);
        a = (a ^ (a >> 16)).wrapping_mul(2246822519);
        (a >> 8) as f32 / 16777216.
    };
    let row = |y| h(0, y) + (h(1, y) - h(0, y)) * ease(f.x);
    row(0) + (row(1) - row(0)) * ease(f.y)
}
fn pool(p: Vec2, stored: f32) -> f32 {
    if stored <= 0. {
        return 0.;
    }
    let depth = 0.65 * basin(p * 0.48) + 0.24 * basin(p * 1.34) + 0.11 * basin(p * 4.3);
    stored * ease((depth - 0.99 + 0.37 * stored) / 0.078)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Uniform {
    pub state: [f32; 4], // rainfall, cloud, pooled water, time
    grid: [f32; 4],
    wind: [f32; 4],  // horizontal velocity and integrated displacement
    drops: [f32; 4], // body film, lens film, airflow phase, vehicle speed
    quality: [f32; 4],
    pub screen: [f32; 4],
    last_vp: [[f32; 4]; 4],
    travel: [f32; 4],
    jets: [[f32; 4]; 16],
    fog: [f32; 4],
}

#[derive(Default)]
struct History {
    climate: Climate,
    camera: Option<(Vec3, Mat4)>,
    wheels: [Vec3; 16],
}
#[derive(Clone, Copy)]
struct Player {
    center: Vec3,
    velocity: Vec3,
}

pub(super) struct Weather {
    map: Option<WeatherMap>,
    history: RefCell<History>,
    pub cover: cover::Cover,
    sample: Cell<WeatherSample>,
    player: Cell<Option<Player>>,
    capture: Option<(f32, f32)>,
    fixed: Option<f32>,
    count: Cell<u32>,
    pipeline: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
}

impl Renderer {
    pub fn weather_sample(&self) -> WeatherSample {
        self.world
            .get()
            .map(|w| w.graphics.rain.sample.get())
            .unwrap_or_default()
    }
}

impl Weather {
    pub fn track(&self, frame: &DrivingFrame) {
        self.player.set(frame.mesh_transforms.first().map(|m| {
            let pose = Mat4::from_cols_array_2d(&m.matrix);
            Player {
                center: frame
                    .camera_motion
                    .map_or(pose.w_axis.truncate(), |m| m.anchor),
                velocity: frame.camera_motion.map_or_else(
                    || pose.transform_vector3(Vec3::NEG_Z) * frame.speed_kmh / 3.6,
                    |m| m.velocity,
                ),
            }
        }));
    }
    pub fn reset(&self) {
        self.player.set(None);
        self.cover.dirty.set(true);
        self.sample.set(WeatherSample::default());
        let mut h = self.history.borrow_mut();
        h.camera = None;
        h.wheels.fill(Vec3::ZERO);
    }
    pub fn new(d: &wgpu::Device, buffer: &wgpu::Buffer, root: Option<&std::path::Path>) -> Self {
        let cover = cover::Cover::new(d);
        let shader = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("world rain and tire spray"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(
                    include_str!("lighting.wgsl"),
                    include_str!("weather/rain.wgsl")
                )
                .into(),
            ),
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            ty,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            count: None,
        };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("precipitation"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
            ],
        });
        let pipeline_layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rain"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("precipitation"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_rain",
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_rain",
                targets: &[
                    Some(wgpu::ColorTargetState {
                        format: HDR,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    }),
                    Some(wgpu::ColorTargetState {
                        format: HDR,
                        blend: None,
                        write_mask: wgpu::ColorWrites::empty(),
                    }),
                ],
            }),
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview: None,
        });
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rain"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&cover.view),
                },
            ],
        });
        let arg = |key| {
            std::env::var(key)
                .ok()?
                .parse::<f32>()
                .ok()
                .filter(|x| x.is_finite())
        };
        let map = root.and_then(|root| WeatherMap::load(root).ok());
        Self {
            map,
            cover,
            history: RefCell::default(),
            sample: Cell::default(),
            player: Cell::new(None),
            capture: arg("ROCKPORT_CAPTURE_RAIN").map(|rain| {
                let clouds = arg("ROCKPORT_CAPTURE_CLOUDS").unwrap_or(rain);
                (rain.clamp(0., 1.), clouds.clamp(0., 1.))
            }),
            fixed: arg("ROCKPORT_WEATHER_STEP").map(|x| x.clamp(0., 0.25)),
            count: Cell::default(),
            pipeline,
            group,
        }
    }

    pub fn update(
        &self,
        r: &Renderer,
        cfg: GraphicsSettings,
        dt: f32,
        frozen: bool,
        sun: f32,
        vp: Mat4,
        tires: &[[f32; 4]; 16],
    ) -> (Uniform, f32) {
        let eye = r.camera.eye();
        let mut history = self.history.borrow_mut();
        let History {
            climate: c,
            camera,
            wheels,
        } = &mut *history;
        let dt = if frozen {
            0.
        } else {
            self.fixed.unwrap_or(dt).min(0.25)
        };
        let player = self.player.get().unwrap_or(Player {
            center: eye,
            velocity: Vec3::ZERO,
        });
        let region = self
            .map
            .as_ref()
            .map(|m| m.sample(player.center.to_array()));
        let wind = c.step(cfg, dt, sun, self.capture, region, player.center.x);
        let wet = c.rain > 0. || c.film > 0.;
        let grid = self.cover.update(r, eye, wet, self.map.as_ref());
        let speed = player.velocity.length().min(130.);
        let sky = |p| f32::from(self.cover.sample(p)[0] < p.y + 0.45);
        let exposure = sky(eye);
        let outdoor = c.outdoors.get_or_insert(exposure);
        follow(outdoor, exposure, 6., dt);
        let air = *outdoor;
        // Dry roads skip the rain grid. Query just the camera against the
        // track's shelter polygons so tunnel entrances still fade the glare.
        // Keep this history separate from the fog, audio and wetness inputs.
        let grade_exposure = if !wet && cfg.color_grading != graphics::ColorGrading::Modern
            && cfg.grading_intensity > 0.
        {
            let under_roof = self.map.as_ref().is_some_and(|m| m.covered(eye.to_array()));
            let target = f32::from(!under_roof);
            let value = c.dry_grade_exposure.get_or_insert(target);
            follow(value, target, 6., dt);
            *value
        } else {
            c.dry_grade_exposure = None;
            air
        };
        let vehicle_exposure = sky(player.center + Vec3::Y * 0.5);
        let mut puddle = 0f32;
        let right = (r.camera.target - eye)
            .cross(r.camera.up)
            .normalize_or_zero();
        let mut passing_power = Vec2::ZERO;
        let mut jets = [[0.; 4]; 16];
        let mut slots = 0;
        for (i, &tire) in tires.iter().enumerate() {
            let center = Vec4::from(tire).truncate();
            let prev = std::mem::replace(&mut wheels[i], center);
            if tire[3] <= 0. || c.film <= 0. {
                continue;
            }
            let own = center.distance_squared(player.center) < 3.3 * 3.3;
            let [height, retention] = self.cover.sample(center);
            if retention < 0.
                || height > center.y + 0.25
                || (height - center.y + tire[3]).abs() > 0.6
            {
                continue;
            }
            let depth = pool(center.xz(), c.pools * retention);
            if own {
                puddle = puddle.max(depth);
            }
            let v = if own {
                player.velocity
            } else {
                (center - prev) / dt.max(0.001)
            };
            let tire_speed = v.length();
            if !(1.8..130.).contains(&tire_speed) {
                continue;
            }
            if !own && dt > 0. && prev != Vec3::ZERO {
                // Sum power from the same exposed, grounded wheels as spray.
                // One stereo voice suffices even in dense traffic.
                let offset = center - eye;
                let pan = offset.normalize_or_zero().dot(right).clamp(-1., 1.);
                let distance = offset.length();
                let gain = (1. - ease(distance / 24.)) / (1. + distance * 0.1);
                let power = gain * gain * (tire_speed / 45.).min(1.) * (0.18 + 0.35 * depth);
                passing_power += Vec2::new(1. - pan, 1. + pan) * power;
            }
            jets[i] = v.extend(depth).to_array();
            slots = i + 1;
        }
        let passing_tires = passing_power
            .to_array()
            .map(|p| p.sqrt().min(1.) * c.film * (0.18 + 0.82 * exposure));
        let sample = WeatherSample {
            intensity: c.rain,
            wind_mps: wind.length(),
            exposure,
            vehicle_exposure,
            wetness: c.film * vehicle_exposure,
            puddle,
            speed_mps: speed,
            passing_tires,
        };
        self.sample.set(sample);
        let body = c.rain * vehicle_exposure;
        let lens = c.rain * exposure;
        if self.capture.is_some() && camera.is_none() {
            c.lens = lens;
            c.body = body;
        }
        let drying = 0.09 + speed * 0.005;
        let rate = if body > c.body { 1.3 } else { drying };
        follow(&mut c.body, body, rate, dt);
        follow(&mut c.lens, lens, 0.45 + 0.025 * speed, dt);
        c.run += dt * (0.16 + speed * 0.017);

        let (last, prev_vp) = camera.replace((eye, vp)).unwrap_or((eye, vp));
        let delta = eye - last;
        let shutter = if dt > 0.0001 && delta.length() < 0.8 + dt * 120. {
            (0.012 / dt).min(1.5)
        } else {
            0.
        };
        let w = cfg.weather;
        let streaks = ([4500., 11000., 21000.][w.rain_quality as usize] * c.rain.sqrt()) as u32;
        let per_wheel = [12, 28, 52][w.particle_quality as usize];
        let impacts = ([320., 900., 1800.][w.particle_quality as usize] * c.rain) as u32;
        self.count.set(if cfg.particles {
            streaks + impacts + slots as u32 * per_wheel
        } else {
            0
        });
        let uniform = Uniform {
            state: [c.rain, c.cloud, c.pools, c.elapsed as f32],
            grid,
            wind: [wind.x, wind.y, c.drift.x, c.drift.y],
            drops: [c.body, c.lens, c.run, speed],
            quality: [
                w.reflection_quality as u8 as f32,
                streaks as f32,
                impacts as f32,
                per_wheel as f32,
            ],
            screen: [r.config.width as f32, r.config.height as f32, c.film, air],
            fog: c.fog.unwrap_or_default().to_array(),
            last_vp: prev_vp.to_cols_array_2d(),
            travel: delta.extend(shutter).to_array(),
            jets,
        };
        (uniform, grade_exposure)
    }

    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        if self.count.get() == 0 {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..6, 0..self.count.get());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_paving_and_terrain_use_their_own_substrate_without_surface_scans() {
        let mut mesh = Mesh {
            name: String::new(),
            vertices: vec![],
            indices: vec![],
            texture: Texture { width: 1, height: 1, rgba: Arc::from([255; 4]) },
            tint: [1.; 4],
            transparent: false,
            environment: None,
        };
        for (name, material) in [
            ("101:1:TRN_ROAD:RO_GENFILL_CRK", ASPHALT),
            ("101:1:TRN_ROAD:PavementA_WDiaL_01@TRNS_ALL_LB_PAVEMENTA_W", ASPHALT),
            ("101:1:TRN_ROAD:slab@TRNS_ALL_LZ_SIDEWALKA_0", CONCRETE),
            ("101:1:TRN_ROAD:SPEC_TER_Conc_Walk1@TER_CONC_WALK1", CONCRETE),
            ("101:1:TRN_ROAD:ARC_BarrierConcrete", CONCRETE),
            ("101:1:TRN_ROAD:Cobble", STONE),
            ("101:1:TRN_LAND:CLIFF@TRN_ROCKCLIFFA_KT", STONE),
            ("101:1:TRN_ROAD:SPEC_TRNS_GravelA_LC_PavementB_GravelA_01", SOIL),
            ("101:1:XW_SIDEWALKRAILING:brick@OBJ_METALRAILING", METAL),
            ("BODY::BODY_CHROME", 0.),
            ("CAR::GLASS", 0.),
        ] {
            mesh.name = name.into();
            assert_eq!(substrate(&mesh, Surface::classify(name)), material, "{name}");
        }
    }

    #[test]
    fn world_material_shader_validates() {
        use wgpu::naga::{front::wgsl, valid};
        let module = wgsl::parse_str(WORLD_SHADER)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(WORLD_SHADER)));
        valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(WORLD_SHADER)));
    }

    fn test_device() -> (wgpu::Device, wgpu::Queue) {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap()
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn precipitation_pipeline_accepts_the_host_bindings() {
        let (device, _) = test_device();
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("weather test lighting"),
            size: u64::from(device.limits().max_uniform_buffer_binding_size),
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: false,
        });
        let _weather = Weather::new(&device, &buffer, None);
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn wet_shader_keeps_porous_finishes_rough_and_limits_sharp_rays_to_pools() {
        let (device, queue) = test_device();
        // Exercise the production functions directly, including the material IDs.
        let probe = r#"
            @group(0) @binding(1) var<storage,read_write> measured:array<vec4f,7>;
            @compute @workgroup_size(1) fn check_film() {
                for(var i=0u;i<5u;i++) {
                    let m=wet_layer(f32(i+1u),0.86,1.,1.,0.,0.);
                    measured[i]=vec4f(m.tint,m.rough,m.coat,m.width);
                }
                measured[5]=vec4f(water_ray(0.,0.083),water_ray(1.,0.083),
                                  water_ray(1.,0.48),standing_water(vec3f(7.),0.5,1.));
                let dry=wet_layer(2.,0.86,0.,1.,0.,0.);
                let pore=wet_layer(2.,0.86,1.,0.,0.,0.);
                measured[6]=vec4f(dry.tint,dry.rough,dry.coat,pore.coat);
            }
        "#;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("wet material test"),
            source: wgpu::ShaderSource::Wgsl([WORLD_SHADER, probe].concat().into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: "check_film",
        });
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 7 * 16,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 1,
                resource: buffer.as_entire_binding(),
            }],
        });
        let mut commands = device.create_command_encoder(&Default::default());
        {
            let mut pass = commands.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        queue.submit([commands.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        wgpu::util::DownloadBuffer::read_buffer(&device, &queue, &buffer.slice(..), move |data| {
            tx.send(data.unwrap()).unwrap();
        });
        device.poll(wgpu::Maintain::Wait);
        let data = rx.recv().unwrap();
        let layers: &[[f32; 4]] = bytemuck::cast_slice(&data);
        let [asphalt, slab, stone, soil, metal] =
            [ASPHALT, CONCRETE, STONE, SOIL, METAL].map(|id| layers[id as usize - 1]);
        assert!(slab[1] > 0.75 && slab[1] > stone[1] && stone[1] > asphalt[1]);
        assert!(slab[2] < 0.1 && slab[2] < stone[2] && stone[2] < asphalt[2]);
        assert!(metal[3] < asphalt[3] && slab[3] > stone[3]);
        assert!(soil[0] < slab[0] && soil[2] < slab[2]);
        assert_eq!(layers[5], [0., 1., 0., 0.]);
        assert_eq!(layers[6], [1., 0.86, 0., 0.]);
    }
    #[test]
    fn time_constants_and_accumulation_survive_a_change_in_refresh_rate() {
        let mut cfg = GraphicsSettings::default();
        cfg.weather.rain = Some(1.);
        let simulate = |fps| {
            let mut c = Climate::default();
            for _ in 0..fps {
                c.step(cfg, 1. / fps as f32, 0., None, None, 0.);
            }
            c
        };
        let a = simulate(30);
        let b = simulate(144);
        assert!((a.rain - 0.63212).abs() < 0.0001);
        assert!((a.cloud - 0.09516).abs() < 0.0001);
        assert!((a.rain - b.rain).abs() < 0.0001);
        assert!((a.film - b.film).abs() < 0.005);
    }

    #[test]
    fn fixed_wetness_and_wind_are_independent_of_rainfall() {
        let mut cfg = GraphicsSettings::default();
        cfg.weather.lock_wetness = true;
        cfg.weather.wind_degrees = -90.;
        cfg.weather.rain = Some(0.);
        cfg.wetness = 0.6;
        let mut c = Climate::default();
        let v = c.step(cfg, 0.1, 0., None, None, 0.);
        assert_eq!((c.film, c.pools, c.rain), (0.6, 0.6, 0.));
        assert!((v + Vec2::Y * cfg.weather.wind_mps).length() < 1e-5);
        let zeros = WeatherSettings {
            wind_mps: f32::NAN,
            wind_degrees: f32::INFINITY,
            rain: Some(-100.),
            ..Default::default()
        }
        .bounded();
        assert_eq!(
            (zeros.wind_mps, zeros.wind_degrees, zeros.rain),
            (0., 0., Some(0.))
        );
    }

    #[test]
    fn shower_accumulates_then_drains_after_rain_stops() {
        let mut cfg = GraphicsSettings::default();
        let mut c = Climate::default();
        cfg.weather.rain = Some(1.);
        c.step(cfg, 0.25, 1., None, None, 0.);
        assert!(c.cloud < c.rain && c.cloud > 0. && c.film < c.rain && c.pools == 0.);
        for _ in 0..200 {
            c.step(cfg, 0.25, 1., None, None, 0.);
        }
        assert_eq!((c.rain, c.film, c.pools), (1., 1., 1.));
        cfg.weather.rain = Some(0.);
        for _ in 0..96 {
            c.step(cfg, 0.25, 1., None, None, 0.);
        }
        assert!(c.rain < 0.001 && c.film > 0.4 && c.pools > 0.);
        for _ in 0..900 {
            c.step(cfg, 0.25, 1., None, None, 0.);
        }
        assert_eq!((c.rain, c.film, c.pools), (0., 0., 0.));
    }
    #[test]
    fn front_crosses_the_city_and_repeats_on_the_native_clock() {
        assert_eq!(forecast(0., 0., None).0, 0.);
        assert_eq!(forecast(215., 0., None).0, 0.8);
        assert_eq!(forecast(215., 4000., None).0, 0.);
        for t in 0..503 {
            assert_eq!(
                forecast(t as f64, 500., None),
                forecast((t + 503) as f64, 500., None)
            );
        }
    }
    #[test]
    fn basins_are_sparse_and_stay_in_place_as_the_water_recedes() {
        let mut full = 0;
        for i in -1024..1024 {
            let p = Vec2::new(i as f32 * 0.3, 12.);
            if pool(p, 1.) > 0.2 {
                full += 1;
            }
            assert!(pool(p, 0.8) <= pool(p, 1.));
        }
        assert!((30..700).contains(&full));
    }

    #[test]
    fn porous_paving_fills_only_a_subset_of_road_basins() {
        let road = retention(Surface::Asphalt, ASPHALT);
        let walk = retention(Surface::Concrete, CONCRETE);
        let cobble = retention(Surface::Concrete, STONE);
        let mut counts = [0; 3];
        for i in -1024..1024 {
            let pos = Vec2::new(i as f32 * 0.3, 12.);
            let depths = [walk, cobble, road].map(|storage| pool(pos, storage));
            assert!(depths[0] <= depths[1] && depths[1] <= depths[2]);
            for (count, depth) in counts.iter_mut().zip(depths) {
                *count += usize::from(depth > 0.1);
            }
        }
        let [slabs, stone, asphalt] = counts;
        assert!(slabs > 0 && slabs * 3 < asphalt && slabs < stone && stone < asphalt);
        assert_eq!(retention(Surface::Wall(architecture::Cladding::Cement), CONCRETE), 0.);
        assert_eq!(retention(Surface::Rock, STONE), 0.);
    }
}

//! Shared forward lighting, directional depth map and HDR resolve.
use super::*;
use super::architecture::Cladding;
#[path = "probe.rs"]
mod probe;
#[path = "road.rs"]
mod road;
#[path = "light_range.rs"]
mod light_range;
use light_range::{FarShadow, StreetGrid};
pub(crate) use light_range::ShadowBatch;
use std::time::Instant;

pub(super) const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Report the actual renderer selection to asset inspection tools.
pub fn material_role(name: &str) -> String {
    format!("{:?}", Surface::classify(name))
}
const SHADOW: u32 = 2048;
const LIGHTS: usize = 16;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Low,
    Balanced,
    High,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorGrading {
    #[default]
    Modern,
    Classic2005,
    Remastered2005,
}

impl ColorGrading {
    pub const ALL: [Self; 3] = [Self::Modern, Self::Classic2005, Self::Remastered2005];

    pub fn label(self) -> &'static str {
        match self {
            Self::Modern => "Modern",
            Self::Classic2005 => "Classic 2005",
            Self::Remastered2005 => "Remastered 2005",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GraphicsSettings {
    pub hour: f32,
    pub cycle_minutes: f32,
    /// Rotate the sun path about world up for matching a reference camera.
    pub sun_offset_degrees: f32,
    pub sun: f32,
    pub ambient: f32,
    pub exposure: f32,
    pub color_grading: ColorGrading,
    /// Fraction of the selected treatment, retained while Modern is active.
    pub grading_intensity: f32,
    pub reflections: f32,
    pub bloom: f32,
    pub occlusion: f32,
    pub quality: Quality,
    pub headlights: bool,
    /// Scenery lamp activation distance in metres, independent of beam throw.
    pub lighting_distance: f32,
    /// Distance to the end of the directional shadow fade, in metres.
    pub shadow_distance: f32,
    /// Minimum film coverage, or the fixed coverage with lock_wetness.
    pub wetness: f32,
    pub weather: weather::WeatherSettings,
    pub vegetation_density: f32,
    pub wind_intensity: f32,
    /// Base texture mip bias for gameplay. This changes sampling, not asset residency.
    pub texture_bias: f32,
    /// Limit streamed scenery submission without changing physics or streaming.
    pub scenery_distance: f32,
    pub atmospheric_fog: bool,
    pub detail_distance: f32,
    pub particles: bool,
}
impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            hour: 15.5,
            cycle_minutes: 30.,
            sun_offset_degrees: 0.,
            sun: 1.,
            ambient: 1.,
            exposure: 1.,
            color_grading: ColorGrading::Modern,
            grading_intensity: 1.,
            reflections: 1.,
            bloom: 0.12,
            occlusion: 0.8,
            quality: Quality::Balanced,
            headlights: false,
            lighting_distance: 360.,
            shadow_distance: 280.,
            wetness: 0.,
            weather: Default::default(),
            vegetation_density: 1.,
            wind_intensity: 1.,
            texture_bias: 0.,
            scenery_distance: f32::INFINITY,
            atmospheric_fog: true,
            detail_distance: 95.,
            particles: true,
        }
    }
}
impl GraphicsSettings {
    pub const LIGHTING_RANGE: std::ops::RangeInclusive<f32> = 100.0..=480.0;
    pub const SHADOW_RANGE: std::ops::RangeInclusive<f32> = 80.0..=400.0;

    fn bounded(mut self) -> Self {
        fn limit(value: f32, range: std::ops::RangeInclusive<f32>, fallback: f32) -> f32 {
            if value.is_finite() { value.clamp(*range.start(), *range.end()) } else { fallback }
        }
        let defaults = Self::default();
        self.lighting_distance = limit(self.lighting_distance, Self::LIGHTING_RANGE, defaults.lighting_distance);
        self.shadow_distance = limit(self.shadow_distance, Self::SHADOW_RANGE, defaults.shadow_distance);
        self.texture_bias = limit(self.texture_bias, 0.0..=2.0, 0.);
        self.grading_intensity = limit(self.grading_intensity, 0.0..=1.0, 0.);
        self.sun_offset_degrees = limit(self.sun_offset_degrees, -180.0..=180., 0.);
        self.wetness = limit(self.wetness, 0.0..=1.0, 0.);
        self.weather = self.weather.bounded();
        self.detail_distance = limit(self.detail_distance, 60.0..=220., 95.);
        self.scenery_distance = limit(self.scenery_distance, 120.0..=1500., f32::INFINITY);
        self
    }
    // Only the world resolve and foliage need these values. Use the smoothed
    // climate and shelter samples so transitions follow the actual lighting.
    fn grading(&self, sun_y: f32, clouds: f32, rain: f32, outdoors: f32) -> [f32; 4] {
        if self.color_grading == ColorGrading::Modern || self.grading_intensity == 0. {
            return [0.; 4];
        }
        let smooth = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let day = smooth((sun_y + 0.12) / 0.34);
        // Keep a broad golden hour while the sun clears the rooftops.
        let low_sun = 1. - smooth((sun_y.abs() - 0.165) / 0.405);
        let clear = (1. - 0.46 * clouds) * (1. - 0.62 * rain);
        let light = day * clear * (0.28 + 0.72 * outdoors);
        [
            self.grading_intensity,
            f32::from(self.color_grading == ColorGrading::Classic2005),
            light,
            low_sun,
        ]
    }
    pub(crate) fn casts_shadows(&self) -> bool {
        self.quality != Quality::Low && self.sun > 0. && self.direction().y > 0.
    }
    fn weather(&self) -> [f32; 4] {
        [self.wind_intensity.clamp(0., 2.), 0., 0., 0.]
    }
    fn advance(mut self, seconds: f32) -> Self {
        if self.cycle_minutes > 0. {
            self.hour = (self.hour + seconds * 0.4 / self.cycle_minutes).rem_euclid(24.);
        }
        self
    }
    fn direction(self) -> Vec3 {
        let a = (self.hour - 6.) * std::f32::consts::TAU / 24.;
        let sun = Vec3::new(
            a.cos() * 0.54 + a.sin() * 0.3,
            a.sin() * 0.92,
            a.cos() * 0.84 - a.sin() * 0.2,
        )
        .normalize();
        if self.sun_offset_degrees == 0. {
            sun
        } else {
            Mat4::from_rotation_y(self.sun_offset_degrees.to_radians()).transform_vector3(sun)
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) enum Surface {
    Base,
    Paint,
    Glass,
    Wall(Cladding),
    Glazed(Cladding),
    Metal,
    Asphalt,
    Concrete,
    Marking,
    Head,
    Tail,
    Civilian,
    Emergency,
    Lamp,
    ParkLantern,
    TunnelSpot,
    Foliage,
    Shrub,
    Reeds,
    Turf,
    Rock,
    Bark,
    Neon,
    Rubber,
    Tread,
    Plastic,
    Carbon,
    Aluminum,
    Interior,
    Lens,
}
impl Surface {
    pub(super) fn is_architecture(self) -> bool {
        matches!(self, Self::Wall(_) | Self::Glazed(_))
    }

    pub(super) fn classify(name: &str) -> Self {
        if name.contains(":RESCULPT:") { return Self::Bark; }
        // Converted panorama strips and movable campus trees also use
        // the crown cutout and bark passes. Keep their original solid IDs.
        if name.ends_with(":treecards:DETAIL") || name.contains(":treecards:STAND") { return Self::Foliage; }
        if name.ends_with(":Trunk:DETAIL") || name.contains(":Trunk:STAND") { return Self::Bark; }
        if name.contains(":REBUILT") || name.ends_with(":DETAIL") {
            return Self::Base;
        }
        if name.ends_with("::flash") || name == "emergency lamp active" {
            return Self::Emergency;
        }
        if name.ends_with("::CIVILIAN_OPTICS") {
            return Self::Civilian;
        }
        if name.ends_with(":TUNNEL_SPOT") {
            return Self::TunnelSpot;
        }
        let upper = name.to_ascii_uppercase();
        // Preserve original object matching for vegetation, vehicles and props.
        let (key, atlas) = upper.split_once('@').unwrap_or((&upper, ""));
        // The other draw on this solid carries the stone pedestal, pole and cap.
        // Only the intact scenery draw owns a light, never detached fragments.
        let mut fields = key.split(':');
        if fields.nth(2) == Some("XO_PARKLAMPA_1B_00")
            && fields.next() == Some("ARC_WIND_STORELIT_LIGHTS10073") {
            return Self::ParkLantern;
        }
        let has = |words: &[&str]| words.iter().any(|w| key.contains(w));
        if let Some(draw) = key.split("::").nth(1) {
            if draw.contains("BULB") || draw.contains("LENS") {
                if has(&["HEADLIGHT", "HEADLAMP"]) {
                    return Self::Head;
                }
                if has(&["BRAKELIGHT", "TAILLIGHT", "REARLIGHT"]) {
                    return Self::Tail;
                }
            }
            // The draw names the finish. The parent may include unrelated terms
            // like TIRE for a rim, or BODY for a chrome strip.
            let finish = |names: &[&str]| names.iter().any(|s| draw.contains(s));
            if finish(&["CARBON"]) {
                return Self::Carbon;
            }
            if finish(&["MASK", "DOORLINE", "PLASTIC", "MOLDING", "MOULDING", "TRIM"]) {
                return Self::Plastic;
            }
            if finish(&["INTERIOR", "DASHBOARD", "SEAT"]) {
                return Self::Interior;
            }
            if finish(&["GLASS"]) && has(&["LIGHT", "LAMP"]) {
                return Self::Lens;
            }
            if finish(&["WINDOW", "GLASS", "WINDSHIELD"]) {
                return Self::Glass;
            }
            if finish(&["TREAD"]) {
                return Self::Tread;
            }
            if finish(&["TIRE", "TYRE", "BOTTOM", "RUBBER"]) {
                return Self::Rubber;
            }
            if finish(&["CHROME", "EXHAUST", "METAL", "ROTOR"]) {
                return Self::Metal;
            }
            if finish(&["ALUMIN", "RIM_", "WHEEL"]) {
                return Self::Aluminum;
            }
            if draw.contains("BODY")
                || has(&[
                    "HOOD", "SPOILER", "BUMPER", "SKIRT", "FENDER", "DOOR", "MIRROR",
                ])
            {
                return Self::Paint;
            }
            if has(&[
                "RIM", "WHEEL", "CALIPER", "ROTOR", "EXHAUST", "CHROME", "BADGING", "METAL",
            ]) {
                return Self::Metal;
            }
        }
        if let Some(kind) = terrain::classify(key, atlas) {
            return kind.surface();
        }
        if has(&[":TRN_", ":XO_MEDIAN_", ":XO_PLANTER"]) && !has(&["REMOVED-", "PAVATRANS"])
            && has(&["GRASS", "SOUTHFIELDS", "LAWN"]) {
            return Self::Turf;
        }
        if has(&[":XT_", ":XW_HEDGE", ":XO_GRASSCLUMP"]) {
            if key.contains("HEDGE") && has(&[":WORLDSHADER", ":XW_HEDGESTADIUM_WALLS"])
                || key.contains("BUSH") && has(&[":TREELEAVES", ":TREECARDS"]) {
                return Self::Shrub;
            }
            if key.contains("GRASS") && has(&[":TREELEAVES", ":TREECARDS"]) {
                return Self::Reeds;
            }
            if has(&[":TREELEAVES", ":TREECARDS"]) {
                return Self::Foliage;
            }
            if has(&["TRUNK", "BARK"]) {
                return Self::Bark;
            }
        }
        if key.ends_with(":GLASSREFLECT") && !atlas.is_empty() {
            return architecture::classify(key, atlas);
        }
        if has(&["STREETLIGHT", "LAMPPOST", "TELEPOLE", "STREETLAMP"])
            && has(&["BRIGHT", "BULB", "GLOW", "LENS"])
        {
            Self::Lamp
        } else if has(&["NEON", "_GLOW", "_EMISS", "_LIT_", "_BRIGHT", "BILLBOARD"]) {
            Self::Neon
        } else {
            architecture::classify(key, atlas)
        }
    }
    // Metallic, perceptual roughness, coat, shading channel.
    pub(super) fn params(self) -> [f32; 4] {
        match self {
            Self::Base => [0., 0.78, 0., 0.],
            Self::Paint => [0.61, 0.40, 1., 1.],
            Self::Glass => [0., 0.12, 0., 2.],
            Self::Wall(kind) => kind.params(false),
            Self::Glazed(kind) => kind.params(true),
            Self::Metal => [0.87, 0.31, 0.22, 0.],
            Self::Asphalt => [0., 0.91, 0., 3.],
            Self::Concrete => [0., 0.85, 0., 4.],
            Self::Marking => [0., 0.74, 0., 5.],
            Self::Head => [0.45, 0.2, 0.32, 6.],
            Self::Tail => [0.12, 0.24, 0.8, 7.],
            Self::Civilian => [0.33, 0.22, 0.94, 16.5],
            Self::Emergency => [0., 0.18, 0., 16.75],
            Self::Lamp => [0., 0.38, 0., 8.],
            Self::ParkLantern => [0., 0.32, 0., 8.5],
            Self::TunnelSpot => [0., 0.38, 0., 16.],
            Self::Foliage => [0., 0.79, 0., 17.],
            Self::Shrub | Self::Reeds => [0., 0.84, 0., 19.],
            Self::Turf => [0., 0.89, 0., 20.],
            Self::Rock => [0., 0.85, 0., 30.],
            Self::Bark => [0., 0.9, 0., 18.],
            Self::Neon => [0., 0.45, 0., 9.],
            Self::Rubber | Self::Tread => [0., 0.89, 0., 10.],
            Self::Plastic => [0., 0.58, 0., 11.],
            Self::Carbon => [0., 0.42, 0.42, 12.],
            Self::Aluminum => [0.95, 0.32, 0.12, 13.],
            Self::Interior => [0., 0.84, 0., 14.],
            Self::Lens => [0., 0.12, 0., 15.],
        }
    }
}
// Blend only compatible normals at the same position on the same panel.
// UV seams and split draws retain distinct vertices and material assignments.
pub(super) fn smooth_panels(meshes: &mut [Mesh]) {
    let mut seams = HashMap::<(&str, [u32; 3]), Vec<Vec3>>::new();
    let panel = |m: &Mesh| matches!(Surface::classify(&m.name), Surface::Paint | Surface::Glass);
    let keys: Vec<_> = meshes
        .iter()
        .map(|m| panel(m).then(|| m.name.split("::").next().unwrap().to_owned()))
        .collect();
    for (m, id) in meshes.iter().zip(&keys) {
        let Some(id) = id else { continue };
        for v in &m.vertices {
            let normals = seams.entry((id, v.position.map(f32::to_bits))).or_default();
            let n = Vec3::from(v.normal).normalize_or_zero();
            if !normals.contains(&n) {
                normals.push(n);
            }
        }
    }
    for (m, id) in meshes.iter_mut().zip(&keys) {
        let Some(id) = id else { continue };
        for v in &mut m.vertices {
            let n = Vec3::from(v.normal).normalize_or_zero();
            let neighbors = &seams[&(id.as_str(), v.position.map(f32::to_bits))];
            let avg: Vec3 = neighbors
                .iter()
                .copied()
                .filter(|other| n.dot(*other) > 0.94)
                .sum();
            v.normal = avg.normalize_or_zero().to_array();
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LocalLight {
    position: [f32; 4],
    direction: [f32; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Lighting {
    light_vp: [[f32; 4]; 4],
    eye: [f32; 4],
    wind: [f32; 4],
    weather: [f32; 4],
    vp: [[f32; 4]; 4],
    inverse: [[f32; 4]; 4],
    sun: [f32; 4],
    control: [f32; 4],
    effects: [f32; 4],
    contact: [[f32; 4]; 8],
    tires: [[f32; 4]; 16],
    lamps: [LocalLight; LIGHTS],
    traffic: civilian::LightGrid,
    far_vp: [[f32; 4]; 4],
    ranges: [f32; 4],
    streets: StreetGrid,
    motion: [f32; 4],
    player: [f32; 4],
    rain: weather::Uniform,
    grading: [f32; 4],
}
pub(super) struct Graphics {
    pub(super) rain: weather::Weather,
    environment_maps: bool,
    pub(super) cover: ground_cover::Cover,
    probe: probe::Probe,
    settings: Cell<GraphicsSettings>,
    last: Cell<Instant>,
    frozen: bool,
    pub(super) civilian_stats: Cell<civilian::CivilianLightStats>,
    pub(super) scenery_lights: Cell<(usize, usize, f32)>,
    wind_start: Instant,
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) group: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    shadow: wgpu::TextureView,
    shadow_group: wgpu::BindGroup,
    pub(super) far: FarShadow,
    shadow_pipeline: wgpu::RenderPipeline,
    post: wgpu::RenderPipeline,
    resolve_group: std::cell::OnceCell<wgpu::BindGroup>,
}
pub(super) struct Targets {
    pub(super) color: wgpu::TextureView,
    pub(super) normals: wgpu::TextureView,
}
fn target(
    device: &wgpu::Device,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    label: &str,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}
fn view_entry(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(view),
    }
}
impl Targets {
    pub(super) fn new(d: &wgpu::Device, size: [u32; 2]) -> Self {
        Self {
            color: target(d, size, HDR, "scene radiance"),
            normals: target(d, size, HDR, "surface normal and reflection weight"),
        }
    }
    fn bind(
        &self,
        d: &wgpu::Device,
        post: &wgpu::RenderPipeline,
        buffer: &wgpu::Buffer,
        depth: &wgpu::TextureView,
        probe: &probe::Probe,
    ) -> wgpu::BindGroup {
        d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("HDR resolve"),
            layout: &post.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                },
                view_entry(1, &self.color),
                view_entry(2, depth),
                view_entry(3, &self.normals),
                view_entry(4, &probe.view),
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&probe.sampler),
                },
            ],
        })
    }
}

// All channels of these packed detail maps are linear, including the slopes.
// Mips suppress sparkle when moving and viewing the ground at grazing angles.
fn detail_mips(mut data: Vec<u8>, mut width: usize) -> Vec<u8> {
    assert!(width.is_power_of_two());
    assert_eq!(data.len(), width * width * 4);
    let mut start = 0;
    while width > 1 {
        let next = data.len();
        for y in (0..width).step_by(2) {
            for x in (0..width).step_by(2) {
                for c in 0..4 {
                    let i = start + 4 * (y * width + x) + c;
                    let sum: u16 = [i, i + 4, i + width * 4, i + width * 4 + 4]
                        .into_iter()
                        .map(|j| u16::from(data[j]))
                        .sum();
                    data.push(((sum + 2) / 4) as u8);
                }
            }
        }
        start = next;
        width /= 2;
    }
    data
}

pub(super) fn detail_texture(
    d: &wgpu::Device,
    q: &wgpu::Queue,
    label: &str,
    width: usize,
    data: Vec<u8>,
) -> wgpu::TextureView {
    let tex = d.create_texture_with_data(
        q,
        &wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: width as u32,
                height: width as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: width.ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::MipMajor,
        &detail_mips(data, width),
    );
    tex.create_view(&Default::default())
}

impl Graphics {
    // Hold the exact last world clock across the transition and showroom.
    // Moving the wind epoch also prevents a jump in foliage on return.
    pub(super) fn freeze_clock(&mut self, frozen: bool) {
        if self.frozen && !frozen {
            let now = Instant::now();
            self.wind_start += now.duration_since(self.last.replace(now));
        }
        self.frozen = frozen;
    }

    pub(super) fn new(
        d: &wgpu::Device,
        q: &wgpu::Queue,
        config: &wgpu::SurfaceConfiguration,
        layouts: [&wgpu::BindGroupLayout; 3],
        scene: &wgpu::ShaderModule,
        weather_root: Option<&std::path::Path>,
    ) -> Self {
        let buffer = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lighting"),
            size: std::mem::size_of::<Lighting>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let shadow = target(
            d,
            [SHADOW; 2],
            wgpu::TextureFormat::Depth32Float,
            "sun depth",
        );
        let far = FarShadow::new(d, layouts[0]);
        let rain = weather::Weather::new(d, &buffer, weather_root);
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            compare: Some(wgpu::CompareFunction::LessEqual),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let texture = |sample_type| wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: if binding == 0 { wgpu::ShaderStages::VERTEX_FRAGMENT } else { wgpu::ShaderStages::FRAGMENT },
            ty,
            count: None,
        };
        let layers = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false,
        };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lighting"),
            entries: &[
                entry(11, layers), entry(12, layers), entry(13, layers),
                entry(14, texture(wgpu::TextureSampleType::Float { filterable: false })),
                entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(1, texture(wgpu::TextureSampleType::Depth)),
                entry(10, texture(wgpu::TextureSampleType::Depth)),
                entry(5, texture(wgpu::TextureSampleType::Float { filterable: true })),
                entry(6, texture(wgpu::TextureSampleType::Float { filterable: true })),
                entry(7, texture(wgpu::TextureSampleType::Float { filterable: true })),
                entry(8, texture(wgpu::TextureSampleType::Float { filterable: true })),
                entry(9, texture(wgpu::TextureSampleType::Float { filterable: true })),
                entry(
                    2,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                ),
                entry(
                    3,
                    texture(wgpu::TextureSampleType::Float { filterable: true }),
                ),
                entry(
                    4,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::Cube,
                        multisampled: false,
                    },
                ),
            ],
        });
        let uniform = || wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        };
        let shadow_layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sun"),
            bind_group_layouts: &layouts,
            push_constant_ranges: &[],
        });
        let probe = probe::Probe::new(d, layouts[0], &shadow_layout, scene);
        let bank = environment_bank::Bank::new(d,q);
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lighting"),
            layout: &layout,
            entries: &[
                uniform(),
                view_entry(11, &bank.views[0]), view_entry(12, &bank.views[1]), view_entry(13, &bank.views[2]),
                view_entry(14, &rain.cover.view),
                view_entry(1, &shadow),
                view_entry(10, &far.depth),
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                view_entry(3, &road::detail(d, q)),
                view_entry(5, &vegetation::bark_map(d, q)),
                view_entry(6, &ground_cover::turf(d, q)),
                view_entry(7, &architecture_maps::mineral(d, q)),
                view_entry(8, &architecture_maps::finish(d, q)),
                view_entry(9, &terrain::mineral::detail(d, q)),
                view_entry(4, &probe.view),
            ],
        });
        // Lighting begins with the light view-projection and satisfies the camera binding.
        let shadow_group = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("light camera"),
            layout: layouts[0],
            entries: &[uniform()],
        });

        let shadow_pipeline=d.create_render_pipeline(&wgpu::RenderPipelineDescriptor{
 label:Some("sun depth"),layout:Some(&shadow_layout),
 vertex:wgpu::VertexState{module:scene,entry_point:"vs_world",buffers:&[wgpu::VertexBufferLayout{array_stride:std::mem::size_of::<Vertex>() as u64,step_mode:wgpu::VertexStepMode::Vertex,attributes:&wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2,3=>Float32x4]}]},
 fragment:Some(wgpu::FragmentState{module:scene,entry_point:"fs_shadow",targets:&[]}),
 primitive:Default::default(),depth_stencil:Some(wgpu::DepthStencilState{format:wgpu::TextureFormat::Depth32Float,depth_write_enabled:true,depth_compare:wgpu::CompareFunction::LessEqual,stencil:Default::default(),bias:wgpu::DepthBiasState{constant:2,slope_scale:1.4,clamp:0.}}),
 multisample:Default::default(),multiview:None});
        let shader = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("atmosphere and resolve"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(include_str!("lighting.wgsl"), include_str!("resolve.wgsl")).into(),
            ),
        });
        let post = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("HDR resolve"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_full",
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_resolve",
                targets: &[Some(config.format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
        });
        Self {
            environment_maps: bank.ready,
            rain,
            cover: ground_cover::Cover::new(d, q, &layout, layouts[0]),
            probe,
            settings: Cell::new(GraphicsSettings {
                wetness: std::env::var("ROCKPORT_CAPTURE_WETNESS").ok()
                    .and_then(|s| s.parse().ok()).unwrap_or(0.),
                ..Default::default()
            }.bounded()),
            last: Cell::new(Instant::now()),
            frozen: false,
            civilian_stats: Cell::default(),
            scenery_lights: Cell::default(),
            wind_start: Instant::now(),
            layout,
            group,
            buffer,
            shadow,
            shadow_group,
            far,
            shadow_pipeline,
            post,
            resolve_group: Default::default(),
        }
    }
    pub(super) fn resize(&mut self) {
        self.resolve_group.take();
    }
    pub(super) fn resolve(&self, renderer: &Renderer, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let group = self.resolve_group.get_or_init(|| renderer.targets.bind(
            &renderer.device, &self.post, &self.buffer, &renderer.depth, &self.probe,
        ));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tone mapping"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&self.post);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
}
impl Renderer {
    /// Observe a cold renderer without joining or consuming its startup worker.
    pub fn graphics_if_ready(&self) -> Option<GraphicsSettings> {
        self.world.get().map(|world| world.graphics.settings.get())
    }
    pub fn graphics(&self) -> GraphicsSettings {
        self.world().graphics.settings.get()
    }
    pub fn set_graphics(&self, settings: GraphicsSettings) {
        let g = &self.world().graphics;
        g.settings.set(settings.bounded());
        if !g.frozen {
            g.last.set(Instant::now());
        }
    }
    pub(crate) fn shadow_matrix(&self) -> Mat4 {
        let sun = self.graphics().direction();
        let eye = self.camera.eye();
        let center = eye + (self.camera.target - eye).normalize_or_zero() * 18.;
        light_range::projection(center, sun, 64., SHADOW, self.graphics().shadow_distance + 180.)
    }
    pub(crate) fn light_scene(&self, encoder: &mut wgpu::CommandEncoder, view: &Frustum, trees: &forest::Frame) -> terrain::instances::Frame {
        let g = &self.world().graphics;
        let now = if g.frozen { g.last.get() } else { Instant::now() };
        let dt = now.duration_since(g.last.replace(now)).as_secs_f32();
        let cfg = self.graphics().advance(dt);
        g.settings.set(cfg);
        let sun = cfg.direction();
        let eye = self.camera.eye();
        // One clock for the main, sun depth and rolling reflection views.
        let wind = eye.extend(now.duration_since(g.wind_start).as_secs_f32()).to_array();
        let mut weather = cfg.weather();
        weather[1] = if environment_enabled() { 1. } else { 0. };
        weather[2] = if g.environment_maps { 1. } else { 0. };
        // Texture transfers keep progressing when the simulation clock is frozen.
        weather[3] = self.stream_epoch.elapsed().as_secs_f32();
        self.queue.write_buffer(
            &self.camera_buffer,
            std::mem::offset_of!(CameraUniform, wind) as u64,
            bytemuck::cast_slice(&[wind, weather]),
        );
        let vp = self
            .camera
            .relative_matrix(self.config.width as f32 / self.config.height as f32);
        let light_vp = self.shadow_matrix();
        let sites = self.rocks.iter().chain(self.sectors.values().flat_map(|s| {
            s.rocks.iter().filter(|site| s.custom || world_scene_visible(site.owner, self.active_world_scenes.as_ref()))
        }));
        let rocks = self.world().outcrops.prepare(self, sites, view);
        let mut lighting = Lighting {
            light_vp: light_vp.to_cols_array_2d(),
            far_vp: g.far.update(self, encoder, cfg, wind).to_cols_array_2d(),
            ranges: [cfg.shadow_distance, 0., cfg.texture_bias, if cfg.atmospheric_fog { 1. } else { 0. }],
            streets: StreetGrid::zeroed(),
            motion: [0.; 4],
            player: [0.; 4],
            rain: weather::Uniform::zeroed(),
            grading: [0.; 4],
            weather,
            wind,
            vp: vp.to_cols_array_2d(),
            inverse: vp.inverse().to_cols_array_2d(),
            eye: eye.extend(cfg.exposure).to_array(),
            sun: sun.extend(cfg.sun).to_array(),
            control: [cfg.ambient, cfg.reflections, cfg.bloom, cfg.occlusion],
            effects: [
                cfg.quality as u8 as f32,
                if cfg.headlights { 1. } else { 0. },
                0.,
                cfg.wetness.clamp(0., 1.),
            ],
            contact: [[0.; 4]; 8],
            tires: [[0.; 4]; 16],
            lamps: [LocalLight::zeroed(); LIGHTS],
            traffic: civilian::LightGrid::zeroed(),
        };
        if let Some(motion) = self.camera.motion {
            let speed = motion.velocity.length();
            let ramp = ((speed - 25.) / 50.).clamp(0., 1.);
            let amount = ramp * ramp * (3. - 2. * ramp);
            // Project a short, fixed exposure so blur is independent of frame rate.
            lighting.motion = (vp * (motion.velocity / 180.).extend(0.)).to_array();
            lighting.player = (motion.anchor - eye).extend(amount).to_array();
        }
        let meshes = || {
            self.meshes
                .iter()
                .chain(self.sectors.values().flat_map(|s| s.meshes.iter()))
                .filter(|m| m.prop_visible)
        };
        // Approximate near-field occlusion below each vehicle from the local body footprint.
        let mut used = 0;
        for mesh in self
            .meshes
            .iter()
            .filter(|m| m.prop_visible && m.surface == Surface::Paint)
        {
            let pose = mesh.model_matrix;
            let origin = pose.w_axis.truncate();
            if origin.distance_squared(eye) > 45. * 45.
                || (0..used).any(|i| {
                    Vec4::from(lighting.contact[2 * i])
                        .truncate()
                        .distance_squared(origin)
                        < 0.25
                })
            {
                continue;
            }
            let mut half = Vec3::ZERO;
            for part in &self.meshes {
                if part.model_matrix == pose && part.surface == Surface::Paint {
                    half = half.max(part.bounds.center.abs() + part.bounds.extent);
                }
            }
            if half.x < 0.4 || half.z < 0.8 || half.z > 8. {
                continue;
            }
            lighting.contact[used * 2] = origin.extend(half.x).to_array();
            lighting.contact[used * 2 + 1] = pose.z_axis.truncate().extend(half.z).to_array();
            used += 1;
            if used == 4 {
                break;
            }
        }
        // The rotating tread's local bounds follow the wheel carrier even
        // when the body pitches. Skip distant wheels and retracted reserves.
        for (slot, wheel) in lighting.tires.iter_mut().zip(
            self.meshes
                .iter()
                .filter(|m| m.prop_visible && m.surface == Surface::Tread)
                .filter_map(|m| {
                    let center = m.model_matrix.transform_point3(m.bounds.center);
                    let radius = m.bounds.extent.max_element();
                    (center.distance_squared(eye) < 24. * 24. && (0.12..1.25).contains(&radius))
                        .then_some(center.extend(radius).to_array())
                }),
        ) {
            *slot = wheel;
        }
        let (rain, outdoors) = g.rain.update(self, cfg, dt, g.frozen, sun.y, vp, &lighting.tires);
        lighting.rain = rain;
        let [intensity, clouds, ..] = lighting.rain.state;
        lighting.grading = cfg.grading(sun.y, clouds, intensity, outdoors);
        lighting.effects[3] = lighting.rain.screen[2];
        lighting.sun[3] *= 1. - 0.84 * clouds;
        lighting.control[0] *= 1. - 0.24 * clouds;
        lighting.effects[1] = lighting.effects[1].max((intensity * 2.5 - 0.55).clamp(0., 1.));
        if !g.frozen {
            g.probe.update(self, encoder, sun, GraphicsSettings { sun: lighting.sun[3], ..cfg }, wind);
        }
        {
            let night = sun.y < 0.32;
            let driving_lights = night || lighting.effects[1] > 0.;
            let mut lamps = Vec::new();
            let mut street = Vec::new();
            let mut tunnel = Vec::new();
            let mut carriers = Vec::new();
            let mut strobes = Vec::new();
            for m in meshes()
                .filter(|m| match m.surface {
                    Surface::Civilian | Surface::Emergency => true,
                    Surface::TunnelSpot => world_scene_visible(m.world_scene, self.active_world_scenes.as_ref()),
                    Surface::Lamp => night,
                    Surface::ParkLantern => night && m.model_matrix == Mat4::IDENTITY
                        && world_scene_visible(m.world_scene, self.active_world_scenes.as_ref()),
                    Surface::Head => driving_lights,
                    Surface::Tail => driving_lights || m.brake > 0.,
                    _ => false,
                })
            {
                // Gather the optical draws while walking the resident meshes
                // for conventional lights. The traffic pass only needs these.
                if let Some(optics) = &m.optics {
                    carriers.push((m, optics.as_ref()));
                    continue;
                }
                if m.surface == Surface::Emergency {
                    strobes.push(m);
                    continue;
                }
                let mut p = m.model_matrix.transform_point3(m.bounds.center);
                if m.surface == Surface::ParkLantern {
                    // The glass occupies v=0.08..0.69 from the top of the draw.
                    p.y += m.bounds.extent.y * 0.23;
                }
                let dist = p.distance_squared(eye);
                // Traffic uses nearby tunnel positions even behind the camera.
                if m.surface == Surface::TunnelSpot && dist <= 120. * 120. {
                    tunnel.push(p);
                }
                let scenery = matches!(m.surface, Surface::Lamp | Surface::ParkLantern | Surface::TunnelSpot);
                if scenery {
                    if dist >= cfg.lighting_distance.powi(2)
                        || !view.intersects(Bounds { center: p, extent: Vec3::splat(26.) })
                    {
                        continue;
                    }
                } else if dist > 120. * 120. {
                    continue;
                }
                let (dir, kind) = match m.surface {
                    Surface::Head => (
                        m.model_matrix.transform_vector3(Vec3::new(0., -0.095, -1.)),
                        1.,
                    ),
                    Surface::Tail => (m.model_matrix.transform_vector3(Vec3::Z), 2.),
                    Surface::Lamp => (Vec3::NEG_Y, 3.),
                    Surface::ParkLantern => (Vec3::NEG_Y, 5.),
                    Surface::TunnelSpot => (m.model_matrix.transform_vector3(m.spot_axis), 4.),
                    _ => continue,
                };
                // Only tails need brake pressure. Headlights use this component
                // for the pursuit beam cutoff even between flashes.
                let signal = if matches!(m.emergency, emergency::Geometry::PoliceHeadlight) {
                    1.
                } else {
                    m.brake
                };
                let selected = if scenery { &mut street } else { &mut lamps };
                selected.push((
                    dist,
                    LocalLight {
                        position: p.extend(kind).to_array(),
                        direction: dir.normalize_or_zero().extend(signal).to_array(),
                    },
                ));
            }
            let candidates = street.len();
            let (count, end) = lighting.streets.build(eye, cfg, street);
            g.scenery_lights.set((candidates, count, end));
            lighting.ranges[1] = count.div_ceil(32) as f32;
            lamps.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            for (slot, (_, lamp)) in lighting
                .lamps
                .iter_mut()
                .take(if cfg.quality == Quality::Low {
                    6
                } else {
                    LIGHTS
                })
                .zip(lamps)
            {
                *slot = lamp;
                lighting.effects[2] += 1.;
            }
            // Keep off-camera casters, but skip scenery selection work for
            // distant batches. No iteration at all when the banks are dark.
            let walls = meshes().filter_map(|m| {
                let emergency::Geometry::Walls(faces) = &m.emergency else { return None };
                let gap = (eye - m.bounds.center).abs() - m.bounds.extent;
                // Maximum High selection distance plus the longest throw.
                if gap.max_element() > 84. + 40.
                    || !world_scene_visible(m.world_scene, self.active_world_scenes.as_ref())
                {
                    return None;
                }
                Some((m.bounds, faces.as_ref()))
            });
            lighting.traffic.emergency_lights(&strobes, view, cfg.quality, eye, sun.y, walls);
            g.civilian_stats.set(lighting.traffic.prepare(
                &self.queue, &carriers, view, cfg.quality, eye, sun.y.min(0.95 - intensity*1.5), &tunnel,
            ));
        }
        g.cover.update(self, cfg, dt, &lighting.contact);
        self.queue
            .write_buffer(&g.buffer, 0, bytemuck::bytes_of(&lighting));
        if !cfg.casts_shadows() {
            return rocks;
        }
        light_range::draw_cascade(self, encoder, light_vp, Some((&rocks, trees)));
        rocks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_presets_bypass_the_entire_treatment() {
        let mut cfg = GraphicsSettings::default();
        assert_eq!(cfg.color_grading, ColorGrading::Modern);
        assert_eq!(cfg.grading_intensity, 1.);
        assert_eq!(cfg.grading(0.8, 0., 0., 1.), [0.; 4]);
        for preset in ColorGrading::ALL {
            cfg.color_grading = preset;
            for value in [0., -0.1, f32::NAN, f32::INFINITY] {
                cfg.grading_intensity = value;
                assert_eq!(cfg.bounded().grading(0.8, 0., 0., 1.), [0.; 4]);
            }
            cfg.grading_intensity = 2.;
            assert_eq!(cfg.bounded().grading_intensity, 1.);
        }
    }

    #[test]
    fn grading_follows_solar_elevation_weather_and_shelter() {
        for preset in [ColorGrading::Classic2005, ColorGrading::Remastered2005] {
            let mut cfg = GraphicsSettings {
                color_grading: preset,
                grading_intensity: 0.55,
                ..Default::default()
            };
            let noon = cfg.grading(0.9, 0., 0., 1.);
            let cloudy = cfg.grading(0.9, 1., 0., 1.);
            let raining = cfg.grading(0.9, 1., 1., 1.);
            assert_eq!(noon[0], 0.55);
            assert_eq!(noon[1], f32::from(preset == ColorGrading::Classic2005));
            assert!(noon[2] > cloudy[2] && cloudy[2] > raining[2]);
            assert!(raining[2] > cfg.grading(-0.5, 0., 0., 1.)[2]);
            assert!(noon[2] > cfg.grading(0.9, 0., 0., 0.)[2]);
            assert!(cfg.grading(0.18, 0., 0., 1.)[3] > noon[3]);
            let mut last = cfg.grading(-0.9, 0., 0., 1.);
            for minute in 0..1440 {
                cfg.hour = minute as f32 / 60.;
                let next = cfg.grading(cfg.direction().y, 0., 0., 1.);
                for (a, b) in next.iter().zip(last) {
                    assert!((0.0..=1.).contains(a) && (a - b).abs() < 0.025);
                }
                last = next;
            }
        }
    }

    #[test]
    fn reference_light_rotation_preserves_elevation_and_weather_response() {
        let mut cfg = GraphicsSettings {
            color_grading: ColorGrading::Classic2005,
            ..Default::default()
        };
        let sun = cfg.direction();
        cfg.sun_offset_degrees = 90.;
        let turned = cfg.direction();
        assert!(turned.abs_diff_eq(Vec3::new(sun.z, sun.y, -sun.x), 0.00001));
        assert_eq!(cfg.grading(sun.y, 0.5, 0., 1.), cfg.grading(turned.y, 0.5, 0., 1.));
    }

    #[test]
    fn cycle_wraps_and_freezes_without_pole_singularities() {
        let mut s = GraphicsSettings {
            hour: 23.,
            cycle_minutes: 12.,
            ..Default::default()
        };
        s = s.advance(60.);
        assert!((s.hour - 1.).abs() < 0.0001);
        s.cycle_minutes = 0.;
        assert_eq!(s.advance(1800.).hour, s.hour);
        for i in 0..1440 {
            s.hour = i as f32 / 60.;
            let sun = s.direction();
            assert!(sun.is_normalized() && sun.cross(Vec3::Y).length() > 0.1);
            if i == 720 {
                assert!(sun.y > 0.9);
            }
            if i == 0 {
                assert!(sun.y < -0.9);
            }
        }
    }
    #[test]
    fn smoothing_respects_panel_boundaries_and_hard_edges() {
        let panel = |name: &str, normal: Vec3| Mesh {
            environment: None,
            name: name.into(),
            vertices: vec![Vertex {
                position: [1., 2., 3.],
                normal: normal.to_array(),
                uv: [0.1, 0.4],
                color: [1.; 4],
            }],
            indices: vec![],
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            tint: [1.; 4],
            transparent: false,
        };
        let mut meshes = [
            panel("SHELL::BODY_LEFT", Vec3::X),
            panel("SHELL::BODY_TOP", Vec3::new(1., 0.2, 0.)),
            panel("SHELL::BODY_SIDE", Vec3::Y),
            panel("OTHER::BODY_LEFT", Vec3::X),
        ];
        smooth_panels(&mut meshes);
        let [left, top, side, other] = meshes.map(|m| {
            assert_eq!(m.vertices[0].position, [1., 2., 3.]);
            assert_eq!(m.vertices[0].uv, [0.1, 0.4]);
            Vec3::from(m.vertices[0].normal)
        });
        assert!(left.is_normalized() && left.y > 0.);
        assert_eq!(left, top);
        assert_eq!(side, Vec3::Y);
        assert_eq!(other, Vec3::X);
    }

    #[test]
    fn paving_is_dry_and_dielectric_by_default() {
        assert_eq!(GraphicsSettings::default().advance(45.).wetness, 0.);
        for surface in [Surface::Asphalt, Surface::Concrete, Surface::Marking] {
            let [metal, rough, coat, _] = surface.params();
            assert_eq!((metal, coat), (0., 0.));
            assert!(rough >= 0.7);
        }
    }

    #[test]
    fn material_roles_do_not_depend_on_vehicle_identity() {
        for (name, expected) in [
            ("population-slot/32/7/car::BODY", Surface::Paint),
            ("population-slot/32/7/COP_KIT00::GLASS::flash", Surface::Emergency),
            ("emergency lamp active", Surface::Emergency),
            ("COUPE::WINDOW_LEFT_FRONT", Surface::Glass),
            ("101:9:BUILDING:WINDOW_BRICK", Surface::Wall(Cladding::Brick)),
            ("CAR::LEFT_HEADLIGHT_KIT00_BULB", Surface::Head),
            ("CAR::RIGHT_BRAKELIGHT_KIT00_BULB", Surface::Tail),
            ("CAR::TIRE_KIT00_SIDEWALL", Surface::Rubber),
            ("CAR::TIRE_KIT00_TREAD", Surface::Tread),
            ("BODY::BODY_ALUMINUM", Surface::Aluminum),
            ("BODY::BODY_CHROME", Surface::Metal),
            ("BODY::CARBONFIBRE_HOOD", Surface::Carbon),
            ("FRONT_TIRE_A::RIM_KIT00_SILVER", Surface::Aluminum),
            ("FRONT_TIRE_A::RIM_KIT00_DULL_PLASTIC", Surface::Plastic),
            ("COUPE::WINDOW_FRONT_MASK", Surface::Plastic),
            ("CAR::LEFT_HEADLIGHT_KIT00_GLASS", Surface::Lens),
            ("101:8:TRN_ROAD_:PavementA_PED", Surface::Marking),
            ("101:8:TRN_ROAD_:OBJ_Guardrail", Surface::Wall(Cladding::Alloy)),
            ("101:8:TRN_ROAD_:TRNS_SandA_LD_SandA_01", Surface::Base),
            ("101:8:TRN_ROAD_:SPEC_TRNS_GravelA_LC_PavementB_GravelA_01", Surface::Base),
            ("101:9:TRN_ROAD_:Sidewalk", Surface::Concrete),
            ("101:6:XT_CT_FALLTREES_1B_JG_00:treeleaves", Surface::Foliage),
            ("709:482:XT_BUSH_FOREST_1A_JG_00:treeleaves", Surface::Shrub),
            ("709:63:XT_EVRGRN_TREELINEL_1B_00:treecards", Surface::Foliage),
            ("709:28:XT_JPNMAPLE_1B_JG_00:Falltree2 trunk_CollegeTrees10014", Surface::Bark),
            ("CAR::TRUNK", Surface::Base),
            (
                "101:0:XO_STREETLIGHTD2:OBJ_telepole_lite_BRIGHT",
                Surface::Lamp,
            ),
            ("101:0:XO_STREETLIGHTD2:ARC_Crossbeam", Surface::Base),
            ("2013:69:XO_PARKLAMPA_1B_00:ARC_WIND_STORELIT_Lights10073:m63", Surface::ParkLantern),
            ("301:21:XO_PARKLAMPA_1B_00:ARC_WIND_STORELIT_Lights10073", Surface::ParkLantern),
        ] {
            assert_eq!(Surface::classify(name), expected);
            let params = expected.params();
            assert!(params[1] > 0. && params[..3].iter().all(|v| (0.0..=1.0).contains(v)));
        }
    }
}

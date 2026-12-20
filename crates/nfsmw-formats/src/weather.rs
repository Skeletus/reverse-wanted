//! PC L2RA weather fields and precipitation exclusions. See WEATHER-EVIDENCE.md
//! for the native consumers. All queries take engine world metres [X, Y, Z].
use crate::{chunk::Chunks, u32le, world_visibility::Region, Error, Result};
use std::{fs::File, io::Read, path::Path};

const MAX_TRACK: usize = 16 * 1024 * 1024;
const MAX_DEPTH: u8 = 16;
const MAX_COVER_POINTS: usize = 128;

#[derive(Clone, Debug)]
pub struct WeatherMap {
    rain: Field<2>,
    clouds: Field<2>,
    normal_fog: Field<8>,
    rain_fog: Field<8>,
    cover: Vec<(f32, Region)>,
}

/// Regional targets before time gating, temporal smoothing or shelter.
/// Gate values are thresholds on a periodic signal, not event probabilities.
#[derive(Clone, Copy, Debug)]
pub struct WeatherSample {
    pub rain: f32,
    pub rain_gate: f32,
    pub clouds: f32,
    pub cloud_gate: f32,
    pub covered: bool,
    /// Unblended native rows. Channels 2..=4 store RGB on a 0–255 scale.
    pub normal_fog: [f32; 8],
    pub rain_fog: [f32; 8],
}

impl WeatherMap {
    pub fn load(game_root: &Path) -> Result<Self> {
        let mut bytes = Vec::new();
        File::open(game_root.join("TRACKS/L2RA.BUN"))
            .and_then(|f| f.take(MAX_TRACK as u64 + 1).read_to_end(&mut bytes))
            .map_err(|_| Error("cannot read weather track"))?;
        Self::parse(&bytes)
    }

    pub fn parse(track: &[u8]) -> Result<Self> {
        if track.len() > MAX_TRACK {
            return Err(Error("weather track exceeds input budget"));
        }
        let fields = child(track, 0x8003b600)?;
        let regions = child(child(track, 0x80034147)?, 0x3414a)?;
        let (mut rain, mut clouds, mut normal_fog, mut rain_fog) = (None, None, None, None);
        for layer in Chunks::new(fields) {
            let layer = layer?;
            if layer.id != 0x8003b601 {
                continue;
            }
            let bytes = layer.payload;
            let header = child(bytes, 0x3b602)?;
            // Case-sensitive bStringHash of "Rain", "Clouds", "Normal Fog", "Rain Fog".
            let dst = match u32le(header, 0)? {
                0x001c8929 => &mut rain,
                0x573098e9 => &mut clouds,
                0x1da6aca4 => &mut normal_fog,
                0x6031ba45 => &mut rain_fog,
                _ => continue,
            };
            if dst.replace((header, bytes)).is_some() {
                return Err(Error("duplicate weather field"));
            }
        }
        Ok(Self {
            rain: Field::parse(rain)?,
            clouds: Field::parse(clouds)?,
            normal_fog: Field::parse(normal_fog)?,
            rain_fog: Field::parse(rain_fog)?,
            cover: parse_cover(regions)?,
        })
    }

    /// Classes 3, 4, 5 and 7 feed the native rain exclusion test. Above a
    /// bridge's ceiling the same footprint remains open to the weather.
    pub fn covered(&self, [x, y, z]: [f32; 3]) -> bool {
        self.cover
            .iter()
            .any(|(roof, region)| y < *roof && region.contains([x, -z]))
    }

    /// Add virtual roofs to an X/Z grid of [height, retention] samples.
    /// Negative retention excludes artificial roofs from impact particles.
    pub fn raster_cover(
        &self,
        origin: [f32; 2],
        cell_size: f32,
        side: usize,
        pixels: &mut [[f32; 2]],
    ) {
        if side.checked_mul(side) != Some(pixels.len())
            || side == 0
            || cell_size <= 0.
            || !cell_size.is_finite()
            || !origin.iter().all(|v| v.is_finite())
        {
            return;
        }
        let end = origin.map(|start| start + side as f32 * cell_size);
        let cell = |v: f32, start: f32| (((v - start) / cell_size) as usize).min(side);
        let mut crossings = [0.; MAX_COVER_POINTS];
        for (roof, region) in &self.cover {
            let [x0, y0] = region.bounds_min;
            let [x1, y1] = region.bounds_max;
            if x0 >= end[0] || x1 <= origin[0] || -y1 >= end[1] || -y0 <= origin[1] {
                continue;
            }
            let zs = cell(-y1, origin[1])..(cell(-y0, origin[1]) + 1).min(side);
            for z in zs {
                let world_z = origin[1] + (z as f32 + 0.5) * cell_size;
                // Intersect a roof once per scanline. Tunnel polygons can
                // otherwise require a full edge walk for every covered texel.
                let mut count = 0;
                for x in region.crossings(-world_z) {
                    crossings[count] = x;
                    count += 1;
                }
                crossings[..count].sort_unstable_by(f32::total_cmp);
                for pair in crossings[..count].chunks_exact(2) {
                    let first = cell(pair[0], origin[0]);
                    let end = (cell(pair[1], origin[0]) + 1).min(side);
                    for x in first..end {
                        let world_x = origin[0] + (x as f32 + 0.5) * cell_size;
                        let pixel = &mut pixels[z * side + x];
                        if world_x >= pair[0] && world_x < pair[1] && *roof > pixel[0] + 0.35 {
                            *pixel = [*roof, -1.];
                        }
                    }
                }
            }
        }
    }

    pub fn sample(&self, position: [f32; 3]) -> WeatherSample {
        let p = [position[0], -position[2]];
        let [rain, rain_gate] = self.rain.at(p);
        let [clouds, cloud_gate] = self.clouds.at(p);
        WeatherSample {
            rain,
            rain_gate,
            clouds,
            cloud_gate,
            covered: self.covered(position),
            normal_fog: self.normal_fog.at(p),
            rain_fog: self.rain_fog.at(p),
        }
    }
}

fn child(bytes: &[u8], id: u32) -> Result<&[u8]> {
    let mut result = None;
    for chunk in Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id == id && result.replace(chunk.payload).is_some() {
            return Err(Error("duplicate weather chunk"));
        }
    }
    result.ok_or(Error("missing weather chunk"))
}

fn floats<const N: usize>(bytes: &[u8], offset: usize) -> Result<[f32; N]> {
    let mut values = [0.; N];
    for (i, v) in values.iter_mut().enumerate() {
        *v = f32::from_bits(u32le(bytes, offset + 4 * i)?);
        if !v.is_finite() || v.abs() > 1_000_000. {
            return Err(Error("invalid weather value"));
        }
    }
    Ok(values)
}

/// Nodes may share children. A zero first index marks a leaf whose second
/// word selects a row. PC tables use both 8-bit and 16-bit node indices.
#[derive(Clone, Debug)]
struct Field<const N: usize> {
    bounds: [f32; 4],
    nodes: Vec<[u16; 4]>,
    rows: Vec<[f32; N]>,
}

impl<const N: usize> Field<N> {
    fn parse(parts: Option<(&[u8], &[u8])>) -> Result<Self> {
        let (header, bytes) = parts.ok_or(Error("missing weather field"))?;
        let bounds = floats::<4>(header, 4)?;
        let n = u32le(header, 20)? as usize;
        let count = u32le(header, 24)? as usize;
        if bounds[0] >= bounds[2]
            || bounds[1] >= bounds[3]
            || !(1..=4096).contains(&n)
            || !(1..=256).contains(&count)
            || u32le(header, 28)? as usize != N * 4
            || u32le(header, 32)? as usize != N
        {
            return Err(Error("unsupported weather field"));
        }
        let types = child(bytes, 0x3b603)?;
        let columns = child(bytes, 0x3b604)?;
        let data = child(bytes, 0x3b605)?;
        if data.len() != count * N * 4 || columns.len() != N * 4 || types.len() != N * 4 {
            return Err(Error("invalid weather row size"));
        }
        for i in 0..N {
            if u32le(types, i * 4)? != 0 || u32le(columns, i * 4)? as usize != i * 4 {
                return Err(Error("unsupported weather columns"));
            }
        }
        let mut rows = Vec::with_capacity(count);
        for row in data.chunks_exact(4 * N) {
            let values = floats::<N>(row, 0)?;
            if N == 2 && !values.iter().all(|v| (0.0..=1.0).contains(v)) {
                return Err(Error("invalid weather target"));
            }
            rows.push(values);
        }
        let mut nodes = Vec::with_capacity(n);
        for chunk in Chunks::new(bytes) {
            let chunk = chunk?;
            let size = match chunk.id {
                0x3b607 => 4,
                0x3b608 => 8,
                _ => continue,
            };
            if !nodes.is_empty() || chunk.payload.len() != n * size {
                return Err(Error("invalid weather tree size"));
            }
            for b in chunk.payload.chunks_exact(size) {
                nodes.push(std::array::from_fn(|i| {
                    if size == 4 {
                        u16::from(b[i])
                    } else {
                        u16::from_le_bytes([b[2 * i], b[2 * i + 1]])
                    }
                }));
            }
        }
        let field = Self {
            bounds,
            nodes,
            rows,
        };
        field.depth(0, &mut vec![0; n], MAX_DEPTH)?;
        Ok(field)
    }

    // Memoize subtree depths so shared branches cannot amplify parse work.
    fn depth(&self, i: usize, depths: &mut [u8], remaining: u8) -> Result<u8> {
        let node = self
            .nodes
            .get(i)
            .ok_or(Error("weather child outside tree"))?;
        if remaining == 0 || depths[i] > remaining {
            return Err(Error("cyclic or deep weather tree"));
        }
        if depths[i] != 0 {
            return Ok(depths[i]);
        }
        depths[i] = u8::MAX;
        let mut depth = 1;
        if node[0] == 0 {
            if usize::from(node[1]) >= self.rows.len() {
                return Err(Error("weather row outside table"));
            }
        } else {
            for &child in node {
                depth = depth.max(1 + self.depth(usize::from(child), depths, remaining - 1)?);
            }
        }
        depths[i] = depth;
        Ok(depth)
    }

    fn at(&self, p: [f32; 2]) -> [f32; N] {
        let mut bounds = self.bounds;
        let mut node = self.nodes[0];
        while node[0] != 0 {
            let mut quadrant = 0;
            for axis in 0..2 {
                let mid = (bounds[axis] + bounds[axis + 2]) * 0.5;
                let high = p[axis] >= mid;
                quadrant = 2 * quadrant + usize::from(high);
                bounds[if high { axis } else { axis + 2 }] = mid;
            }
            node = self.nodes[usize::from(node[quadrant])];
        }
        self.rows[usize::from(node[1])]
    }
}

fn parse_cover(mut bytes: &[u8]) -> Result<Vec<(f32, Region)>> {
    let mut cover = Vec::new();
    while !bytes.is_empty() {
        let layout = u32le(bytes, 0x40)?;
        let count = (layout & 0xffff) as usize;
        let size = (layout >> 16) as usize;
        let row = bytes
            .get(..size)
            .filter(|_| size >= 0x44 + 8 * count)
            .ok_or(Error("invalid weather polygon stride"))?;
        bytes = &bytes[size..];
        if !matches!(u32le(row, 0)?, 3 | 4 | 5 | 7) {
            continue;
        }
        if !(3..=MAX_COVER_POINTS).contains(&count) || cover.len() >= 2048 {
            return Err(Error("weather polygon budget exceeded"));
        }
        let [roof] = floats(row, 0x14)?;
        let bounds_min = floats(row, 0x20)?;
        let bounds_max = floats(row, 0x28)?;
        let mut points = Vec::with_capacity(count);
        for i in 0..count {
            let p = floats::<2>(row, 0x44 + 8 * i)?;
            if (0..2).any(|a| p[a] < bounds_min[a] || p[a] > bounds_max[a]) {
                return Err(Error("weather point outside bounds"));
            }
            points.push(p);
        }
        cover.push((
            roof,
            Region {
                id: 0,
                bounds_min,
                bounds_max,
                points,
                scene_ids: Vec::new(),
            },
        ));
    }
    Ok(cover)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(id: u32, data: &[u8]) -> Vec<u8> {
        [
            id.to_le_bytes().as_slice(),
            &(data.len() as u32).to_le_bytes(),
            data,
        ]
        .concat()
    }

    fn field(wide: bool, nodes: &[u8]) -> Result<Field<2>> {
        let mut header = [0u8; 36];
        for (i, word) in [8f32.to_bits(), 8f32.to_bits(), 5, 4, 8, 2]
            .iter()
            .enumerate()
        {
            header[12 + i * 4..16 + i * 4].copy_from_slice(&word.to_le_bytes());
        }
        let data = [0., 0., 0.25, 0., 0.5, 0., 1., 0.]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<_>>();
        let tree = if wide {
            let words = nodes
                .iter()
                .flat_map(|&x| u16::from(x).to_le_bytes())
                .collect::<Vec<_>>();
            chunk(0x3b608, &words)
        } else {
            chunk(0x3b607, nodes)
        };
        let bytes = [
            chunk(0x3b603, &[0; 8]),
            chunk(0x3b604, &[0, 0, 0, 0, 4, 0, 0, 0]),
            chunk(0x3b605, &data),
            tree,
        ]
        .concat();
        Field::parse(Some((&header, &bytes)))
    }

    #[test]
    fn tree_orientation_boundaries_and_bad_links() {
        let mut nodes = [1, 2, 3, 4, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0];
        for wide in [false, true] {
            let f = field(wide, &nodes).unwrap();
            assert_eq!(f.at([1., 1.])[0], 0.);
            assert_eq!(f.at([1., 4.])[0], 0.25);
            assert_eq!(f.at([4., 1.])[0], 0.5);
            assert_eq!(f.at([4., 4.])[0], 1.);
        }
        assert!(field(false, &nodes[..19]).is_err());
        nodes[5] = 4;
        assert!(field(true, &nodes).is_err());
        nodes[4] = 1;
        assert!(field(false, &nodes).is_err());
        nodes[4] = 5;
        assert!(field(true, &nodes).is_err());
    }

    #[test]
    fn cover_uses_polygon_and_ceiling_and_clips_to_grid() {
        // Triangle from (-2, 2) to (2, 2) to (-2, 6) in source XY.
        let mut row = vec![0u8; 0x44 + 3 * 8];
        row[0] = 4;
        row[0x14..0x18].copy_from_slice(&12f32.to_le_bytes());
        row[0x40] = 3;
        row[0x42] = row.len() as u8;
        for (offset, values) in [
            (0x20, &[-2., 2., 2., 6.][..]),
            (0x44, &[-2., 2., 2., 2., -2., 6.]),
        ] {
            for (index, value) in values.iter().enumerate() {
                let start = offset + index * 4;
                row[start..start + 4].copy_from_slice(&f32::to_le_bytes(*value));
            }
        }
        let cover = parse_cover(&row).unwrap();
        let empty = Field {
            bounds: [0.; 4],
            nodes: vec![[0; 4]],
            rows: vec![[0.; 2]],
        };
        let fog = Field {
            bounds: [0.; 4],
            nodes: vec![[0; 4]],
            rows: vec![[0.; 8]],
        };
        let mut m = WeatherMap {
            rain: empty.clone(),
            clouds: empty,
            normal_fog: fog.clone(),
            rain_fog: fog,
            cover,
        };
        assert!(m.covered([-1., 11., -3.]));
        assert!(!m.covered([-1., 12., -3.]));
        assert!(!m.covered([1., 11., -5.]));
        let mut pixels = [[0., 1.]; 9];
        m.raster_cover([-1., -5.], 1., 3, &mut pixels);
        for (i, px) in pixels.into_iter().enumerate() {
            let p = [(i % 3) as f32 - 0.5, 0., (i / 3) as f32 - 4.5];
            assert_eq!(px, if m.covered(p) { [12., -1.] } else { [0., 1.] });
        }
        // Two disjoint spans in a row, shared corners on texel centres,
        // and grid origins that clip the first, last or both spans.
        m.cover[0].1.points = vec![
            [-2., 2.], [2., 2.], [2., 6.], [1., 6.],
            [1., 3.], [-1., 3.], [-1., 6.], [-2., 6.],
        ];
        for x0 in [-3.25, -1.75, 0.25] {
            let mut grid = [[0., 1.]; 12 * 12];
            m.raster_cover([x0, -6.25], 0.5, 12, &mut grid);
            for (i, pixel) in grid.iter().enumerate() {
                let x = x0 + (i % 12) as f32 * 0.5 + 0.25;
                let z = -6. + (i / 12) as f32 * 0.5;
                assert_eq!(pixel[1] < 0., m.covered([x, 0., z]), "at {x}, {z}");
            }
        }
        assert!(parse_cover(&row[..row.len() - 1]).is_err());
        row[0] = 9;
        assert!(parse_cover(&row).unwrap().is_empty());
        row[0x42] = 0;
        assert!(parse_cover(&row).is_err());
    }

    #[test]
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn installed_track_uses_engine_axes_and_elevated_cover() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let m = WeatherMap::load(Path::new(&root)).unwrap();
        assert_eq!(m.cover.len(), 399);
        let p = [4337., 29., -1509.];
        let s = m.sample(p);
        assert_eq!((s.rain, s.rain_gate), (0.6, 0.04));
        assert_eq!((s.clouds, s.cloud_gate), (1., 0.05));
        assert_eq!(s.normal_fog[1], 243.);
        assert_eq!(s.rain_fog[1], 60.);
        assert!(s.covered);
        assert!(!m.covered([p[0], 30., p[2]]));
        assert!(!m.covered([p[0], 29., -p[2]]));
        let mut pixels = [[29., 0.5]; 4];
        pixels[1] = [29.7, 0.8];
        pixels[3] = [32., 1.0];
        m.raster_cover([4336.5, -1509.5], 1., 2, &mut pixels);
        assert_eq!(pixels, [[30., -1.], [29.7, 0.8], [30., -1.], [32., 1.]]);
    }
}

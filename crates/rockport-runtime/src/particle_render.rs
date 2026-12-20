//! Camera-facing quads from recovered particle sprite fields and original TPKs.
//! This is the host mesh adapter; emitter simulation owns size/color/UV/rotation.
use crate::environment_particles::ParticleSprite;
use glam::Vec3;
use nfsmw_render::{Mesh, ParticleBatch, Vertex};
use rockport_assets::destruction_particle_textures::ParticleTexture;
use std::collections::BTreeMap;

pub fn batches(
    sprites: &[ParticleSprite],
    textures: &BTreeMap<u32, ParticleTexture>,
    right: Vec3,
    up: Vec3,
) -> Vec<ParticleBatch> {
    if !right.is_finite()
        || !up.is_finite()
        || right.length_squared() < 0.5
        || up.length_squared() < 0.5
    {
        return Vec::new();
    }
    let right = right.normalize();
    let up = up.normalize();
    let normal = right.cross(up).normalize_or_zero();
    let mut grouped: BTreeMap<u32, Vec<&ParticleSprite>> = BTreeMap::new();
    for sprite in sprites.iter().take(1024) {
        if sprite.center.is_finite()
            && sprite.half_size.is_finite()
            && sprite.half_size > 0.
            && sprite.rotation_radians.is_finite()
        {
            grouped.entry(sprite.texture_key).or_default().push(sprite);
        }
    }
    let mut out = Vec::new();
    for (key, mut sprites) in grouped {
        let Some(texture) = textures.get(&key) else {
            continue;
        };
        if ![1, 2].contains(&texture.raw_blend) {
            continue;
        }
        // Stable within-texture depth order. Cross-material ordering remains a
        // host renderer policy, not a claim of native D3D batching parity.
        sprites.sort_by(|a, b| a.center.dot(normal).total_cmp(&b.center.dot(normal)));
        let mut vertices = Vec::with_capacity(sprites.len() * 4);
        let mut indices = Vec::with_capacity(sprites.len() * 6);
        for sprite in sprites {
            let base = vertices.len() as u32;
            let (sin, cos) = sprite.rotation_radians.sin_cos();
            let h = sprite.half_size;
            let corners = [
                // Native6c1160: UV.y increases along the camera-up corner.
                (-h, -h, sprite.uv_min),
                (h, -h, [sprite.uv_max[0], sprite.uv_min[1]]),
                (h, h, sprite.uv_max),
                (-h, h, [sprite.uv_min[0], sprite.uv_max[1]]),
            ];
            for (x, y, uv) in corners {
                vertices.push(Vertex {
                    position: (sprite.center
                        + right * (x * cos - y * sin)
                        + up * (x * sin + y * cos))
                        .to_array(),
                    normal: normal.to_array(),
                    uv,
                    color: sprite.color,
                });
            }
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        out.push(ParticleBatch {
            texture_key: key,
            additive: texture.raw_blend == 2,
            mesh: Mesh {
                environment: None,
                name: format!("m63-original-particle-{key:08x}"),
                vertices,
                indices,
                texture: texture.texture.clone(),
                tint: [1.; 4],
                transparent: true,
            },
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_sprite_fields_reach_quad_without_generic_texture_or_color() {
        let texture = ParticleTexture {
            key: 7,
            name: "fixture".into(),
            texture: nfsmw_render::Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            descriptor_offset: 0,
            raw_descriptor: [0; 124],
            raw_alpha_test: 2,
            raw_blend: 2,
        };
        let textures = BTreeMap::from([(7, texture)]);
        let sprite = ParticleSprite {
            center: Vec3::new(1., 2., 3.),
            half_size: 2.,
            rotation_radians: 0.,
            color: [0.2, 0.3, 0.4, 0.5],
            texture_key: 7,
            uv_min: [0.25, 0.5],
            uv_max: [0.5, 0.75],
        };
        let result = batches(std::slice::from_ref(&sprite), &textures, Vec3::X, Vec3::Y);
        assert_eq!(result.len(), 1);
        assert!(result[0].additive);
        assert_eq!(result[0].mesh.indices, [0, 1, 2, 0, 2, 3]);
        assert_eq!(result[0].mesh.vertices[0].position, [-1., 0., 3.]);
        assert_eq!(result[0].mesh.vertices[0].color, sprite.color);
        assert_eq!(result[0].mesh.vertices[0].uv, [0.25, 0.5]);
        assert!(batches(&[sprite], &BTreeMap::new(), Vec3::X, Vec3::Y).is_empty());
    }
}

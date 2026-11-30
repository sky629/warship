//! 수면입니다. 표준 재질에 물결의 셰이더(`shaders/water.wesl`)를 더한 재질로 그립니다.
//!
//! 셰이더는 시간에 따라 움직이는 물결의 법선으로 해의 빛을 받고, 섬의 물가와 물마루에 물거품을 그립니다.
//! 수면은 맵보다 넓어서, 맵의 밖에서도 바다가 이어져 보입니다.

use bevy::light::NotShadowCaster;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use warship_protocol::WireIsland;

const SHADER: &str = "shaders/water.wesl";
/// 셰이더가 물가를 그리는 섬의 수의 한도입니다. 셰이더의 배열의 길이와 같습니다.
const ISLANDS: usize = 32;
/// 수면이 맵의 가장자리 밖으로 이어지는 거리(타일)입니다.
const MARGIN: f32 = 90.0;
const DEEP: LinearRgba = LinearRgba::rgb(0.006, 0.04, 0.085);
const SHALLOW: LinearRgba = LinearRgba::rgb(0.035, 0.27, 0.3);
const FOAM: LinearRgba = LinearRgba::rgb(0.85, 0.93, 0.95);

pub type WaterMaterial = ExtendedMaterial<StandardMaterial, Water>;

/// 표준 재질에 더하는 수면의 값입니다.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Water {
    #[uniform(100)]
    settings: WaterSettings,
}

/// 셰이더의 `Water`와 같은 순서의 값입니다.
#[derive(ShaderType, Debug, Clone)]
struct WaterSettings {
    deep: Vec4,
    shallow: Vec4,
    foam: Vec4,
    /// x는 섬의 수입니다.
    count: Vec4,
    /// 섬마다 가운데의 x와 z, 반지름입니다.
    islands: [Vec4; ISLANDS],
}

impl MaterialExtension for Water {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// 섬의 둘레에 물가가 생기는 수면의 재질입니다. 섬이 한도보다 많으면 앞의 섬만 물가를 그립니다.
pub fn material(islands: &[WireIsland]) -> WaterMaterial {
    let mut places = [Vec4::ZERO; ISLANDS];
    for (place, island) in places.iter_mut().zip(islands) {
        *place = Vec4::new(island.center.x, -island.center.y, island.radius, 0.0);
    }
    let rgb = |color: LinearRgba| Vec4::new(color.red, color.green, color.blue, 1.0);
    ExtendedMaterial {
        base: StandardMaterial {
            perceptual_roughness: 0.16,
            reflectance: 0.6,
            ..default()
        },
        extension: Water {
            settings: WaterSettings {
                deep: rgb(DEEP),
                shallow: rgb(SHALLOW),
                foam: rgb(FOAM),
                count: Vec4::new(islands.len().min(ISLANDS) as f32, 0.0, 0.0, 0.0),
                islands: places,
            },
        },
    }
}

/// 너비와 높이가 `map`인 맵의 수면을 놓을 자리입니다. `mesh`는 한 변이 1인 평면입니다.
pub fn plane(mesh: Handle<Mesh>, material: Handle<WaterMaterial>, map: (f32, f32)) -> impl Bundle {
    let (width, height) = map;
    (
        Mesh3d(mesh),
        MeshMaterial3d(material),
        NotShadowCaster,
        Transform::from_xyz(width / 2.0, 0.0, -height / 2.0).with_scale(Vec3::new(
            width + MARGIN * 2.0,
            1.0,
            height + MARGIN * 2.0,
        )),
    )
}

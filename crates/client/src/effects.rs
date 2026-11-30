//! 화면의 효과입니다. 포를 쏠 때의 섬광과 연기, 포탄이 떨어진 자리의 물보라, 폭발, 배의 뒤의 항적, 불이 붙은 배의 연기를 그립니다.
//!
//! 효과는 모두 잠깐 보였다가 사라지는 덩어리(`Puff`)입니다. 덩어리는 정해진 시간 동안 움직이면서 커졌다가, 끝에 가서 작아지며 사라집니다.
//! 덩어리의 종류마다 도형과 재질을 하나씩 함께 쓰고, 덩어리마다 다른 것은 자리와 크기뿐입니다.
//! 어떤 효과를 낼지는 앞 프레임과 이번 프레임을 비교해서 정합니다. 규칙에는 효과가 없습니다.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use warship_client_core::Frame;
use warship_protocol::WireShot;

use crate::draw::on_water;
use crate::net::CurrentFrame;

/// 한꺼번에 보이는 덩어리의 수의 한도입니다. 넘으면 새 덩어리를 만들지 않습니다.
const MOST: usize = 500;
/// 움직이는 배가 항적을 남기는 간격(초)입니다.
const WAKE_EVERY: f32 = 0.11;
/// 불이 붙은 배가 연기를 내는 간격(초)입니다.
const SMOKE_EVERY: f32 = 0.16;
/// 덩어리가 수명의 이 비율을 지나면 작아지기 시작합니다.
const FADE_FROM: f32 = 0.55;

/// 잠깐 보였다가 사라지는 덩어리입니다.
#[derive(Component)]
pub struct Puff {
    age: f32,
    life: f32,
    /// 1초에 움직이는 거리입니다.
    drift: Vec3,
    /// 처음의 크기와 가장 클 때의 크기입니다.
    size: (f32, f32),
    /// 수면에 납작하게 퍼지는 덩어리는 높이가 변하지 않습니다.
    flat: bool,
}

/// 덩어리의 종류입니다.
#[derive(Clone, Copy)]
enum Kind {
    /// 포구와 폭발의 섬광입니다. 밝아서 번집니다.
    Flash,
    Smoke,
    /// 튀어 오르는 물보라입니다.
    Spray,
    /// 수면에 퍼지는 물거품입니다.
    Foam,
    Ember,
}

/// 덩어리의 도형과 재질입니다.
#[derive(Resource)]
pub struct Looks {
    ball: Handle<Mesh>,
    disc: Handle<Mesh>,
    flash: Handle<StandardMaterial>,
    smoke: Handle<StandardMaterial>,
    spray: Handle<StandardMaterial>,
    foam: Handle<StandardMaterial>,
    ember: Handle<StandardMaterial>,
}

/// 효과를 고를 때 비교하는 앞 프레임과, 되풀이하는 효과의 시계입니다.
#[derive(Resource, Default)]
pub struct Watch {
    prev: Option<Frame>,
    wake: f32,
    smoke: f32,
    /// 덩어리마다 조금씩 다른 값을 주는 데 쓰는 번호입니다.
    count: u32,
}

pub fn setup(
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let mut glow = |color: Color, light: LinearRgba| {
        materials.add(StandardMaterial {
            base_color: color,
            emissive: light,
            unlit: true,
            ..default()
        })
    };
    let flash = glow(Color::srgb(1.0, 0.85, 0.5), LinearRgba::rgb(9.0, 5.0, 1.6));
    let ember = glow(Color::srgb(1.0, 0.5, 0.1), LinearRgba::rgb(5.0, 1.6, 0.3));
    let mut haze = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            ..default()
        })
    };
    commands.insert_resource(Looks {
        ball: meshes.add(
            Sphere::new(0.5)
                .mesh()
                .ico(1)
                .unwrap_or_else(|_| Sphere::new(0.5).into()),
        ),
        disc: meshes.add(Cylinder::new(0.5, 0.01)),
        flash,
        ember,
        smoke: haze(Color::srgba(0.55, 0.55, 0.57, 0.6)),
        spray: haze(Color::srgba(0.9, 0.96, 1.0, 0.75)),
        foam: haze(Color::srgba(0.85, 0.93, 0.97, 0.28)),
    });
    commands.init_resource::<Watch>();
}

/// 번호에서 0 이상 1 미만의 값을 만듭니다. 같은 번호는 같은 값입니다.
fn scatter(seed: u32) -> f32 {
    let mixed = seed.wrapping_mul(0x9E37_79B9) ^ (seed >> 15);
    (mixed.wrapping_mul(0x85EB_CA6B) >> 8) as f32 / (1u32 << 24) as f32
}

/// 앞 프레임과 이번 프레임 사이에 일어난 일의 효과를 만듭니다.
pub fn spawn_effects(
    frame: Res<CurrentFrame>,
    looks: Res<Looks>,
    time: Res<Time>,
    puffs: Query<(), With<Puff>>,
    mut watch: ResMut<Watch>,
    mut commands: Commands,
) {
    let Some(frame) = frame.0.as_ref() else {
        watch.prev = None;
        return;
    };
    let Some(prev) = watch.prev.replace(frame.clone()) else {
        return;
    };
    watch.wake += time.delta_secs();
    watch.smoke += time.delta_secs();
    let (wake, smoke) = (watch.wake >= WAKE_EVERY, watch.smoke >= SMOKE_EVERY);
    if wake {
        watch.wake = 0.0;
    }
    if smoke {
        watch.smoke = 0.0;
    }
    let mut room = MOST.saturating_sub(puffs.iter().count());
    let mut count = watch.count;
    let mut puff = |kind: Kind, at: Vec3, drift: Vec3, size: (f32, f32), life: f32| {
        if room == 0 {
            return;
        }
        room -= 1;
        let (mesh, material, flat) = match kind {
            Kind::Flash => (&looks.ball, &looks.flash, false),
            Kind::Smoke => (&looks.ball, &looks.smoke, false),
            Kind::Spray => (&looks.ball, &looks.spray, false),
            Kind::Foam => (&looks.disc, &looks.foam, true),
            Kind::Ember => (&looks.ball, &looks.ember, false),
        };
        commands.spawn((
            Puff {
                age: 0.0,
                life,
                drift,
                size,
                flat,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            NotShadowCaster,
            Transform::from_translation(at).with_scale(Vec3::splat(size.0)),
        ));
    };
    // 한 자리에서 여러 방향으로 흩어지는 덩어리들입니다.
    let mut burst =
        |kind: Kind, at: Vec3, many: u32, reach: f32, rise: f32, size: f32, life: f32| {
            for _ in 0..many {
                count = count.wrapping_add(1);
                let turn = scatter(count) * std::f32::consts::TAU;
                let out = reach * (0.35 + 0.65 * scatter(count ^ 0x5bd1));
                let drift = Vec3::new(
                    turn.cos() * out,
                    rise * (0.6 + 0.8 * scatter(count ^ 0x1234)),
                    turn.sin() * out,
                );
                let big = size * (0.7 + 0.6 * scatter(count ^ 0x77));
                puff(
                    kind,
                    at,
                    drift,
                    (big * 0.35, big),
                    life * (0.75 + 0.5 * scatter(count ^ 0x99)),
                );
            }
        };

    // 앞 프레임에 없던 포탄은 그사이에 쏜 포탄입니다. 포구에서 섬광과 연기가 납니다.
    for shot in &frame.shots {
        if prev.shots.iter().any(|old| old.volley == shot.volley) {
            continue;
        }
        let at = on_water(shot.pos) + Vec3::Y * shot.lift.max(0.25);
        burst(Kind::Flash, at, 1, 0.0, 0.0, 0.5 * shot.size, 0.09);
        burst(Kind::Smoke, at, 3, 0.5, 0.7, 0.42 * shot.size, 0.8);
    }
    // 사라진 포탄은 그사이에 닿은 포탄입니다. 불은 불씨를, 나머지는 물보라를 남깁니다.
    for shot in &prev.shots {
        if frame.shots.iter().any(|new| new.volley == shot.volley) {
            continue;
        }
        let at = on_water(shot.pos) + Vec3::Y * 0.1;
        match shot.kind {
            WireShot::Fire { .. } => burst(Kind::Ember, at, 4, 0.9, 1.2, 0.26, 0.5),
            _ => {
                burst(Kind::Spray, at, 4, 0.8, 2.2, 0.24 * shot.size, 0.45);
                burst(Kind::Foam, at, 1, 0.0, 0.0, 0.9 * shot.size, 0.7);
            }
        }
    }
    // 산탄과 폭탄이 터진 자리의 폭발입니다.
    for blast in &frame.blasts {
        if prev.blasts.iter().any(|old| old.volley == blast.volley) {
            continue;
        }
        let at = on_water(blast.pos) + Vec3::Y * 0.2;
        burst(Kind::Flash, at, 1, 0.0, 0.0, blast.radius * 0.9, 0.12);
        burst(Kind::Ember, at, 5, blast.radius * 0.9, 1.5, 0.3, 0.5);
        burst(
            Kind::Smoke,
            at,
            5,
            blast.radius * 0.6,
            1.1,
            blast.radius * 0.55,
            1.1,
        );
        burst(Kind::Foam, at, 1, 0.0, 0.0, blast.radius * 2.0, 0.9);
    }
    // 가라앉은 배와 파괴된 건물의 자리입니다.
    for ship in frame.ships.iter().filter(|ship| ship.sunk) {
        let before = prev.ships.iter().find(|old| old.id == ship.id);
        if before.is_some_and(|old| !old.sunk) {
            let at = on_water(ship.pos) + Vec3::Y * 0.2;
            burst(Kind::Flash, at, 1, 0.0, 0.0, 1.2 * ship.size, 0.14);
            burst(Kind::Spray, at, 10, 1.6, 3.0, 0.4, 0.7);
            burst(Kind::Smoke, at, 6, 0.9, 1.3, 0.9, 1.6);
            burst(Kind::Foam, at, 1, 0.0, 0.0, 3.0 * ship.size, 1.4);
        }
    }
    for site in &prev.structures {
        if !frame.structures.iter().any(|new| new.id == site.id) {
            let at = on_water(site.pos) + Vec3::Y * 0.6;
            burst(Kind::Flash, at, 2, 0.5, 0.5, 2.4, 0.18);
            burst(Kind::Ember, at, 12, 2.6, 3.0, 0.45, 0.8);
            burst(Kind::Smoke, at, 12, 1.6, 1.8, 1.6, 2.2);
        }
    }
    // 움직이는 배와 NPC 배는 뒤에 물거품을 남깁니다. 지난 프레임의 자리에서 온 방향의 뒤쪽이 배꼬리입니다.
    if wake {
        let ships = frame.ships.iter().filter(|ship| !ship.sunk);
        let ships = ships.map(|ship| {
            (
                ship.pos,
                prev.ships
                    .iter()
                    .find(|old| old.id == ship.id)
                    .map(|old| old.pos),
                ship.size,
            )
        });
        let creeps = frame.creeps.iter();
        let creeps = creeps.map(|creep| {
            (
                creep.pos,
                prev.creeps
                    .iter()
                    .find(|old| old.id == creep.id)
                    .map(|old| old.pos),
                creep.size * 0.8,
            )
        });
        for (pos, before, size) in ships.chain(creeps).collect::<Vec<_>>() {
            let Some(before) = before else {
                continue;
            };
            let moved = on_water(pos) - on_water(before);
            if moved.length_squared() < 1e-7 {
                continue;
            }
            let stern = on_water(pos) - moved.normalize() * 0.45 * size + Vec3::Y * 0.03;
            burst(Kind::Foam, stern, 1, 0.1, 0.0, 0.42 * size, 1.5);
        }
    }
    // 불이 붙은 배에서는 연기와 불씨가 올라갑니다.
    if smoke {
        for ship in frame.ships.iter().filter(|ship| ship.burning && !ship.sunk) {
            let at = on_water(ship.pos) + Vec3::Y * 0.5 * ship.size;
            burst(Kind::Smoke, at, 1, 0.25, 1.5, 0.5 * ship.size, 1.2);
            burst(Kind::Ember, at, 1, 0.3, 1.0, 0.18, 0.4);
        }
    }
    watch.count = count;
}

/// 덩어리를 움직이고 크기를 바꿉니다. 수명이 끝난 덩어리는 치웁니다.
pub fn animate_puffs(
    time: Res<Time>,
    mut puffs: Query<(Entity, &mut Puff, &mut Transform)>,
    mut commands: Commands,
) {
    let step = time.delta_secs();
    for (entity, mut puff, mut transform) in &mut puffs {
        puff.age += step;
        let share = puff.age / puff.life;
        if share >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // 떠오르는 덩어리는 차츰 느려집니다.
        transform.translation += puff.drift * step * (1.0 - share);
        let grown = 1.0 - (1.0 - share).powi(3);
        let left = ((1.0 - share) / (1.0 - FADE_FROM)).min(1.0);
        let size = (puff.size.0 + (puff.size.1 - puff.size.0) * grown) * left;
        transform.scale = if puff.flat {
            Vec3::new(size, 1.0, size)
        } else {
            Vec3::splat(size)
        };
    }
}

/// 시작 화면으로 돌아오면 남은 덩어리를 치우고 앞 프레임을 잊습니다.
pub fn clear(puffs: Query<Entity, With<Puff>>, mut watch: ResMut<Watch>, mut commands: Commands) {
    watch.prev = None;
    for entity in &puffs {
        commands.entity(entity).despawn();
    }
}

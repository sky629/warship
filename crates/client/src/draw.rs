//! 방을 3D로 그립니다. 타일 좌표의 (x, y)는 수면 위의 점 (x, 0, -y)입니다. 타일 하나의 한 변이 길이 1이고, 북쪽(y가 큰 쪽)이 화면의 위쪽입니다.
//!
//! 게임은 수면 위의 평면에서 진행되므로, 높이는 화면에만 있습니다. 배, NPC 배, 건물, 포탄은 간단한 입체 도형이고,
//! 스냅샷에 있는 개체마다 도형 하나를 두고 프레임마다 위치를 맞춥니다(`sync_pieces`).
//! HP 막대, 사거리, 라인, 목적지는 선으로 그립니다(`draw_overlays`). 카메라는 `camera`가 움직입니다.
//! 해가 그림자를 만들고, 밝은 곳은 번지고, 먼 곳은 안개에 덮입니다. 수면은 `water`가 그립니다.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gltf::{GltfAssetLabel, GltfMaterialName};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;
use warship_client_core::{Frame, ModelKind, Phase, model_path, shot_models};
use warship_protocol::{WireShot, WireStructureKind, WireTeam};

use crate::camera::{CAMERA_OFFSET, Rig};
use crate::net::{CurrentFrame, Destination, LeavePrompt, Net};
use crate::water::{self, WaterMaterial};
use crate::{shapes, ui};

/// 먼 바다와 하늘의 색입니다. 먼 곳은 안개가 이 색으로 덮습니다.
pub const SEA: Color = Color::srgb(0.42, 0.56, 0.66);
/// 해의 빛의 색입니다.
const SUN: Color = Color::srgb(1.0, 0.94, 0.82);
/// 그늘을 채우는 하늘의 빛의 색입니다.
const SKY: Color = Color::srgb(0.62, 0.76, 1.0);
/// 안개가 시작하는 거리와, 모두 덮는 거리입니다. 카메라에서 잰 거리입니다.
const FOG: (f32, f32) = (70.0, 190.0);
const ISLAND: Color = Color::srgb(0.42, 0.5, 0.28);
const PORT: Color = Color::srgb(0.95, 0.8, 0.3);
const FIRE: Color = Color::srgb(1.0, 0.65, 0.05);
/// 산탄의 알이 포탄의 자리에서 떨어져 있는 거리입니다.
const SCATTER: [Vec3; 3] = [
    Vec3::new(0.18, 0.0, 0.0),
    Vec3::new(-0.1, 0.0, 0.16),
    Vec3::new(-0.1, 0.0, -0.16),
];
/// 은신한 배의 둘레에 그리는 원의 색입니다.
const CLOAKED: Color = Color::srgb(0.7, 0.5, 1.0);
/// NPC 배를 그리는 크기의 배율입니다. 섬과 건물 사이에서 잘 보이게 모형을 키웁니다. 플레이어의 배는 서버가 알려 준 길이로 그립니다.
const CREEPS: f32 = 1.5;
/// 감속된 배의 둘레에 그리는 원의 색입니다.
/// 스킬을 쓰지 못하는 배의 둘레의 원입니다.
const SILENCED: Color = Color::srgb(0.75, 0.75, 0.8);
/// 보호막이 남아 있는 배의 둘레의 원입니다.
const SHIELDED: Color = Color::srgb(0.45, 0.65, 1.0);
const SLOWED: Color = Color::srgb(0.4, 0.9, 0.9);
const BORDER: Color = Color::srgb(0.35, 0.55, 0.65);
const LANE: Color = Color::srgb(0.2, 0.36, 0.45);
const RED: Color = Color::srgb(0.9, 0.3, 0.25);
const BLUE: Color = Color::srgb(0.3, 0.55, 1.0);
const WILD: Color = Color::srgb(0.85, 0.85, 0.75);
const MINE: Color = Color::srgb(1.0, 1.0, 1.0);
const SUNK: Color = Color::srgb(0.35, 0.35, 0.35);
const HP: Color = Color::srgb(0.4, 0.9, 0.4);
const HP_BACK: Color = Color::srgb(0.35, 0.1, 0.1);

/// 가라앉은 배가 옆으로 기운 각도, 앞뒤로 기운 각도, 오르내린 높이입니다.
const SUNK_LIST: (f32, f32, f32) = (0.5, 0.12, 0.0);
/// 선으로 그리는 것을 수면에서 띄우는 높이입니다. 수면과 겹쳐서 깜빡이지 않게 합니다.
const LINE_HEIGHT: f32 = 0.05;
/// 섬의 높이입니다.
const ISLAND_HEIGHT: f32 = 0.5;
/// 섬의 질감입니다. 에셋 폴더에 있으면 씁니다.
const LAND_TEXTURE: &str = "textures/island.png";

/// 타일 좌표를 수면 위의 점으로 바꿉니다.
pub fn on_water(pos: warship_rules::Vec2) -> Vec3 {
    Vec3::new(pos.x, 0.0, -pos.y)
}

/// 화면에 놓인 개체 하나입니다. 값은 스냅샷에서 그 개체를 가리키는 번호입니다. 포탄은 번호가 없어서 프레임 안의 순서를 씁니다.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Piece {
    Ship(u32),
    Creep(u32),
    Structure(u32),
    Shot(usize),
    /// 튕긴 포탄입니다. 서버가 그 튕김에 붙인 번호입니다.
    Skip(u32),
}

/// 방마다 한 번 놓는 것(수면과 섬)입니다.
#[derive(Component)]
pub struct Scenery;

/// 방에 놓은 모든 것을 고르는 조건입니다.
type InRoom = Or<(With<Piece>, With<Scenery>)>;

/// 개체의 모양입니다. 에셋 폴더에 그 개체의 모형 파일이 있으면 그 모형이고, 없으면 기본 도형을 합친 모양입니다.
#[derive(Component, Clone, PartialEq)]
pub enum Shape {
    Mesh(Handle<Mesh>),
    /// 에셋 폴더 안의 모형 파일의 경로입니다.
    Model(String),
}

impl Shape {
    /// `models` 가운데 파일이 있는 첫 모형이고, 하나도 없으면 `mesh`입니다.
    fn of(models: &[String], mesh: &Handle<Mesh>) -> Shape {
        match models.iter().find(|path| ui::has(path)) {
            Some(path) => Shape::Model(path.clone()),
            None => Shape::Mesh(mesh.clone()),
        }
    }
}

/// 개체의 색을 정하는 재질입니다. 기본 도형은 이 재질로 그리고, 모형은 이름이 `team`인 재질을 이 재질로 바꿉니다.
#[derive(Component, Clone, PartialEq)]
pub struct Tint(Handle<StandardMaterial>);

/// 모형 안에서 진영의 색으로 바꾸는 재질의 이름입니다.
const TEAM_MATERIAL: &str = "team";

/// 화면에 놓을 개체 하나입니다.
struct Wanted {
    piece: Piece,
    shape: Shape,
    material: Handle<StandardMaterial>,
    /// 도형의 중심이 놓일 자리입니다.
    at: Vec3,
    /// 움직인 방향으로 도형을 돌리는지입니다.
    turns: bool,
    /// 도형의 크기의 배율입니다.
    scale: f32,
    /// 물결에 흔들리는 개체가 옆으로 기운 각도, 앞뒤로 기운 각도, 오르내린 높이입니다.
    sway: Option<(f32, f32, f32)>,
}

/// 지금 화면에 놓인 개체와 그 엔티티입니다.
#[derive(Resource, Default)]
pub struct Pieces(HashMap<Piece, Entity>);

/// 도형과 재질입니다. 한 번 만들어서 모든 개체가 함께 씁니다.
#[derive(Resource)]
pub struct Look {
    /// 돛대가 1개, 2개, 3개인 배입니다. 선체의 칸이 많을수록 돛대가 많습니다.
    ships: [Handle<Mesh>; 3],
    creep: Handle<Mesh>,
    tower: Handle<Mesh>,
    harbor: Handle<Mesh>,
    base: Handle<Mesh>,
    shot: Handle<Mesh>,
    /// 반지름과 높이가 1인 원기둥입니다. 섬마다 크기를 맞춰서 씁니다.
    island: Handle<Mesh>,
    port: Handle<Mesh>,
    /// 한 변이 1인 평면입니다. 맵의 크기에 맞춰서 씁니다.
    water: Handle<Mesh>,
    red: Handle<StandardMaterial>,
    blue: Handle<StandardMaterial>,
    /// 중립 몬스터의 재질입니다.
    wild: Handle<StandardMaterial>,
    sunk: Handle<StandardMaterial>,
    land: Handle<StandardMaterial>,
    /// 어느 진영의 것도 아닌 교역항의 재질입니다.
    neutral: Handle<StandardMaterial>,
    /// 불을 붙이는 포탄의 재질입니다.
    fire: Handle<StandardMaterial>,
}

impl Look {
    fn team(&self, team: WireTeam) -> Handle<StandardMaterial> {
        match team {
            WireTeam::Red => self.red.clone(),
            WireTeam::Blue => self.blue.clone(),
            WireTeam::Wild => self.wild.clone(),
        }
    }
}

#[derive(Component)]
pub struct StatusText;

/// 방을 나갈지 묻는 확인창의 글자입니다.
#[derive(Component)]
pub struct PromptText;

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 밝은 곳이 번지고, 먼 곳은 안개에 덮입니다.
    commands.spawn((
        Camera3d::default(),
        Tonemapping::TonyMcMapface,
        Bloom::NATURAL,
        DistanceFog {
            color: SEA,
            falloff: FogFalloff::Linear {
                start: FOG.0,
                end: FOG.1,
            },
            ..default()
        },
        Transform::from_translation(CAMERA_OFFSET).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    // 해가 남서쪽 위에서 비추고 그림자를 만듭니다. 그림자는 카메라가 가장 멀리 물러났을 때 보이는 넓이까지 그립니다.
    commands.spawn((
        DirectionalLight {
            color: SUN,
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 2,
            first_cascade_far_bound: 45.0,
            maximum_distance: 130.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-10.0, 16.0, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.insert_resource(GlobalAmbientLight {
        color: SKY,
        brightness: 260.0,
        ..default()
    });
    // 섬은 에셋 폴더에 질감이 있으면 그 질감으로 그립니다.
    let texture = ui::has(LAND_TEXTURE).then(|| assets.load::<Image>(LAND_TEXTURE));
    let land = materials.add(StandardMaterial {
        // 질감이 있으면 질감의 색을 그대로 보여 줍니다.
        base_color: if texture.is_some() {
            Color::WHITE
        } else {
            ISLAND
        },
        base_color_texture: texture,
        perceptual_roughness: 0.9,
        ..default()
    });
    let mut matte = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.9,
            ..default()
        })
    };
    let look = Look {
        red: matte(RED),
        blue: matte(BLUE),
        wild: matte(WILD),
        sunk: matte(SUNK),
        land,
        neutral: matte(PORT),
        fire: matte(FIRE),
        // 모양의 바닥이 높이 0입니다. NPC 배는 배의 모양을 작게 줄인 것입니다.
        ships: [1, 2, 3].map(|masts| meshes.add(shapes::ship(masts))),
        creep: meshes.add(shapes::ship(1).scaled_by(Vec3::splat(0.55))),
        tower: meshes.add(shapes::tower()),
        harbor: meshes.add(shapes::harbor()),
        base: meshes.add(shapes::base()),
        shot: meshes.add(Sphere::new(0.12)),
        island: meshes.add(Cylinder::new(1.0, 1.0)),
        port: meshes.add(shapes::port()),
        water: meshes.add(Plane3d::default().mesh().size(1.0, 1.0)),
    };
    commands.insert_resource(look);
    commands.init_resource::<Pieces>();
    commands.spawn((
        PromptText,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(22.0),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: percent(40),
            left: percent(35),
            padding: UiRect::all(px(16)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
    ));
    commands.spawn((
        StatusText,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(13.0),
            ..default()
        },
        TextColor(Color::srgb(0.75, 0.8, 0.85)),
        Node {
            position_type: PositionType::Absolute,
            top: px(36),
            left: px(10),
            ..default()
        },
    ));
}

fn team_color(team: WireTeam) -> Color {
    match team {
        WireTeam::Red => RED,
        WireTeam::Blue => BLUE,
        WireTeam::Wild => WILD,
    }
}

/// 입장하면 수면, 섬, 교역항을 한 번 놓습니다.
pub fn build_scenery(
    net: NonSend<Net>,
    look: Res<Look>,
    scenery: Query<(), With<Scenery>>,
    mut waters: ResMut<Assets<WaterMaterial>>,
    mut commands: Commands,
) {
    let Some(welcome) = net.session.welcome() else {
        return;
    };
    if !scenery.is_empty() {
        return;
    }
    let sea = waters.add(water::material(&welcome.islands));
    let map = (welcome.map_width, welcome.map_height);
    commands.spawn((Scenery, water::plane(look.water.clone(), sea, map)));
    // 섬의 모형은 반지름이 1이고 바닥이 수면입니다. 섬마다 반지름에 맞춰서 키웁니다.
    // 모형이 없으면 납작한 원기둥이고, 원기둥의 가운데가 높이의 반에 오게 놓습니다.
    let island_model = [model_path(ModelKind::Scenery, "island")];
    let shape = Shape::of(&island_model, &look.island);
    for island in &welcome.islands {
        let (lift, scale) = match shape {
            Shape::Model(_) => (0.0, Vec3::splat(island.radius)),
            Shape::Mesh(_) => (
                ISLAND_HEIGHT / 2.0,
                Vec3::new(island.radius, ISLAND_HEIGHT, island.radius),
            ),
        };
        let center = Vec3::new(island.center.x, lift, -island.center.y);
        commands.spawn((
            Scenery,
            shape.clone(),
            Tint(look.land.clone()),
            Transform::from_translation(center).with_scale(scale),
            Visibility::default(),
        ));
    }
    let port_model = [model_path(ModelKind::Structure, "port")];
    for port in &welcome.ports {
        commands.spawn((
            Scenery,
            Shape::of(&port_model, &look.port),
            Tint(look.neutral.clone()),
            Transform::from_xyz(port.x, 0.0, -port.y),
            Visibility::default(),
        ));
    }
}

/// 시작 화면으로 돌아오면 방에 놓았던 것을 모두 치우고, 카메라가 보던 점을 잊습니다.
pub fn clear_room(
    placed: Query<Entity, InRoom>,
    mut pieces: ResMut<Pieces>,
    mut rig: ResMut<Rig>,
    mut commands: Commands,
) {
    rig.0 = None;
    for entity in &placed {
        commands.entity(entity).despawn();
    }
    pieces.0.clear();
}

/// 프레임에 있는 개체마다 도형 하나를 두고 위치를 맞춥니다. 프레임에서 사라진 개체의 도형은 치웁니다.
pub fn sync_pieces(
    net: NonSend<Net>,
    frame: Res<CurrentFrame>,
    look: Res<Look>,
    time: Res<Time>,
    mut pieces: ResMut<Pieces>,
    mut placed: Query<(&mut Transform, &mut Tint, &mut Shape)>,
    mut commands: Commands,
) {
    let Some(frame) = &frame.0 else {
        return;
    };
    let now = time.elapsed_secs();
    let welcome = net.session.welcome();
    let hulls = welcome.map_or(&[][..], |welcome| &welcome.hulls);
    let creeps = welcome.map_or(&[][..], |welcome| &welcome.creeps);
    let mut wanted: Vec<Wanted> = Vec::new();
    let mut want = |piece, models: &[String], mesh: &Handle<Mesh>, material, at, turns| {
        let shape = Shape::of(models, mesh);
        let scale = match piece {
            Piece::Ship(id) => {
                let ship = frame.ships.iter().find(|ship| ship.id == id);
                ship.map_or(1.0, |ship| ship.size)
            }
            // 포탄은 피해가 큰 무기일수록 크고, 산탄의 알은 작습니다.
            Piece::Shot(id) => frame.shots.get(id / SCATTER.len()).map_or(1.0, |shot| {
                let pellet = matches!(shot.kind, WireShot::Scatter { .. });
                shot.size * if pellet { 0.5 } else { 1.0 }
            }),
            Piece::Creep(id) => {
                let creep = frame.creeps.iter().find(|creep| creep.id == id);
                creep.map_or(1.0, |creep| creep.size) * CREEPS
            }
            Piece::Structure(id) => {
                let site = frame.structures.iter().find(|site| site.id == id);
                site.map_or(1.0, |site| structure_scale(site.kind))
            }
            _ => 1.0,
        };
        // 떠 있는 배와 NPC 배는 물결에 흔들리고, 가라앉은 배는 옆으로 기웁니다. 값은 옆으로 기운 각도, 앞뒤로 기운 각도, 오르내린 높이입니다.
        let swell = |seed: f32| {
            let turn = |speed: f32, shift: f32| (now * speed + seed * shift).sin();
            (
                0.05 * turn(1.3, 1.0),
                0.03 * turn(0.9, 1.7),
                0.035 * turn(1.1, 2.3),
            )
        };
        let sway = match piece {
            Piece::Ship(id) => {
                let sunk = frame.ships.iter().any(|ship| ship.id == id && ship.sunk);
                Some(if sunk { SUNK_LIST } else { swell(id as f32) })
            }
            Piece::Creep(id) => Some(swell(id as f32 + 40.0)),
            _ => None,
        };
        wanted.push(Wanted {
            piece,
            shape,
            material,
            at,
            turns,
            scale,
            sway,
        });
    };
    for site in &frame.structures {
        let (name, mesh) = match site.kind {
            // 타워는 네 종류가 같은 모형을 쓰고, 튼튼한 타워일수록 큽니다.
            WireStructureKind::Tower
            | WireStructureKind::RapidTower
            | WireStructureKind::GreatTower
            | WireStructureKind::Fortress => ("tower", &look.tower),
            WireStructureKind::Harbor => ("harbor", &look.harbor),
            WireStructureKind::Base => ("base", &look.base),
        };
        let at = on_water(site.pos);
        want(
            Piece::Structure(site.id),
            &[model_path(ModelKind::Structure, name)],
            mesh,
            look.team(site.team),
            at,
            false,
        );
    }
    for creep in &frame.creeps {
        let at = on_water(creep.pos);
        let material = look.team(creep.team);
        let model = creeps.get(usize::from(creep.kind));
        let model = model.map(|spec| model_path(ModelKind::Creep, &spec.name));
        want(
            Piece::Creep(creep.id),
            model.as_slice(),
            &look.creep,
            material,
            at,
            true,
        );
    }
    for ship in &frame.ships {
        // 가라앉은 배는 회색이고 수면 아래로 내려가서 돛만 보입니다.
        let (material, lift) = if ship.sunk {
            (look.sunk.clone(), -0.35)
        } else {
            (look.team(ship.team), 0.0)
        };
        let at = on_water(ship.pos) + Vec3::Y * lift;
        // 칸이 3개까지는 돛대 1개, 5개까지는 2개, 그보다 많으면 3개입니다.
        let hull = hulls.get(usize::from(ship.hull));
        let mounts = hull.map_or(0, |hull| hull.mounts);
        let model = hull.map(|hull| model_path(ModelKind::Hull, &hull.name));
        let masts = match mounts {
            0..=3 => 0,
            4..=5 => 1,
            _ => 2,
        };
        let mesh = &look.ships[masts];
        want(
            Piece::Ship(ship.id),
            model.as_slice(),
            mesh,
            material,
            at,
            true,
        );
    }
    for (index, shot) in frame.shots.iter().enumerate() {
        let at = on_water(shot.pos) + Vec3::Y * shot.lift;
        // 불은 주황색이고, 나머지 포탄은 쏜 진영의 색입니다.
        let material = match shot.kind {
            WireShot::Fire { .. } => look.fire.clone(),
            _ => look.team(shot.team),
        };
        // 산탄은 작은 알 여러 개가 함께 날아갑니다.
        let pellets: &[Vec3] = match shot.kind {
            WireShot::Scatter { .. } => &SCATTER,
            _ => &[Vec3::ZERO],
        };
        // 포탄의 모형은 날아가는 쪽을 봅니다. 기본 모양은 공이라서 돌리지 않습니다.
        let models = shot_models(&shot.weapon, shot.kind);
        let turns = models.iter().any(|path| ui::has(path));
        for (pellet, offset) in pellets.iter().enumerate() {
            let piece = Piece::Shot(index * SCATTER.len() + pellet);
            let at = at + *offset;
            want(piece, &models, &look.shot, material.clone(), at, turns);
        }
    }
    for skip in &frame.skips {
        let at = on_water(skip.pos) + Vec3::Y * skip.lift;
        let piece = Piece::Skip(skip.id);
        want(piece, &[], &look.shot, look.team(skip.team), at, false);
    }

    let mut seen = Vec::with_capacity(wanted.len());
    for Wanted {
        piece,
        shape,
        material,
        at,
        turns,
        scale,
        sway,
    } in wanted
    {
        seen.push(piece);
        let found = pieces
            .0
            .get(&piece)
            .and_then(|entity| placed.get_mut(*entity).ok());
        match found {
            Some((mut transform, mut tint, mut shown)) => {
                // 선체를 바꾼 배는 모양이 바뀝니다.
                if *shown != shape {
                    *shown = shape;
                }
                // 움직인 방향으로 뱃머리를 돌립니다. 멈춘 배는 마지막 방향을 유지합니다.
                let moved = at - transform.translation;
                if turns && moved.xz().length_squared() > 1e-6 {
                    transform.rotation = Quat::from_rotation_y((-moved.z).atan2(moved.x));
                }
                transform.translation = at;
                // 뱃머리의 방향은 그대로 두고, 그 방향을 기준으로 기울입니다.
                if let Some((roll, pitch, heave)) = sway {
                    let (yaw, ..) = transform.rotation.to_euler(EulerRot::YXZ);
                    transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, roll, pitch);
                    transform.translation.y += heave;
                }
                transform.scale = Vec3::splat(scale);
                if tint.0 != material {
                    tint.0 = material;
                }
            }
            None => {
                let spawned = (
                    piece,
                    shape,
                    Tint(material),
                    Transform::from_translation(at).with_scale(Vec3::splat(scale)),
                    Visibility::default(),
                );
                pieces.0.insert(piece, commands.spawn(spawned).id());
            }
        }
    }
    pieces.0.retain(|piece, entity| {
        let keep = seen.contains(piece);
        if !keep {
            commands.entity(*entity).despawn();
        }
        keep
    });
}

/// 모양이 정해지거나 바뀐 개체에 그 모양을 입힙니다. 기본 도형은 개체에 바로 입히고, 모형은 개체의 아래에 둡니다.
/// 색이 바뀐 기본 도형은 새 재질로 그립니다.
pub fn dress_pieces(
    assets: Res<AssetServer>,
    reshaped: Query<(Entity, &Shape, &Tint), Changed<Shape>>,
    mut recolored: Query<(&Tint, &mut MeshMaterial3d<StandardMaterial>), Changed<Tint>>,
    mut commands: Commands,
) {
    for (tint, mut material) in &mut recolored {
        if material.0 != tint.0 {
            material.0 = tint.0.clone();
        }
    }
    for (entity, shape, tint) in &reshaped {
        let mut piece = commands.entity(entity);
        piece
            .despawn_children()
            .remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>)>();
        match shape {
            Shape::Mesh(mesh) => {
                piece.insert((Mesh3d(mesh.clone()), MeshMaterial3d(tint.0.clone())));
            }
            Shape::Model(path) => {
                let scene = GltfAssetLabel::Scene(0).from_asset(path.clone());
                piece.with_child(WorldAssetRoot(assets.load(scene)));
            }
        }
    }
}

/// 모형 안에서 이름이 `team`인 재질을 그 개체의 색의 재질로 바꿉니다. 가라앉아서 색이 바뀐 배도 여기서 따라 바뀝니다.
pub fn tint_models(
    mut parts: Query<(
        Entity,
        &GltfMaterialName,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    parents: Query<&ChildOf>,
    tints: Query<&Tint>,
) {
    for (entity, name, mut material) in &mut parts {
        if name.0 != TEAM_MATERIAL {
            continue;
        }
        let tint = parents
            .iter_ancestors(entity)
            .find_map(|above| tints.get(above).ok());
        if let Some(tint) = tint.filter(|tint| material.0 != tint.0) {
            material.0 = tint.0.clone();
        }
    }
}

/// 수면에 누운 원을 그립니다.
fn flat_circle(gizmos: &mut Gizmos, center: Vec3, radius: f32, color: Color) {
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    let center = center + Vec3::Y * LINE_HEIGHT;
    gizmos.circle(Isometry3d::new(center, flat), radius, color);
}

/// 맵의 경계, 라인, 목적지, 사거리, HP 막대를 선으로 그립니다.
pub fn draw_overlays(
    net: NonSend<Net>,
    frame: Res<CurrentFrame>,
    destination: Res<Destination>,
    mut gizmos: Gizmos,
) {
    let (Some(welcome), Some(frame)) = (net.session.welcome(), &frame.0) else {
        return;
    };
    let lifted = |x: f32, y: f32| Vec3::new(x, LINE_HEIGHT, -y);
    let (width, height) = (welcome.map_width, welcome.map_height);
    let corners = [
        lifted(0.0, 0.0),
        lifted(width, 0.0),
        lifted(width, height),
        lifted(0.0, height),
        lifted(0.0, 0.0),
    ];
    gizmos.linestrip(corners, BORDER);
    for lane in &welcome.lanes {
        gizmos.linestrip(lane.iter().map(|point| lifted(point.x, point.y)), LANE);
    }
    if let Some(point) = destination.0 {
        let (center, arm) = (lifted(point.x, point.y), 0.3);
        gizmos.line(center - Vec3::X * arm, center + Vec3::X * arm, MINE);
        gizmos.line(center - Vec3::Z * arm, center + Vec3::Z * arm, MINE);
    }
    draw_frame(&mut gizmos, frame);
}

fn draw_frame(gizmos: &mut Gizmos, frame: &Frame) {
    for site in &frame.structures {
        let center = on_water(site.pos);
        if let Some(range) = site.range {
            let color = team_color(site.team).with_alpha(0.25);
            flat_circle(gizmos, center, range, color);
        }
        let top = match site.kind {
            kind if kind.is_tower() => 2.3 * structure_scale(kind),
            WireStructureKind::Harbor => 1.3,
            _ => 2.6,
        };
        draw_hp(gizmos, center + Vec3::Y * top, site.hp);
    }
    // 터진 범위는 쏜 진영의 색의 원이고, 시간이 지나면서 옅어집니다.
    for blast in &frame.blasts {
        let color = team_color(blast.team).with_alpha(1.0 - blast.age);
        flat_circle(gizmos, on_water(blast.pos), blast.radius, color);
        flat_circle(gizmos, on_water(blast.pos), blast.radius * blast.age, color);
    }
    for creep in &frame.creeps {
        draw_hp(
            gizmos,
            on_water(creep.pos) + Vec3::Y * 0.85 * CREEPS * creep.size,
            creep.hp,
        );
    }
    for ship in frame.ships.iter().filter(|ship| !ship.sunk) {
        let center = on_water(ship.pos);
        // 배의 둘레의 원은 배의 크기에 맞춥니다. 큰 선체의 아래에 가려지지 않게 배보다 조금 크게 그립니다.
        let around = |share: f32| share * ship.size;
        // 내 배는 흰 원으로 표시하고, 무기마다 사거리를 그립니다.
        if ship.mine {
            flat_circle(gizmos, center, around(0.8), MINE);
            for range in &ship.ranges {
                flat_circle(gizmos, center, *range, MINE.with_alpha(0.25));
            }
        }
        if ship.slowed {
            flat_circle(gizmos, center, around(0.9), SLOWED);
        }
        if ship.silenced {
            flat_circle(gizmos, center, around(1.2), SILENCED);
        }
        if ship.shielded {
            flat_circle(gizmos, center, around(1.3), SHIELDED);
            flat_circle(gizmos, center, around(1.35), SHIELDED);
        }
        if ship.cloaked {
            flat_circle(gizmos, center, around(1.1), CLOAKED);
        }
        if ship.burning {
            flat_circle(gizmos, center, around(1.0), FIRE);
        }
        draw_hp(gizmos, center + Vec3::Y * 1.55 * ship.size, ship.hp);
    }
}

/// `center`에 HP 막대를 그립니다. `fraction`은 최대 HP에 대한 비율입니다. 카메라가 북쪽을 보므로 막대는 동서 방향입니다.
fn draw_hp(gizmos: &mut Gizmos, center: Vec3, fraction: f32) {
    let half = Vec3::X * 0.6;
    let (left, right) = (center - half, center + half);
    // 남은 HP와 잃은 HP를 이어서 그립니다. 두 선을 겹쳐 그리면 어느 선이 보일지 정해지지 않습니다.
    let split = left + half * (2.0 * fraction.clamp(0.0, 1.0));
    gizmos.line(left, split, HP);
    gizmos.line(split, right, HP_BACK);
}

/// 방을 나갈지 묻는 동안 확인창을 보여 줍니다.
pub fn show_prompt(
    prompt: Res<LeavePrompt>,
    window: Single<(&mut Node, &mut Text), With<PromptText>>,
) {
    let (mut node, mut text) = window.into_inner();
    let (display, lines) = if prompt.0 {
        (
            Display::Flex,
            "방에서 나가시겠습니까?\n\nEnter: 나가기   Esc: 계속하기",
        )
    } else {
        (Display::None, "")
    };
    if node.display != display {
        node.display = display;
        text.0 = lines.to_string();
    }
}

/// 접속 상태를 화면 왼쪽 위에 글자로 보여 줍니다. 방 안에서는 조작의 안내(또는 다시 나타날 때까지 남은 시간)입니다.
pub fn show_status(
    net: Option<NonSend<Net>>,
    frame: Res<CurrentFrame>,
    mut text: Single<&mut Text, With<StatusText>>,
) {
    let line = net.map_or(String::new(), |net| status_line(&net, frame.0.as_ref()));
    if text.0 != line {
        text.0 = line;
    }
}

fn status_line(net: &Net, frame: Option<&Frame>) -> String {
    match (net.session.phase(), net.session.welcome()) {
        (Phase::Connecting, _) => "서버에 연결하는 중입니다...".to_string(),
        (Phase::Joining, _) => "방에 들어가는 중입니다...".to_string(),
        (Phase::Playing, Some(_)) => {
            // 첫째 줄은 조작의 안내입니다. 대전이 끝났으면 나가는 방법이고, 배가 가라앉아 있는 동안에는 다시 나타날 때까지 남은 시간입니다.
            let over = frame.is_some_and(|frame| frame.outcome.is_some());
            let respawn = frame.and_then(|frame| frame.me.as_ref()?.respawn_secs);
            match respawn {
                _ if over => "경기가 끝났습니다.   Esc: 나가기".to_string(),
                Some(secs) => format!("격침되었습니다. {secs:.0}초 뒤에 돌아옵니다   B: 상점"),
                None => "우클릭: 이동   방향키: 화면 이동   Space: 내 배   B: 상점   1-6: 소모품 사용   Tab: 점수판   Esc: 나가기".to_string(),
            }
        }
        (Phase::Reconnecting, _) => "연결이 끊어졌습니다. 다시 연결하는 중입니다...".to_string(),
        (Phase::Playing, None) => String::new(),
        (Phase::Ended(reason), _) => format!("연결이 끝났습니다: {reason}\nEsc: 시작 화면으로"),
    }
}

/// 건물의 모형을 그리는 배율입니다. 튼튼한 타워일수록 큽니다.
fn structure_scale(kind: WireStructureKind) -> f32 {
    match kind {
        WireStructureKind::RapidTower => 1.1,
        WireStructureKind::GreatTower => 1.25,
        WireStructureKind::Fortress => 1.45,
        WireStructureKind::Tower | WireStructureKind::Harbor | WireStructureKind::Base => 1.0,
    }
}

//! 진영별 시야입니다. 자동 사격은 여기서 보이는 적만 쏩니다. 진영별 스냅샷도 같은 결과를 읽습니다.

use crate::ids::Team;
use crate::math::Vec2;
use crate::ship::Ship;
use crate::tuning::{Shot, Tuning};
use crate::weapon::Target;
use crate::world::World;

/// 한 Tick에 진영마다 보이는 적입니다. 기본값은 아무도 보이지 않는 상태입니다.
#[derive(Default)]
pub(crate) struct Sight {
    /// `Team::index` 자리의 쪽에 보이는 적입니다. 순서는 `World::targets`의 순서입니다.
    seen: [Vec<(Target, Vec2)>; 3],
}

impl Sight {
    /// `team`에 보이는 적과 그 위치입니다.
    pub fn enemies_seen_by(&self, team: Team) -> &[(Target, Vec2)] {
        &self.seen[team.index()]
    }

    pub fn sees(&self, team: Team, target: Target) -> bool {
        self.enemies_seen_by(team)
            .iter()
            .any(|(seen, _)| *seen == target)
    }
}

/// 개체가 자기 진영에 주는 시야 거리입니다.
fn vision_of(world: &World, tuning: &Tuning, watcher: Target) -> f32 {
    match watcher {
        Target::Ship(id) => world.ships.get(&id).map_or(0.0, |ship| ship.vision(tuning)),
        Target::Creep(id) => world
            .creeps
            .get(&id)
            .map_or(0.0, |creep| tuning.creeps[creep.kind].vision),
        Target::Structure(id) => world
            .structures
            .get(&id)
            .map_or(0.0, |structure| tuning.structures.of(structure.kind).vision),
    }
}

/// `tick`에 배가 은신한 배를 보는 거리입니다. 단 무기 가운데 가장 먼 `Shot::Lookout`의 거리와, 쓰고 있는 망원경의 거리 가운데 큰 값입니다. 둘 다 없으면 0입니다.
fn lookout(ship: &Ship, tuning: &Tuning, tick: u64) -> f32 {
    let weapons = ship
        .mounts
        .iter()
        .flatten()
        .filter_map(|mount| mount.weapon());
    let radii =
        weapons.filter_map(
            |weapon| match tuning.weapons.get(usize::from(weapon.0))?.shot {
                Shot::Lookout { radius } => Some(radius),
                _ => None,
            },
        );
    let spyglass = ship.spyglass.filter(|(_, until)| *until > tick);
    radii.fold(spyglass.map_or(0.0, |(radius, _)| radius), f32::max)
}

/// 적은 아군의 떠 있는 배, NPC 배, 서 있는 건물 가운데 하나의 시야 거리 안에 있으면 보입니다.
/// 은신한 배는 건물의 시야 거리 안에 있거나, 은신을 보는 무기(`Shot::Lookout`)를 단 배의 그 무기의 거리 안에 있거나, 망원경을 쓰고 있는 배의 망원경의 거리 안에 있을 때만 보입니다.
pub(crate) fn look(world: &World, tuning: &Tuning, tick: u64) -> Sight {
    let mut seen = [Vec::new(), Vec::new(), Vec::new()];
    for team in [Team::RED, Team::BLUE, Team::WILD] {
        // 시야를 주는 개체의 자리, 시야 거리, 은신한 배를 보는 거리입니다.
        let eyes: Vec<(Vec2, f32, f32)> = world
            .targets()
            .filter(|(_, owner, _)| *owner == team)
            .map(|(watcher, _, pos)| {
                let vision = vision_of(world, tuning, watcher);
                let detects = match watcher {
                    Target::Structure(_) => vision,
                    Target::Ship(id) => world
                        .ships
                        .get(&id)
                        .map_or(0.0, |ship| lookout(ship, tuning, tick)),
                    Target::Creep(_) => 0.0,
                };
                (pos, vision, detects)
            })
            .collect();
        let cloaked = |target: Target| match target {
            Target::Ship(id) => world.ships.get(&id).is_some_and(|ship| ship.cloaked(tick)),
            _ => false,
        };
        seen[team.index()] = world
            .targets()
            .filter(|(_, owner, _)| owner.is_hostile_to(team))
            .filter(|(target, _, pos)| {
                let hidden = cloaked(*target);
                eyes.iter().any(|(eye, vision, detects)| {
                    let distance = eye.distance(*pos);
                    distance <= *vision && (!hidden || distance <= *detects)
                })
            })
            .map(|(target, _, pos)| (target, pos))
            .collect();
    }
    Sight { seen }
}

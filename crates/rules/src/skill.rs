//! 스킬입니다. 배는 레벨마다 받는 스킬 포인트를 스킬에 넣어서 배우고, 배운 스킬을 쿨다운마다 한 번 씁니다.
//!
//! 모든 스킬은 자기 배를 중심으로 일어나므로 표적을 고르지 않습니다. 자기 배에만 주는 효과, 가까이에 있는 배에 주는 효과, 같은 진영의 NPC 배를 부르는 효과가 있습니다.
//! 배는 지금 선체에 있는 스킬만 배우고 씁니다. 선체를 바꾸면 새 선체에 없는 스킬에 넣은 스킬 포인트가 돌아옵니다.

use crate::command::Refusal;
use crate::ids::{ShipId, SkillId};
use crate::ship::{Boost, Ship};
use crate::tuning::{SkillEffect, Tuning};
use crate::weapon::{Impact, Target};
use crate::world::World;

/// 스킬 포인트 하나를 스킬에 넣습니다. 가라앉은 배도 할 수 있습니다.
pub(crate) fn learn(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    which: SkillId,
) -> Result<(), Refusal> {
    let index = usize::from(which.0);
    let spec = tuning.skills.get(index).ok_or(Refusal::UnknownItem)?;
    let ship = world.ships.get_mut(&id).ok_or(Refusal::Sunk)?;
    if !ship.has_skill(tuning, which) {
        return Err(Refusal::NotOnThisHull);
    }
    if ship.skill_points(tuning) == 0 {
        return Err(Refusal::NoSkillPoint);
    }
    if ship.skills[index].rank >= spec.max_rank {
        return Err(Refusal::MaxRank);
    }
    ship.skills[index].rank += 1;
    Ok(())
}

/// 스킬을 씁니다. 피해는 다음 Tick에 들어가고, 그 피해로 적이 가라앉으면 포탄과 같이 보상을 받습니다.
pub(crate) fn cast(
    world: &mut World,
    tuning: &Tuning,
    tick: u64,
    id: ShipId,
    which: SkillId,
) -> Result<(), Refusal> {
    let index = usize::from(which.0);
    let spec = tuning.skills.get(index).ok_or(Refusal::UnknownItem)?;
    let ship = world.ships.get(&id).ok_or(Refusal::Sunk)?;
    if !ship.has_skill(tuning, which) {
        return Err(Refusal::NotOnThisHull);
    }
    let state = ship.skills[index];
    let rank = u32::from(state.rank);
    if rank == 0 {
        return Err(Refusal::NotLearned);
    }
    if !ship.is_afloat() {
        return Err(Refusal::Sunk);
    }
    if state.ready_at > tick {
        return Err(Refusal::OnCooldown);
    }
    if ship.silenced_until > tick {
        return Err(Refusal::Silenced);
    }
    if matches!(spec.effect, SkillEffect::Dash { .. }) && ship.route.is_empty() {
        return Err(Refusal::NoRoute);
    }
    let (team, pos) = (ship.team, ship.pos);
    // 범위 안의 적에게 주는 피해입니다: 단계마다의 피해, 반지름, 건물도 맞는지, 불이 1초마다 주는 단계마다의 피해와 그 초 수, 준 피해로 회복하는 백분율.
    let blast = match spec.effect {
        SkillEffect::Salvo {
            damage_per_rank,
            radius,
        } => Some((damage_per_rank, radius, false, (0, 0), 0)),
        SkillEffect::Drain {
            damage_per_rank,
            radius,
        } => Some((damage_per_rank, radius, false, (0, 0), 100)),
        SkillEffect::Firestorm {
            damage_per_rank,
            radius,
            burn_per_rank,
            burn_secs,
        } => Some((
            damage_per_rank,
            radius,
            false,
            (burn_per_rank, burn_secs),
            0,
        )),
        SkillEffect::Scuttle {
            damage_per_rank,
            radius,
        } => Some((damage_per_rank, radius, true, (0, 0), 0)),
        _ => None,
    };
    let hostile = |radius: f32, structures: bool| {
        let targets = world.targets().filter(move |(target, owner, at)| {
            (structures || !matches!(target, Target::Structure(_)))
                && owner.is_hostile_to(team)
                && at.distance(pos) <= radius
        });
        targets.map(|(target, _, at)| (target, at.distance(pos)))
    };
    let second = u64::from(tuning.tick_hz);
    let hit = |target, damage, burn_secs: u32, leech_percent| Impact {
        due: tick + 1,
        target,
        damage,
        by: Some(id),
        blast: None,
        burn_ticks: u64::from(burn_secs) * second,
        snare: None,
        structure_percent: 100,
        skip: None,
        leech_percent,
    };
    let mut impacts = Vec::new();
    if let Some((damage, radius, structures, (burn, secs), leech)) = blast {
        for (target, _) in hostile(radius, structures) {
            impacts.push(hit(target, damage * rank, secs, leech));
            // 불은 1초마다 피해를 줍니다.
            impacts.extend((1..=u64::from(secs)).map(|sec| Impact {
                due: tick + 1 + sec * second,
                ..hit(target, burn * rank, 0, 0)
            }));
        }
    }
    if let SkillEffect::Strike {
        damage_per_rank,
        radius,
    } = spec.effect
    {
        let nearest = hostile(radius, true).min_by(|a, b| a.1.total_cmp(&b.1));
        impacts.extend(nearest.map(|(target, _)| hit(target, damage_per_rank * rank, 0, 0)));
    }
    // 자폭한 배는 다음 Tick에 가라앉습니다. 장갑이 가장 두꺼워도 남지 않는 피해입니다.
    if matches!(spec.effect, SkillEffect::Scuttle { .. }) {
        let sink = Impact {
            by: None,
            ..hit(Target::Ship(id), ship.max_hp(tuning) * 5, 0, 0)
        };
        impacts.push(sink);
    }
    world.impacts.extend(impacts);
    if let SkillEffect::Summon {
        creep,
        count_per_rank,
    } = spec.effect
    {
        let count = u32::from(count_per_rank) * rank;
        world.summons.push((team, pos, creep, count));
    }
    // 범위 안의 다른 배에 주는 효과입니다. 아군 수리는 자기 배도 받습니다.
    let near =
        |other: &&mut Ship, radius: f32| other.is_afloat() && other.pos.distance(pos) <= radius;
    match spec.effect {
        SkillEffect::Rally {
            hp_per_rank,
            radius,
        } => {
            let friends = world.ships.values_mut();
            for friend in friends.filter(|other| other.team == team && near(other, radius)) {
                friend.hp = (friend.hp + hp_per_rank * rank).min(friend.max_hp(tuning));
            }
        }
        SkillEffect::Snare {
            percent_per_rank,
            radius,
            ticks,
        } => {
            let enemies = world.ships.values_mut();
            for enemy in
                enemies.filter(|other| other.team.is_hostile_to(team) && near(other, radius))
            {
                enemy.slow(percent_per_rank * rank, tick + u64::from(ticks), tick);
            }
        }
        SkillEffect::Bind {
            radius,
            ticks_per_rank,
        } => {
            let enemies = world.ships.values_mut();
            for enemy in
                enemies.filter(|other| other.team.is_hostile_to(team) && near(other, radius))
            {
                enemy.slow(100, tick + u64::from(ticks_per_rank * rank), tick);
            }
        }
        SkillEffect::Silence {
            radius,
            ticks_per_rank,
        } => {
            let enemies = world.ships.values_mut();
            for enemy in
                enemies.filter(|other| other.team.is_hostile_to(team) && near(other, radius))
            {
                let until = tick + u64::from(ticks_per_rank * rank);
                enemy.silenced_until = enemy.silenced_until.max(until);
            }
        }
        SkillEffect::Tailwind {
            percent_per_rank,
            radius,
            ticks,
        } => {
            let friends = world.ships.values_mut();
            for friend in friends.filter(|other| other.team == team && near(other, radius)) {
                friend.sprint = Some(Boost {
                    until: tick + u64::from(ticks),
                    percent: percent_per_rank * rank,
                });
            }
        }
        SkillEffect::Fortify {
            percent_per_rank,
            radius,
            ticks,
        } => {
            let friends = world.ships.values_mut();
            for friend in friends.filter(|other| other.team == team && near(other, radius)) {
                friend.brace = Some(Boost {
                    until: tick + u64::from(ticks),
                    percent: percent_per_rank * rank,
                });
            }
        }
        _ => {}
    }
    let ship = world.ships.get_mut(&id).ok_or(Refusal::Sunk)?;
    match spec.effect {
        SkillEffect::Repair { hp_per_rank } => {
            ship.hp = (ship.hp + hp_per_rank * rank).min(ship.max_hp(tuning));
        }
        SkillEffect::Sprint {
            percent_per_rank,
            ticks,
        } => {
            ship.sprint = Some(Boost {
                until: tick + u64::from(ticks),
                percent: percent_per_rank * rank,
            });
        }
        SkillEffect::Brace {
            percent_per_rank,
            ticks,
        } => {
            ship.brace = Some(Boost {
                until: tick + u64::from(ticks),
                percent: percent_per_rank * rank,
            });
        }
        SkillEffect::Reload => {
            for mount in ship.mounts.iter_mut().flatten() {
                mount.ready_at = tick;
            }
        }
        SkillEffect::Dash { distance_per_rank } => {
            // 길의 지점을 차례로 지나면서 남은 거리만큼 갑니다. 지난 지점은 길에서 뺍니다.
            let mut left = distance_per_rank * rank as f32;
            while let Some(next) = ship.route.first().copied() {
                let step = next.distance(ship.pos);
                if step > left {
                    ship.pos = ship.pos + (next - ship.pos) * (left / step);
                    break;
                }
                ship.pos = next;
                left -= step;
                ship.route.remove(0);
            }
        }
        SkillEffect::Shield {
            amount_per_rank,
            ticks,
        } => {
            ship.shield = Some((amount_per_rank * rank, tick + u64::from(ticks)));
        }
        SkillEffect::Cloak { .. }
        | SkillEffect::Salvo { .. }
        | SkillEffect::Rally { .. }
        | SkillEffect::Snare { .. }
        | SkillEffect::Bind { .. }
        | SkillEffect::Silence { .. }
        | SkillEffect::Drain { .. }
        | SkillEffect::Firestorm { .. }
        | SkillEffect::Strike { .. }
        | SkillEffect::Scuttle { .. }
        | SkillEffect::Tailwind { .. }
        | SkillEffect::Fortify { .. }
        | SkillEffect::Summon { .. } => {}
    }
    // 은신은 다른 스킬을 쓰면 끝납니다.
    ship.cloaked_until = match spec.effect {
        SkillEffect::Cloak { ticks_per_rank } => tick + u64::from(ticks_per_rank * rank),
        _ => 0,
    };
    ship.skills[index].ready_at = tick + u64::from(spec.cooldown_ticks);
    Ok(())
}

//! 기본 수치가 검사를 통과하는지와, 규칙의 전제를 어기는 수치가 거절되는지 확인합니다.

use crate::ids::{GearId, HullId, SkillId, WeaponId};
use crate::math::Vec2;
use crate::sim::Sim;
use crate::tuning::{GearEffect, Shot, SkillEffect, SupplyEffect, Tuning};

#[test]
fn the_default_tuning_is_valid_and_starts_a_room() {
    let tuning = Tuning::default();
    assert_eq!(tuning.validate(), Ok(()));

    let sim = Sim::new(tuning);
    // 진영마다 본진 하나와 그 곁의 타워 둘, 라인 셋에 항구 하나와 타워 셋씩입니다.
    assert_eq!(sim.structures().count(), 30);
}

#[test]
fn a_new_ship_carries_the_start_weapons() {
    let mut sim = Sim::new(Tuning::default());
    let id = sim.add_ship(crate::ids::Team::BLUE);

    let ship = sim.ship(id).unwrap();
    assert_eq!(ship.pos, Vec2::new(87.0, 50.0));
    assert_eq!(ship.hp, 400);
    assert_eq!(ship.mounts[0].unwrap().weapon(), Some(WeaponId(0)));
    assert!(ship.mounts[1].is_none());
}

#[test]
fn tunings_that_break_the_rules_are_refused() {
    let broken: [fn(&mut Tuning); 59] = [
        |t| t.tick_hz = 0,
        |t| t.team_size = 0,
        |t| t.weapons[0].cooldown_ticks = 0,
        |t| t.weapons[1].range = f32::NAN,
        |t| t.ship.start_weapons = vec![WeaponId(99)],
        // 시작 선체의 칸은 3개입니다.
        |t| t.ship.start_weapons = vec![WeaponId(0); 4],
        |t| t.map.spawns[0] = Vec2::new(-1.0, 0.0),
        |t| t.creeps[0].speed = 0.0,
        |t| t.waves[0].creep = 9,
        |t| t.waves[0].period_ticks = 0,
        |t| t.map.lanes[0].truncate(1),
        // 본진이 둘인 진영과, 없는 라인을 맡은 항구입니다.
        |t| {
            let base = t.map.structures[0];
            t.map.structures.push(base);
        },
        |t| t.map.structures[1].lane = Some(7),
        |t| t.hulls.clear(),
        |t| t.hulls[1].mounts = 7,
        |t| t.hulls[1].max_hp = 0,
        |t| t.hulls[2].speed = 0.0,
        |t| t.shop.refund_percent = 101,
        |t| t.shop.repair_percent_per_sec = 101,
        |t| t.shop.range = 0.0,
        |t| t.growth.level_xp = vec![100, 100],
        |t| t.skills[0].max_rank = 0,
        |t| t.skills[1].cooldown_ticks = 0,
        // 표에 없는 스킬을 가진 선체, 같은 스킬을 두 번 가진 선체, 가장 높은 단계에서 100%를 넘는 피해 감소입니다.
        |t| t.hulls[0].skills = vec![SkillId(99)],
        |t| t.hulls[0].skills = vec![SkillId(0), SkillId(0)],
        |t| {
            t.skills[4].effect = SkillEffect::Brace {
                percent_per_rank: 40,
                ticks: 10,
            }
        },
        // 재료가 하나인 조합, 표에 없는 무기를 만드는 조합, 상한을 넘는 장갑입니다.
        |t| t.recipes[0].parts.truncate(1),
        |t| t.recipes[0].result = WeaponId(99),
        |t| {
            t.gear[3].effects = vec![GearEffect::Plating { armor_percent: 81 }];
        },
        // 효과가 없는 장비, 배를 세우는 장비입니다.
        |t| t.gear[0].effects.clear(),
        |t| t.gear[0].effects = vec![GearEffect::Drag { slow_percent: 100 }],
        |t| t.map.islands[0].radius = 0.0,
        // 맵의 가장자리에 붙은 섬, 다른 섬에 붙은 섬, 시작 자리를 덮은 섬, 라인을 막은 섬입니다.
        |t| t.map.islands[0].center = Vec2::new(5.5, 24.0),
        |t| t.map.islands[1].center = Vec2::new(40.0, 42.0),
        |t| t.map.islands[1].center = Vec2::new(9.0, 30.0),
        |t| t.map.islands[1].center = Vec2::new(32.0, 50.0),
        // 없는 교역항의 교역, 값보다 보상이 크지 않은 교역, 맵 밖의 교역항, 섬 위의 교역항입니다.
        |t| t.trades[0].ports[1] = 99,
        |t| t.trades[0].reward = t.trades[0].price,
        |t| t.map.ports[0].pos = Vec2::new(97.0, 24.0),
        |t| t.map.ports[0].pos = Vec2::new(48.0, 42.0),
        // 없는 NPC 배의 자리, 다시 나오는 시간이 없는 자리, 섬 위의 자리입니다.
        |t| t.map.camps[0].creep = 9,
        |t| t.map.camps[0].respawn_ticks = 0,
        |t| t.map.camps[0].pos = Vec2::new(48.0, 42.0),
        // 없는 NPC 배를 부르는 고용, 한 척도 부르지 않는 고용, 값이 없는 고용입니다.
        |t| t.hire.creep = 9,
        |t| t.hire.count = 0,
        |t| t.hire.price = 0,
        // 없는 선체를 바꾸어 주는 상점, 어느 상점도 바꾸어 주지 않는 선체입니다.
        |t| t.home_stock.hulls.push(HullId(99)),
        |t| t.home_stock.hulls.retain(|hull| *hull != HullId(2)),
        // 조합으로만 얻는 무기를 파는 상점, 없는 장비를 파는 상점입니다.
        |t| t.home_stock.weapons.push(WeaponId(5)),
        |t| t.map.ports[2].stock.gear.push(GearId(99)),
        // 범위가 없는 폭탄과, 이어지는 시간이 없는 화염입니다.
        |t| t.weapons[4].shot = Shot::Bomb { radius: 0.0 },
        |t| {
            t.weapons[0].shot = Shot::Fire {
                damage_per_sec: 5,
                secs: 0,
            }
        },
        // 이어지는 시간이 없는 은신과 결박, 없는 NPC 배를 부르는 스킬입니다.
        |t| t.skills[7].effect = SkillEffect::Cloak { ticks_per_rank: 0 },
        |t| {
            t.skills[9].effect = SkillEffect::Bind {
                radius: 4.0,
                ticks_per_rank: 0,
            }
        },
        |t| {
            t.skills[15].effect = SkillEffect::Summon {
                creep: 99,
                count_per_rank: 1,
            }
        },
        // 받는 피해를 100%보다 많이 줄이는 소모품입니다.
        |t| {
            t.supplies[2].effect = SupplyEffect::Brace {
                percent: 101,
                ticks: 10,
            }
        },
        // 상한을 넘는 선체의 장갑, 가장 높은 단계에서 배를 세우는 감속, 범위가 없는 아군 수리입니다.
        |t| t.hulls[0].armor_percent = 81,
        |t| {
            t.skills[6].effect = SkillEffect::Snare {
                percent_per_rank: 34,
                radius: 4.0,
                ticks: 10,
            }
        },
        |t| {
            t.skills[5].effect = SkillEffect::Rally {
                hp_per_rank: 10,
                radius: 0.0,
            }
        },
    ];
    for adjust in broken {
        let mut tuning = Tuning::default();
        adjust(&mut tuning);
        assert!(tuning.validate().is_err());
    }
}

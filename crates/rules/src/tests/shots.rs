//! 무기마다 다른 공격 방식을 확인합니다.
//!
//! `SCATTER_GUN`은 표적에 닿을 때 표적의 둘레 2타일 안의 적을 함께 맞힙니다.
//! `BOMB`은 쏠 때 표적이 있던 자리로 느리게(1초에 5타일) 날아가서, 그 자리의 둘레 2타일 안의 적을 맞힙니다.
//! `FIRE_GUN`은 맞힌 뒤 2초 동안 1초마다 피해 5를 더 줍니다. 쿨다운이 200Tick이어서 테스트에서는 한 번만 쏩니다.
//! `SNARE_GUN`은 맞은 배의 속도를 40Tick 동안 50% 줄이고, `BREACH_GUN`은 건물에 피해의 300%를 줍니다.
//! `SKIP_GUN`은 맞은 자리에서 3타일 안의 가장 가까운 다른 적으로 두 번까지 튕깁니다.
//! `LEECH_GUN`은 쏜 배의 HP를 피해의 50%만큼 채웁니다.
//! 모든 무기가 사거리 5, 피해 10입니다.

use super::support::{
    BOMB, BREACH_GUN, FIRE_GUN, GUN, LEECH_GUN, SCATTER_GUN, SKIP_GUN, SNARE_GUN, Scenario,
    assert_close,
};
use crate::StructureKind;
use crate::ids::Team;
use crate::math::Vec2;
use crate::note::NoteKind;
use crate::weapon::{SKIP_TICKS, Target};

#[test]
fn a_scatter_gun_hits_the_target_and_the_enemies_beside_it() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let target = s.ship_at(Team::BLUE, 14.0, 10.0);
    let beside = s.ship_at(Team::BLUE, 15.5, 10.0);
    let apart = s.ship_at(Team::BLUE, 14.0, 12.5);
    let friend = s.ship_at(Team::RED, 14.0, 9.0);
    s.arm(a, SCATTER_GUN);

    s.run_ticks(5);

    assert_eq!(s.ship(target).hp, 990);
    assert_eq!(s.ship(beside).hp, 990);
    assert_eq!(s.ship(apart).hp, 1000, "2.5 tiles from the target");
    assert_eq!(s.ship(friend).hp, 1000);
}

#[test]
fn a_bomb_lands_where_the_target_was_and_misses_a_ship_that_sailed_away() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let runner = s.ship_at(Team::BLUE, 14.0, 10.0);
    let still = s.ship_at(Team::BLUE, 14.5, 11.0);
    s.arm(a, BOMB);
    s.sail_to(runner, 14.0, 30.0);

    s.run_ticks(1);
    let mount = s.ship(a).mounts[0].expect("the bomb is mounted");
    // 배가 움직인 뒤에 쏘므로, 달아나는 배가 한 Tick 간 자리입니다.
    assert_eq!(mount.aim, Some(Vec2::new(14.0, 10.2)));

    // 4타일보다 조금 먼 거리를 17Tick 동안 날아서 18번째 Tick에 떨어집니다. 그동안 달아난 배는 3타일 넘게 갔습니다.
    s.run_ticks(16);
    assert_eq!(s.ship(still).hp, 1000);
    s.run_ticks(1);
    assert_eq!(s.ship(still).hp, 990);
    assert_eq!(s.ship(runner).hp, 1000);
}

#[test]
fn a_fire_gun_keeps_burning_its_target_for_a_while() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let b = s.ship_at(Team::BLUE, 14.0, 10.0);
    s.arm(a, FIRE_GUN);

    s.run_ticks(5);
    assert_eq!(s.ship(b).hp, 990);
    assert!(s.ship(b).burning(s.sim.tick()));
    s.run_ticks(20);
    assert_eq!(s.ship(b).hp, 985);
    s.run_ticks(20);
    assert_eq!(s.ship(b).hp, 980);
    s.run_ticks(40);
    assert_eq!(s.ship(b).hp, 980, "the fire is out");
    assert!(!s.ship(b).burning(s.sim.tick()));
}

#[test]
fn the_ship_that_fired_gets_the_bounty_of_an_enemy_sunk_by_its_blast() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    s.ship_at(Team::BLUE, 14.0, 10.0);
    let beside = s.ship_at(Team::BLUE, 15.0, 10.0);
    s.arm(a, SCATTER_GUN);
    s.arm(beside, GUN);
    s.set_ship_hp(beside, 5);
    let gold = s.ship(a).gold;

    s.run_ticks(5);

    assert!(!s.ship(beside).is_afloat());
    assert_eq!(s.ship(a).gold, gold + 200);
}

#[test]
fn a_snare_gun_slows_the_ship_it_hits_for_a_while() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let target = s.ship_at(Team::BLUE, 14.0, 10.0);
    s.arm(a, SNARE_GUN);

    s.run_ticks(5);
    assert_eq!(s.ship(target).hp, 990);
    let tick = s.sim.tick();
    assert!(s.ship(target).slowed(tick));
    assert_close(s.ship(target).speed(s.sim.tuning(), tick), 2.0);

    s.run_ticks(41);
    let tick = s.sim.tick();
    assert!(!s.ship(target).slowed(tick), "the snare lasts 40 ticks");
    assert_close(s.ship(target).speed(s.sim.tuning(), tick), 4.0);
}

#[test]
fn a_breach_gun_does_more_damage_to_a_structure_than_to_a_ship() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let ship = s.ship_at(Team::BLUE, 14.0, 10.0);
    s.arm(a, BREACH_GUN);
    s.run_ticks(5);
    assert_eq!(s.ship(ship).hp, 990);

    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let harbor = s.structure_at(StructureKind::Harbor, Team::BLUE, 14.0, 10.0);
    s.arm(a, BREACH_GUN);
    s.run_ticks(5);
    let hp = s
        .sim
        .structures()
        .find(|site| site.id == harbor)
        .map(|site| site.hp);
    assert_eq!(hp, Some(970));
}

#[test]
fn a_skip_gun_bounces_to_the_nearest_other_enemies_and_never_back() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let first = s.ship_at(Team::BLUE, 14.0, 10.0);
    let second = s.ship_at(Team::BLUE, 16.0, 10.0);
    let third = s.ship_at(Team::BLUE, 18.5, 10.0);
    let fourth = s.ship_at(Team::BLUE, 20.5, 10.0);
    let friend = s.ship_at(Team::RED, 14.0, 11.0);
    s.arm(a, SKIP_GUN);

    s.run_ticks(5);
    assert_eq!(s.ship(first).hp, 990);
    assert_eq!(s.ship(second).hp, 1000, "the bounce is still flying");
    let skip = s.sim.notes().iter().find_map(|note| match note.kind {
        NoteKind::Skip {
            from, target, team, ..
        } => Some((from, target, team, note.pos)),
        _ => None,
    });
    let (from, to) = (s.ship(first).pos, s.ship(second).pos);
    assert_eq!(skip, Some((from, Target::Ship(second), Team::RED, to)));

    s.run_ticks(SKIP_TICKS as u32 * 3);
    assert_eq!(s.ship(second).hp, 990);
    assert_eq!(s.ship(third).hp, 990);
    assert_eq!(s.ship(first).hp, 990, "it does not bounce back");
    assert_eq!(s.ship(fourth).hp, 1000, "two bounces only");
    assert_eq!(s.ship(friend).hp, 1000);
}

#[test]
fn a_skip_gun_does_not_bounce_to_an_enemy_out_of_its_reach() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let first = s.ship_at(Team::BLUE, 14.0, 10.0);
    let far = s.ship_at(Team::BLUE, 17.5, 10.0);
    s.arm(a, SKIP_GUN);

    s.run_ticks(20);
    assert_eq!(s.ship(first).hp, 990);
    assert_eq!(s.ship(far).hp, 1000);
}

#[test]
fn a_skip_to_an_enemy_the_shooting_team_does_not_see_is_shown_only_to_the_other_team() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    s.ship_at(Team::BLUE, 14.9, 10.0);
    s.ship_at(Team::BLUE, 17.8, 10.0);
    let unseen = s.ship_at(Team::BLUE, 20.7, 10.0);
    s.arm(a, SKIP_GUN);

    s.run_ticks(5 + SKIP_TICKS as u32 * 3);
    assert!(
        !s.sim.sees(Team::RED, Target::Ship(unseen)),
        "10.7 tiles away"
    );
    assert_eq!(s.ship(unseen).hp, 990, "the shot still hits it");
    let shown = s.sim.notes().iter().filter_map(|note| match note.kind {
        NoteKind::Skip { shown, .. } => Some(shown),
        _ => None,
    });
    assert_eq!(shown.collect::<Vec<_>>(), [[true, true], [false, true]]);
}

#[test]
fn a_leech_gun_repairs_the_ship_that_fired_by_a_share_of_the_damage() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    let target = s.ship_at(Team::BLUE, 14.0, 10.0);
    s.arm(a, LEECH_GUN);
    s.set_ship_hp(a, 900);

    s.run_ticks(5);

    assert_eq!(s.ship(target).hp, 990);
    assert_eq!(s.ship(a).hp, 905);
}

#[test]
fn a_leech_gun_does_not_repair_past_the_full_hp_or_raise_a_sunk_ship() {
    let mut s = Scenario::open_sea();
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    s.ship_at(Team::BLUE, 14.0, 10.0);
    s.arm(a, LEECH_GUN);
    s.set_ship_hp(a, 998);
    s.run_ticks(5);
    assert_eq!(s.ship(a).hp, 1000);

    // 먼저 쏜 적의 포탄이 먼저 닿아서 배가 가라앉고, 그 뒤에 배가 쏜 포탄이 닿습니다.
    let mut s = Scenario::open_sea();
    let enemy = s.ship_at(Team::BLUE, 14.0, 10.0);
    let a = s.ship_at(Team::RED, 10.0, 10.0);
    s.arm(enemy, GUN);
    s.arm(a, LEECH_GUN);
    s.set_ship_hp(a, 5);
    s.run_ticks(5);
    assert_eq!(s.ship(enemy).hp, 990);
    assert_eq!(s.ship(a).hp, 0);
    assert!(!s.ship(a).is_afloat());
}

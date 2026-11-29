//! 수치의 균형을 재는 도구입니다. 봇끼리 5대5 대전을 한 판 돌리고, 교역선 한 척이 교역만 하는 방을 교역마다 돌립니다.
//!
//! 실행: `cargo run -p warship_bot --example measure`
//! 값을 하나 주면(`... --example measure 8000`) 그 값의 선체끼리의 균형만 잽니다.
//! `trade`를 주면(`... --example measure trade`) 교역하는 봇이 전투용 선체로 바꾸는 시점에 따른 승수만 잽니다.
//! 대전에서는 건물이 파괴된 시각, 정해진 시각마다의 레벨과 골드, 대전이 끝난 시각, 배 한 척이 1분에 번 골드를 출력합니다.
//! 교역에서는 교역마다 배 한 척이 1분에 남긴 이익을 출력합니다. 두 값을 비교해서 교역의 보상을 정합니다.
//! 마지막으로 봇이 계획을 세우는 Tick만 조금씩 바꾼 대전을 여러 판 돌립니다. 한 진영만 같은 값의 다른 선체를 쓰는 대전으로
//! 같은 값의 선체끼리의 균형을 재고, 두 진영이 같은 선체를 쓰는 대전으로 진영의 자리에 따른 차이를 잽니다.
//! 규칙에 무작위가 없으므로 같은 수치에서는 항상 같은 결과가 나옵니다.

use std::collections::BTreeMap;

use warship_bot::{TRADE_UNTIL, plan_with};
use warship_rules::{
    Command, HullId, Item, PlayerInput, PlayerInputs, ShipId, Sim, StructureId, StructureKind,
    Team, TradeId, Tuning, Waypoint,
};

/// 봇이 이 Tick 수마다 한 번 계획을 세웁니다. 서버와 같은 값입니다.
const THINK_TICKS: u64 = 10;
/// 이 시간(분)이 지나도 끝나지 않으면 멈춥니다.
const LIMIT_MINUTES: u64 = 90;
/// 이 시간(분)마다 배의 상태를 출력합니다.
const REPORT_MINUTES: u64 = 5;
/// 교역선 한 척이 교역만 하는 시간(분)입니다.
const TRADE_MINUTES: u64 = 10;
/// 진영의 자리에 따른 차이를 재는 대전의 판 수입니다.
const SIDE_MATCHES: u64 = 40;
/// 같은 값의 선체 한 쌍의 균형을 재는 대전의 판 수입니다.
const HULL_MATCHES: u64 = 40;

fn clock(tick: u64, tick_hz: u32) -> String {
    let secs = tick / u64::from(tick_hz);
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn team_name(team: Team) -> &'static str {
    if team == Team::RED { "red" } else { "blue" }
}

fn main() {
    let only: Option<u32> = std::env::args().nth(1).and_then(|price| price.parse().ok());
    if only.is_some() {
        return hull_matches(only);
    }
    if std::env::args().nth(1).as_deref() == Some("trade") {
        return trade_matches();
    }
    let (outcome, tick, per_ship) = battle([None, None], 0, true);
    let tick_hz = Tuning::default().tick_hz;
    println!("{}  end: {outcome:?}", clock(tick, tick_hz));
    println!("a fighting ship earns {per_ship:.0} gold a minute (income and bounties)");

    let trades = Tuning::default().trades.len();
    for trade in 0..trades {
        trade_run(TradeId(trade as u16));
    }

    hull_matches(None);

    let mut wins = [0u32; 2];
    let mut minutes = 0;
    for stagger in 0..SIDE_MATCHES {
        let (outcome, tick, _) = battle([None, None], stagger, false);
        if let Some(warship_rules::Outcome::Victory(team)) = outcome {
            wins[team.index()] += 1;
        }
        minutes += tick / (60 * u64::from(tick_hz));
    }
    println!(
        "sides over {SIDE_MATCHES} matches: red {} blue {}, {} minutes a match",
        wins[0],
        wins[1],
        minutes / SIDE_MATCHES
    );
}

/// 같은 값의 선체끼리의 균형을 잽니다. `only`가 있으면 그 값의 선체만 잽니다.
fn hull_matches(only: Option<u32>) {
    // 한 진영만 봇이 고른 선체를 같은 값의 다른 선체로 바꿉니다. 자리를 바꾼 대전도 돌려서 진영의 차이를 뺍니다.
    let tuning = Tuning::default();
    let fighters = || (0..tuning.hulls.len()).filter(|index| !tuning.hulls[*index].trader);
    for hull in fighters() {
        let price = tuning.hulls[hull].price;
        if only.is_some_and(|only| only != price) {
            continue;
        }
        let Some(first) = fighters().find(|other| tuning.hulls[*other].price == price) else {
            continue;
        };
        if first == hull {
            continue;
        }
        let mut won = 0;
        for stagger in 0..HULL_MATCHES / 2 {
            for team in Team::ALL {
                let mut hulls = [None, None];
                hulls[team.index()] = Some(HullId(hull as u16));
                let (outcome, _, _) = battle(hulls, stagger, false);
                if outcome == Some(warship_rules::Outcome::Victory(team)) {
                    won += 1;
                }
            }
        }
        println!(
            "hull {} against {}: won {won} of {HULL_MATCHES}",
            tuning.hulls[hull].name, tuning.hulls[first].name
        );
    }
}

/// 한 진영만 교역을 맡은 봇의 행동을 바꾸고, 그 진영이 이긴 판의 수를 출력합니다. 상대는 교역하지 않는 진영입니다.
fn trade_matches() {
    for until in [1_000, 2_800, 6_000, 13_000, 18_000, 30_000] {
        let mut won = 0;
        for stagger in 0..HULL_MATCHES / 2 {
            for team in Team::ALL {
                let mut plans = [None, None];
                plans[team.index()] = Some(until);
                let (outcome, _, _) = battle_with([None, None], plans, stagger, false);
                if outcome == Some(warship_rules::Outcome::Victory(team)) {
                    won += 1;
                }
            }
        }
        println!(
            "trading until {until} against a team that does not trade: won {won} of {HULL_MATCHES}"
        );
    }
}

/// 봇이 고른 전투용 선체가 `hull`과 같은 값이면 `hull`로 바꿉니다. 교역하는 봇이 고른 교역선은 그대로 둡니다.
fn swapped(tuning: &Tuning, command: Command, hull: Option<HullId>) -> Command {
    match (command, hull) {
        (Command::ChangeHull(chosen), Some(hull))
            if !tuning.hull(chosen).trader
                && tuning.hull(chosen).price == tuning.hull(hull).price =>
        {
            Command::ChangeHull(hull)
        }
        _ => command,
    }
}

/// 봇끼리 5대5 대전을 한 판 돌리고, 결과와 끝난 Tick과 배 한 척이 1분에 번 골드를 돌려줍니다.
/// `hulls`는 진영마다 봇이 고른 같은 값의 선체 대신 쓰는 선체이고, 없으면 봇이 고른 선체를 그대로 씁니다. `verbose`이면 진행을 출력합니다.
/// `stagger`가 0이 아니면 봇마다 계획을 세우는 Tick이 다릅니다. 두 진영의 같은 자리의 봇은 같은 Tick에 계획을 세웁니다.
fn battle(
    hulls: [Option<HullId>; 2],
    stagger: u64,
    verbose: bool,
) -> (Option<warship_rules::Outcome>, u64, f32) {
    battle_with(hulls, [Some(TRADE_UNTIL); 2], stagger, verbose)
}

/// `battle`과 같고, `until`은 진영마다 교역을 맡은 봇이 전투용 선체로 바꾸는 값입니다. 없으면 그 진영의 봇은 교역하지 않습니다.
fn battle_with(
    hulls: [Option<HullId>; 2],
    until: [Option<u32>; 2],
    stagger: u64,
    verbose: bool,
) -> (Option<warship_rules::Outcome>, u64, f32) {
    let tuning = Tuning::default();
    let tick_hz = tuning.tick_hz;
    let mut sim = Sim::new(tuning);
    let ships: Vec<ShipId> = (0..10).filter_map(|_| sim.join().ok()).collect();
    let mut standing: BTreeMap<StructureId, (StructureKind, Team)> = sim
        .structures()
        .map(|site| (site.id, (site.kind, site.team)))
        .collect();
    let mut seq = 0;
    let per_minute = 60 * u64::from(tick_hz);
    // 배마다 지금까지 번 골드입니다. 골드가 늘어난 양만 더하므로 산 것은 빼지 않습니다.
    let mut earned: BTreeMap<ShipId, u32> = BTreeMap::new();

    while sim.outcome().is_none() && sim.tick() < LIMIT_MINUTES * per_minute {
        let mut inputs = PlayerInputs::new();
        for (index, &id) in ships.iter().enumerate() {
            let pair = index as u64 / 2;
            let shift = stagger % THINK_TICKS * (pair + 1) + stagger / THINK_TICKS * pair * pair;
            if (sim.tick() + shift).is_multiple_of(THINK_TICKS) {
                let team = sim.ship(id).map_or(0, |ship| ship.team.index());
                let plan = plan_with(&sim, id, until[team]);
                seq += 1;
                let destination = plan.destination.and_then(|p| Waypoint::new(p.x, p.y));
                inputs.insert(id, PlayerInput { seq, destination });
                let hull = sim.ship(id).and_then(|ship| hulls[ship.team.index()]);
                for command in plan.commands {
                    seq += 1;
                    let command = swapped(sim.tuning(), command, hull);
                    let gold = |sim: &Sim| sim.ship(id).map_or(0, |ship| ship.gold);
                    let before = gold(&sim);
                    sim.command(id, seq, command);
                    // 계약의 값은 보상으로 돌아오므로, 번 골드에서 뺍니다.
                    if matches!(command, Command::Contract(_)) {
                        let paid = before.saturating_sub(gold(&sim));
                        let earned = earned.entry(id).or_default();
                        *earned = earned.saturating_sub(paid);
                    }
                }
            }
        }
        let before: Vec<u32> = ships
            .iter()
            .map(|id| sim.ship(*id).map_or(0, |s| s.gold))
            .collect();
        sim.step(&inputs);
        for (id, before) in ships.iter().zip(before) {
            let after = sim.ship(*id).map_or(0, |ship| ship.gold);
            *earned.entry(*id).or_default() += after.saturating_sub(before);
        }

        let fallen: Vec<StructureId> = standing
            .keys()
            .copied()
            .filter(|id| sim.structure(*id).is_none())
            .collect();
        for id in fallen {
            if let Some((kind, team)) = standing.remove(&id)
                && verbose
            {
                let now = clock(sim.tick(), tick_hz);
                println!("{now}  {} {kind:?} destroyed", team_name(team));
            }
        }
        if verbose && sim.tick().is_multiple_of(REPORT_MINUTES * per_minute) {
            report(&sim);
        }
    }
    if verbose {
        report(&sim);
        let sum = |count: fn(&warship_rules::Ship) -> u32| sim.ships().map(count).sum::<u32>();
        let (kills, assists, deaths) = (
            sum(|ship| ship.kills),
            sum(|ship| ship.assists),
            sum(|ship| ship.deaths),
        );
        println!("ships sunk {deaths} times: {kills} by a ship, {assists} assists");
    }
    let minutes = sim.tick() as f32 / per_minute as f32;
    // 교역을 맡은 봇은 진영의 다섯 번째 배입니다. 싸우는 배의 수입에서 뺍니다.
    let (traders, fighters): (Vec<_>, Vec<_>) =
        ships.iter().enumerate().partition(|(i, _)| *i >= 8);
    let mean = |ids: &[(usize, &ShipId)]| {
        let total: u32 = ids.iter().map(|(_, id)| earned[*id]).sum();
        total as f32 / ids.len().max(1) as f32 / minutes
    };
    if verbose {
        println!(
            "a trading bot earns {:.0} gold a minute (rewards less contracts, then as a fighter)",
            mean(&traders)
        );
    }
    let per_ship = mean(&fighters);
    (sim.outcome(), sim.tick(), per_ship)
}

/// 교역선 한 척이 `trade`만 되풀이하는 방을 돌리고, 1분에 남긴 이익(보상에서 계약의 값을 뺀 것)을 출력합니다.
/// 배는 골드가 모이면 가장 싼 교역선으로 바꾸고, 빈 칸마다 계약을 사서 교역항에 갔다가 본진으로 돌아옵니다. 적의 배는 없고 NPC 배는 있습니다.
fn trade_run(trade: TradeId) {
    let tuning = Tuning::default();
    let per_minute = 60 * u64::from(tuning.tick_hz);
    let spec = tuning.trades[usize::from(trade.0)].clone();
    let port = tuning.map.ports[spec.ports[Team::RED.index()]].pos;
    let trader = tuning.hulls.iter().position(|hull| hull.trader);
    let Some(trader) = trader.map(|index| HullId(index as u16)) else {
        return;
    };
    let mut sim = Sim::new(tuning);
    let Ok(id) = sim.join() else { return };
    let base = sim.tuning().map.base_of(Team::RED);
    let (mut seq, mut trips, mut loads, mut sunk, mut first) = (0, 0u32, 0u32, 0u32, None);
    let mut afloat = true;
    while sim.tick() < TRADE_MINUTES * per_minute {
        let Some(ship) = sim.ship(id) else { return };
        let holds = |wanted: fn(&Item) -> bool| {
            let mut items = ship.mounts.iter().flatten().map(|mount| mount.item);
            items.any(|item| wanted(&item))
        };
        let contract = holds(|item| matches!(item, Item::Contract(_)));
        let cargo = holds(|item| matches!(item, Item::Cargo(_)));
        if afloat && !ship.is_afloat() {
            sunk += 1;
        }
        afloat = ship.is_afloat();
        // 빈 칸마다 계약을 하나씩 삽니다. 살 수 있는 동안에는 본진을 떠나지 않습니다.
        let mounts = sim.tuning().hull(ship.hull).mounts;
        let free = mounts.saturating_sub(ship.mounts.iter().flatten().count());
        let carried = ship.mounts.iter().flatten();
        let carried = carried.filter(|mount| matches!(mount.item, Item::Cargo(_)));
        let carried = carried.count() as u32;
        let more = free > 0 && !cargo && ship.gold >= spec.price && sim.at_dock(id);
        let command = if ship.hull != trader {
            Some(Command::ChangeHull(trader))
        } else if more {
            Some(Command::Contract(trade))
        } else {
            None
        };
        let destination = if contract && !more { Some(port) } else { base };
        let mut inputs = PlayerInputs::new();
        if sim.tick().is_multiple_of(THINK_TICKS) {
            seq += 1;
            let destination = destination.and_then(|p| Waypoint::new(p.x, p.y));
            inputs.insert(id, PlayerInput { seq, destination });
            if let Some(command) = command.filter(|_| sim.at_dock(id)) {
                seq += 1;
                sim.command(id, seq, command);
            }
        }
        sim.step(&inputs);
        let unloaded = cargo
            && sim.ship(id).is_some_and(|ship| {
                let mut items = ship.mounts.iter().flatten().map(|mount| mount.item);
                ship.is_afloat() && !items.any(|item| matches!(item, Item::Cargo(_)))
            });
        if unloaded {
            trips += 1;
            loads += carried;
            first.get_or_insert(sim.tick());
        }
    }
    let profit = loads * (spec.reward - spec.price);
    let first = first.map_or("never".to_string(), |tick| {
        clock(tick, sim.tuning().tick_hz)
    });
    println!(
        "trade {:<7} {trips} trips ({loads} loads) in {TRADE_MINUTES} minutes, first delivery at {first}, sunk {sunk} times: {} gold a minute",
        spec.name,
        profit as f32 / TRADE_MINUTES as f32,
    );
}

/// 진영마다 배의 레벨, 선체, 무기의 수, 골드의 평균과 배가 있는 자리, 남은 건물의 HP를 출력합니다.
fn report(sim: &Sim) {
    let tuning = sim.tuning();
    for team in Team::ALL {
        let sites = sim.structures().filter(|site| site.team == team);
        let hps: Vec<String> = sites
            .map(|site| format!("{:?} {}", site.kind, site.hp))
            .collect();
        let xs: Vec<String> = sim
            .ships()
            .filter(|ship| ship.team == team)
            .map(|ship| format!("{:.0}", ship.pos.x))
            .collect();
        let creeps = sim.creeps().filter(|creep| creep.team == team).count();
        println!(
            "       {:<4} ships at x {}  creeps {creeps}  {}",
            team_name(team),
            xs.join(" "),
            hps.join(", ")
        );
        let ships: Vec<_> = sim.ships().filter(|ship| ship.team == team).collect();
        let count = ships.len().max(1) as f32;
        let mean = |total: u32| total as f32 / count;
        let level: u32 = ships.iter().map(|ship| ship.level(tuning)).sum();
        let hull: u32 = ships.iter().map(|ship| u32::from(ship.hull.0)).sum();
        let weapons = ships
            .iter()
            .map(|ship| ship.mounts.iter().flatten().count());
        let gold: u32 = ships.iter().map(|ship| ship.gold).sum();
        println!(
            "{}  {:<4} level {:.1}  hull {:.1}  weapons {:.1}  gold {:.0}",
            clock(sim.tick(), tuning.tick_hz),
            team_name(team),
            mean(level),
            mean(hull),
            mean(weapons.sum::<usize>() as u32),
            mean(gold),
        );
    }
}

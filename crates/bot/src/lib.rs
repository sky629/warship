//! 빈자리를 채우는 봇입니다. 자기 진영에 보이는 상태만 읽고, 사람과 같은 입력(이동 지점과 명령)을 만듭니다.
//!
//! 봇은 기억을 가지지 않습니다. `plan`은 지금의 방 상태만 보고 결정하므로, 같은 상태에서는 항상 같은 계획이 나옵니다.
//!
//! 봇이 하는 일은 다음과 같습니다.
//! - 스킬 포인트가 있으면 지금 선체의 스킬 가운데 단계가 가장 낮은 스킬에 넣습니다.
//! - 사고 싶은 것(조합, 수리하는 소모품, 빈 칸에 달 무기나 장비, 다음 선체)의 값이 모이면 상점으로 가서 삽니다.
//! - HP가 적으면 수리 스킬과 수리하는 소모품을 씁니다.
//! - HP가 적으면 본진으로 돌아가서 수리를 받습니다.
//! - 그 밖에는 맡은 라인에서 가장 앞선 아군 NPC 배와 함께 싸웁니다. 아군 NPC 배가 없으면 그 라인의 적 건물을 치러 갑니다.
//! - 진영마다 한 척은 교역을 합니다. 처음의 선체에서 골드가 모이면 교역선으로 바꾸고, 계약을 사서 교역항에 갔다가 본진으로 돌아옵니다.
//!   값이 `TRADE_UNTIL` 이상인 전투용 선체의 값이 모이면 그 선체로 바꾸고, 그 뒤에는 다른 봇과 같이 싸웁니다.

use warship_rules::{
    Command, GearId, Hits, HullId, HullSpec, Item, RecipeId, Ship, ShipId, Sim, SkillEffect, Stock,
    StructureKind, SupplyEffect, SupplyId, Target, Team, TradeId, Tuning, Vec2, WeaponId,
};

/// HP가 최대 HP의 이 백분율보다 적으면 본진으로 돌아갑니다.
const RETREAT_PERCENT: u32 = 35;
/// 본진에서 수리를 받는 동안 HP가 이 백분율이 될 때까지 떠나지 않습니다.
const REJOIN_PERCENT: u32 = 90;
/// HP가 이 백분율보다 적으면 수리 스킬을 씁니다.
const REPAIR_PERCENT: u32 = 60;
/// HP가 이 백분율보다 적고 적이 가까이에 있으면 자폭 스킬을 씁니다.
const SCUTTLE_PERCENT: u32 = 15;
/// 칸이 이 수 이상인 선체에서 칸 하나를 수리하는 소모품에 씁니다.
const KIT_MOUNTS: usize = 4;
/// 라인의 입구에서 남북으로 이 거리 안에 있는 건물을 그 라인의 건물로 봅니다.
const LANE_WIDTH: f32 = 4.0;
/// 진영 안의 순서가 이 값인 배가 교역을 합니다. 배가 다섯 척인 진영의 마지막 배입니다.
const TRADER_RANK: usize = 4;
/// 교역하는 봇은 값이 이 값 이상인 전투용 선체를 살 수 있게 되면 그 선체로 바꾸고 싸웁니다.
/// 봇끼리의 대전에서, 교역하지 않는 진영을 상대로 가장 많이 이긴 값입니다. 더 오래 교역하면 라인을 비우는 손해가 커집니다.
pub const TRADE_UNTIL: u32 = 6_000;

/// 봇이 이번에 하려는 일입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// 배가 향할 지점입니다. 없으면 멈춥니다.
    pub destination: Option<Vec2>,
    pub commands: Vec<Command>,
}

/// 봇의 행동을 정하는 값입니다. 기본값이 서버의 봇의 행동이고, 측정 도구가 다른 값으로 행동을 비교합니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Habits {
    /// 교역을 맡은 봇은 값이 이 값 이상인 전투용 선체를 살 수 있을 때까지 교역합니다. 없으면 교역하지 않습니다.
    pub trade_until: Option<u32>,
    /// 다음에 살 값의 선체 가운데 이 선체가 있으면 이 선체를 고릅니다. 없으면 진영 안의 순서에 따라 고릅니다.
    pub hull: Option<HullId>,
}

impl Default for Habits {
    fn default() -> Habits {
        Habits {
            trade_until: Some(TRADE_UNTIL),
            hull: None,
        }
    }
}

/// `id` 배의 계획입니다. 방에 없는 배의 계획은 비어 있습니다.
pub fn plan(sim: &Sim, id: ShipId) -> Plan {
    plan_with(sim, id, Habits::default())
}

/// 행동을 `habits`로 정한 `id` 배의 계획입니다.
pub fn plan_with(sim: &Sim, id: ShipId, habits: Habits) -> Plan {
    let Some(ship) = sim.ship(id) else {
        return Plan::default();
    };
    let tuning = sim.tuning();
    let mut commands = Vec::new();
    // 지금 선체의 스킬과 그 수치, 배의 상태입니다.
    let skills = tuning.hull(ship.hull).skills.iter().map(|&id| {
        let index = usize::from(id.0);
        (id, &tuning.skills[index], ship.skills[index])
    });
    if ship.skill_points(tuning) > 0 {
        let lowest = skills
            .clone()
            .filter(|(_, spec, state)| state.rank < spec.max_rank)
            .min_by_key(|(_, _, state)| state.rank);
        if let Some((id, _, _)) = lowest {
            commands.push(Command::Learn(id));
        }
    }
    if !ship.is_afloat() {
        return Plan {
            destination: None,
            commands,
        };
    }

    let max_hp = ship.max_hp(tuning);
    let below = |percent: u32| ship.hp * 100 < max_hp * percent;
    let hurt = below(RETREAT_PERCENT) || (sim.at_dock(id) && below(REJOIN_PERCENT));
    let rank = rank_in_team(sim, ship);
    let until = habits.trade_until.filter(|_| rank == TRADER_RANK);
    let trades = until.is_some();
    let errand = until.and_then(|until| errand(sim, ship, until));
    if let Some(command) = errand.and_then(|errand| errand.command) {
        commands.push(command);
    }
    let charter = trades.then(|| charter(ship, tuning)).flatten();
    let wish = charter.or_else(|| wish(ship, tuning, rank, sim.at_home(id), habits.hull));
    // 교역선은 교역에 쓰는 것만 삽니다.
    let wish = wish.filter(|_| errand.is_none());
    let purchase = wish.filter(|wish| ship.gold >= wish.cost);
    // 사려는 것을 파는 상점에 와 있으면 삽니다.
    let here = purchase.is_some_and(|wish| match wish.port {
        Some(port) => port.distance(ship.pos) <= tuning.shop.range,
        None => sim.at_home(id),
    });
    if let Some(wish) = purchase.filter(|_| here) {
        commands.push(wish.command);
    }
    for (id, spec, state) in skills {
        let useful = match spec.effect {
            SkillEffect::Repair { .. }
            | SkillEffect::Brace { .. }
            | SkillEffect::Rally { .. }
            | SkillEffect::Fortify { .. }
            | SkillEffect::Shield { .. } => below(REPAIR_PERCENT),
            SkillEffect::Salvo { radius, .. }
            | SkillEffect::Snare { radius, .. }
            | SkillEffect::Bind { radius, .. }
            | SkillEffect::Silence { radius, .. }
            | SkillEffect::Drain { radius, .. }
            | SkillEffect::Firestorm { radius, .. }
            | SkillEffect::Strike { radius, .. } => enemy_within(sim, ship, radius),
            // 자폭하면 최근에 맞힌 적이 보상을 받습니다. 그래서 곧 가라앉을 만큼 HP가 적을 때에만 씁니다.
            SkillEffect::Scuttle { radius, .. } => {
                below(SCUTTLE_PERCENT) && enemy_within(sim, ship, radius)
            }
            SkillEffect::Sprint { .. }
            | SkillEffect::Cloak { .. }
            | SkillEffect::Tailwind { .. } => hurt,
            // 길을 따라 옮겨 가는 스킬은 가고 있는 길이 있을 때에만 씁니다.
            SkillEffect::Dash { .. } => hurt && !ship.route.is_empty(),
            SkillEffect::Summon { .. } => true,
            SkillEffect::Reload => enemy_within(sim, ship, reach(ship, tuning)),
        };
        if useful && state.rank > 0 && state.ready_at <= sim.tick() {
            commands.push(Command::Cast(id));
        }
    }
    // HP가 적으면 수리하는 소모품을 하나 씁니다.
    let kit = ship.mounts.iter().position(|mount| {
        let supply = mount.and_then(|mount| match mount.item {
            Item::Supply(supply) => tuning.supply_of(supply),
            _ => None,
        });
        supply.is_some_and(|supply| matches!(supply.effect, SupplyEffect::Repair { .. }))
    });
    if let Some(slot) = kit.filter(|_| below(REPAIR_PERCENT)) {
        commands.push(Command::Use { slot: slot as u8 });
    }
    // 수리는 본진에서만 받습니다. 본진이 없는 맵에서는 물러나지 않습니다.
    let dock = tuning.map.base_of(ship.team).filter(|_| hurt);
    let destination = if dock.is_some() {
        dock
    } else if let Some(errand) = errand {
        Some(errand.destination)
    } else if let Some(wish) = purchase {
        wish.port.or_else(|| nearest_shop(sim, ship))
    } else {
        front(sim, ship)
    };
    Plan {
        destination,
        commands,
    }
}

/// 봇이 다음에 사려는 것입니다.
#[derive(Clone, Copy)]
struct Wish {
    command: Command,
    cost: u32,
    /// 이것을 파는 교역항의 자리입니다. 없으면 자기 진영의 본진과 항구에서 삽니다.
    port: Option<Vec2>,
}

/// 봇이 다음에 사려는 것입니다. 무기와 조합은 자기 진영의 상점과 교역항에서 사고, 나머지는 자기 진영의 상점에서만 삽니다.
/// 다음 순서로 고르고, 더 살 것이 없으면 없습니다.
/// 1. 재료를 모두 단 조합이 있으면 조합합니다.
/// 2. 칸이 넷 이상인 선체에서 빈 칸이 하나 남았고 소모품이 없으면, 상점에 있을 때 수리하는 소모품을 삽니다.
/// 3. 빈 칸이 있으면 아이템을 삽니다. 칸 셋마다 둘은 무기, 하나는 장비입니다.
///    단 무기와 조합할 짝이 모자라면 그 짝을 사고, 그런 무기가 없으면 진영 안의 순서와 이미 단 수에 따라 표를 돌아가며 고릅니다.
/// 4. 더 비싼 전투용 선체로 바꿉니다. 그 값의 선체 가운데 `favorite`이 있으면 그것을 고릅니다.
fn wish(
    ship: &Ship,
    tuning: &Tuning,
    rank: usize,
    at_shop: bool,
    favorite: Option<HullId>,
) -> Option<Wish> {
    let hull = tuning.hull(ship.hull);
    let stock = &tuning.home_stock;
    // 자기 진영의 상점이 앞이고, 교역항이 그 뒤입니다.
    let ports = tuning
        .map
        .ports
        .iter()
        .map(|port| (Some(port.pos), &port.stock));
    let shops: Vec<(Option<Vec2>, &Stock)> = std::iter::once((None, stock)).chain(ports).collect();
    let mounted = || ship.mounts.iter().flatten();
    let carried: Vec<WeaponId> = mounted().filter_map(|mount| mount.weapon()).collect();
    let gear = mounted().filter_map(|mount| mount.gear()).count();
    let held = |part: &WeaponId| carried.iter().filter(|w| *w == part).count();
    let recipes = shops.iter().flat_map(|(port, stock)| {
        let recipes = stock.recipes.iter();
        recipes.map(move |id| (*port, usize::from(id.0)))
    });
    let ready = recipes.clone().find(|(_, index)| {
        let recipe = &tuning.recipes[*index];
        let needed = |part: &WeaponId| recipe.parts.iter().filter(|p| *p == part).count();
        recipe.parts.iter().all(|part| held(part) >= needed(part))
    });
    if let Some((port, index)) = ready {
        return Some(Wish {
            command: Command::Combine(RecipeId(index as u16)),
            cost: tuning.recipes[index].price,
            port,
        });
    }
    let for_sale: Vec<(Option<Vec2>, usize)> = shops
        .iter()
        .flat_map(|(port, stock)| {
            let weapons = stock.weapons.iter();
            weapons.map(move |id| (*port, usize::from(id.0)))
        })
        // 플레이어의 배만 쏘는 무기는 사지 않습니다. 봇은 NPC 배와 건물도 쏘아야 합니다.
        .filter(|(_, index)| tuning.weapons[*index].hits != Hits::CaptainsOnly)
        .collect();
    // 단 무기가 재료인 조합에서 아직 모자란 재료입니다.
    let missing = recipes.clone().find_map(|(_, index)| {
        let recipe = &tuning.recipes[index];
        let needed = |part: &WeaponId| recipe.parts.iter().filter(|p| *p == part).count();
        let started = recipe.parts.iter().any(|part| held(part) > 0);
        let part = recipe.parts.iter().find(|part| held(part) < needed(part))?;
        let sold = for_sale
            .iter()
            .find(|(_, index)| *index == usize::from(part.0));
        sold.filter(|_| started).copied()
    });
    let supplies = mounted().filter(|mount| matches!(mount.item, Item::Supply(_)));
    let supplies = supplies.count();
    let free = hull.mounts.saturating_sub(carried.len() + gear + supplies);
    // 칸이 넷 이상인 선체에서는 마지막 빈 칸을 수리하는 소모품에 씁니다.
    let kit = stock.supplies.iter().map(|id| usize::from(id.0));
    let kit = kit
        .clone()
        .find(|index| matches!(tuning.supplies[*index].effect, SupplyEffect::Repair { .. }));
    let reserved = free == 1 && supplies == 0 && hull.mounts >= KIT_MOUNTS;
    if let Some(index) = kit.filter(|_| reserved && at_shop) {
        return Some(Wish {
            command: Command::BuySupply(SupplyId(index as u16)),
            cost: tuning.supplies[index].price,
            port: None,
        });
    }
    // 소모품을 사러 상점까지 가지는 않습니다. 그 칸은 다음에 상점에 들를 때까지 비워 둡니다.
    let free = free > 0 && !(reserved && kit.is_some());
    // 무기 둘에 장비 하나의 비율을 넘지 않는 동안에는 장비를 삽니다.
    // 본진이 파는 장비 가운데 비싼 것 셋을 번갈아 삽니다. 돛은 하나만 적용되므로 돛이 있으면 돛을 뺍니다.
    let sailing = mounted().filter_map(|mount| mount.gear());
    let sailing = sailing
        .clone()
        .any(|id| tuning.gear[usize::from(id.0)].is_sail());
    let mut choices: Vec<usize> = stock.gear.iter().map(|id| usize::from(id.0)).collect();
    choices.retain(|index| !(sailing && tuning.gear[*index].is_sail()));
    choices.sort_by_key(|index| std::cmp::Reverse(tuning.gear[*index].price));
    choices.truncate(3);
    let wants_gear = !choices.is_empty() && gear * 2 < carried.len();
    if free && wants_gear {
        let index = choices[gear % choices.len()];
        return Some(Wish {
            command: Command::BuyGear(GearId(index as u16)),
            cost: tuning.gear[index].price,
            port: None,
        });
    }
    if free && !for_sale.is_empty() {
        let next = for_sale[(rank + carried.len()) % for_sale.len()];
        let (port, index) = missing.unwrap_or(next);
        return Some(Wish {
            command: Command::Buy(WeaponId(index as u16)),
            cost: tuning.weapons[index].price,
            port,
        });
    }
    // 지금 선체보다 비싼 전투용 선체 가운데 가장 싼 값의 선체로 바꿉니다. 그 값의 선체가 여럿이면 진영 안의 순서에 따라 다른 것을 골라서, 두 진영이 같은 구성이 됩니다.
    // 선체마다 그 선체를 바꾸어 주는 상점입니다. 자기 진영의 상점이 먼저입니다.
    let seller = |index: usize| {
        let sells =
            |(_, stock): &&(Option<Vec2>, &Stock)| stock.hulls.contains(&HullId(index as u16));
        shops.iter().find(sells).map(|(port, _)| *port)
    };
    let fits = |index: &usize| {
        let spec = &tuning.hulls[*index];
        !spec.trader && spec.price > hull.price && spec.mounts >= hull.mounts
    };
    let sold: Vec<(usize, Option<Vec2>)> = (0..tuning.hulls.len())
        .filter(fits)
        .filter_map(|index| Some((index, seller(index)?)))
        .collect();
    let price = sold
        .iter()
        .map(|(index, _)| tuning.hulls[*index].price)
        .min()?;
    let choices: Vec<(usize, Option<Vec2>)> = sold
        .into_iter()
        .filter(|(index, _)| tuning.hulls[*index].price == price)
        .collect();
    let favorite = |(index, _): &&(usize, Option<Vec2>)| Some(HullId(*index as u16)) == favorite;
    let (index, port) = *choices
        .iter()
        .find(favorite)
        .unwrap_or(&choices[rank % choices.len()]);
    let (next, spec) = (HullId(index as u16), &tuning.hulls[index]);
    let refund = u64::from(hull.price) * u64::from(tuning.shop.refund_percent) / 100;
    let cost = spec.price.saturating_sub(refund as u32);
    Some(Wish {
        command: Command::ChangeHull(next),
        cost,
        port,
    })
}

/// 교역을 맡은 봇이 처음의 선체에서 사려는 가장 싼 교역선입니다. 처음의 선체가 아니거나 교역선이 없으면 없습니다.
fn charter(ship: &Ship, tuning: &Tuning) -> Option<Wish> {
    let hull = tuning.hull(ship.hull);
    if hull.price > 0 || tuning.trades.is_empty() {
        return None;
    }
    let at_home = |index: &usize| tuning.home_stock.hulls.contains(&HullId(*index as u16));
    let traders =
        (0..tuning.hulls.len()).filter(|index| tuning.hulls[*index].trader && at_home(index));
    let index = traders.min_by_key(|index| tuning.hulls[*index].price)?;
    Some(Wish {
        command: Command::ChangeHull(HullId(index as u16)),
        cost: tuning.hulls[index].price,
        port: None,
    })
}

/// 교역선이 이번에 갈 자리와 본진에서 내릴 명령입니다.
#[derive(Clone, Copy)]
struct Errand {
    destination: Vec2,
    command: Option<Command>,
}

/// 교역선을 탄 봇의 할 일입니다. 교역선이 아니거나 본진이 없으면 없습니다.
/// - 계약을 달고 있으면 그 교역의 교역항으로 갑니다. 본진을 떠나기 전에 빈 칸에 같은 계약을 살 수 있는 만큼 삽니다.
/// - 화물만 달고 있으면 본진으로 돌아갑니다.
/// - 아무것도 달고 있지 않으면 본진에서 선체를 바꾸거나 계약을 삽니다. 값이 `until` 이상인 전투용 선체의 값이 모였으면 그 가운데 가장 싼 선체로 바꾸고,
///   `until`보다 싼 더 비싼 교역선의 값과 그 칸을 가장 싼 계약으로 채울 값이 모였으면 그 교역선으로 바꿉니다.
///   그 밖에는 한 번 다녀와서 남는 이익을 본진에서 교역항까지의 거리로 나눈 값이 가장 큰 교역의 계약을 삽니다.
fn errand(sim: &Sim, ship: &Ship, until: u32) -> Option<Errand> {
    let tuning = sim.tuning();
    let hull = tuning.hull(ship.hull);
    let base = tuning.map.base_of(ship.team).filter(|_| hull.trader)?;
    let port = |trade: TradeId| {
        let spec = tuning.trade_of(trade)?;
        let port = tuning.map.ports.get(spec.ports[ship.team.index()])?;
        Some((spec, port.pos))
    };
    let items = || ship.mounts.iter().flatten().map(|mount| mount.item);
    let free = hull.mounts.saturating_sub(items().count()) as u32;
    let docked = sim.at_dock(ship.id);
    let contract = items().find_map(|item| match item {
        Item::Contract(trade) => Some(trade),
        _ => None,
    });
    if let Some(trade) = contract {
        let (spec, destination) = port(trade)?;
        let more = docked && free > 0 && ship.gold >= spec.price;
        return Some(Errand {
            destination: if more { base } else { destination },
            command: more.then_some(Command::Contract(trade)),
        });
    }
    let cargo = items().any(|item| matches!(item, Item::Cargo(_)));
    let command = if cargo || !docked {
        None
    } else {
        next_hull(ship, tuning, until).or_else(|| {
            let trades = (0..tuning.trades.len()).map(|index| TradeId(index as u16));
            // 임무는 받지 않습니다. 교역선은 여러 칸에 실을 수 있는 보통의 교역이 낫습니다.
            let worth = |trade: &TradeId| {
                let (spec, pos) = port(*trade)?;
                spec.mission.is_none().then_some(())?;
                let count = free.min(ship.gold / spec.price.max(1));
                let profit = spec.reward.saturating_sub(spec.price) * count;
                (profit > 0).then(|| profit as f32 / pos.distance(base).max(1.0))
            };
            let best = trades
                .filter_map(|trade| Some((trade, worth(&trade)?)))
                .max_by(|a, b| a.1.total_cmp(&b.1));
            best.map(|(trade, _)| Command::Contract(trade))
        })
    };
    Some(Errand {
        destination: base,
        command,
    })
}

/// 아무것도 달지 않은 교역선이 본진에서 바꿀 선체입니다. 바꿀 값이 모이지 않았으면 없습니다.
fn next_hull(ship: &Ship, tuning: &Tuning, until: u32) -> Option<Command> {
    let hull = tuning.hull(ship.hull);
    let refund = u64::from(hull.price) * u64::from(tuning.shop.refund_percent) / 100;
    let funds = ship.gold + refund as u32;
    // 본진에서 바꾸어 주는 선체입니다.
    let home = tuning.home_stock.hulls.iter().map(|id| usize::from(id.0));
    let hulls = || home.clone().map(|index| (index, &tuning.hulls[index]));
    let roomy = |spec: &HullSpec| spec.mounts >= hull.mounts;
    // 값이 `until` 이상인 전투용 선체 가운데 가장 싼 것입니다.
    let fighter = hulls()
        .filter(|(_, spec)| !spec.trader && roomy(spec) && spec.price >= until)
        .min_by_key(|(_, spec)| spec.price);
    let cheapest = tuning.trades.iter().map(|trade| trade.price).min()?;
    let trader = hulls()
        .filter(|(_, spec)| {
            spec.trader && roomy(spec) && spec.price > hull.price && spec.price < until
        })
        .min_by_key(|(_, spec)| spec.price)
        .filter(|(_, spec)| funds >= spec.price + cheapest * spec.mounts as u32);
    let next = fighter.filter(|(_, spec)| funds >= spec.price).or(trader);
    next.map(|(index, _)| Command::ChangeHull(HullId(index as u16)))
}

/// 배에 달린 무기 가운데 가장 짧은 사거리입니다. 이 거리 안의 적은 모든 무기가 쏠 수 있습니다. 무기가 없으면 0입니다.
fn reach(ship: &Ship, tuning: &Tuning) -> f32 {
    let ranges = ship.mounts.iter().flatten();
    let ranges = ranges
        .filter_map(|mount| mount.weapon())
        .map(|weapon| tuning.weapons[usize::from(weapon.0)].range);
    ranges.reduce(f32::min).unwrap_or(0.0)
}

/// 배의 진영에 보이는 적의 배나 NPC 배가 `radius` 안에 있는지입니다.
fn enemy_within(sim: &Sim, ship: &Ship, radius: f32) -> bool {
    let near = |pos: Vec2| pos.distance(ship.pos) <= radius;
    let hostile = |team: Team| team.is_hostile_to(ship.team);
    let ships = sim.ships().any(|other| {
        hostile(other.team)
            && other.is_afloat()
            && near(other.pos)
            && sim.sees(ship.team, Target::Ship(other.id))
    });
    let mut creeps = sim.creeps();
    ships
        || creeps.any(|creep| {
            hostile(creep.team) && near(creep.pos) && sim.sees(ship.team, Target::Creep(creep.id))
        })
}

/// 배에서 가장 가까운 상점(자기 진영의 서 있는 본진이나 항구)의 자리입니다.
fn nearest_shop(sim: &Sim, ship: &Ship) -> Option<Vec2> {
    let shops = sim
        .structures()
        .filter(|site| site.team == ship.team && !site.kind.is_tower());
    let nearest = shops.min_by(|a, b| {
        let (a, b) = (a.pos.distance(ship.pos), b.pos.distance(ship.pos));
        a.total_cmp(&b)
    });
    nearest.map(|site| site.pos)
}

/// 진영 안에서 번호가 몇 번째로 작은 배인지입니다. 가장 작은 배가 0입니다.
fn rank_in_team(sim: &Sim, ship: &Ship) -> usize {
    let ahead = |other: &&Ship| other.team == ship.team && other.id < ship.id;
    sim.ships().filter(ahead).count()
}

/// 배가 싸우러 갈 자리입니다. 맡은 라인에서 적의 본진에 가장 가까운 아군 NPC 배의 자리입니다.
/// 아군 NPC 배가 없으면 그 라인에 서 있는 적의 건물 가운데 가장 가까운 건물로 가고, 그 라인의 건물이 모두 파괴되었으면 적의 본진으로 갑니다.
/// 라인이 없는 맵이면 없습니다.
fn front(sim: &Sim, ship: &Ship) -> Option<Vec2> {
    let map = &sim.tuning().map;
    if map.lanes.is_empty() {
        return None;
    }
    // 진영 안의 순서로 라인을 나눕니다. 그래서 한 진영의 배가 모든 라인에 고르게 갑니다.
    let lane = rank_in_team(sim, ship) % map.lanes.len();
    let entry = map.path_point(ship.team, lane, 0)?;
    let goal = map.base_of(ship.team.enemy()).unwrap_or(entry);
    let nearest_to =
        |from: Vec2| move |a: &Vec2, b: &Vec2| a.distance(from).total_cmp(&b.distance(from));
    let mine = sim
        .creeps()
        .filter(|creep| creep.team == ship.team && creep.lane == Some(lane));
    let leader = mine.map(|creep| creep.pos).min_by(nearest_to(goal));
    // 라인은 동서로 뻗어 있으므로, 라인의 입구와 남북으로 가까운 건물이 그 라인의 건물입니다.
    let on_lane = sim.structures().filter(|site| {
        site.team != ship.team
            && site.kind != StructureKind::Base
            && (site.pos.y - entry.y).abs() <= LANE_WIDTH
    });
    let objective = on_lane.map(|site| site.pos).min_by(nearest_to(entry));
    Some(leader.or(objective).unwrap_or(goal))
}

#[cfg(test)]
mod tests {
    use warship_rules::{Outcome, PlayerInput, PlayerInputs, Waypoint};

    use super::*;

    /// 봇이 이 Tick 수마다 한 번 계획을 세웁니다.
    const THINK_TICKS: u64 = 10;

    /// 기본 수치의 방에 진영마다 배 다섯 척을 넣습니다. 번호가 홀수인 배가 붉은 진영입니다.
    fn full_room() -> (Sim, Vec<ShipId>) {
        let mut sim = Sim::new(Tuning::default());
        let ships = (0..10).map(|_| sim.join().expect("the room has a free seat"));
        let ships = ships.collect();
        (sim, ships)
    }

    /// `bots`의 배를 봇이 조종하면서 대전이 끝나거나 `ticks`가 지날 때까지 진행합니다. 나머지 배는 가만히 있습니다.
    fn play(sim: &mut Sim, bots: &[ShipId], ticks: u64) {
        // 여러 번 불러도 입력의 번호가 이어지도록 Tick에서 시작합니다. 한 Tick의 입력은 1000개보다 적습니다.
        let mut seq = (sim.tick() * 1_000) as u32;
        for _ in 0..ticks {
            let mut inputs = PlayerInputs::new();
            if sim.tick().is_multiple_of(THINK_TICKS) {
                for &id in bots {
                    let plan = plan(sim, id);
                    seq += 1;
                    let destination = plan.destination.and_then(|p| Waypoint::new(p.x, p.y));
                    inputs.insert(id, PlayerInput { seq, destination });
                    for command in plan.commands {
                        seq += 1;
                        sim.command(id, seq, command);
                    }
                }
            }
            sim.step(&inputs);
            if sim.outcome().is_some() {
                return;
            }
        }
    }

    #[test]
    fn a_team_of_bots_beats_a_team_that_does_nothing() {
        let (mut sim, ships) = full_room();
        let red: Vec<ShipId> = ships.iter().copied().step_by(2).collect();

        // 1초는 20Tick이고, 40분 안에 끝나야 합니다.
        play(&mut sim, &red, 48_000);

        assert_eq!(sim.outcome(), Some(Outcome::Victory(Team::RED)));
    }

    #[test]
    fn a_bot_learns_skills_and_spends_its_gold_at_the_shop() {
        let (mut sim, ships) = full_room();

        play(&mut sim, &ships, 6_000);

        for id in ships {
            let ship = sim.ship(id).expect("the ship is in the room");
            let weapons = ship.mounts.iter().flatten().count();
            assert!(weapons >= 2, "ship {id:?} carries {weapons} weapon(s)");
            assert_eq!(ship.skill_points(sim.tuning()), 0);
            assert_eq!(ship.refusal, None, "ship {id:?}");
        }
    }

    #[test]
    fn bots_combine_weapons_and_buy_weapons_that_only_a_port_sells() {
        let (mut sim, ships) = full_room();

        // 교역항에서 산 무기는 곧 조합의 재료로 쓰이므로, 30분 동안 100Tick마다 단 무기를 모읍니다.
        let mut carried: Vec<WeaponId> = Vec::new();
        for _ in 0..360 {
            play(&mut sim, &ships, 100);
            let mounts = sim.ships().flat_map(|ship| ship.mounts.iter().flatten());
            carried.extend(mounts.filter_map(|mount| mount.weapon()));
        }
        carried.sort();
        carried.dedup();

        let tuning = sim.tuning();
        let made = |weapon: &WeaponId| !tuning.weapons[usize::from(weapon.0)].buyable;
        let port_only = |weapon: &WeaponId| {
            let ports = tuning.map.ports.iter();
            let sold_at_a_port = ports
                .clone()
                .any(|port| port.stock.weapons.contains(weapon));
            sold_at_a_port && !tuning.home_stock.weapons.contains(weapon)
        };
        assert!(
            carried.iter().any(made),
            "no combined weapon in {carried:?}"
        );
        assert!(
            carried.iter().any(port_only),
            "no port weapon in {carried:?}"
        );
    }

    #[test]
    fn a_bot_with_four_mounts_buys_a_repair_kit_and_uses_it() {
        let (mut sim, ships) = full_room();
        let kits = |sim: &Sim| {
            let items = sim.ships().flat_map(|ship| ship.mounts.iter().flatten());
            items
                .filter(|mount| matches!(mount.item, Item::Supply(_)))
                .count()
        };

        // 20분이면 칸이 넷인 선체를 가진 봇이 있습니다. 소모품을 가진 봇의 수는 사고 쓰는 것에 따라 바뀝니다.
        let mut seen = Vec::new();
        for _ in 0..24 {
            play(&mut sim, &ships, 1_000);
            seen.push(kits(&sim));
        }

        assert!(seen.iter().any(|count| *count > 0), "kits held: {seen:?}");
        let used = seen.windows(2).any(|pair| pair[1] < pair[0]);
        assert!(used, "kits held: {seen:?}");
    }

    #[test]
    fn the_bots_of_a_team_split_over_the_lanes() {
        let (mut sim, ships) = full_room();
        // 첫 NPC 배가 나와서 두 진영이 라인의 가운데에서 만날 때까지 진행합니다.
        play(&mut sim, &ships, 300);

        // 라인은 북쪽(y 70), 가운데(y 50), 남쪽(y 30)입니다. 배 다섯 척은 둘, 둘, 하나로 나뉩니다.
        for team in Team::ALL {
            let near = |lane: f32| {
                let mine = sim.ships().filter(|ship| ship.team == team);
                mine.filter(|ship| (ship.pos.y - lane).abs() < 6.0).count()
            };
            let split = [near(70.0), near(50.0), near(30.0)];
            assert_eq!(split, [2, 2, 1], "{team:?}");
        }
    }

    #[test]
    fn one_bot_of_each_team_trades_and_then_fights_in_a_better_hull() {
        let (mut sim, ships) = full_room();
        let hull = |sim: &Sim, id: ShipId| {
            let ship = sim.ship(id).expect("the ship is in the room");
            sim.tuning().hull(ship.hull).clone()
        };

        // 2분이면 가장 싼 교역선의 값이 모입니다. 그때 진영마다 한 척이 교역선입니다.
        play(&mut sim, &ships, 2_400);
        let traders: Vec<ShipId> = ships
            .iter()
            .copied()
            .filter(|id| hull(&sim, *id).trader)
            .collect();
        assert_eq!(traders.len(), 2, "traders: {traders:?}");

        // 그 뒤의 6분 안에 교역의 이익으로 다른 봇보다 비싼 전투용 선체를 탑니다.
        play(&mut sim, &ships, 7_200);
        let dearest = ships.iter().map(|id| hull(&sim, *id).price).max();
        for id in traders {
            let hull = hull(&sim, id);
            assert!(!hull.trader, "ship {id:?} still trades");
            assert!(hull.price >= TRADE_UNTIL, "ship {id:?}: {}", hull.price);
            assert_eq!(Some(hull.price), dearest);
        }
    }

    #[test]
    fn a_plan_for_a_ship_that_is_not_in_the_room_is_empty() {
        let (sim, _) = full_room();
        assert_eq!(plan(&sim, ShipId(99)), Plan::default());
    }
}

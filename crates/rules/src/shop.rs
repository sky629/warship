//! 상점입니다. 자기 진영의 서 있는 본진과 항구 가까이에 떠 있는 배가 무기와 장비를 사고팔고, 무기를 조합하고, 선체를 바꿉니다. 본진 가까이에서는 수리를 받습니다.

use crate::command::Refusal;
use crate::ids::{CaptainId, GearId, HullId, RecipeId, ShipId, SkillId, SupplyId, Team, WeaponId};
use crate::ship::{Boost, Item, Mount, Ship};
use crate::structures::StructureKind;
use crate::trade;
use crate::tuning::{Recipe, Stock, SupplyEffect, Tuning};
use crate::world::World;

/// 상점에서 사는 것 하나입니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ware {
    Weapon(WeaponId),
    Gear(GearId),
    Supply(SupplyId),
    Recipe(RecipeId),
    Hull(HullId),
    Hire,
    Repair,
    Captain(CaptainId),
}

impl Stock {
    fn sells(&self, ware: Ware) -> bool {
        match ware {
            Ware::Weapon(id) => self.weapons.contains(&id),
            Ware::Gear(id) => self.gear.contains(&id),
            Ware::Supply(id) => self.supplies.contains(&id),
            Ware::Recipe(id) => self.recipes.contains(&id),
            Ware::Hull(id) => self.hulls.contains(&id),
            Ware::Hire => self.hire,
            Ware::Repair => self.repair,
            Ware::Captain(id) => self.captains.contains(&id),
        }
    }
}

/// 배가 자기 진영의 서 있는 본진이나 항구에서 상점 거리 안에 있는지입니다.
pub(crate) fn at_home(world: &World, tuning: &Tuning, ship: &Ship) -> bool {
    world.structures.values().any(|site| {
        !site.kind.is_tower()
            && site.hp > 0
            && site.team == ship.team
            && site.pos.distance(ship.pos) <= tuning.shop.range
    })
}

/// 배가 쓸 수 있는 상점들이 파는 것입니다. 떠 있는 배는 상점 거리 안에 있는 상점을 씁니다: 자기 진영의 서 있는 본진과 항구, 그리고 어느 진영의 것도 아닌 항구입니다.
/// 가라앉아 있는 배는 어디에서 가라앉았든 본진의 상점을 씁니다. 다시 나타나기를 기다리는 동안 살 것을 삽니다.
fn stocks_near<'a>(world: &World, tuning: &'a Tuning, ship: &Ship) -> Vec<&'a Stock> {
    if !ship.is_afloat() {
        return vec![&tuning.home_stock];
    }
    let home = at_home(world, tuning, ship).then_some(&tuning.home_stock);
    let ports = tuning.map.ports.iter();
    let ports = ports.filter(|port| port.pos.distance(ship.pos) <= tuning.shop.range);
    home.into_iter()
        .chain(ports.map(|port| &port.stock))
        .collect()
}

/// 배가 자기 진영의 서 있는 본진에서 상점 거리 안에 있는지입니다. 여기에 떠 있는 배가 수리를 받습니다.
pub(crate) fn at_dock(world: &World, tuning: &Tuning, ship: &Ship) -> bool {
    world.structures.values().any(|site| {
        site.kind == StructureKind::Base
            && site.hp > 0
            && site.team == ship.team
            && site.pos.distance(ship.pos) <= tuning.shop.range
    })
}

/// 자기 진영의 본진에 떠 있는 배를 1초에 한 번 수리합니다. 최대 HP의 일정한 비율을 회복하므로, 큰 배도 같은 시간에 수리됩니다.
pub(crate) fn repair(world: &mut World, tuning: &Tuning, tick: u64) {
    if !tick.is_multiple_of(u64::from(tuning.tick_hz)) {
        return;
    }
    let docked = |ship: &&Ship| ship.is_afloat() && at_dock(world, tuning, ship);
    let docked: Vec<ShipId> = world
        .ships
        .values()
        .filter(docked)
        .map(|ship| ship.id)
        .collect();
    for id in docked {
        if let Some(ship) = world.ships.get_mut(&id) {
            let max_hp = ship.max_hp(tuning);
            let percent = u64::from(tuning.shop.repair_percent_per_sec);
            let repaired = (u64::from(max_hp) * percent).div_ceil(100) as u32;
            ship.hp = (ship.hp + repaired).min(max_hp);
        }
    }
}

/// 상점을 쓸 수 있는 배를 돌려줍니다. 떠 있는데 상점에서 먼 배는 거절합니다.
pub(crate) fn customer<'a>(
    world: &'a mut World,
    tuning: &Tuning,
    id: ShipId,
) -> Result<&'a mut Ship, Refusal> {
    let ship = world.ships.get(&id).ok_or(Refusal::Sunk)?;
    if stocks_near(world, tuning, ship).is_empty() {
        return Err(Refusal::NoShopInRange);
    }
    world.ships.get_mut(&id).ok_or(Refusal::Sunk)
}

/// `ware`를 살 수 있는 배를 돌려줍니다. 상점을 쓸 수 없는 배와, 가까이에 있는 상점이 `ware`를 팔지 않는 배는 거절합니다.
fn buyer<'a>(
    world: &'a mut World,
    tuning: &Tuning,
    id: ShipId,
    ware: Ware,
) -> Result<&'a mut Ship, Refusal> {
    customer(world, tuning, id)?;
    let ship = world.ships.get(&id).ok_or(Refusal::Sunk)?;
    let stocks = stocks_near(world, tuning, ship);
    if !stocks.iter().any(|stock| stock.sells(ware)) {
        return Err(Refusal::NotSoldHere);
    }
    world.ships.get_mut(&id).ok_or(Refusal::Sunk)
}

fn refund(price: u32, tuning: &Tuning) -> u32 {
    (u64::from(price) * u64::from(tuning.shop.refund_percent) / 100) as u32
}

pub(crate) fn buy(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    weapon: WeaponId,
) -> Result<(), Refusal> {
    let spec = tuning.weapons.get(usize::from(weapon.0));
    let spec = spec.ok_or(Refusal::UnknownItem)?;
    if !spec.buyable {
        return Err(Refusal::NotForSale);
    }
    let ship = buyer(world, tuning, id, Ware::Weapon(weapon))?;
    mount_bought(ship, tuning, Item::Weapon(weapon), spec.price)
}

/// 장비를 사서 첫 빈 칸에 답니다. HP는 최대 HP에 대한 비율을 유지합니다.
pub(crate) fn buy_gear(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    gear: GearId,
) -> Result<(), Refusal> {
    let spec = tuning.gear_of(gear).ok_or(Refusal::UnknownItem)?;
    let ship = buyer(world, tuning, id, Ware::Gear(gear))?;
    let before = ship.max_hp(tuning);
    mount_bought(ship, tuning, Item::Gear(gear), spec.price)?;
    keep_hp_share(ship, tuning, before);
    Ok(())
}

/// 최대 HP가 `before`에서 바뀐 뒤에 HP를 같은 비율로 맞춥니다.
/// 최대 HP가 늘 때는 올림하고 줄 때는 내림해서, 늘렸다가 되돌려도 HP가 늘지 않습니다.
fn keep_hp_share(ship: &mut Ship, tuning: &Tuning, before: u32) {
    let after = u64::from(ship.max_hp(tuning));
    let before = u64::from(before);
    let scaled = u64::from(ship.hp) * after;
    ship.hp = if after >= before {
        scaled.div_ceil(before) as u32
    } else {
        ((scaled / before) as u32).max(ship.hp.min(1))
    };
}

/// 소모품을 사서 첫 빈 칸에 답니다.
pub(crate) fn buy_supply(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    supply: SupplyId,
) -> Result<(), Refusal> {
    let spec = tuning.supply_of(supply).ok_or(Refusal::UnknownItem)?;
    let ship = buyer(world, tuning, id, Ware::Supply(supply))?;
    mount_bought(ship, tuning, Item::Supply(supply), spec.price)
}

/// 칸의 소모품을 씁니다. 효과를 내고 칸을 비웁니다. 떠 있는 배는 어디에서나 쓰고, 쓴 뒤에는 정해진 시간 동안 다른 소모품을 쓰지 못합니다.
pub(crate) fn use_supply(
    world: &mut World,
    tuning: &Tuning,
    tick: u64,
    id: ShipId,
    slot: usize,
) -> Result<(), Refusal> {
    let ship = world.ships.get(&id).ok_or(Refusal::Sunk)?;
    if !ship.is_afloat() {
        return Err(Refusal::Sunk);
    }
    let mount = ship.mounts.get(slot).copied().flatten();
    let mount = mount.ok_or(Refusal::EmptyMount)?;
    let Item::Supply(supply) = mount.item else {
        return Err(Refusal::NotUsable);
    };
    let spec = tuning.supply_of(supply).ok_or(Refusal::UnknownItem)?;
    if ship.supply_ready_at > tick {
        return Err(Refusal::OnCooldown);
    }
    // 그물은 은신하지 않은 가장 가까운 적의 배에 던집니다.
    if let SupplyEffect::Net { radius, ticks } = spec.effect {
        let (team, pos) = (ship.team, ship.pos);
        let reach = |other: &&mut Ship| {
            other.is_afloat()
                && other.team.is_hostile_to(team)
                && !other.cloaked(tick)
                && other.pos.distance(pos) <= radius
        };
        let caught = world.ships.values_mut().filter(reach);
        let caught = caught.min_by(|a, b| a.pos.distance(pos).total_cmp(&b.pos.distance(pos)));
        let caught = caught.ok_or(Refusal::NoTarget)?;
        caught.slow(100, tick + u64::from(ticks), tick);
    }
    let ship = world.ships.get_mut(&id).ok_or(Refusal::Sunk)?;
    let lasting = |percent: u32, ticks: u32| Boost {
        until: tick + u64::from(ticks),
        percent,
    };
    match spec.effect {
        SupplyEffect::Repair { hp } => ship.hp = (ship.hp + hp).min(ship.max_hp(tuning)),
        SupplyEffect::Sprint { percent, ticks } => ship.sprint = Some(lasting(percent, ticks)),
        SupplyEffect::Brace { percent, ticks } => ship.brace = Some(lasting(percent, ticks)),
        SupplyEffect::Net { .. } => {}
        SupplyEffect::Smoke { ticks } => ship.cloaked_until = tick + u64::from(ticks),
        SupplyEffect::Spyglass { radius, ticks } => {
            ship.spyglass = Some((radius, tick + u64::from(ticks)));
        }
    }
    ship.mounts[slot] = None;
    ship.supply_ready_at = tick + u64::from(tuning.shop.supply_cooldown_ticks);
    Ok(())
}

/// 값을 내고 아이템을 선체의 첫 빈 칸에 답니다. 빈 칸이 없거나 골드가 모자라면 거절합니다.
pub(crate) fn mount_bought(
    ship: &mut Ship,
    tuning: &Tuning,
    item: Item,
    price: u32,
) -> Result<(), Refusal> {
    let usable = &mut ship.mounts[..tuning.hull(ship.hull).mounts];
    let free = usable.iter_mut().find(|mount| mount.is_none());
    let free = free.ok_or(Refusal::NoFreeMount)?;
    if ship.gold < price {
        return Err(Refusal::NotEnoughGold);
    }
    ship.gold -= price;
    *free = Some(Mount::new(item));
    Ok(())
}

/// 칸의 아이템을 팝니다. HP는 최대 HP에 대한 비율을 유지합니다.
pub(crate) fn sell(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    slot: usize,
) -> Result<(), Refusal> {
    let ship = customer(world, tuning, id)?;
    let before = ship.max_hp(tuning);
    let mount = ship.mounts.get_mut(slot).and_then(Option::take);
    let mount = mount.ok_or(Refusal::EmptyMount)?;
    let price = match mount.item {
        Item::Weapon(weapon) => tuning.weapons[usize::from(weapon.0)].price,
        Item::Gear(gear) => tuning.gear_of(gear).map_or(0, |gear| gear.price),
        Item::Supply(supply) => tuning.supply_of(supply).map_or(0, |supply| supply.price),
        Item::Contract(trade) | Item::Cargo(trade) => {
            tuning.trade_of(trade).map_or(0, |trade| trade.price)
        }
    };
    ship.gold += refund(price, tuning);
    keep_hp_share(ship, tuning, before);
    Ok(())
}

/// 조합 하나를 끝내는 데 드는 골드와, 재료로 쓰는 칸입니다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assembly {
    pub cost: u32,
    pub slots: Vec<usize>,
}

/// `recipe`번 조합을 끝내는 방법입니다. 칸(`held`)에 달린 재료는 그대로 쓰고, 없는 재료는 그 값을 더합니다.
/// 없는 재료가 상점에서 파는 무기이면 `sold`가 주는 값이고, 조합하는 무기이면 그 조합을 같은 방법으로 셉니다.
/// 구할 수 없는 재료가 있으면 `None`입니다.
pub fn assembly(
    recipes: &[Recipe],
    sold: &impl Fn(WeaponId) -> Option<u32>,
    recipe: RecipeId,
    held: &[Option<WeaponId>],
) -> Option<Assembly> {
    let mut plan = Assembly {
        cost: 0,
        slots: Vec::new(),
    };
    let recipe = recipes.get(usize::from(recipe.0))?;
    add_recipe(recipes, sold, recipe, held, &mut plan, recipes.len())?;
    Some(plan)
}

/// 조합의 값과 그 재료를 마련하는 값을 `plan`에 더합니다. `depth`는 더 들어갈 수 있는 조합의 단계입니다.
fn add_recipe(
    recipes: &[Recipe],
    sold: &impl Fn(WeaponId) -> Option<u32>,
    recipe: &Recipe,
    held: &[Option<WeaponId>],
    plan: &mut Assembly,
    depth: usize,
) -> Option<()> {
    plan.cost += recipe.price;
    for &part in &recipe.parts {
        // 아직 고르지 않은 칸 가운데 그 무기가 달린 칸을 고릅니다.
        let slot =
            (0..held.len()).find(|slot| !plan.slots.contains(slot) && held[*slot] == Some(part));
        if let Some(slot) = slot {
            plan.slots.push(slot);
        } else if let Some(price) = sold(part) {
            plan.cost += price;
        } else {
            let inner = recipes.iter().find(|recipe| recipe.result == part)?;
            add_recipe(recipes, sold, inner, held, plan, depth.checked_sub(1)?)?;
        }
    }
    Some(())
}

/// 재료 무기를 결과 무기 하나로 바꿉니다. 칸에 없는 재료는 그 값을 함께 내고 삽니다.
/// 결과 무기는 재료가 있던 칸 가운데 가장 앞의 칸에 달리고, 재료가 하나도 없었으면 첫 빈 칸에 달립니다. 바로 쏠 수 있습니다.
pub(crate) fn combine(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    recipe: RecipeId,
) -> Result<(), Refusal> {
    if tuning.recipes.get(usize::from(recipe.0)).is_none() {
        return Err(Refusal::UnknownItem);
    }
    let ship = buyer(world, tuning, id, Ware::Recipe(recipe))?;
    let held: Vec<Option<WeaponId>> = ship
        .mounts
        .iter()
        .map(|mount| mount.and_then(|mount| mount.weapon()))
        .collect();
    let sold = |weapon: WeaponId| {
        let spec = tuning.weapons.get(usize::from(weapon.0))?;
        spec.buyable.then_some(spec.price)
    };
    let plan = assembly(&tuning.recipes, &sold, recipe, &held).ok_or(Refusal::MissingParts)?;
    let usable = tuning.hull(ship.hull).mounts;
    let free = (0..usable).find(|slot| ship.mounts[*slot].is_none());
    let place = plan.slots.iter().copied().min().or(free);
    let place = place.ok_or(Refusal::NoFreeMount)?;
    if ship.gold < plan.cost {
        return Err(Refusal::NotEnoughGold);
    }
    ship.gold -= plan.cost;
    for slot in &plan.slots {
        ship.mounts[*slot] = None;
    }
    let result = tuning.recipes[usize::from(recipe.0)].result;
    ship.mounts[place] = Some(Mount::new(Item::Weapon(result)));
    Ok(())
}

/// 선체를 바꿉니다. 지금 선체의 가격의 일부를 돌려받고 새 선체의 가격을 냅니다. HP는 최대 HP에 대한 비율을 유지합니다.
/// 새 선체에 없는 스킬은 배우지 않은 스킬이 되고, 그 스킬 포인트는 다시 쓸 수 있습니다.
pub(crate) fn change_hull(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    hull: HullId,
) -> Result<(), Refusal> {
    let new = tuning.hulls.get(usize::from(hull.0));
    let new = new.ok_or(Refusal::UnknownItem)?;
    let ship = buyer(world, tuning, id, Ware::Hull(hull))?;
    if hull == ship.hull {
        return Err(Refusal::SameHull);
    }
    if ship.mounts[new.mounts..].iter().any(Option::is_some) {
        return Err(Refusal::MountsInUse);
    }
    if !new.trader && trade::carries_trader_freight(ship, tuning) {
        return Err(Refusal::CarryingFreight);
    }
    let old = tuning.hull(ship.hull);
    let funds = ship.gold + refund(old.price, tuning);
    if funds < new.price {
        return Err(Refusal::NotEnoughGold);
    }
    ship.gold = funds - new.price;
    let before = ship.max_hp(tuning);
    ship.hull = hull;
    keep_hp_share(ship, tuning, before);
    // 새 선체에 없는 스킬에 넣은 스킬 포인트는 돌아옵니다.
    for (index, skill) in ship.skills.iter_mut().enumerate() {
        if !new.skills.contains(&SkillId(index as u16)) {
            skill.rank = 0;
        }
    }
    Ok(())
}

/// 용병을 고용합니다. 값을 내면 다음 Tick에 그 라인의 자기 진영 항구에서 용병이 나옵니다.
pub(crate) fn hire(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    lane: usize,
) -> Result<(), Refusal> {
    if lane >= tuning.map.lanes.len() {
        return Err(Refusal::UnknownItem);
    }
    let team = buyer(world, tuning, id, Ware::Hire)?.team;
    let harbor = world.structures.values().any(|site| {
        site.kind == StructureKind::Harbor
            && site.hp > 0
            && site.team == team
            && site.lane == Some(lane)
    });
    if !harbor {
        return Err(Refusal::NoHarbor);
    }
    let ship = world.ships.get_mut(&id).ok_or(Refusal::Sunk)?;
    if ship.gold < tuning.hire.price {
        return Err(Refusal::NotEnoughGold);
    }
    ship.gold -= tuning.hire.price;
    world.hires.push((team, lane));
    Ok(())
}

/// 값을 내고 자기 진영의 건물을 수리합니다. 그 수리가 맡는 종류의 서 있는 건물 가운데 HP의 비율이 가장 낮은 건물을 고칩니다.
pub(crate) fn repair_structure(
    world: &mut World,
    tuning: &Tuning,
    tick: u64,
    id: ShipId,
    service: usize,
) -> Result<(), Refusal> {
    let spec = tuning.repairs.get(service).ok_or(Refusal::UnknownItem)?;
    let team = buyer(world, tuning, id, Ware::Repair)?.team;
    let done = |entry: &&(Team, usize, u64)| entry.0 == team && entry.1 == service;
    if world
        .repairs
        .iter()
        .find(done)
        .is_some_and(|entry| tick < entry.2)
    {
        return Err(Refusal::RepairNotReady);
    }
    let max_hp = |kind| tuning.structures.of(kind).max_hp;
    let worn = world.structures.values().filter(|site| {
        site.team == team
            && spec.kinds.contains(&site.kind)
            && site.hp > 0
            && site.hp < max_hp(site.kind)
    });
    let share = |hp: u32, kind| u64::from(hp) * 1_000_000 / u64::from(max_hp(kind).max(1));
    let worst = worn.min_by_key(|site| share(site.hp, site.kind));
    let target = worst.map(|site| site.id).ok_or(Refusal::NothingToRepair)?;
    let ship = world.ships.get_mut(&id).ok_or(Refusal::Sunk)?;
    if ship.gold < spec.price {
        return Err(Refusal::NotEnoughGold);
    }
    ship.gold -= spec.price;
    if let Some(site) = world.structures.get_mut(&target) {
        site.hp = (site.hp + spec.hp).min(max_hp(site.kind));
    }
    world
        .repairs
        .retain(|entry| !(entry.0 == team && entry.1 == service));
    let ready = tick + u64::from(spec.cooldown_ticks);
    world.repairs.push((team, service, ready));
    Ok(())
}

/// 캡틴을 고용해서 태웁니다. 캡틴 한 사람은 방 전체에서 배 한 척만 탑니다. HP는 최대 HP에 대한 비율을 유지합니다.
pub(crate) fn hire_captain(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
    captain: CaptainId,
) -> Result<(), Refusal> {
    let spec = tuning.captain_of(captain).ok_or(Refusal::UnknownItem)?;
    buyer(world, tuning, id, Ware::Captain(captain))?;
    if world
        .ships
        .values()
        .any(|ship| ship.captain == Some(captain))
    {
        return Err(Refusal::CaptainTaken);
    }
    let ship = world.ships.get_mut(&id).ok_or(Refusal::Sunk)?;
    if ship.captain.is_some() {
        return Err(Refusal::HasCaptain);
    }
    if ship.gold < spec.price {
        return Err(Refusal::NotEnoughGold);
    }
    let before = ship.max_hp(tuning);
    ship.gold -= spec.price;
    ship.captain = Some(captain);
    keep_hp_share(ship, tuning, before);
    Ok(())
}

/// 타고 있는 캡틴을 내보내고 값의 일부를 돌려받습니다. 어느 상점에서나 합니다. 내보낸 캡틴은 다른 배가 고용할 수 있습니다.
pub(crate) fn dismiss_captain(
    world: &mut World,
    tuning: &Tuning,
    id: ShipId,
) -> Result<(), Refusal> {
    let ship = customer(world, tuning, id)?;
    let captain = ship.captain.ok_or(Refusal::NoCaptain)?;
    let before = ship.max_hp(tuning);
    ship.captain = None;
    ship.gold += tuning
        .captain_of(captain)
        .map_or(0, |spec| refund(spec.price, tuning));
    keep_hp_share(ship, tuning, before);
    Ok(())
}

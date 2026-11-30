//! 입장할 때 한 번 보내는, 접속 중에 바뀌지 않는 정보입니다.

use serde::{Deserialize, Serialize};
use warship_rules::{
    GearEffect, Hits, HullSpec, ShipId, Shot, Sim, SkillEffect, StructureKind, StructureSpec,
    SupplyEffect, WeaponSpec,
};
use warship_rules::{HullId, Stock, Team};

use crate::messages::{WireTeam, WireVec2};
use crate::seat_token::SeatToken;
use crate::snapshot::WireStructureKind;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Welcome {
    /// 해석된 방 코드입니다.
    pub room: String,
    /// 이 자리의 표식입니다. 접속이 끊긴 뒤 다시 입장할 때 `Join`에 실으면 같은 배를 다시 조종합니다.
    pub token: SeatToken,
    /// 이 접속이 조종하는 배의 번호입니다.
    pub ship: u32,
    pub team: WireTeam,
    pub tick_hz: u32,
    /// 2레벨부터 차례로, 그 레벨이 되는 데 필요한 누적 경험치입니다.
    pub level_xp: Vec<u32>,
    /// 상점에서 이 거리 안에 있는 배가 사고팔 수 있습니다.
    pub shop_range: f32,
    pub map_width: f32,
    pub map_height: f32,
    /// 선체 표입니다. 스냅샷의 선체 번호가 이 목록의 자리입니다.
    pub hulls: Vec<WireHull>,
    /// 무기 표입니다. 스냅샷의 무기 번호가 이 목록의 자리입니다. 상점은 `buyable`인 무기를 팝니다.
    pub weapons: Vec<WireWeapon>,
    /// 장비 표입니다. 장비는 무기와 같은 칸에 답니다. 상점이 이 장비를 모두 팝니다.
    pub gear: Vec<WireGear>,
    /// 조합 표입니다.
    pub recipes: Vec<WireRecipe>,
    pub supplies: Vec<WireSupply>,
    pub trades: Vec<WireTrade>,
    /// 상점에서 고용하는 용병입니다.
    pub hire: WireHire,
    /// 상점에서 하는 건물의 수리입니다.
    pub repairs: Vec<WireRepair>,
    /// 교역항에서 고용하는 캡틴입니다.
    pub captains: Vec<WireCaptain>,
    /// 상점마다 파는 것입니다. 첫 번째는 자기 진영의 본진과 항구이고, 그 뒤는 `ports`의 순서입니다.
    pub shops: Vec<WireShop>,
    /// 스킬 표입니다. 스냅샷의 스킬 목록과 같은 순서이고, 선체마다 이 가운데 일부를 씁니다.
    pub skills: Vec<WireSkillSpec>,
    pub tower: WireStructureSpec,
    pub rapid_tower: WireStructureSpec,
    pub great_tower: WireStructureSpec,
    pub fortress: WireStructureSpec,
    pub harbor: WireStructureSpec,
    pub base: WireStructureSpec,
    /// NPC 배의 종류입니다. 스냅샷의 NPC 배의 종류 번호가 이 목록의 자리입니다.
    pub creeps: Vec<WireCreepSpec>,
    /// 라인마다 NPC 배가 지나가는 지점입니다.
    pub lanes: Vec<Vec<WireVec2>>,
    /// 배가 지나가지 못하는 섬입니다.
    pub islands: Vec<WireIsland>,
    /// 어느 진영의 것도 아닌 항구의 자리입니다.
    pub ports: Vec<WireVec2>,
    /// 중립 몬스터가 지키는 자리입니다.
    pub camps: Vec<WireVec2>,
}

/// 원 모양의 섬입니다.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireIsland {
    pub center: WireVec2,
    pub radius: f32,
}

impl Welcome {
    pub fn structure(&self, kind: WireStructureKind) -> &WireStructureSpec {
        match kind {
            WireStructureKind::Tower => &self.tower,
            WireStructureKind::RapidTower => &self.rapid_tower,
            WireStructureKind::GreatTower => &self.great_tower,
            WireStructureKind::Fortress => &self.fortress,
            WireStructureKind::Harbor => &self.harbor,
            WireStructureKind::Base => &self.base,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireHull {
    pub name: String,
    pub price: u32,
    pub max_hp: u32,
    /// 1초에 움직이는 거리입니다.
    pub speed: f32,
    /// 이 선체의 배의 길이입니다. 화면이 배를 이 길이로 그립니다.
    pub length: f32,
    /// 아이템(무기와 장비)을 달 수 있는 칸의 수입니다.
    pub mounts: u8,
    /// 이 선체의 배가 쓸 수 있는 스킬의 번호입니다. 클라이언트가 이 순서로 단축키에 놓습니다.
    pub skills: Vec<u16>,
    /// 선체의 고유한 점(교역선, 장갑, 자체 수리)을 설명하는 글입니다. 없으면 빈 글입니다.
    pub traits: String,
}

/// 장비 한 종류입니다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireGear {
    pub name: String,
    pub price: u32,
    /// 효과를 설명하는, 화면에 그대로 보이는 짧은 글자입니다.
    pub effect: String,
}

/// 무기의 조합 하나입니다. 번호는 `Welcome::weapons`의 자리입니다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireRecipe {
    pub parts: Vec<u16>,
    pub result: u16,
    pub price: u32,
}

/// 소모품 한 종류입니다. `effect`는 쓸 때의 효과를 설명하는 글입니다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireSupply {
    pub name: String,
    pub price: u32,
    pub effect: String,
}

/// 상점 하나가 파는 것입니다. 번호는 `Welcome`의 무기, 장비, 소모품, 조합 목록의 자리입니다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireShop {
    pub name: String,
    pub weapons: Vec<u16>,
    pub gear: Vec<u16>,
    pub supplies: Vec<u16>,
    pub recipes: Vec<u16>,
    /// 이 상점에서 바꾸어 주는 선체입니다. `Welcome::hulls`의 자리입니다.
    pub hulls: Vec<u16>,
    /// 용병을 고용해 주는지입니다.
    pub hire: bool,
    /// 자기 진영의 건물을 수리해 주는지입니다.
    pub repair: bool,
    /// 이 상점에서 고용하는 캡틴입니다. `Welcome::captains`의 자리입니다.
    pub captains: Vec<u16>,
}

impl WireShop {
    fn new(name: &str, stock: &Stock) -> WireShop {
        WireShop {
            name: name.to_string(),
            weapons: stock.weapons.iter().map(|id| id.0).collect(),
            gear: stock.gear.iter().map(|id| id.0).collect(),
            supplies: stock.supplies.iter().map(|id| id.0).collect(),
            recipes: stock.recipes.iter().map(|id| id.0).collect(),
            hulls: stock.hulls.iter().map(|id| id.0).collect(),
            hire: stock.hire,
            repair: stock.repair,
            captains: stock.captains.iter().map(|id| id.0).collect(),
        }
    }
}

/// 고용하는 캡틴 한 사람입니다. 배 한 척은 캡틴을 한 사람만 태우고, 캡틴 한 사람은 배 한 척만 탑니다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireCaptain {
    pub name: String,
    pub price: u32,
    /// 캡틴이 배에 주는 효과를 설명하는 글입니다.
    pub effect: String,
}

/// 건물의 수리 하나입니다. 값을 내면 자기 진영의 그 종류의 건물 가운데 가장 많이 상한 건물의 HP를 `hp`만큼 채웁니다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireRepair {
    pub name: String,
    pub price: u32,
    pub hp: u32,
    /// 한 번 수리한 진영이 같은 수리를 다시 할 수 있을 때까지의 Tick 수입니다.
    pub cooldown_ticks: u32,
}

/// 용병의 고용입니다. `creep`은 `Welcome::creeps`의 자리이고, 그 NPC 배 `count`척이 고른 라인의 항구에서 나옵니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireHire {
    pub price: u32,
    pub creep: u16,
    pub count: u8,
}

/// 교역 하나입니다. `port`는 `Welcome::ports`의 자리입니다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireTrade {
    pub name: String,
    pub price: u32,
    pub reward: u32,
    pub port: u16,
    /// 임무이면 그 수치입니다. 임무는 교역선이 아닌 선체도 받습니다.
    pub mission: Option<WireMission>,
}

/// 교역 임무의 수치입니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireMission {
    /// 화물을 본진에 가져온 배가 받는 경험치입니다.
    pub xp: u32,
    /// 임무를 받은 배가 다음 임무를 받을 수 있을 때까지의 Tick 수입니다.
    pub cooldown_ticks: u32,
    /// 화물을 본진에 가져오면 본진에서 나오는 NPC 배의 종류(`Welcome::creeps`의 자리)와 수입니다.
    pub reinforcement: Option<(u16, u32)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireSkillSpec {
    pub name: String,
    pub cooldown_ticks: u32,
    pub max_rank: u8,
    /// 스킬이 하는 일을 설명하는 글입니다.
    pub effect: String,
}

/// 클라이언트가 사거리와 날아가는 포탄을 그리고 상점의 목록을 보여 주는 데 쓰는 무기의 수치입니다.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireWeapon {
    pub name: String,
    /// 무기의 값입니다. 건물과 NPC 배의 포에서는 뜻이 없습니다.
    pub price: u32,
    /// 상점에서 바로 살 수 있는지입니다. 조합으로만 얻는 무기는 거짓입니다.
    pub buyable: bool,
    pub damage: u32,
    pub range: f32,
    pub cooldown_ticks: u32,
    pub shot_speed: f32,
    pub shot: WireShot,
    pub hits: WireHits,
}

/// 무기가 쏠 수 있는 표적의 종류입니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WireHits {
    /// 플레이어의 배만 쏩니다.
    CaptainsOnly,
    /// 플레이어의 배와 NPC 배를 쏩니다.
    ShipsOnly,
    ShipsAndStructures,
}

impl From<Hits> for WireHits {
    fn from(hits: Hits) -> WireHits {
        match hits {
            Hits::CaptainsOnly => WireHits::CaptainsOnly,
            Hits::ShipsOnly => WireHits::ShipsOnly,
            Hits::ShipsAndStructures => WireHits::ShipsAndStructures,
        }
    }
}

/// 포탄이 날아가서 피해를 주는 방식입니다. 화면은 이 방식에 따라 포탄을 다르게 그립니다.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum WireShot {
    /// 표적 하나를 맞히는 포탄입니다.
    Shell,
    /// 표적과 그 둘레 `radius` 안의 적을 맞히는 산탄입니다.
    Scatter { radius: f32 },
    /// 쏠 때 표적이 있던 자리에 떨어져서 그 둘레 `radius` 안의 적을 맞히는 폭탄입니다.
    Bomb { radius: f32 },
    /// 맞힌 뒤 `secs`초 동안 1초마다 `damage_per_sec`의 피해를 더 주는 불입니다.
    Fire { damage_per_sec: u32, secs: u32 },
    /// 맞은 배의 속도를 `ticks` 동안 백분율만큼 줄이는 막대탄입니다.
    Snare { percent: u32, ticks: u32 },
    /// 건물에 피해의 `structure_percent` 백분율을 주는 돌 포탄입니다.
    Breach { structure_percent: u32 },
    /// 맞은 자리에서 `reach` 안의 다른 적으로 `jumps`번까지 튕기는 포탄입니다.
    Skip { jumps: u8, reach: f32 },
    /// 이 무기를 단 배가 `radius` 안의 은신한 배를 보는 포탄입니다.
    Lookout { radius: f32 },
    /// 쏜 배의 HP를 피해의 `percent` 백분율만큼 채우는 포탄입니다.
    Leech { percent: u32 },
}

impl From<Shot> for WireShot {
    fn from(shot: Shot) -> WireShot {
        match shot {
            Shot::Shell => WireShot::Shell,
            Shot::Scatter { radius } => WireShot::Scatter { radius },
            Shot::Bomb { radius } => WireShot::Bomb { radius },
            Shot::Fire {
                damage_per_sec,
                secs,
            } => WireShot::Fire {
                damage_per_sec,
                secs,
            },
            Shot::Snare { percent, ticks } => WireShot::Snare { percent, ticks },
            Shot::Breach { structure_percent } => WireShot::Breach { structure_percent },
            Shot::Skip { jumps, reach } => WireShot::Skip { jumps, reach },
            Shot::Lookout { radius } => WireShot::Lookout { radius },
            Shot::Leech { percent } => WireShot::Leech { percent },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireStructureSpec {
    pub max_hp: u32,
    /// 건물의 포입니다. 쏘지 않는 건물에는 없습니다.
    pub weapon: Option<WireWeapon>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireCreepSpec {
    pub name: String,
    pub max_hp: u32,
    pub weapon: WireWeapon,
}

/// 화면에 그대로 보이는 문장입니다.
/// 스킬이 하는 일을 설명하는 글입니다. 화면에 그대로 보이는 문장입니다.
fn skill_text(effect: SkillEffect, tick_hz: u32) -> String {
    let secs = |ticks: u32| ticks / tick_hz.max(1);
    match effect {
        SkillEffect::Repair { hp_per_rank } => {
            format!("자기 배의 HP를 단계마다 {hp_per_rank} 회복")
        }
        SkillEffect::Salvo {
            damage_per_rank,
            radius,
        } => format!("거리 {radius} 안의 적 배와 NPC 배에 단계마다 {damage_per_rank}의 피해"),
        SkillEffect::Sprint {
            percent_per_rank,
            ticks,
        } => format!(
            "{}초 동안 자기 배의 속도 단계마다 +{percent_per_rank}%",
            secs(ticks)
        ),
        SkillEffect::Reload => "자기 배의 모든 무기를 바로 다시 쏨".to_string(),
        SkillEffect::Brace {
            percent_per_rank,
            ticks,
        } => format!(
            "{}초 동안 자기 배가 받는 피해 단계마다 -{percent_per_rank}%",
            secs(ticks)
        ),
        SkillEffect::Rally {
            hp_per_rank,
            radius,
        } => format!("자기 배와 거리 {radius} 안의 아군 배의 HP를 단계마다 {hp_per_rank} 회복"),
        SkillEffect::Cloak { ticks_per_rank } => format!(
            "단계마다 {}초 동안 적 배에게 보이지 않음, 무기를 쏘거나 스킬을 쓰면 끝남",
            secs(ticks_per_rank)
        ),
        SkillEffect::Snare {
            percent_per_rank,
            radius,
            ticks,
        } => format!(
            "{}초 동안 거리 {radius} 안의 적 배의 속도 단계마다 -{percent_per_rank}%",
            secs(ticks)
        ),
        SkillEffect::Bind {
            radius,
            ticks_per_rank,
        } => format!(
            "거리 {radius} 안의 적 배가 단계마다 {:.1}초 동안 움직이지 못함",
            ticks_per_rank as f32 / tick_hz.max(1) as f32
        ),
        SkillEffect::Drain {
            damage_per_rank,
            radius,
        } => format!(
            "거리 {radius} 안의 적 배와 NPC 배에 단계마다 {damage_per_rank}의 피해, 준 피해만큼 자기 배의 HP 회복"
        ),
        SkillEffect::Firestorm {
            damage_per_rank,
            radius,
            burn_per_rank,
            burn_secs,
        } => format!(
            "거리 {radius} 안의 적 배와 NPC 배에 단계마다 {damage_per_rank}의 피해, {burn_secs}초 동안 1초마다 단계마다 {burn_per_rank}의 불 피해"
        ),
        SkillEffect::Strike {
            damage_per_rank,
            radius,
        } => format!(
            "거리 {radius} 안의 가장 가까운 적 하나(건물 포함)에 단계마다 {damage_per_rank}의 피해"
        ),
        SkillEffect::Scuttle {
            damage_per_rank,
            radius,
        } => format!(
            "거리 {radius} 안의 모든 적(건물 포함)에 단계마다 {damage_per_rank}의 피해, 자기 배는 가라앉음"
        ),
        SkillEffect::Tailwind {
            percent_per_rank,
            radius,
            ticks,
        } => format!(
            "{}초 동안 자기 배와 거리 {radius} 안의 아군 배의 속도 단계마다 +{percent_per_rank}%",
            secs(ticks)
        ),
        SkillEffect::Fortify {
            percent_per_rank,
            radius,
            ticks,
        } => format!(
            "{}초 동안 자기 배와 거리 {radius} 안의 아군 배가 받는 피해 단계마다 -{percent_per_rank}%",
            secs(ticks)
        ),
        SkillEffect::Summon { count_per_rank, .. } => format!(
            "자기 배의 옆에 아군 NPC 배를 단계마다 {count_per_rank}척 부름, 가까운 라인을 따라 적의 본진으로 감"
        ),
        SkillEffect::Dash { distance_per_rank } => {
            format!("가고 있는 길을 따라 단계마다 {distance_per_rank}만큼 바로 옮겨 감")
        }
        SkillEffect::Silence {
            radius,
            ticks_per_rank,
        } => format!(
            "거리 {radius} 안의 적 배가 단계마다 {:.1}초 동안 스킬을 쓰지 못함",
            ticks_per_rank as f32 / tick_hz.max(1) as f32
        ),
        SkillEffect::Shield {
            amount_per_rank,
            ticks,
        } => format!(
            "{}초 동안 받는 피해를 단계마다 {amount_per_rank}까지 대신 받음",
            secs(ticks)
        ),
    }
}

fn supply_text(effect: SupplyEffect, tick_hz: u32) -> String {
    let secs = |ticks: u32| ticks / tick_hz.max(1);
    match effect {
        SupplyEffect::Repair { hp } => format!("HP +{hp}"),
        SupplyEffect::Sprint { percent, ticks } => {
            format!("{}초 동안 속도 +{percent}%", secs(ticks))
        }
        SupplyEffect::Brace { percent, ticks } => {
            format!("{}초 동안 받는 피해 -{percent}%", secs(ticks))
        }
        SupplyEffect::Net { radius, ticks } => {
            format!(
                "거리 {radius} 안의 가장 가까운 적 배가 {}초 동안 멈춤",
                secs(ticks)
            )
        }
        SupplyEffect::Smoke { ticks } => format!("{}초 동안 은신", secs(ticks)),
        SupplyEffect::Spyglass { radius, ticks } => {
            format!("{}초 동안 거리 {radius} 안의 은신한 배를 봄", secs(ticks))
        }
    }
}

/// 화면에 그대로 보이는 문장입니다.
fn traits_text(hull: &HullSpec) -> String {
    let mut traits = Vec::new();
    if hull.trader {
        traits.push("교역선".to_string());
    }
    if hull.armor_percent > 0 {
        traits.push(format!("받는 피해 -{}%", hull.armor_percent));
    }
    if hull.repair_per_sec > 0 {
        traits.push(format!("1초에 HP +{}", hull.repair_per_sec));
    }
    traits.join(", ")
}

/// 화면에 그대로 보이는 문장입니다.
fn effect_text(effects: &[GearEffect]) -> String {
    let text = |effect: &GearEffect| match *effect {
        GearEffect::Planking { max_hp } => format!("HP +{max_hp}"),
        GearEffect::Sails { speed_percent } => format!("속도 +{speed_percent}% (돛은 하나만 적용)"),
        GearEffect::Drag { slow_percent } => format!("속도 -{slow_percent}%"),
        GearEffect::Crew { repair_per_sec } => format!("1초에 HP +{repair_per_sec}"),
        GearEffect::Plating { armor_percent } => format!("받는 피해 -{armor_percent}%"),
    };
    effects.iter().map(text).collect::<Vec<_>>().join(", ")
}

fn wire_weapon(spec: &WeaponSpec) -> WireWeapon {
    WireWeapon {
        name: spec.name.to_string(),
        price: spec.price,
        buyable: spec.buyable,
        damage: spec.damage,
        range: spec.range,
        cooldown_ticks: spec.cooldown_ticks,
        shot_speed: spec.shot_speed,
        shot: spec.shot.into(),
        hits: spec.hits.into(),
    }
}

fn wire_structure_spec(spec: &StructureSpec) -> WireStructureSpec {
    WireStructureSpec {
        max_hp: spec.max_hp,
        weapon: spec.weapon.as_ref().map(wire_weapon),
    }
}

impl Welcome {
    /// `ship`이 방에 없으면 `None`입니다.
    pub fn from_sim(sim: &Sim, room: &str, ship: ShipId, token: SeatToken) -> Option<Welcome> {
        let tuning = sim.tuning();
        let structure = |kind| wire_structure_spec(tuning.structures.of(kind));
        let creeps = tuning.creeps.iter().map(|creep| WireCreepSpec {
            name: creep.name.to_string(),
            max_hp: creep.max_hp,
            weapon: wire_weapon(&creep.weapon),
        });
        let lane = |points: &Vec<warship_rules::Vec2>| {
            let wire = points.iter().map(|point| WireVec2::new(point.x, point.y));
            wire.collect()
        };
        let team = sim.ship(ship)?.team;
        Some(Welcome {
            room: room.to_string(),
            token,
            ship: ship.0,
            team: team.into(),
            tick_hz: tuning.tick_hz,
            level_xp: tuning.growth.level_xp.clone(),
            shop_range: tuning.shop.range,
            map_width: tuning.map.width,
            map_height: tuning.map.height,
            hulls: tuning
                .hulls
                .iter()
                .enumerate()
                .map(|(id, hull)| WireHull {
                    name: hull.name.to_string(),
                    price: hull.price,
                    max_hp: hull.max_hp,
                    speed: hull.speed,
                    length: tuning.hull_length(HullId(id as u16)),
                    mounts: hull.mounts as u8,
                    skills: hull.skills.iter().map(|skill| skill.0).collect(),
                    traits: traits_text(hull),
                })
                .collect(),
            skills: tuning
                .skills
                .iter()
                .map(|skill| WireSkillSpec {
                    name: skill.name.to_string(),
                    cooldown_ticks: skill.cooldown_ticks,
                    max_rank: skill.max_rank,
                    effect: skill_text(skill.effect, tuning.tick_hz),
                })
                .collect(),
            weapons: tuning.weapons.iter().map(wire_weapon).collect(),
            gear: tuning
                .gear
                .iter()
                .map(|gear| WireGear {
                    name: gear.name.to_string(),
                    price: gear.price,
                    effect: effect_text(&gear.effects),
                })
                .collect(),
            recipes: tuning
                .recipes
                .iter()
                .map(|recipe| WireRecipe {
                    parts: recipe.parts.iter().map(|part| part.0).collect(),
                    result: recipe.result.0,
                    price: recipe.price,
                })
                .collect(),
            supplies: tuning
                .supplies
                .iter()
                .map(|supply| WireSupply {
                    name: supply.name.to_string(),
                    price: supply.price,
                    effect: supply_text(supply.effect, tuning.tick_hz),
                })
                .collect(),
            trades: tuning
                .trades
                .iter()
                .map(|trade| WireTrade {
                    name: trade.name.to_string(),
                    price: trade.price,
                    reward: trade.reward,
                    port: trade.ports[team.index()] as u16,
                    mission: trade.mission.map(|mission| WireMission {
                        xp: mission.xp,
                        cooldown_ticks: mission.cooldown_ticks,
                        reinforcement: mission
                            .reinforcement
                            .map(|(creep, count)| (creep as u16, count)),
                    }),
                })
                .collect(),
            hire: WireHire {
                price: tuning.hire.price,
                creep: tuning.hire.creep as u16,
                count: tuning.hire.count,
            },
            captains: tuning
                .captains
                .iter()
                .map(|captain| {
                    let effects = [
                        (captain.max_hp > 0).then(|| format!("HP +{}", captain.max_hp)),
                        (captain.speed_percent > 0)
                            .then(|| format!("속도 +{}%", captain.speed_percent)),
                        (captain.repair_per_sec > 0)
                            .then(|| format!("1초에 HP +{}", captain.repair_per_sec)),
                        (captain.vision > 0.0).then(|| format!("시야 +{}", captain.vision)),
                    ];
                    WireCaptain {
                        name: captain.name.to_string(),
                        price: captain.price,
                        effect: effects.into_iter().flatten().collect::<Vec<_>>().join(", "),
                    }
                })
                .collect(),
            repairs: tuning
                .repairs
                .iter()
                .map(|repair| WireRepair {
                    name: repair.name.to_string(),
                    price: repair.price,
                    hp: repair.hp,
                    cooldown_ticks: repair.cooldown_ticks,
                })
                .collect(),
            shops: std::iter::once(WireShop::new("Base and harbors", &tuning.home_stock))
                .chain(
                    tuning
                        .map
                        .ports
                        .iter()
                        .map(|port| WireShop::new(port.name, &port.stock)),
                )
                .collect(),
            ports: tuning
                .map
                .ports
                .iter()
                .map(|port| WireVec2::new(port.pos.x, port.pos.y))
                .collect(),
            camps: tuning
                .map
                .camps
                .iter()
                .filter(|camp| camp.team == Team::WILD)
                .map(|camp| WireVec2::new(camp.pos.x, camp.pos.y))
                .collect(),
            tower: structure(StructureKind::Tower),
            rapid_tower: structure(StructureKind::RapidTower),
            great_tower: structure(StructureKind::GreatTower),
            fortress: structure(StructureKind::Fortress),
            harbor: structure(StructureKind::Harbor),
            base: structure(StructureKind::Base),
            creeps: creeps.collect(),
            lanes: tuning.map.lanes.iter().map(lane).collect(),
            islands: tuning
                .map
                .islands
                .iter()
                .map(|island| WireIsland {
                    center: WireVec2::new(island.center.x, island.center.y),
                    radius: island.radius,
                })
                .collect(),
        })
    }
}

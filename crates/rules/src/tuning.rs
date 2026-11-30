//! 게임의 모든 수치입니다. 규칙의 다른 모듈은 숫자를 직접 쓰지 않고 이 구조체에서 읽습니다.
//!
//! 거리의 단위는 타일이고, 시간의 단위는 수치마다 적혀 있습니다(초 또는 Tick).
//! 기본 수치(`Tuning::default`)는 프로토타입용 값이고, 배와 무기의 이름과 맵의 배치는 이 게임에서 새로 지은 것입니다.

use crate::ids::{CaptainId, GearId, HullId, RecipeId, SkillId, SupplyId, Team, TradeId, WeaponId};
use crate::math::Vec2;
use crate::nav;
use crate::ship::MOUNTS;
use crate::structures::StructureKind;

#[derive(Clone, Debug, PartialEq)]
pub struct Tuning {
    /// 서버가 1초에 실행하는 Tick의 수입니다. Tick 속도는 이 값 하나로만 정합니다.
    pub tick_hz: u32,
    /// 한 진영에 들어올 수 있는 배의 수입니다.
    pub team_size: usize,
    pub ship: ShipTuning,
    /// 선체 표입니다. `HullId`가 이 표의 행 번호이고, 새 배는 0번 선체로 시작합니다.
    pub hulls: Vec<HullSpec>,
    /// 무기 표입니다. `WeaponId`가 이 표의 행 번호입니다. 상점은 이 표의 무기를 모두 팝니다.
    pub weapons: Vec<WeaponSpec>,
    /// 스킬 표입니다. `SkillId`가 이 표의 행 번호이고, 모든 배가 같은 스킬을 배울 수 있습니다.
    pub skills: Vec<SkillSpec>,
    /// 장비 표입니다. 장비는 무기와 같은 칸에 달고, 쏘지 않고, 달려 있는 동안 배의 수치를 올립니다. 상점이 이 장비를 모두 팝니다.
    pub gear: Vec<GearSpec>,
    /// 조합 표입니다. 재료 무기를 모두 단 배가 값을 내면 재료가 결과 무기 하나로 바뀝니다.
    pub recipes: Vec<Recipe>,
    /// 소모품 표입니다. `SupplyId`가 이 표의 행 번호입니다. 상점이 이 소모품을 모두 팝니다.
    pub supplies: Vec<SupplySpec>,
    /// 교역 표입니다. `TradeId`가 이 표의 행 번호입니다. 본진이 이 교역의 계약을 모두 팝니다.
    pub trades: Vec<TradeSpec>,
    /// 상점에서 고용하는 용병입니다.
    pub hire: HireSpec,
    /// 상점에서 하는 건물의 수리입니다.
    pub repairs: Vec<RepairSpec>,
    /// 교역항에서 고용하는 캡틴입니다.
    pub captains: Vec<CaptainSpec>,
    /// 자기 진영의 본진과 항구가 파는 것입니다.
    pub home_stock: Stock,
    pub shop: ShopTuning,
    pub growth: GrowthTuning,
    pub structures: StructureTable,
    /// NPC 배의 종류입니다. `Wave::creep`이 이 표의 행 번호입니다.
    pub creeps: Vec<CreepSpec>,
    /// 항구가 NPC 배를 내보내는 일정입니다. 모든 항구가 같은 일정을 따릅니다.
    pub waves: Vec<Wave>,
    pub economy: EconomyTuning,
    pub map: MapSpec,
}

/// 플레이어의 배에 관한 수치입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipTuning {
    /// 배가 처음 가지는 무기입니다. 앞 칸부터 차례로 답니다.
    pub start_weapons: Vec<WeaponId>,
    /// 가라앉은 배가 시작 자리에 다시 나타날 때까지의 Tick 수입니다.
    pub respawn_ticks: u32,
    /// 이 배를 가라앉힌 배가 받는 골드입니다. 가까이 있던 적이 나누어 받는 경험치이기도 합니다.
    pub bounty: u32,
    /// 이 배를 가라앉히는 데 도운 배들이 나누어 받는 골드입니다. 도운 배들끼리 이 배에 준 피해의 비율로 나눕니다.
    pub assist_bounty: u32,
    /// 첫 번째 선체의 배의 길이입니다. HP가 큰 선체는 `Tuning::hull_length`만큼 깁니다.
    pub length: f32,
    /// 준 피해를 도움으로 치는 Tick 수입니다. 마지막으로 맞힌 뒤 이만큼 지나면 그 배가 준 피해는 잊습니다.
    pub assist_ticks: u32,
}

/// 선체 한 종류의 수치입니다. 플레이어는 상점에서 선체를 바꿉니다.
#[derive(Clone, Debug, PartialEq)]
pub struct HullSpec {
    pub name: &'static str,
    pub price: u32,
    pub max_hp: u32,
    /// 1초에 움직이는 거리입니다.
    pub speed: f32,
    /// 이 거리 안의 적이 배의 진영에 보입니다.
    pub vision: f32,
    /// 아이템(무기와 장비)을 달 수 있는 칸의 수입니다. 앞에서부터 이 수만큼의 칸을 씁니다.
    pub mounts: usize,
    /// 이 선체의 배가 배우고 쓸 수 있는 스킬입니다. 클라이언트가 이 순서로 단축키에 놓습니다.
    pub skills: Vec<SkillId>,
    /// 선체가 받는 피해를 줄이는 백분율입니다. 장비와 스킬의 피해 감소와 더해집니다.
    pub armor_percent: u32,
    /// 떠 있는 동안 선체가 1초마다 회복하는 HP입니다.
    pub repair_per_sec: u32,
    /// 교역선인지입니다. 교역선만 교역의 계약을 사고 화물을 싣습니다.
    pub trader: bool,
}

/// 상점 하나가 파는 것입니다. 상점마다 다르고, 배는 가까이에 있는 상점이 파는 것만 삽니다. 파는 일은 어느 상점에서나 합니다.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stock {
    pub weapons: Vec<WeaponId>,
    pub gear: Vec<GearId>,
    pub supplies: Vec<SupplyId>,
    /// 이 상점에서 하는 조합입니다.
    pub recipes: Vec<RecipeId>,
    /// 이 상점에서 바꾸어 주는 선체입니다.
    pub hulls: Vec<HullId>,
    /// 용병을 고용해 주는지입니다.
    pub hire: bool,
    /// 자기 진영의 건물을 수리해 주는지입니다.
    pub repair: bool,
    /// 이 상점에서 고용하는 캡틴입니다.
    pub captains: Vec<CaptainId>,
}

/// 어느 진영의 것도 아닌 항구입니다. 어느 진영의 배나 여기서 상점을 쓰고, 교역의 계약을 화물로 바꿉니다.
#[derive(Clone, Debug, PartialEq)]
pub struct Port {
    pub name: &'static str,
    pub pos: Vec2,
    pub stock: Stock,
}

/// 용병의 고용입니다. 값을 내면 NPC 배 `count`척이 고른 라인의 자기 진영 항구에서 나와서 그 라인을 따라갑니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HireSpec {
    pub price: u32,
    /// `Tuning::creeps`의 행 번호입니다.
    pub creep: usize,
    pub count: u8,
}

/// 고용하는 캡틴 한 사람의 수치입니다. 배 한 척은 캡틴을 한 사람만 태우고, 캡틴 한 사람은 방 전체에서 배 한 척만 탑니다.
/// 캡틴은 칸을 차지하지 않고, 타고 있는 동안 배에 효과를 줍니다. 배가 가라앉거나 선체를 바꾸어도 남습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaptainSpec {
    pub name: &'static str,
    pub price: u32,
    /// 최대 HP를 올립니다.
    pub max_hp: u32,
    /// 속도를 백분율만큼 올립니다. 돛 장비와 더해집니다.
    pub speed_percent: u32,
    /// 떠 있는 동안 1초마다 HP를 회복합니다.
    pub repair_per_sec: u32,
    /// 시야 거리를 늘립니다.
    pub vision: f32,
}

/// 건물의 수리 하나입니다. 값을 내면 자기 진영의 서 있는 `kinds`의 건물 가운데 HP의 비율이 가장 낮은 건물의 HP를 `hp`만큼 채웁니다.
/// 한 번 수리하면 그 진영은 `cooldown_ticks` 동안 같은 수리를 다시 하지 못합니다. 파괴된 건물은 수리하지 못합니다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairSpec {
    pub name: &'static str,
    pub kinds: Vec<StructureKind>,
    pub price: u32,
    pub hp: u32,
    pub cooldown_ticks: u32,
}

/// 상점에 관한 수치입니다. 자기 진영의 서 있는 본진과 항구가 상점입니다. 수리는 본진에서만 받습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShopTuning {
    /// 상점에서 이 거리 안에 있는 배가 사고팔 수 있습니다.
    pub range: f32,
    /// 무기를 팔거나 선체를 바꿀 때 돌려받는, 가격에 대한 백분율입니다.
    pub refund_percent: u32,
    /// 자기 진영의 본진 가까이에 떠 있는 배가 1초마다 회복하는, 최대 HP에 대한 백분율입니다.
    pub repair_percent_per_sec: u32,
    /// 소모품 하나를 쓴 배가 다음 소모품을 쓸 때까지 기다리는 Tick 수입니다. 소모품의 종류와 관계없이 함께 기다립니다.
    pub supply_cooldown_ticks: u32,
}

/// 레벨에 관한 수치입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct GrowthTuning {
    /// 2레벨부터 차례로, 그 레벨이 되는 데 필요한 누적 경험치입니다. 배는 레벨마다 스킬 포인트 하나를 받습니다.
    pub level_xp: Vec<u32>,
    /// 적이 가라앉거나 파괴된 자리에서 이 거리 안에 떠 있는 배가 경험치를 나누어 받습니다.
    pub share_range: f32,
}

/// 스킬 한 종류의 수치입니다. 스킬마다 다른 점은 모두 이 구조체의 값입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct SkillSpec {
    pub name: &'static str,
    /// 한 번 쓴 뒤 다시 쓸 수 있을 때까지의 Tick 수입니다.
    pub cooldown_ticks: u32,
    /// 스킬 포인트를 넣을 수 있는 횟수입니다.
    pub max_rank: u8,
    pub effect: SkillEffect,
}

/// 스킬이 하는 일입니다. 수치는 스킬의 단계(넣은 스킬 포인트의 수)에 비례합니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkillEffect {
    /// 자기 배의 HP를 최대 HP까지 회복합니다.
    Repair { hp_per_rank: u32 },
    /// `radius` 안의 모든 적의 배와 NPC 배에 피해를 줍니다. 건물에는 피해가 없습니다.
    Salvo { damage_per_rank: u32, radius: f32 },
    /// `ticks` 동안 자기 배의 속도를 백분율만큼 올립니다.
    Sprint { percent_per_rank: u32, ticks: u32 },
    /// 자기 배의 모든 무기를 바로 쏠 수 있게 합니다. 단계가 올라도 효과는 같습니다.
    Reload,
    /// `ticks` 동안 자기 배가 받는 피해를 백분율만큼 줄입니다.
    Brace { percent_per_rank: u32, ticks: u32 },
    /// 자기 배와 `radius` 안의 같은 진영의 배의 HP를 최대 HP까지 회복합니다.
    Rally { hp_per_rank: u32, radius: f32 },
    /// 자기 배가 적의 배와 NPC 배에게 보이지 않게 됩니다. 적의 건물에게는 보입니다.
    /// 무기를 쏘거나 다른 스킬을 쓰면 끝납니다.
    Cloak { ticks_per_rank: u32 },
    /// `ticks` 동안 `radius` 안의 적의 배의 속도를 백분율만큼 줄입니다.
    Snare {
        percent_per_rank: u32,
        radius: f32,
        ticks: u32,
    },
    /// `radius` 안의 적의 배가 단계마다 `ticks_per_rank` 동안 움직이지 못합니다.
    Bind { radius: f32, ticks_per_rank: u32 },
    /// `radius` 안의 모든 적의 배와 NPC 배에 피해를 주고, 준 피해만큼 자기 배의 HP를 회복합니다.
    Drain { damage_per_rank: u32, radius: f32 },
    /// `radius` 안의 모든 적의 배와 NPC 배에 피해를 주고 불을 붙입니다. 불은 `burn_secs` 동안 1초마다 단계마다 `burn_per_rank`의 피해를 줍니다.
    Firestorm {
        damage_per_rank: u32,
        radius: f32,
        burn_per_rank: u32,
        burn_secs: u32,
    },
    /// `radius` 안의 가장 가까운 적 하나(배, NPC 배, 건물)에 피해를 줍니다.
    Strike { damage_per_rank: u32, radius: f32 },
    /// `radius` 안의 모든 적(건물 포함)에 피해를 주고, 자기 배는 가라앉습니다.
    Scuttle { damage_per_rank: u32, radius: f32 },
    /// `ticks` 동안 자기 배와 `radius` 안의 같은 진영의 배의 속도를 백분율만큼 올립니다.
    Tailwind {
        percent_per_rank: u32,
        radius: f32,
        ticks: u32,
    },
    /// `ticks` 동안 자기 배와 `radius` 안의 같은 진영의 배가 받는 피해를 백분율만큼 줄입니다.
    Fortify {
        percent_per_rank: u32,
        radius: f32,
        ticks: u32,
    },
    /// 자기 배의 옆에 같은 진영의 NPC 배(`Tuning::creeps`의 `creep` 행)를 단계마다 `count_per_rank` 척씩 내보냅니다.
    /// NPC 배는 가장 가까운 라인을 따라 적의 본진으로 갑니다.
    Summon { creep: usize, count_per_rank: u8 },
    /// 자기 배가 가고 있는 길을 따라 단계마다 `distance_per_rank`만큼 바로 옮겨 갑니다. 목적지를 넘지 않습니다.
    Dash { distance_per_rank: f32 },
    /// `radius` 안의 적의 배가 단계마다 `ticks_per_rank` 동안 스킬을 쓰지 못합니다.
    Silence { radius: f32, ticks_per_rank: u32 },
    /// `ticks` 동안 자기 배가 받는 피해를 단계마다 `amount_per_rank`까지 대신 받습니다.
    Shield { amount_per_rank: u32, ticks: u32 },
}

/// 장비 한 종류의 수치입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct GearSpec {
    pub name: &'static str,
    pub price: u32,
    /// 이 장비가 주는 효과입니다. 장비 하나가 여러 효과를 줄 수 있습니다.
    pub effects: Vec<GearEffect>,
}

impl GearSpec {
    /// 속도를 올리는 돛인지입니다.
    pub fn is_sail(&self) -> bool {
        let sail = |effect: &GearEffect| matches!(effect, GearEffect::Sails { .. });
        self.effects.iter().any(sail)
    }
}

/// 장비가 달려 있는 동안 배에 주는 효과입니다. 돛을 뺀 효과는 장비를 여러 개 달면 더해집니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GearEffect {
    /// 최대 HP를 올립니다.
    Planking { max_hp: u32 },
    /// 속도를 백분율만큼 올립니다. 돛을 여러 개 달면 가장 큰 값 하나만 적용됩니다.
    Sails { speed_percent: u32 },
    /// 속도를 백분율만큼 내립니다.
    Drag { slow_percent: u32 },
    /// 떠 있는 동안 1초마다 HP를 회복합니다.
    Crew { repair_per_sec: u32 },
    /// 받는 피해를 백분율만큼 줄입니다. 스킬의 피해 감소와 더해지고, 합은 `ARMOR_CAP_PERCENT`를 넘지 않습니다.
    Plating { armor_percent: u32 },
}

/// 받는 피해를 줄이는 효과를 모두 더한 값의 상한(백분율)입니다.
pub const ARMOR_CAP_PERCENT: u32 = 80;

/// 무기의 조합 하나입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    /// 재료 무기입니다. 같은 무기가 두 번 있으면 그 무기를 두 개 달고 있어야 합니다.
    pub parts: Vec<WeaponId>,
    pub result: WeaponId,
    /// 조합할 때 내는 골드입니다.
    pub price: u32,
}

/// 소모품 한 종류의 수치입니다. 소모품은 칸 하나를 차지하고, 한 번 쓰면 사라집니다.
#[derive(Clone, Debug, PartialEq)]
pub struct SupplySpec {
    pub name: &'static str,
    pub price: u32,
    pub effect: SupplyEffect,
}

/// 소모품을 쓸 때 일어나는 일입니다. 속도와 피해 감소의 효과는 같은 종류의 스킬 효과를 대신합니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SupplyEffect {
    /// HP를 최대 HP까지 회복합니다.
    Repair { hp: u32 },
    /// `ticks` 동안 속도를 백분율만큼 올립니다.
    Sprint { percent: u32, ticks: u32 },
    /// `ticks` 동안 받는 피해를 백분율만큼 줄입니다.
    Brace { percent: u32, ticks: u32 },
    /// `radius` 안의 은신하지 않은 가장 가까운 적의 배가 `ticks` 동안 움직이지 못합니다. 그런 배가 없으면 쓰지 못합니다.
    Net { radius: f32, ticks: u32 },
    /// `ticks` 동안 은신합니다. 무기를 쏘거나 스킬을 쓰면 끝납니다.
    Smoke { ticks: u32 },
    /// `ticks` 동안 `radius` 안의 은신한 배를 봅니다.
    Spyglass { radius: f32, ticks: u32 },
}

/// 교역 하나입니다. 본진에서 계약을 사고, 교역항에서 화물을 싣고, 본진에 돌아오면 보상을 받습니다.
/// 계약과 화물은 칸 하나를 차지하고, 배가 가라앉으면 사라집니다.
#[derive(Clone, Debug, PartialEq)]
pub struct TradeSpec {
    pub name: &'static str,
    /// 계약의 값입니다.
    pub price: u32,
    /// 화물을 본진에 가져오면 받는 골드입니다. 계약의 값보다 큽니다.
    pub reward: u32,
    /// 화물을 싣는 교역항입니다. `MapSpec::ports`의 자리이고, 순서는 `Team::index`입니다.
    /// 진영마다 다른 교역항을 적으면 두 진영이 본진에서 같은 거리를 갑니다.
    pub ports: [usize; 2],
    /// 임무이면 그 수치입니다. 임무는 교역선이 아닌 선체도 받습니다.
    pub mission: Option<Mission>,
}

/// 교역 임무의 수치입니다. 임무의 계약은 어느 선체나 사고, 화물을 본진에 가져오면 골드와 함께 경험치를 받습니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mission {
    /// 화물을 본진에 가져온 배가 받는 경험치입니다.
    pub xp: u32,
    /// 임무의 계약을 산 배가 다음 임무의 계약을 살 수 있을 때까지의 Tick 수입니다.
    pub cooldown_ticks: u32,
    /// 화물을 본진에 가져오면 본진에서 나와 자기 진영을 돕는 NPC 배의 종류(`Tuning::creeps`의 행 번호)와 수입니다.
    pub reinforcement: Option<(usize, u32)>,
}

/// 무기 한 종류의 수치입니다. 무기마다 다른 점은 모두 이 구조체의 값입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponSpec {
    pub name: &'static str,
    /// 포탄 하나가 주는 피해입니다.
    pub damage: u32,
    /// 이 거리 안에 있고 진영에 보이는 적을 쏩니다.
    pub range: f32,
    /// 한 번 쏜 뒤 다시 쏠 수 있을 때까지의 Tick 수입니다.
    pub cooldown_ticks: u32,
    /// 포탄이 1초에 날아가는 거리입니다. 피해는 포탄이 표적까지 날아가는 시간이 지난 뒤에 들어갑니다.
    pub shot_speed: f32,
    pub hits: Hits,
    /// 포탄이 날아가서 피해를 주는 방식입니다.
    pub shot: Shot,
    /// 무기의 값입니다. 상점에서 사는 가격이고, 팔 때 이 값의 일부를 돌려받습니다. 건물과 NPC 배의 포에서는 쓰지 않습니다.
    pub price: u32,
    /// 상점에서 바로 살 수 있는지입니다. 조합으로만 얻는 무기는 거짓입니다.
    pub buyable: bool,
}

/// 포탄이 날아가서 피해를 주는 방식입니다. 범위 안의 적 가운데 무기가 쏠 수 있는 종류(`Hits`)만 피해를 받습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shot {
    /// 표적을 따라가서 그 표적만 맞힙니다.
    Shell,
    /// 표적을 따라가서, 닿을 때 표적과 그 둘레 `radius` 안의 적을 모두 맞힙니다.
    Scatter { radius: f32 },
    /// 쏠 때 표적이 있던 자리로 날아가서, 닿을 때 그 자리의 둘레 `radius` 안의 적을 모두 맞힙니다. 그 자리를 벗어난 표적은 맞지 않습니다.
    Bomb { radius: f32 },
    /// 표적을 따라가서 맞히고, 그 뒤 `secs`초 동안 1초마다 `damage_per_sec`의 피해를 더 줍니다.
    Fire { damage_per_sec: u32, secs: u32 },
    /// 표적을 따라가서 맞히고, 맞은 배의 속도를 `ticks` 동안 백분율만큼 줄입니다.
    Snare { percent: u32, ticks: u32 },
    /// 표적을 따라가서 맞히고, 건물에는 피해의 `structure_percent` 백분율을 줍니다.
    Breach { structure_percent: u32 },
    /// 표적을 따라가서 맞히고, 맞은 자리에서 `reach` 안의 가장 가까운 다른 적으로 `jumps`번까지 튕겨서 같은 피해를 줍니다.
    /// 한 번 맞은 적에게는 다시 튕기지 않습니다.
    Skip { jumps: u8, reach: f32 },
    /// 표적을 따라가서 맞힙니다. 이 무기를 단 배는 `radius` 안의 은신한 배를 봅니다.
    Lookout { radius: f32 },
    /// 표적을 따라가서 맞히고, 쏜 배의 HP를 피해의 `percent` 백분율만큼 채웁니다.
    Leech { percent: u32 },
}

/// 무기가 쏠 수 있는 표적의 종류입니다. 배에는 플레이어의 배와 NPC 배가 모두 들어갑니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hits {
    /// 플레이어의 배만 쏩니다.
    CaptainsOnly,
    ShipsOnly,
    ShipsAndStructures,
}

/// 건물 종류별 수치입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureTable {
    pub tower: StructureSpec,
    pub rapid_tower: StructureSpec,
    pub great_tower: StructureSpec,
    pub fortress: StructureSpec,
    pub harbor: StructureSpec,
    pub base: StructureSpec,
}

impl StructureTable {
    pub fn of(&self, kind: StructureKind) -> &StructureSpec {
        match kind {
            StructureKind::Tower => &self.tower,
            StructureKind::RapidTower => &self.rapid_tower,
            StructureKind::GreatTower => &self.great_tower,
            StructureKind::Fortress => &self.fortress,
            StructureKind::Harbor => &self.harbor,
            StructureKind::Base => &self.base,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructureSpec {
    pub max_hp: u32,
    /// 이 거리 안의 적이 건물의 진영에 보입니다.
    pub vision: f32,
    /// 건물의 포입니다. 배의 무기와 같은 규칙으로 쏩니다. 없으면 쏘지 않습니다.
    pub weapon: Option<WeaponSpec>,
    /// 이 건물을 파괴한 배가 받는 골드입니다.
    pub bounty: u32,
}

/// NPC 배 한 종류의 수치입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct CreepSpec {
    pub name: &'static str,
    pub max_hp: u32,
    /// 1초에 움직이는 거리입니다.
    pub speed: f32,
    pub vision: f32,
    pub weapon: WeaponSpec,
    /// 이 NPC 배를 가라앉힌 배가 받는 골드입니다.
    pub bounty: u32,
    /// 가라앉힌 배의 진영의 모든 배가 따로 받는 골드입니다.
    pub team_bounty: u32,
}

/// 항구가 NPC 배를 되풀이해서 내보내는 일정 하나입니다.
/// `first_tick`에 첫 무리가 나오고, 그 뒤 `period_ticks`마다 다음 무리가 나옵니다. 무리 안의 배는 `gap_ticks` 간격으로 한 척씩 나옵니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wave {
    /// `Tuning::creeps`의 행 번호입니다.
    pub creep: usize,
    /// 무리 하나의 배의 수입니다.
    pub count: u32,
    pub first_tick: u64,
    pub period_ticks: u32,
    pub gap_ticks: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EconomyTuning {
    /// 모든 배가 1초마다 받는 골드입니다.
    pub income_per_sec: u32,
}

/// 맵의 크기와 처음부터 놓여 있는 것입니다. 맵은 (0, 0)에서 (`width`, `height`)까지입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct MapSpec {
    pub width: f32,
    pub height: f32,
    /// 진영마다 배가 처음 놓이는 자리입니다. 순서는 `Team::index`입니다.
    pub spawns: [Vec2; 2],
    /// 라인마다 NPC 배가 지나가는 지점입니다. `Team::RED` 쪽에서 `Team::BLUE` 쪽으로 가는 순서이고, `Team::BLUE`의 NPC 배는 거꾸로 갑니다.
    pub lanes: Vec<Vec<Vec2>>,
    pub structures: Vec<StructureSite>,
    /// 배가 지나가지 못하는 섬입니다.
    pub islands: Vec<Island>,
    /// 어느 진영의 것도 아닌 항구입니다. 교역은 이 가운데 하나를 목적지로 삼습니다.
    pub ports: Vec<Port>,
    /// 중립 몬스터와 진영의 수호함이 지키는 자리입니다.
    pub camps: Vec<Camp>,
}

/// NPC 배 하나가 지키는 자리입니다. 중립 몬스터의 자리이거나 진영의 수호함의 자리입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camp {
    /// 자리를 지키는 NPC 배의 진영입니다. 중립 몬스터는 `Team::WILD`입니다.
    pub team: Team,
    pub pos: Vec2,
    /// `Tuning::creeps`의 행 번호입니다.
    pub creep: usize,
    /// 자리를 지키던 NPC 배가 가라앉은 뒤 다시 나올 때까지의 Tick 수입니다.
    pub respawn_ticks: u32,
}

/// 원 모양의 섬입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Island {
    pub center: Vec2,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructureSite {
    pub kind: StructureKind,
    pub team: Team,
    pub pos: Vec2,
    /// 항구가 맡은 라인의 번호입니다. 항구에만 있습니다.
    pub lane: Option<usize>,
}

impl Tuning {
    pub fn hull(&self, id: HullId) -> &HullSpec {
        &self.hulls[usize::from(id.0)]
    }

    /// 이 선체의 배의 길이입니다. 첫 번째 선체의 길이에, 최대 HP의 비율의 세제곱근을 곱합니다.
    /// 화면이 배를 이 길이로 그리고, 배는 건물에서 이 길이의 절반만큼 떨어져서 섭니다.
    pub fn hull_length(&self, id: HullId) -> f32 {
        let ratio = self.hull(id).max_hp as f32 / self.hulls[0].max_hp.max(1) as f32;
        self.ship.length * ratio.cbrt()
    }

    /// 소모품 표에 있는 번호이면 그 소모품입니다.
    pub fn supply_of(&self, id: SupplyId) -> Option<&SupplySpec> {
        self.supplies.get(usize::from(id.0))
    }

    /// 교역 표에 있는 번호이면 그 교역입니다.
    /// 캡틴 표에 있는 번호이면 그 캡틴입니다.
    pub fn captain_of(&self, id: CaptainId) -> Option<&CaptainSpec> {
        self.captains.get(usize::from(id.0))
    }

    pub fn trade_of(&self, id: TradeId) -> Option<&TradeSpec> {
        self.trades.get(usize::from(id.0))
    }

    /// 장비 표에 있는 번호이면 그 장비입니다.
    pub fn gear_of(&self, id: GearId) -> Option<&GearSpec> {
        self.gear.get(usize::from(id.0))
    }
}

impl MapSpec {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= 0.0 && p.x <= self.width && p.y >= 0.0 && p.y <= self.height
    }

    /// 맵 안에서 `p`와 가장 가까운 점입니다.
    pub fn clamp(&self, p: Vec2) -> Vec2 {
        Vec2::new(p.x.clamp(0.0, self.width), p.y.clamp(0.0, self.height))
    }

    /// `team`의 본진이 놓이는 자리입니다. 본진이 없는 맵이면 없습니다.
    pub fn base_of(&self, team: Team) -> Option<Vec2> {
        let is_base = |site: &&StructureSite| site.kind == StructureKind::Base && site.team == team;
        self.structures.iter().find(is_base).map(|site| site.pos)
    }

    /// `team`의 NPC 배가 `lane`에서 `leg`번째로 향하는 지점입니다. 라인의 지점을 모두 지나면 적의 본진으로 향하고, 그 뒤에는 없습니다.
    pub fn path_point(&self, team: Team, lane: usize, leg: usize) -> Option<Vec2> {
        let points = self.lanes.get(lane)?;
        if leg == points.len() {
            return self.base_of(team.enemy());
        }
        let index = if team == Team::RED {
            leg
        } else {
            points.len().checked_sub(leg + 1)?
        };
        points.get(index).copied()
    }
}

impl WeaponSpec {
    fn validate(&self) -> Result<(), String> {
        let name = self.name;
        if self.damage == 0 {
            return Err(format!("weapon {name}: damage must be at least 1"));
        }
        if self.cooldown_ticks == 0 {
            return Err(format!("weapon {name}: cooldown_ticks must be at least 1"));
        }
        if !is_positive(self.range) {
            return Err(format!("weapon {name}: range must be positive"));
        }
        if !is_positive(self.shot_speed) {
            return Err(format!("weapon {name}: shot_speed must be positive"));
        }
        let shot_fits = match self.shot {
            Shot::Shell => true,
            Shot::Scatter { radius } | Shot::Bomb { radius } => is_positive(radius),
            Shot::Fire { secs, .. } => secs > 0,
            Shot::Snare { percent, ticks } => ticks > 0 && (1..100).contains(&percent),
            Shot::Breach { structure_percent } => structure_percent > 100,
            Shot::Skip { jumps, reach } => {
                (1..=crate::weapon::MAX_JUMPS).contains(&usize::from(jumps)) && is_positive(reach)
            }
            Shot::Lookout { radius } => is_positive(radius),
            Shot::Leech { percent } => (1..=100).contains(&percent),
        };
        if !shot_fits {
            return Err(format!(
                "weapon {name}: a blast and a lookout need a positive radius, a fire and a snare must last, a snare takes less than 100 percent, a breach more than 100 percent, a leech 1 to 100 percent, and a skip jumps 1 to {} times over a positive reach",
                crate::weapon::MAX_JUMPS
            ));
        }
        Ok(())
    }
}

fn is_positive(value: f32) -> bool {
    value.is_finite() && value > 0.0
}

impl Tuning {
    /// 규칙이 전제하는 조건을 수치가 지키는지 확인합니다. `Sim::new`에는 이 검사를 통과한 수치만 넘깁니다.
    pub fn validate(&self) -> Result<(), String> {
        if self.tick_hz == 0 {
            return Err("tick_hz must be at least 1".to_string());
        }
        if self.team_size == 0 {
            return Err("team_size must be at least 1".to_string());
        }
        let Some(starter) = self.hulls.first() else {
            return Err("the hull table needs at least one hull".to_string());
        };
        for hull in &self.hulls {
            if !is_positive(hull.speed) {
                return Err(format!("hull {}: speed must be positive", hull.name));
            }
            if hull.armor_percent > ARMOR_CAP_PERCENT {
                return Err(format!(
                    "hull {}: armor takes at most {ARMOR_CAP_PERCENT} percent",
                    hull.name
                ));
            }
            if hull.mounts == 0 || hull.mounts > MOUNTS {
                return Err(format!("hull {}: mounts must be 1 to {MOUNTS}", hull.name));
            }
            let known = |skill: &SkillId| usize::from(skill.0) < self.skills.len();
            let repeated = |(nth, skill): (usize, &SkillId)| hull.skills[..nth].contains(skill);
            if !hull.skills.iter().all(known) || hull.skills.iter().enumerate().any(repeated) {
                return Err(format!(
                    "hull {}: skills must be distinct rows of the skill table",
                    hull.name
                ));
            }
        }
        let known = |weapon: &WeaponId| usize::from(weapon.0) < self.weapons.len();
        for recipe in &self.recipes {
            if recipe.parts.len() < 2 || !recipe.parts.iter().all(known) || !known(&recipe.result) {
                return Err(
                    "a recipe needs two or more parts, and its parts and result must be weapons of the table"
                        .to_string(),
                );
            }
        }
        for supply in &self.supplies {
            let fits = match supply.effect {
                SupplyEffect::Brace { percent, .. } => percent <= 100,
                SupplyEffect::Net { radius, ticks } | SupplyEffect::Spyglass { radius, ticks } => {
                    is_positive(radius) && ticks > 0
                }
                SupplyEffect::Smoke { ticks } => ticks > 0,
                SupplyEffect::Repair { .. } | SupplyEffect::Sprint { .. } => true,
            };
            if !fits {
                return Err(format!(
                    "supply {}: a brace takes at most 100 percent, and a net, smoke and a spyglass have a positive radius and last",
                    supply.name
                ));
            }
        }
        if self.hire.creep >= self.creeps.len() || self.hire.count == 0 || self.hire.price == 0 {
            return Err(
                "a hire names a creep of the table, has a price and brings at least one creep"
                    .to_string(),
            );
        }
        let stocks = self.map.ports.iter().map(|port| &port.stock);
        for stock in stocks.chain([&self.home_stock]) {
            let sold = |id: &WeaponId| {
                self.weapons
                    .get(usize::from(id.0))
                    .is_some_and(|w| w.buyable)
            };
            let known = stock.weapons.iter().all(sold)
                && stock.gear.iter().all(|id| self.gear_of(*id).is_some())
                && stock
                    .captains
                    .iter()
                    .all(|id| self.captain_of(*id).is_some())
                && stock
                    .supplies
                    .iter()
                    .all(|id| self.supply_of(*id).is_some())
                && stock
                    .recipes
                    .iter()
                    .all(|id| usize::from(id.0) < self.recipes.len())
                && stock
                    .hulls
                    .iter()
                    .all(|id| usize::from(id.0) < self.hulls.len());
            if !known {
                return Err(
                    "a shop sells buyable weapons, gear, supplies, recipes and hulls of the tables"
                        .to_string(),
                );
            }
        }
        // 처음의 선체가 아닌 선체는 어느 상점에서든 바꿀 수 있어야 합니다.
        let stocks = || {
            self.map
                .ports
                .iter()
                .map(|port| &port.stock)
                .chain([&self.home_stock])
        };
        let unsold = (1..self.hulls.len())
            .find(|index| !stocks().any(|stock| stock.hulls.contains(&HullId(*index as u16))));
        if let Some(index) = unsold {
            return Err(format!("hull {}: no shop sells it", self.hulls[index].name));
        }
        for trade in &self.trades {
            let on_map = trade.ports.iter().all(|port| *port < self.map.ports.len());
            if !on_map || trade.reward <= trade.price {
                return Err(format!(
                    "trade {}: it names a port of the map and pays more than its price",
                    trade.name
                ));
            }
            let reinforcement = trade.mission.and_then(|mission| mission.reinforcement);
            if reinforcement.is_some_and(|(creep, count)| creep >= self.creeps.len() || count == 0)
            {
                return Err(format!(
                    "trade {}: the reinforcement is at least one creep of the creep table",
                    trade.name
                ));
            }
        }
        for gear in &self.gear {
            let heavy = |effect: &GearEffect| match *effect {
                GearEffect::Plating { armor_percent } => armor_percent > ARMOR_CAP_PERCENT,
                GearEffect::Drag { slow_percent } => slow_percent >= 100,
                _ => false,
            };
            if gear.effects.is_empty() || gear.effects.iter().any(heavy) {
                return Err(format!(
                    "gear {}: an effect, plating of at most {ARMOR_CAP_PERCENT} percent and drag below 100 percent",
                    gear.name
                ));
            }
        }
        let percents = [self.shop.refund_percent, self.shop.repair_percent_per_sec];
        if !is_positive(self.shop.range) || percents.iter().any(|percent| *percent > 100) {
            return Err(
                "the shop needs a positive range, and a refund and a repair of at most 100 percent"
                    .to_string(),
            );
        }
        if !is_positive(self.growth.share_range) {
            return Err("the experience share range must be positive".to_string());
        }
        if !self.growth.level_xp.is_sorted_by(|a, b| a < b) {
            return Err("level_xp must increase with every level".to_string());
        }
        for skill in &self.skills {
            let effect_fits = match skill.effect {
                SkillEffect::Salvo { radius, .. }
                | SkillEffect::Rally { radius, .. }
                | SkillEffect::Drain { radius, .. }
                | SkillEffect::Firestorm { radius, .. }
                | SkillEffect::Strike { radius, .. }
                | SkillEffect::Scuttle { radius, .. }
                | SkillEffect::Tailwind { radius, .. } => is_positive(radius),
                SkillEffect::Bind {
                    radius,
                    ticks_per_rank,
                }
                | SkillEffect::Silence {
                    radius,
                    ticks_per_rank,
                } => is_positive(radius) && ticks_per_rank > 0,
                SkillEffect::Dash { distance_per_rank } => is_positive(distance_per_rank),
                SkillEffect::Shield {
                    amount_per_rank,
                    ticks,
                } => amount_per_rank > 0 && ticks > 0,
                SkillEffect::Fortify {
                    percent_per_rank,
                    radius,
                    ..
                } => is_positive(radius) && percent_per_rank * u32::from(skill.max_rank) <= 100,
                SkillEffect::Summon {
                    creep,
                    count_per_rank,
                } => creep < self.creeps.len() && count_per_rank > 0,
                // 가장 높은 단계에서도 배가 서지 않아야 합니다.
                SkillEffect::Snare {
                    percent_per_rank,
                    radius,
                    ..
                } => is_positive(radius) && percent_per_rank * u32::from(skill.max_rank) < 100,
                // 가장 높은 단계에서도 피해가 음수가 되지 않아야 합니다.
                SkillEffect::Brace {
                    percent_per_rank, ..
                } => percent_per_rank * u32::from(skill.max_rank) <= 100,
                SkillEffect::Cloak { ticks_per_rank } => ticks_per_rank > 0,
                SkillEffect::Repair { .. } | SkillEffect::Sprint { .. } | SkillEffect::Reload => {
                    true
                }
            };
            if skill.cooldown_ticks == 0 || skill.max_rank == 0 || !effect_fits {
                return Err(format!(
                    "skill {}: cooldown_ticks, max_rank, radius and distance must be positive, a cloak, a bind, a silence and a shield must last, a brace takes at most 100 percent, a snare less than 100 percent, and a summon names a creep of the table",
                    skill.name
                ));
            }
        }
        let kinds = StructureKind::ALL;
        let structures = kinds.map(|kind| self.structures.of(kind));
        let mut max_hps: Vec<u32> = self.hulls.iter().map(|hull| hull.max_hp).collect();
        let mut visions: Vec<f32> = self.hulls.iter().map(|hull| hull.vision).collect();
        let mut weapons: Vec<&WeaponSpec> = self.weapons.iter().collect();
        for spec in structures {
            max_hps.push(spec.max_hp);
            visions.push(spec.vision);
            weapons.extend(&spec.weapon);
        }
        for creep in &self.creeps {
            max_hps.push(creep.max_hp);
            visions.push(creep.vision);
            weapons.push(&creep.weapon);
            if !is_positive(creep.speed) {
                return Err(format!("creep {}: speed must be positive", creep.name));
            }
        }
        if max_hps.contains(&0) {
            return Err("max_hp must be at least 1".to_string());
        }
        if !visions.into_iter().all(is_positive) {
            return Err("vision must be positive".to_string());
        }
        for weapon in weapons {
            weapon.validate()?;
        }
        if self.ship.start_weapons.len() > starter.mounts {
            return Err(format!(
                "the starting hull carries at most {} weapons",
                starter.mounts
            ));
        }
        for id in &self.ship.start_weapons {
            if usize::from(id.0) >= self.weapons.len() {
                return Err(format!("start weapon {} is not in the weapon table", id.0));
            }
        }
        for repair in &self.repairs {
            if repair.kinds.is_empty() || repair.hp == 0 || repair.cooldown_ticks == 0 {
                return Err(format!(
                    "repair {}: a kind of structure, hp and cooldown_ticks of at least 1",
                    repair.name
                ));
            }
        }
        for camp in &self.map.camps {
            if camp.creep >= self.creeps.len() {
                return Err(format!(
                    "camp creep {} is not in the creep table",
                    camp.creep
                ));
            }
            if camp.respawn_ticks == 0 {
                return Err("camp respawn_ticks must be at least 1".to_string());
            }
        }
        for wave in &self.waves {
            if wave.creep >= self.creeps.len() {
                return Err(format!(
                    "wave creep {} is not in the creep table",
                    wave.creep
                ));
            }
            if wave.count == 0 || wave.period_ticks == 0 {
                return Err(
                    "a wave needs at least one creep and a period of at least one tick".to_string(),
                );
            }
        }
        self.map.validate()
    }
}

impl MapSpec {
    fn validate(&self) -> Result<(), String> {
        if !is_positive(self.width) || !is_positive(self.height) {
            return Err("the map must have a positive size".to_string());
        }
        let sites = self.structures.iter().map(|site| site.pos);
        let lane_points = self.lanes.iter().flatten().copied();
        if !sites
            .chain(self.spawns)
            .chain(lane_points)
            .chain(self.ports.iter().map(|port| port.pos))
            .chain(self.camps.iter().map(|camp| camp.pos))
            .all(|p| self.contains(p))
        {
            return Err(
                "spawns, lanes, structures, ports and camps must be inside the map".to_string(),
            );
        }
        if self.lanes.iter().any(|lane| lane.len() < 2) {
            return Err("a lane needs at least two points".to_string());
        }
        for team in Team::ALL {
            let is_base =
                |site: &&StructureSite| site.kind == StructureKind::Base && site.team == team;
            if self.structures.iter().filter(is_base).count() > 1 {
                return Err("a team has at most one base".to_string());
            }
        }
        for site in &self.structures {
            let lane_fits = match (site.kind, site.lane) {
                (StructureKind::Harbor, Some(lane)) => lane < self.lanes.len(),
                (StructureKind::Harbor, None) => false,
                (_, lane) => lane.is_none(),
            };
            if !lane_fits {
                return Err(
                    "a harbor names one of the lanes, and other structures name none".to_string(),
                );
            }
        }
        for (index, island) in self.islands.iter().enumerate() {
            let (center, reach) = (island.center, island.radius + nav::CHANNEL);
            let inside = center.x >= reach
                && center.x <= self.width - reach
                && center.y >= reach
                && center.y <= self.height - reach;
            if !is_positive(island.radius) || !inside {
                return Err(
                    "an island has a positive radius and leaves a channel to the map edge"
                        .to_string(),
                );
            }
            let apart = |other: &Island| center.distance(other.center) >= reach + other.radius;
            if !self.islands[..index].iter().all(apart) {
                return Err("islands must leave a channel between them".to_string());
            }
        }
        let sites = self.structures.iter().map(|site| site.pos);
        let ports = self.ports.iter().map(|port| port.pos);
        let camps = self.camps.iter().map(|camp| camp.pos);
        if !sites
            .chain(self.spawns)
            .chain(ports)
            .chain(camps)
            .all(|p| nav::is_open(self, p))
        {
            return Err("spawns, structures, ports and camps must be off the islands".to_string());
        }
        // NPC 배는 길을 찾지 않으므로, 항구에서 적의 본진까지 가는 길의 모든 구간이 섬을 지나지 않아야 합니다.
        for site in &self.structures {
            let Some(lane) = site.lane else { continue };
            let mut from = site.pos;
            let points = (0..).map_while(|leg| self.path_point(site.team, lane, leg));
            for point in points {
                if !nav::clear(self, from, point) {
                    return Err("a lane must not cross an island".to_string());
                }
                from = point;
            }
        }
        Ok(())
    }
}

impl Default for Tuning {
    /// 96 x 100 맵입니다. 두 진영의 본진이 동서 끝에 있고, 가운데의 구역에 북쪽과 가운데와 남쪽의 라인이 하나씩 있습니다.
    /// 라인마다 진영별로 항구 하나와 타워 셋이 있고, 본진의 곁에 타워가 둘 있습니다. 라인과 라인 사이에 섬이 셋씩 있고, 바깥쪽 라인의 바깥 한가운데에 섬과 상점이 하나씩 있습니다.
    /// 라인의 구역의 북쪽과 남쪽에는 섬의 줄로 나뉜 교역 구역이 있고, 구역마다 교역항이 셋 있습니다.
    fn default() -> Tuning {
        let gun = |name, damage, range, cooldown_ticks, shot_speed, hits| WeaponSpec {
            name,
            damage,
            range,
            cooldown_ticks,
            shot_speed,
            hits,
            shot: Shot::Shell,
            price: 0,
            buyable: false,
        };
        let with = |shot, weapon: WeaponSpec| WeaponSpec { shot, ..weapon };
        // 상점에서 파는 무기와, 조합으로만 얻는 무기입니다. 조합한 무기의 값은 재료의 값과 조합 값의 합입니다.
        let sold = |price, weapon: WeaponSpec| WeaponSpec {
            price,
            buyable: true,
            ..weapon
        };
        let made = |price, weapon: WeaponSpec| WeaponSpec { price, ..weapon };
        let recipe = |parts: [u16; 2], result, price| Recipe {
            parts: parts.map(WeaponId).to_vec(),
            result: WeaponId(result),
            price,
        };
        let supply = |name, price, effect| SupplySpec {
            name,
            price,
            effect,
        };
        let trade = |name, price, reward, ports| TradeSpec {
            name,
            price,
            reward,
            ports,
            mission: None,
        };
        let mission = |xp, cooldown_ticks, reinforcement, trade: TradeSpec| TradeSpec {
            mission: Some(Mission {
                xp,
                cooldown_ticks,
                reinforcement,
            }),
            ..trade
        };
        let captain = |name, price, max_hp, speed_percent, repair_per_sec, vision| CaptainSpec {
            name,
            price,
            max_hp,
            speed_percent,
            repair_per_sec,
            vision,
        };
        let planking = |max_hp| GearEffect::Planking { max_hp };
        let plating = |armor_percent| GearEffect::Plating { armor_percent };
        let drag = |slow_percent| GearEffect::Drag { slow_percent };
        let sails = |speed_percent| GearEffect::Sails { speed_percent };
        let crew = |repair_per_sec| GearEffect::Crew { repair_per_sec };
        let gear = |name, price, effects: &[GearEffect]| GearSpec {
            name,
            price,
            effects: effects.to_vec(),
        };
        // 모든 선체가 0번과 1번 스킬을 쓰고, 선체마다 고유한 스킬이 있습니다.
        let hull = |name, price, max_hp, speed, mounts, skills: &[u16]| HullSpec {
            name,
            price,
            max_hp,
            speed,
            vision: 9.0 + max_hp as f32 / 1500.0,
            mounts,
            skills: skills.iter().map(|skill| SkillId(*skill)).collect(),
            armor_percent: 0,
            repair_per_sec: 0,
            trader: false,
        };
        // 스킬 표의 자리입니다.
        let (patch, grape, sail, broadside, iron, rally, chain, night) = (0, 1, 2, 3, 4, 5, 6, 7);
        // 선체마다 하나씩 가진 고유 스킬입니다.
        let (fire_ship, hooks, boarding, powder_fire, long_tom, fair_wind) = (8, 9, 10, 11, 12, 13);
        let (close_order, escort, ram, careen, thunder, sea_anchor) = (14, 15, 16, 17, 18, 19);
        let (ghost_sail, hellfire, kraken, fleet, salute, keg) = (20, 21, 22, 23, 24, 25);
        let (plunder, bastion, trade_wind) = (26, 27, 28);
        let (dash, smoke, bulkheads) = (29, 30, 31);
        let skill = |name, cooldown_ticks, effect| SkillSpec {
            name,
            cooldown_ticks,
            max_rank: 3,
            effect,
        };
        let trader = |hull: HullSpec| HullSpec {
            trader: true,
            ..hull
        };
        let mended = |repair_per_sec, hull: HullSpec| HullSpec {
            repair_per_sec,
            ..hull
        };
        let armored = |armor_percent, hull: HullSpec| HullSpec {
            armor_percent,
            ..hull
        };
        let both = Hits::ShipsAndStructures;
        let captains = Hits::CaptainsOnly;
        // 라인의 남북 자리입니다. 북쪽, 가운데, 남쪽의 순서입니다.
        let lanes = [70.0, 50.0, 30.0];
        let mut structures = Vec::new();
        // 라인마다 항구의 앞에 타워가 셋 있습니다. 항구에 가까운 쪽부터 대형 타워, 속사 타워, 타워입니다.
        // 본진의 북쪽과 남쪽에는 요새 타워가 하나씩 있습니다.
        for (team, base_x, guard_x, harbor_x, towers) in [
            (Team::RED, 5.0, 9.0, 14.0, [22.0, 30.0, 38.0]),
            (Team::BLUE, 91.0, 87.0, 82.0, [74.0, 66.0, 58.0]),
        ] {
            let site = |kind, x, y, lane| StructureSite {
                kind,
                team,
                pos: Vec2::new(x, y),
                lane,
            };
            structures.push(site(StructureKind::Base, base_x, 50.0, None));
            for y in [43.0, 57.0] {
                structures.push(site(StructureKind::Fortress, guard_x, y, None));
            }
            for (lane, y) in lanes.into_iter().enumerate() {
                structures.push(site(StructureKind::Harbor, harbor_x, y, Some(lane)));
                let kinds = [
                    StructureKind::GreatTower,
                    StructureKind::RapidTower,
                    StructureKind::Tower,
                ];
                for (kind, tower_x) in kinds.into_iter().zip(towers) {
                    structures.push(site(kind, tower_x, y, None));
                }
            }
        }
        // 본진과 항구는 작은 소모품과 그물을, 돛 장인의 섬은 모든 소모품을 팝니다.
        let supplies = [0, 1, 2, 3, 5].map(SupplyId).to_vec();
        let mut tuning = Tuning {
            tick_hz: 20,
            team_size: 5,
            ship: ShipTuning {
                start_weapons: vec![WeaponId(0)],
                respawn_ticks: 200,
                bounty: 1200,
                // 배 하나의 격침으로 한 진영이 받는 골드는 `bounty`와 `assist_bounty`의 합(1500)을 넘지 않습니다.
                assist_bounty: 300,
                assist_ticks: 200,
                length: 1.95,
            },
            // 값의 순서입니다. 같은 값의 선체는 서로 다른 역할을 하고, 선체마다 고유 스킬이 하나 있습니다.
            // 값의 단계는 1000, 2800, 4500, 6000, 8000, 13000, 16000, 18000, 24000, 30000이고, 그 위에 35000과 44000의 최종 선체가 하나씩 있습니다.
            // 싸우는 배는 1분에 약 1400골드를 벌고, 한 판은 30분쯤 걸립니다.
            // 같은 값의 전투용 선체는 칸의 수가 같습니다. 칸이 하나 적은 선체는 봇끼리의 대전에서 양쪽 자리 모두 졌습니다.
            hulls: vec![
                hull("Sloop", 0, 400, 4.0, 3, &[patch, grape, sail]),
                trader(hull("Lugger", 500, 220, 4.6, 4, &[sail])),
                hull("Cutter", 1000, 450, 4.8, 3, &[sail, night, dash]),
                hull("Ketch", 1000, 440, 3.7, 3, &[patch, grape]),
                hull("Fire Sloop", 1000, 440, 4.4, 3, &[grape, sail, fire_ship]),
                hull("Smack", 1000, 470, 3.9, 3, &[patch, hooks]),
                hull("Brig", 2800, 650, 3.8, 4, &[patch, grape, sail]),
                hull("Corvette", 2800, 600, 4.6, 4, &[grape, sail, chain, night]),
                mended(
                    2,
                    hull("Schooner", 2800, 540, 4.1, 4, &[patch, rally, sail]),
                ),
                armored(
                    12,
                    hull("Gunboat", 2800, 570, 3.4, 4, &[patch, grape, iron]),
                ),
                hull("Ram Galley", 4500, 800, 4.3, 4, &[patch, grape, ram]),
                hull("Hunter", 4500, 720, 3.8, 4, &[patch, sail, long_tom]),
                hull("Fire Brig", 4500, 700, 4.4, 4, &[sail, iron, keg]),
                hull("Frigate", 6000, 950, 3.6, 5, &[patch, grape, broadside]),
                mended(4, hull("Tender", 6000, 800, 3.7, 5, &[patch, rally, sail])),
                hull("Xebec", 6000, 900, 4.4, 5, &[grape, sail, chain, night]),
                armored(
                    12,
                    hull(
                        "Ironside",
                        6000,
                        900,
                        3.3,
                        5,
                        &[patch, iron, chain, bulkheads],
                    ),
                ),
                trader(hull("Merchantman", 8000, 500, 4.2, 6, &[patch, sail])),
                hull(
                    "Weather Ship",
                    8000,
                    1150,
                    3.5,
                    5,
                    &[patch, grape, sea_anchor],
                ),
                hull("Shadow", 8000, 1100, 4.3, 5, &[sail, boarding, ghost_sail]),
                hull(
                    "Netter",
                    8000,
                    1100,
                    3.7,
                    5,
                    &[patch, hooks, fair_wind, smoke],
                ),
                hull("Galleon", 13000, 1500, 3.2, 6, &[patch, grape, iron]),
                armored(
                    15,
                    hull("Bulwark", 13000, 1400, 2.9, 6, &[patch, iron, close_order]),
                ),
                hull(
                    "Bomb Ketch",
                    13000,
                    1350,
                    3.1,
                    6,
                    &[grape, broadside, powder_fire],
                ),
                hull(
                    "Privateer",
                    13000,
                    1420,
                    4.0,
                    6,
                    &[sail, chain, night, boarding],
                ),
                mended(
                    4,
                    hull("Commodore", 13000, 1200, 3.3, 6, &[patch, rally, escort]),
                ),
                trader(hull(
                    "East Indiaman",
                    16000,
                    1100,
                    3.8,
                    6,
                    &[patch, sail, iron],
                )),
                armored(
                    15,
                    hull(
                        "Turtle Ship",
                        16000,
                        1800,
                        3.0,
                        6,
                        &[patch, iron, powder_fire],
                    ),
                ),
                hull(
                    "Thunderer",
                    16000,
                    1700,
                    3.4,
                    6,
                    &[patch, boarding, thunder],
                ),
                hull("Longship", 16000, 1650, 4.2, 6, &[grape, sail, ram]),
                hull(
                    "Man-of-War",
                    18000,
                    2300,
                    3.0,
                    6,
                    &[patch, grape, broadside, iron],
                ),
                hull(
                    "Razee",
                    18000,
                    2000,
                    3.7,
                    6,
                    &[grape, sail, chain, broadside],
                ),
                armored(
                    18,
                    hull("Ironclad", 18000, 2100, 2.6, 6, &[patch, iron, chain]),
                ),
                hull(
                    "Phantom",
                    18000,
                    2000,
                    3.5,
                    6,
                    &[chain, plunder, ghost_sail, dash],
                ),
                mended(
                    6,
                    hull("Guardian", 18000, 2100, 3.1, 6, &[patch, rally, bastion]),
                ),
                hull(
                    "Sovereign",
                    24000,
                    2800,
                    3.2,
                    6,
                    &[patch, iron, sea_anchor, salute],
                ),
                hull("Tempest", 24000, 2500, 3.9, 6, &[sail, plunder, thunder]),
                hull(
                    "Ship of the Line",
                    30000,
                    3400,
                    2.8,
                    6,
                    &[patch, broadside, iron, long_tom],
                ),
                mended(
                    10,
                    hull(
                        "Flagship",
                        30000,
                        3000,
                        2.9,
                        6,
                        &[patch, rally, close_order, fair_wind, bulkheads],
                    ),
                ),
                hull(
                    "Great Corsair",
                    30000,
                    2900,
                    3.6,
                    6,
                    &[grape, sail, hooks, night, smoke],
                ),
                hull("Abyss", 30000, 3000, 3.3, 6, &[iron, plunder, escort]),
                hull(
                    "Corsair King",
                    35000,
                    3600,
                    4.2,
                    6,
                    &[thunder, kraken, trade_wind, ghost_sail],
                ),
                armored(
                    10,
                    mended(
                        12,
                        hull(
                            "Sea Sovereign",
                            44000,
                            4400,
                            3.2,
                            6,
                            &[careen, bastion, hellfire, fleet],
                        ),
                    ),
                ),
            ],
            weapons: vec![
                sold(290, gun("Deck Gun", 20, 5.5, 30, 14.0, both)),
                sold(480, gun("Swivel Gun", 4, 3.5, 3, 18.0, both)),
                sold(1150, gun("Long Nine", 30, 12.0, 25, 12.0, Hits::ShipsOnly)),
                // 카로네이드는 가까운 적에게 산탄을 쏘고, 박격포는 느린 폭탄을 멀리 쏩니다.
                sold(
                    920,
                    with(
                        Shot::Scatter { radius: 1.5 },
                        gun("Carronade", 45, 3.5, 40, 14.0, both),
                    ),
                ),
                sold(
                    1700,
                    with(
                        Shot::Bomb { radius: 2.0 },
                        gun("Mortar", 50, 9.0, 60, 7.0, both),
                    ),
                ),
                made(1400, gun("Twin Deck Guns", 48, 5.5, 30, 14.0, both)),
                made(2250, gun("Chain Gun", 6, 4.0, 2, 18.0, both)),
                made(
                    2800,
                    with(
                        Shot::Scatter { radius: 2.0 },
                        gun("Heavy Carronade", 80, 4.0, 36, 14.0, both),
                    ),
                ),
                made(
                    6100,
                    with(
                        Shot::Bomb { radius: 2.5 },
                        gun("Siege Mortar", 90, 11.0, 55, 8.0, both),
                    ),
                ),
                // 맞은 배에 불이 붙어서 5초 동안 피해를 더 줍니다. 조합의 번호가 바뀌지 않게 표의 끝에 둡니다.
                sold(
                    1400,
                    with(
                        Shot::Fire {
                            damage_per_sec: 6,
                            secs: 5,
                        },
                        gun("Fire Pot", 15, 5.0, 50, 10.0, Hits::ShipsOnly),
                    ),
                ),
                // 섬의 무기 상점이 파는 큰 포와, 멀리 흩어지는 로켓입니다.
                sold(2500, gun("Culverin", 55, 8.0, 34, 13.0, both)),
                sold(
                    1950,
                    with(
                        Shot::Scatter { radius: 1.8 },
                        gun("Rocket Rack", 28, 9.0, 45, 16.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    5400,
                    with(
                        Shot::Fire {
                            damage_per_sec: 14,
                            secs: 6,
                        },
                        gun("Greek Fire", 30, 6.0, 45, 10.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    4700,
                    gun("Long Twelve", 70, 13.0, 25, 12.0, Hits::ShipsOnly),
                ),
                made(6100, gun("Grand Battery", 110, 6.0, 30, 14.0, both)),
                // 본진이 파는 값싼 포, 맞은 배를 느리게 하는 막대탄, 건물을 부수는 돌 포탄, 섬의 무기 상점이 파는 중간 값의 포입니다.
                sold(150, gun("Falconet", 9, 5.0, 20, 16.0, both)),
                sold(
                    1150,
                    with(
                        Shot::Snare {
                            percent: 20,
                            ticks: 40,
                        },
                        gun("Bar Shot", 14, 5.0, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                sold(
                    1400,
                    with(
                        Shot::Breach {
                            structure_percent: 250,
                        },
                        gun("Perrier", 25, 6.0, 40, 12.0, both),
                    ),
                ),
                sold(3400, gun("Saker", 60, 7.5, 30, 14.0, both)),
                // 조합한 무기 둘을 다시 조합하는 무기입니다.
                made(6800, gun("Volley Gun", 11, 4.5, 2, 18.0, both)),
                made(8200, gun("Demi-Cannon", 120, 8.5, 34, 13.0, both)),
                made(
                    14700,
                    gun("Long Eighteen", 150, 14.0, 25, 12.0, Hits::ShipsOnly),
                ),
                made(
                    9000,
                    with(
                        Shot::Scatter { radius: 2.2 },
                        gun("Smasher", 170, 4.5, 36, 14.0, both),
                    ),
                ),
                made(
                    6800,
                    with(
                        Shot::Scatter { radius: 2.0 },
                        gun("Rocket Battery", 60, 10.0, 45, 16.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    17200,
                    with(
                        Shot::Bomb { radius: 3.0 },
                        gun("Great Bombard", 190, 12.0, 55, 8.0, both),
                    ),
                ),
                made(
                    15500,
                    with(
                        Shot::Fire {
                            damage_per_sec: 28,
                            secs: 6,
                        },
                        gun("Inferno", 60, 6.5, 45, 10.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    4050,
                    with(
                        Shot::Snare {
                            percent: 30,
                            ticks: 50,
                        },
                        gun("Sail Ripper", 34, 5.5, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    12200,
                    with(
                        Shot::Snare {
                            percent: 40,
                            ticks: 60,
                        },
                        gun("Mast Breaker", 80, 6.0, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    4700,
                    with(
                        Shot::Breach {
                            structure_percent: 250,
                        },
                        gun("Battering Gun", 55, 6.5, 40, 12.0, both),
                    ),
                ),
                made(
                    13800,
                    with(
                        Shot::Breach {
                            structure_percent: 300,
                        },
                        gun("Wall Breaker", 120, 7.0, 40, 12.0, both),
                    ),
                ),
                // 종류가 다른 무기 둘을 조합하는 무기입니다.
                made(
                    2800,
                    with(
                        Shot::Fire {
                            damage_per_sec: 8,
                            secs: 4,
                        },
                        gun("Hot Shot", 30, 5.5, 36, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    4050,
                    with(
                        Shot::Snare {
                            percent: 25,
                            ticks: 40,
                        },
                        gun("Chase Gun", 40, 11.0, 28, 12.0, Hits::ShipsOnly),
                    ),
                ),
                // 맞은 뒤에 가까운 다른 적으로 튕기는 포입니다.
                sold(
                    1700,
                    with(
                        Shot::Skip {
                            jumps: 1,
                            reach: 3.0,
                        },
                        gun("Skipping Shot", 22, 6.0, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    5400,
                    with(
                        Shot::Skip {
                            jumps: 2,
                            reach: 3.5,
                        },
                        gun("Ricochet Gun", 50, 6.5, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    15500,
                    with(
                        Shot::Skip {
                            jumps: 3,
                            reach: 4.0,
                        },
                        gun("Storm Battery", 110, 7.0, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                // 이 포를 단 배는 가까이에 있는 은신한 배를 봅니다.
                sold(
                    1700,
                    with(
                        Shot::Lookout { radius: 7.0 },
                        gun("Signal Gun", 18, 6.5, 30, 14.0, both),
                    ),
                ),
                made(
                    4700,
                    with(
                        Shot::Lookout { radius: 10.0 },
                        gun("Beacon Gun", 45, 11.0, 28, 12.0, Hits::ShipsOnly),
                    ),
                ),
                // 값싼 포를 모은 포와, 섬의 포를 다시 조합하는 포입니다.
                made(520, gun("Twin Falconets", 20, 5.0, 20, 16.0, both)),
                made(2250, gun("Organ Gun", 42, 5.5, 20, 16.0, both)),
                made(10600, gun("Basilisk", 140, 8.0, 30, 14.0, both)),
                made(
                    19000,
                    with(
                        Shot::Scatter { radius: 2.4 },
                        gun("Congreve Battery", 130, 11.0, 45, 16.0, Hits::ShipsOnly),
                    ),
                ),
                made(23600, gun("Royal Cannon", 260, 9.0, 34, 13.0, both)),
                made(
                    13800,
                    with(
                        Shot::Lookout { radius: 13.0 },
                        gun("Lighthouse Battery", 100, 12.0, 28, 12.0, Hits::ShipsOnly),
                    ),
                ),
                // 종류가 다른 무기 둘을 조합하는 무기입니다.
                made(
                    5000,
                    with(
                        Shot::Fire {
                            damage_per_sec: 10,
                            secs: 5,
                        },
                        gun("Carcass", 45, 9.0, 55, 8.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    2500,
                    with(
                        Shot::Scatter { radius: 1.2 },
                        gun("Blunderbuss", 14, 3.5, 8, 18.0, both),
                    ),
                ),
                made(
                    5000,
                    with(
                        Shot::Breach {
                            structure_percent: 300,
                        },
                        gun("Stone Mortar", 40, 10.0, 55, 8.0, both),
                    ),
                ),
                made(
                    4050,
                    with(
                        Shot::Scatter { radius: 2.0 },
                        gun("Hail Shot", 55, 6.0, 34, 14.0, Hits::ShipsOnly),
                    ),
                ),
                // 준 피해의 일부만큼 쏜 배를 수리하는 포입니다.
                sold(
                    1950,
                    with(
                        Shot::Leech { percent: 20 },
                        gun("Grapnel Gun", 24, 4.5, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    6100,
                    with(
                        Shot::Leech { percent: 25 },
                        gun("Boarding Gun", 55, 5.0, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    17200,
                    with(
                        Shot::Leech { percent: 30 },
                        gun("Corsair Battery", 120, 5.5, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                // 종류가 다른 무기 둘을 조합하는 무기입니다. 한 재료의 사거리나 재장전에 다른 재료의 공격 방식을 얹습니다.
                made(
                    5400,
                    with(
                        Shot::Fire {
                            damage_per_sec: 12,
                            secs: 5,
                        },
                        gun("Fire Rockets", 35, 9.5, 45, 16.0, Hits::ShipsOnly),
                    ),
                ),
                made(1150, gun("Pepperbox", 6, 4.5, 3, 18.0, both)),
                made(
                    4700,
                    with(
                        Shot::Skip {
                            jumps: 1,
                            reach: 3.5,
                        },
                        gun("Skimming Shot", 40, 11.0, 28, 12.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    3100,
                    with(
                        Shot::Fire {
                            damage_per_sec: 4,
                            secs: 3,
                        },
                        gun("Flame Swivel", 6, 4.0, 6, 18.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    2800,
                    with(
                        Shot::Snare {
                            percent: 15,
                            ticks: 20,
                        },
                        gun("Scrap Shot", 5, 4.0, 4, 18.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    6100,
                    with(
                        Shot::Bomb { radius: 2.5 },
                        gun("Rocket Mortar", 85, 11.0, 50, 12.0, both),
                    ),
                ),
                made(9000, gun("Demi-Culverin", 125, 8.0, 30, 14.0, both)),
                made(690, gun("Minion", 30, 5.5, 26, 14.0, both)),
                made(
                    4700,
                    with(
                        Shot::Leech { percent: 25 },
                        gun("Boarding Carronade", 60, 3.5, 36, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    6800,
                    with(
                        Shot::Snare {
                            percent: 30,
                            ticks: 50,
                        },
                        gun("Dismaster", 70, 7.5, 30, 14.0, Hits::ShipsOnly),
                    ),
                ),
                made(
                    6100,
                    with(
                        Shot::Breach {
                            structure_percent: 250,
                        },
                        gun("Breaching Culverin", 70, 8.0, 36, 13.0, both),
                    ),
                ),
                // 플레이어의 배만 쏘는 근거리 무기의 계열입니다. 한 발의 피해가 크고, NPC 배와 건물은 쏘지 못합니다.
                sold(690, gun("Musketeers", 64, 3.5, 40, 14.0, captains)),
                made(2200, gun("Sharpshooters", 116, 3.5, 40, 14.0, captains)),
                made(5250, gun("Marine Company", 180, 3.8, 40, 14.0, captains)),
                made(11000, gun("Deadeye Battery", 270, 4.0, 40, 14.0, captains)),
                made(18500, gun("Reaper Battery", 370, 4.2, 40, 14.0, captains)),
                // 속사, 산탄, 장거리 계열의 가장 높은 단계입니다.
                made(15500, gun("Hailstorm Battery", 20, 4.5, 2, 18.0, both)),
                made(
                    19000,
                    with(
                        Shot::Scatter { radius: 2.4 },
                        gun("Devastator", 290, 4.5, 36, 14.0, both),
                    ),
                ),
                made(
                    21500,
                    gun("Long Thirty-Two", 190, 14.5, 25, 14.0, Hits::ShipsOnly),
                ),
            ],
            recipes: vec![
                recipe([0, 0], 5, 820),
                recipe([1, 1], 6, 1290),
                recipe([3, 0], 7, 1590),
                recipe([4, 2], 8, 3250),
                recipe([9, 9], 12, 2600),
                recipe([2, 2], 13, 2400),
                recipe([5, 5], 14, 3300),
                recipe([6, 6], 19, 2300),
                recipe([10, 10], 20, 3200),
                recipe([13, 13], 21, 5300),
                recipe([7, 7], 22, 3400),
                recipe([11, 11], 23, 2900),
                recipe([8, 8], 24, 5000),
                recipe([12, 12], 25, 4700),
                recipe([16, 16], 26, 1750),
                recipe([26, 26], 27, 4100),
                recipe([17, 17], 28, 1900),
                recipe([28, 28], 29, 4400),
                recipe([0, 9], 30, 1110),
                recipe([2, 16], 31, 1750),
                recipe([32, 32], 33, 2000),
                recipe([33, 33], 34, 4700),
                recipe([35, 2], 36, 1850),
                recipe([15, 15], 37, 220),
                recipe([37, 37], 38, 1210),
                recipe([18, 18], 39, 3800),
                recipe([23, 23], 40, 5400),
                recipe([20, 20], 41, 7200),
                recipe([36, 36], 42, 4400),
                recipe([4, 9], 43, 1900),
                recipe([1, 3], 44, 1100),
                recipe([4, 17], 45, 1900),
                recipe([32, 3], 46, 1430),
                recipe([47, 47], 48, 2200),
                recipe([48, 48], 49, 5000),
                recipe([11, 9], 50, 2050),
                recipe([1, 15], 51, 520),
                recipe([2, 32], 52, 1850),
                recipe([1, 9], 53, 1220),
                recipe([1, 16], 54, 1170),
                recipe([4, 11], 55, 2450),
                recipe([10, 18], 56, 3100),
                recipe([0, 15], 57, 250),
                recipe([47, 3], 58, 1830),
                recipe([18, 16], 59, 2250),
                recipe([10, 17], 60, 2200),
                recipe([61, 61], 62, 820),
                recipe([62, 62], 63, 850),
                recipe([63, 63], 64, 500),
                recipe([64, 63], 65, 2250),
                recipe([19, 19], 66, 1900),
                recipe([22, 22], 67, 1000),
                recipe([21, 13], 68, 2100),
            ],
            supplies: vec![
                supply("Repair Kit", 220, SupplyEffect::Repair { hp: 200 }),
                supply(
                    "Spare Canvas",
                    150,
                    SupplyEffect::Sprint {
                        percent: 30,
                        ticks: 100,
                    },
                ),
                supply(
                    "Sandbags",
                    180,
                    SupplyEffect::Brace {
                        percent: 30,
                        ticks: 120,
                    },
                ),
                supply("Shipwright's Chest", 650, SupplyEffect::Repair { hp: 600 }),
                supply("Dockyard Stores", 1600, SupplyEffect::Repair { hp: 1400 }),
                supply(
                    "Casting Net",
                    300,
                    SupplyEffect::Net {
                        radius: 5.0,
                        ticks: 60,
                    },
                ),
                supply("Smoke Pots", 650, SupplyEffect::Smoke { ticks: 160 }),
                supply(
                    "Spyglass",
                    1200,
                    SupplyEffect::Spyglass {
                        radius: 9.0,
                        ticks: 400,
                    },
                ),
            ],
            trades: vec![
                // 가장 싼 교역선 한 척이 한 바퀴에 걸리는 시간은 가까운 교역항 약 20초, 가운데 교역항 약 28초, 먼 교역항 약 36초입니다.
                // 한 바퀴의 이익을 그 시간으로 나눈 값은 먼 교역일수록 큽니다. 먼 교역항은 적의 본진 쪽에 있습니다.
                // 가까운 교역항, 가운데 교역항, 적의 본진 쪽의 먼 교역항의 순서입니다. 북쪽 구역과 남쪽 구역에 하나씩 있습니다.
                trade("Timber", 360, 470, [4, 6]),
                trade("Salt", 360, 470, [7, 9]),
                trade("Spice", 1200, 1400, [5, 5]),
                trade("Silk", 1200, 1400, [8, 8]),
                trade("Ivory", 2400, 2700, [6, 4]),
                trade("Jade", 2400, 2700, [9, 7]),
                // 임무입니다. 가까운 교역항에 다녀오는 심부름, 상대 쪽의 교역항에서 선원을 데려오는 구출,
                // 상대 쪽의 먼 교역항에서 선장을 데려와서 전투 갤리온의 지원을 받는 구출입니다.
                mission(150, 600, None, trade("Dispatch Run", 200, 350, [4, 6])),
                mission(600, 3600, None, trade("Castaway Rescue", 500, 1400, [6, 4])),
                mission(
                    1500,
                    6000,
                    Some((5, 1)),
                    trade("Captain Rescue", 800, 2400, [9, 7]),
                ),
            ],
            // 피복(HP와 장갑, 무거우면 느려짐), 갑판(HP), 돛(속도, 하나만 적용), 수리공(회복)의 네 계열입니다.
            gear: vec![
                gear("Tarred Hull", 150, &[planking(40), plating(3)]),
                gear(
                    "Copper Sheathing",
                    550,
                    &[planking(100), plating(7), drag(3)],
                ),
                gear("Iron Plating", 1850, &[planking(220), plating(13), drag(8)]),
                gear("Oak Planking", 750, &[planking(250)]),
                gear("Teak Decking", 2500, &[planking(500)]),
                gear("Ironwood Decking", 4450, &[planking(700)]),
                gear("Steel Bracing", 6500, &[planking(950)]),
                gear("Great Keel", 23000, &[planking(2400), crew(8)]),
                gear("Extra Sails", 350, &[sails(8)]),
                gear("Lateen Rig", 750, &[sails(13)]),
                gear("Storm Sails", 3950, &[sails(20)]),
                gear("Deckhands", 180, &[crew(1)]),
                gear("Carpenters", 400, &[crew(2)]),
                gear("Shipwrights", 1200, &[crew(5)]),
                gear("Master Shipwrights", 3600, &[crew(11)]),
                gear("Dockyard Crew", 11000, &[crew(24)]),
            ],
            skills: vec![
                skill("Patch Up", 600, SkillEffect::Repair { hp_per_rank: 80 }),
                skill(
                    "Grapeshot",
                    300,
                    SkillEffect::Salvo {
                        damage_per_rank: 40,
                        radius: 4.0,
                    },
                ),
                skill(
                    "Full Sail",
                    400,
                    SkillEffect::Sprint {
                        percent_per_rank: 20,
                        ticks: 80,
                    },
                ),
                skill("Broadside", 500, SkillEffect::Reload),
                skill(
                    "Iron Hull",
                    600,
                    SkillEffect::Brace {
                        percent_per_rank: 20,
                        ticks: 100,
                    },
                ),
                skill(
                    "Field Repairs",
                    500,
                    SkillEffect::Rally {
                        hp_per_rank: 50,
                        radius: 5.0,
                    },
                ),
                skill(
                    "Chain Shot",
                    400,
                    SkillEffect::Snare {
                        percent_per_rank: 20,
                        radius: 5.0,
                        ticks: 60,
                    },
                ),
                skill("Night Run", 900, SkillEffect::Cloak { ticks_per_rank: 80 }),
                skill(
                    "Fire Ship",
                    400,
                    SkillEffect::Scuttle {
                        damage_per_rank: 150,
                        radius: 4.5,
                    },
                ),
                skill(
                    "Grappling Hooks",
                    500,
                    SkillEffect::Bind {
                        radius: 4.0,
                        ticks_per_rank: 20,
                    },
                ),
                skill(
                    "Boarding Party",
                    400,
                    SkillEffect::Drain {
                        damage_per_rank: 35,
                        radius: 4.0,
                    },
                ),
                skill(
                    "Powder Fire",
                    400,
                    SkillEffect::Firestorm {
                        damage_per_rank: 25,
                        radius: 4.5,
                        burn_per_rank: 8,
                        burn_secs: 4,
                    },
                ),
                skill(
                    "Long Tom",
                    400,
                    SkillEffect::Strike {
                        damage_per_rank: 120,
                        radius: 10.0,
                    },
                ),
                skill(
                    "Fair Wind",
                    600,
                    SkillEffect::Tailwind {
                        percent_per_rank: 20,
                        radius: 6.0,
                        ticks: 80,
                    },
                ),
                skill(
                    "Close Order",
                    700,
                    SkillEffect::Fortify {
                        percent_per_rank: 15,
                        radius: 6.0,
                        ticks: 100,
                    },
                ),
                skill(
                    "Signal Escort",
                    1400,
                    SkillEffect::Summon {
                        creep: 0,
                        count_per_rank: 2,
                    },
                ),
                skill(
                    "Ramming Speed",
                    300,
                    SkillEffect::Sprint {
                        percent_per_rank: 40,
                        ticks: 30,
                    },
                ),
                skill("Careen", 1200, SkillEffect::Repair { hp_per_rank: 200 }),
                skill(
                    "Thunder Volley",
                    500,
                    SkillEffect::Salvo {
                        damage_per_rank: 70,
                        radius: 6.0,
                    },
                ),
                skill(
                    "Sea Anchor",
                    600,
                    SkillEffect::Snare {
                        percent_per_rank: 30,
                        radius: 7.0,
                        ticks: 80,
                    },
                ),
                skill(
                    "Ghost Sail",
                    900,
                    SkillEffect::Cloak {
                        ticks_per_rank: 160,
                    },
                ),
                skill(
                    "Hellfire",
                    600,
                    SkillEffect::Firestorm {
                        damage_per_rank: 60,
                        radius: 6.0,
                        burn_per_rank: 15,
                        burn_secs: 5,
                    },
                ),
                skill(
                    "Kraken Grip",
                    800,
                    SkillEffect::Bind {
                        radius: 7.0,
                        ticks_per_rank: 30,
                    },
                ),
                skill(
                    "Call the Fleet",
                    1000,
                    SkillEffect::Summon {
                        creep: 1,
                        count_per_rank: 2,
                    },
                ),
                skill(
                    "Royal Salute",
                    500,
                    SkillEffect::Strike {
                        damage_per_rank: 300,
                        radius: 12.0,
                    },
                ),
                skill(
                    "Powder Keg",
                    400,
                    SkillEffect::Scuttle {
                        damage_per_rank: 400,
                        radius: 5.5,
                    },
                ),
                skill(
                    "Plunder",
                    500,
                    SkillEffect::Drain {
                        damage_per_rank: 80,
                        radius: 5.0,
                    },
                ),
                skill(
                    "Bastion",
                    800,
                    SkillEffect::Fortify {
                        percent_per_rank: 25,
                        radius: 7.0,
                        ticks: 120,
                    },
                ),
                skill(
                    "Trade Wind",
                    600,
                    SkillEffect::Tailwind {
                        percent_per_rank: 30,
                        radius: 8.0,
                        ticks: 100,
                    },
                ),
                skill(
                    "Sea Dash",
                    500,
                    SkillEffect::Dash {
                        distance_per_rank: 3.0,
                    },
                ),
                skill(
                    "Powder Smoke",
                    700,
                    SkillEffect::Silence {
                        radius: 6.0,
                        ticks_per_rank: 30,
                    },
                ),
                skill(
                    "Sealed Bulkheads",
                    700,
                    SkillEffect::Shield {
                        amount_per_rank: 200,
                        ticks: 120,
                    },
                ),
            ],
            // 본진과 항구는 기본 무기와 기본 장비를 팔고 선체를 바꾸어 줍니다. 나머지는 섬의 항구가 팝니다.
            home_stock: Stock {
                weapons: [15, 0, 1, 3, 16].map(WeaponId).to_vec(),
                gear: [0, 1, 3, 8, 9, 11, 12].map(GearId).to_vec(),
                supplies: supplies.clone(),
                recipes: [0, 1, 2, 6, 7, 10, 14, 15, 23, 24, 30, 36, 39, 42, 50, 51]
                    .map(RecipeId)
                    .to_vec(),
                // 본진과 항구는 6000골드까지의 선체와 교역선을 바꾸어 줍니다. 더 비싼 선체는 교역 구역의 가운데 교역항 두 곳에서 바꿉니다.
                hulls: Vec::new(),
                hire: false,
                repair: true,
                captains: Vec::new(),
            },
            hire: HireSpec {
                price: 1300,
                creep: 1,
                count: 2,
            },
            // 값이 같은 단계에서는 효과의 방향이 다릅니다. 앞의 다섯은 북쪽의 모퉁이 교역항이, 뒤의 다섯은 남쪽의 모퉁이 교역항이 고용해 줍니다.
            captains: vec![
                captain("Bosun", 2500, 150, 0, 2, 0.0),
                captain("Gunner's Mate", 2500, 150, 3, 0, 0.0),
                captain("Quartermaster", 5000, 200, 5, 2, 1.0),
                captain("Old Admiral", 22000, 1000, 5, 10, 0.0),
                captain("Sea Legend", 45000, 2000, 12, 20, 3.0),
                captain("Greenhorn Mate", 2500, 0, 6, 0, 0.0),
                captain("Lookout", 2500, 0, 0, 0, 2.0),
                captain("Privateer Captain", 6500, 400, 6, 0, 0.0),
                captain("Navigator", 14500, 0, 14, 0, 2.0),
                captain("Storm Rider", 44000, 1000, 16, 10, 5.0),
            ],
            repairs: vec![
                RepairSpec {
                    name: "Tower Repair",
                    kinds: StructureKind::ALL
                        .into_iter()
                        .filter(|kind| kind.is_tower())
                        .collect(),
                    price: 1500,
                    hp: 2000,
                    cooldown_ticks: 3600,
                },
                RepairSpec {
                    name: "Harbor Repair",
                    kinds: vec![StructureKind::Harbor],
                    price: 1200,
                    hp: 2500,
                    cooldown_ticks: 2400,
                },
                RepairSpec {
                    name: "Base Repair",
                    kinds: vec![StructureKind::Base],
                    price: 4000,
                    hp: 2500,
                    cooldown_ticks: 4200,
                },
            ],
            shop: ShopTuning {
                range: 5.0,
                refund_percent: 50,
                repair_percent_per_sec: 5,
                supply_cooldown_ticks: 600,
            },
            growth: GrowthTuning {
                level_xp: vec![600, 1500, 2700, 4200, 6000, 8400, 11400, 15000, 19200],
                share_range: 10.0,
            },
            structures: StructureTable {
                // 타워는 안쪽으로 갈수록 튼튼합니다. 본진의 HP(12000)에 대한 비율은 타워 0.33, 속사 타워 0.38, 대형 타워 0.46이고, 요새 타워와 항구는 0.67입니다.
                tower: StructureSpec {
                    max_hp: 4000,
                    vision: 9.0,
                    weapon: Some(gun("Tower Battery", 30, 8.0, 30, 14.0, Hits::ShipsOnly)),
                    bounty: 1800,
                },
                rapid_tower: StructureSpec {
                    max_hp: 4500,
                    vision: 9.0,
                    weapon: Some(gun("Rapid Battery", 12, 8.0, 8, 18.0, Hits::ShipsOnly)),
                    bounty: 2400,
                },
                great_tower: StructureSpec {
                    max_hp: 5500,
                    vision: 10.0,
                    weapon: Some(gun("Great Battery", 60, 9.5, 20, 14.0, Hits::ShipsOnly)),
                    bounty: 3000,
                },
                fortress: StructureSpec {
                    max_hp: 8000,
                    vision: 11.0,
                    weapon: Some(gun("Fortress Battery", 70, 11.0, 30, 14.0, Hits::ShipsOnly)),
                    bounty: 3600,
                },
                harbor: StructureSpec {
                    max_hp: 8000,
                    vision: 9.0,
                    weapon: None,
                    bounty: 3000,
                },
                base: StructureSpec {
                    max_hp: 12000,
                    vision: 11.0,
                    weapon: Some(gun("Citadel Battery", 45, 9.0, 20, 16.0, Hits::ShipsOnly)),
                    bounty: 0,
                },
            },
            creeps: vec![
                CreepSpec {
                    name: "Cutter",
                    max_hp: 120,
                    speed: 2.5,
                    vision: 7.0,
                    weapon: gun("Cutter Gun", 6, 4.0, 20, 14.0, both),
                    bounty: 120,
                    team_bounty: 0,
                },
                CreepSpec {
                    name: "Brig",
                    max_hp: 400,
                    speed: 2.0,
                    vision: 8.0,
                    weapon: gun("Brig Gun", 16, 5.5, 30, 14.0, both),
                    bounty: 300,
                    team_bounty: 0,
                },
                // 자리를 지키는 중립 몬스터입니다. 일정에 없으므로 항구에서 나오지 않습니다.
                CreepSpec {
                    name: "Sea Raider",
                    max_hp: 700,
                    speed: 1.0,
                    vision: 6.0,
                    weapon: gun("Raider Gun", 22, 4.5, 24, 14.0, both),
                    bounty: 900,
                    team_bounty: 0,
                },
                // 진영마다 가까운 쪽에 둘씩 있는 큰 중립 몬스터입니다.
                CreepSpec {
                    name: "Sea Serpent",
                    max_hp: 2000,
                    speed: 1.0,
                    vision: 6.0,
                    weapon: gun("Serpent Bite", 40, 4.5, 20, 14.0, both),
                    bounty: 1500,
                    team_bounty: 0,
                },
                // 북쪽 교역 구역의 끝에 있는 보스입니다. 둘레의 배를 함께 치고, 가라앉히면 진영의 모든 배가 골드를 받습니다.
                CreepSpec {
                    name: "Kraken",
                    max_hp: 7000,
                    speed: 1.0,
                    vision: 6.0,
                    weapon: with(
                        Shot::Scatter { radius: 1.5 },
                        gun("Kraken Lash", 90, 4.0, 20, 14.0, both),
                    ),
                    bounty: 2000,
                    team_bounty: 1000,
                },
                // 5분마다 라인마다 한 척씩 나오는 큰 NPC 배입니다.
                CreepSpec {
                    name: "War Galleon",
                    max_hp: 1500,
                    speed: 1.8,
                    vision: 8.0,
                    weapon: gun("Galleon Gun", 40, 6.0, 30, 14.0, both),
                    bounty: 700,
                    team_bounty: 0,
                },
                // 본진의 앞을 지키는 진영의 수호함입니다. 가라앉히면 진영의 모든 배가 골드를 받습니다.
                CreepSpec {
                    name: "Harbor Warden",
                    max_hp: 6000,
                    speed: 1.0,
                    vision: 9.0,
                    weapon: gun("Warden Gun", 80, 7.0, 20, 14.0, both),
                    bounty: 2500,
                    team_bounty: 800,
                },
            ],
            waves: vec![
                Wave {
                    creep: 0,
                    count: 3,
                    first_tick: 40,
                    period_ticks: 600,
                    gap_ticks: 12,
                },
                Wave {
                    creep: 1,
                    count: 1,
                    first_tick: 1240,
                    period_ticks: 1200,
                    gap_ticks: 0,
                },
                Wave {
                    creep: 5,
                    count: 1,
                    first_tick: 6040,
                    period_ticks: 6000,
                    gap_ticks: 0,
                },
            ],
            economy: EconomyTuning { income_per_sec: 12 },
            map: MapSpec {
                width: 96.0,
                height: 100.0,
                spawns: [Vec2::new(9.0, 50.0), Vec2::new(87.0, 50.0)],
                lanes: lanes
                    .into_iter()
                    .map(|y| vec![Vec2::new(16.0, y), Vec2::new(80.0, y)])
                    .collect(),
                structures,
                // 라인과 라인 사이에 섬이 셋씩 있고, 바깥쪽 라인의 바깥 한가운데에 섬이 하나씩 있습니다.
                // 그 바깥의 섬 다섯 개의 줄이 라인의 구역과 교역 구역을 나누고, 교역 구역의 교역항마다 뒤에 작은 섬이 있습니다.
                // 북쪽 절반의 자리이고, 남쪽 절반은 이것을 뒤집은 것입니다.
                islands: [
                    (48.0, 60.0, 5.0),
                    (32.0, 60.0, 3.5),
                    (64.0, 60.0, 3.5),
                    (48.0, 77.5, 2.5),
                    (14.0, 84.0, 3.0),
                    (32.0, 84.0, 3.5),
                    (48.0, 85.0, 3.0),
                    (64.0, 84.0, 3.5),
                    (82.0, 84.0, 3.0),
                    (22.0, 96.0, 2.5),
                    (48.0, 96.5, 2.5),
                    (74.0, 96.0, 2.5),
                ]
                .into_iter()
                .flat_map(|(x, y, radius)| [(x, y, radius), (x, 100.0 - y, radius)])
                .map(|(x, y, radius)| Island {
                    center: Vec2::new(x, y),
                    radius,
                })
                .collect(),
                // 앞의 넷은 상점이고, 두 진영의 본진에서 같은 거리에 있습니다. 앞의 둘은 바깥쪽 섬의 안쪽이고,
                // 뒤의 둘은 가운데 라인을 사이에 둔 두 큰 섬의 물가입니다.
                // 그 뒤의 여섯은 교역 구역의 교역항이고 교역의 목적지입니다. 서쪽, 가운데, 동쪽의 순서로 북쪽 구역의 셋과 남쪽 구역의 셋입니다.
                ports: [
                    Port {
                        name: "North Port",
                        pos: Vec2::new(48.0, 74.0),
                        // 건물을 부수는 포를 팝니다.
                        stock: Stock {
                            weapons: vec![WeaponId(17)],
                            recipes: [16, 17, 31, 45].map(RecipeId).to_vec(),
                            hire: true,
                            ..Stock::default()
                        },
                    },
                    Port {
                        name: "South Port",
                        pos: Vec2::new(48.0, 26.0),
                        // 튕기는 포를 팝니다.
                        stock: Stock {
                            weapons: vec![WeaponId(32)],
                            recipes: [20, 21, 32, 37].map(RecipeId).to_vec(),
                            hire: true,
                            ..Stock::default()
                        },
                    },
                    Port {
                        name: "Gunsmith Isle",
                        pos: Vec2::new(48.0, 54.0),
                        stock: Stock {
                            // 중거리의 큰 포를 팝니다.
                            weapons: [10, 18].map(WeaponId).to_vec(),
                            recipes: [8, 25, 27, 41, 44].map(RecipeId).to_vec(),
                            ..Stock::default()
                        },
                    },
                    Port {
                        name: "Rigging Isle",
                        pos: Vec2::new(48.0, 46.0),
                        stock: Stock {
                            weapons: vec![WeaponId(35), WeaponId(47)],
                            gear: [2, 4, 5, 10, 13, 14].map(GearId).to_vec(),
                            supplies: (0..8).map(SupplyId).collect(),
                            recipes: [22, 28, 33, 34, 43].map(RecipeId).to_vec(),
                            ..Stock::default()
                        },
                    },
                ]
                .into_iter()
                .chain(
                    [
                        ("Frost Haven", 22.0, 92.0),
                        ("Gull Rock", 48.0, 93.0),
                        ("Amber Quay", 74.0, 92.0),
                        ("Coral Cove", 22.0, 8.0),
                        ("Pearl Shoal", 48.0, 7.0),
                        ("Ember Bay", 74.0, 8.0),
                    ]
                    .map(|(name, x, y)| Port {
                        name,
                        pos: Vec2::new(x, y),
                        stock: Stock::default(),
                    }),
                )
                .collect(),
                // 해적선은 라인과 라인 사이, 섬과 섬 사이의 물길에 있습니다. 바다뱀은 같은 물길에서 진영마다 가까운 쪽에 둘씩 있습니다.
                // 크라켄은 북쪽 교역 구역의 북쪽 끝에 진영마다 가까운 쪽에 하나씩 있습니다. 모두 라인의 NPC 배의 시야 밖이고 교역항을 잇는 길에서 떨어져 있습니다.
                camps: [
                    (40.0, 60.0, 2, 2400),
                    (56.0, 60.0, 2, 2400),
                    (40.0, 40.0, 2, 2400),
                    (56.0, 40.0, 2, 2400),
                    (24.0, 60.0, 3, 3600),
                    (72.0, 60.0, 3, 3600),
                    (24.0, 40.0, 3, 3600),
                    (72.0, 40.0, 3, 3600),
                    (35.0, 97.5, 4, 9600),
                    (61.0, 97.5, 4, 9600),
                ]
                .into_iter()
                .map(|(x, y, creep, respawn_ticks)| (Team::WILD, x, y, creep, respawn_ticks))
                // 수호함은 가운데 라인의 항구와 본진 사이에서 본진을 지킵니다. 배가 다시 나오는 자리, 항구, 요새 타워에서 수호함의 길이보다 멀리 떨어져서 섭니다.
                .chain([
                    (Team::RED, 12.5, 53.5, 6, 6000),
                    (Team::BLUE, 83.5, 53.5, 6, 6000),
                ])
                .map(|(team, x, y, creep, respawn_ticks)| Camp {
                    team,
                    pos: Vec2::new(x, y),
                    creep,
                    respawn_ticks,
                })
                .collect(),
            },
        };
        // 선체를 파는 곳입니다. 본진과 항구는 6000골드까지의 선체와 교역선을, 북쪽 가운데의 교역항은 해군의 큰 선체를,
        // 남쪽 가운데의 교역항은 해적과 특수한 큰 선체를 바꾸어 줍니다. 두 교역항은 두 진영의 본진에서 같은 거리에 있습니다.
        let navy = [
            "Weather Ship",
            "Galleon",
            "Bulwark",
            "Bomb Ketch",
            "Commodore",
            "Turtle Ship",
            "Thunderer",
            "Man-of-War",
            "Ironclad",
            "Guardian",
            "Sovereign",
            "Ship of the Line",
            "Flagship",
            "Sea Sovereign",
        ];
        let corsair = [
            "Shadow",
            "Netter",
            "Privateer",
            "Longship",
            "Razee",
            "Phantom",
            "Tempest",
            "Great Corsair",
            "Abyss",
            "Corsair King",
        ];
        let ids = |keep: &dyn Fn(&HullSpec) -> bool| -> Vec<HullId> {
            let hulls = tuning.hulls.iter().enumerate();
            let kept = hulls.filter(|(_, hull)| keep(hull));
            kept.map(|(index, _)| HullId(index as u16)).collect()
        };
        let (home, navy, corsair) = (
            ids(&|hull| hull.trader || hull.price <= 6000),
            ids(&|hull| navy.contains(&hull.name)),
            ids(&|hull| corsair.contains(&hull.name)),
        );
        tuning.home_stock.hulls = home;
        // 두 교역항은 무기도 팝니다. 북쪽은 장거리 포와 박격포와 로켓을, 남쪽은 불을 붙이는 무기와 플레이어의 배만 쏘는 무기를 팝니다.
        let long_range = (vec![2, 4, 11], vec![3, 5, 9, 11, 12, 19, 26, 40, 52]);
        let fire_and_hunters = (vec![9, 61], vec![4, 13, 18, 29, 35, 38, 46, 47, 48, 49]);
        for (name, hulls, (weapons, recipes)) in [
            ("Gull Rock", navy, long_range),
            ("Pearl Shoal", corsair, fire_and_hunters),
        ] {
            if let Some(port) = tuning.map.ports.iter_mut().find(|port| port.name == name) {
                port.stock.weapons = weapons.into_iter().map(WeaponId).collect();
                port.stock.recipes = recipes.into_iter().map(RecipeId).collect();
                port.stock.hulls = hulls;
                // 가장 비싼 장비는 큰 선체를 바꾸어 주는 두 교역항이 팝니다.
                port.stock.gear = [6, 7, 15].map(GearId).to_vec();
            }
        }
        // 캡틴은 모퉁이의 교역항 네 곳이 고용해 줍니다. 북쪽의 둘과 남쪽의 둘이 각각 같은 캡틴을 내놓아서, 두 진영이 같은 거리를 갑니다.
        for (names, captains) in [
            (["Frost Haven", "Amber Quay"], 0..5),
            (["Coral Cove", "Ember Bay"], 5..10),
        ] {
            let ports = tuning.map.ports.iter_mut();
            for port in ports.filter(|port| names.contains(&port.name)) {
                port.stock.captains = captains.clone().map(CaptainId).collect();
            }
        }
        tuning
    }
}

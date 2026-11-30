//! 서버가 보내는 이름(선체, 무기, 장비, 소모품, 교역품, 스킬, NPC 배, 항구)을 화면에 보여 줄 한국어 이름으로 바꿉니다.
//!
//! 서버의 이름은 영어이고, 에셋 파일의 이름(`assets::slug`)이 그 영어 이름에서 나옵니다. 그래서 서버의 이름은 그대로 두고,
//! 화면에 글자로 보여 줄 때에만 이 표를 거칩니다. 표에 없는 이름은 그대로 보여 줍니다.

/// 영어 이름과 한국어 이름의 표입니다.
const NAMES: &[(&str, &str)] = &[
    // 선체
    ("Sloop", "슬루프"),
    ("Lugger", "러거"),
    ("Cutter", "커터"),
    ("Ketch", "케치"),
    ("Fire Sloop", "화공 슬루프"),
    ("Smack", "어선"),
    ("Ram Galley", "충각 갤리"),
    ("Hunter", "사냥선"),
    ("Fire Brig", "화공 브리그"),
    ("Weather Ship", "폭풍선"),
    ("Shadow", "그림자선"),
    ("Netter", "그물선"),
    ("Turtle Ship", "거북선"),
    ("Thunderer", "천둥함"),
    ("Longship", "롱십"),
    ("Phantom", "유령함"),
    ("Guardian", "수호함"),
    ("Sovereign", "군주함"),
    ("Tempest", "폭풍우함"),
    ("Abyss", "심연함"),
    ("Corsair King", "해적왕"),
    ("Sea Sovereign", "바다의 군주"),
    ("Brig", "브리그"),
    ("Corvette", "코르벳"),
    ("Schooner", "스쿠너"),
    ("Gunboat", "포함"),
    ("Frigate", "프리깃"),
    ("Tender", "보급함"),
    ("Xebec", "지벡"),
    ("Ironside", "철갑 프리깃"),
    ("Merchantman", "상선"),
    ("Galleon", "갤리온"),
    ("Bulwark", "방벽함"),
    ("Bomb Ketch", "포격선"),
    ("Privateer", "사략선"),
    ("Commodore", "기함 호위선"),
    ("East Indiaman", "대형 무역선"),
    ("Man-of-War", "대형 군함"),
    ("Razee", "쾌속 군함"),
    ("Ironclad", "장갑함"),
    ("Ship of the Line", "전열함"),
    ("Flagship", "기함"),
    ("Great Corsair", "대해적선"),
    // 무기
    ("Deck Gun", "갑판포"),
    ("Swivel Gun", "선회포"),
    ("Long Nine", "9파운드 장포"),
    ("Carronade", "캐러네이드"),
    ("Mortar", "박격포"),
    ("Twin Deck Guns", "쌍열 갑판포"),
    ("Chain Gun", "연발포"),
    ("Heavy Carronade", "대형 캐러네이드"),
    ("Siege Mortar", "공성 박격포"),
    ("Fire Pot", "화염 단지"),
    ("Culverin", "컬버린"),
    ("Rocket Rack", "로켓 발사대"),
    ("Greek Fire", "그리스의 불"),
    ("Long Twelve", "12파운드 장포"),
    ("Grand Battery", "대포대"),
    ("Falconet", "팔코넷"),
    ("Bar Shot", "막대탄포"),
    ("Perrier", "투석포"),
    ("Saker", "세이커포"),
    ("Volley Gun", "다연발포"),
    ("Demi-Cannon", "데미캐넌"),
    ("Long Eighteen", "18파운드 장포"),
    ("Smasher", "분쇄포"),
    ("Rocket Battery", "로켓 포대"),
    ("Great Bombard", "대사석포"),
    ("Inferno", "업화포"),
    ("Sail Ripper", "돛 파쇄포"),
    ("Mast Breaker", "돛대 파쇄포"),
    ("Battering Gun", "공성포"),
    ("Wall Breaker", "성벽 파쇄포"),
    ("Hot Shot", "달군 포탄"),
    ("Chase Gun", "추격포"),
    ("Skipping Shot", "물수제비포"),
    ("Ricochet Gun", "도탄포"),
    ("Storm Battery", "폭풍 포대"),
    ("Signal Gun", "신호포"),
    ("Beacon Gun", "등대포"),
    ("Twin Falconets", "쌍열 팔코넷"),
    ("Organ Gun", "오르간포"),
    ("Basilisk", "바실리스크포"),
    ("Congreve Battery", "콩그리브 포대"),
    ("Royal Cannon", "왕립 대포"),
    ("Lighthouse Battery", "등대 포대"),
    ("Carcass", "소이탄포"),
    ("Blunderbuss", "나팔총"),
    ("Stone Mortar", "투석 박격포"),
    ("Hail Shot", "우박탄포"),
    ("Grapnel Gun", "갈고리포"),
    ("Boarding Gun", "승선포"),
    ("Corsair Battery", "해적 포대"),
    ("Fire Rockets", "화염 로켓"),
    ("Pepperbox", "연발 팔코넷"),
    ("Skimming Shot", "물수제비 장포"),
    ("Flame Swivel", "화염 선회포"),
    ("Scrap Shot", "파편포"),
    ("Rocket Mortar", "로켓 박격포"),
    ("Demi-Culverin", "데미컬버린"),
    ("Minion", "미니언포"),
    ("Boarding Carronade", "승선 캐러네이드"),
    ("Dismaster", "돛대 절단포"),
    ("Breaching Culverin", "공성 컬버린"),
    ("Musketeers", "머스킷 사수"),
    ("Sharpshooters", "명사수"),
    ("Marine Company", "해병 중대"),
    ("Deadeye Battery", "저격 포대"),
    ("Reaper Battery", "사신 포대"),
    ("Hailstorm Battery", "우박 포대"),
    ("Devastator", "파괴포"),
    ("Long Thirty-Two", "장거리 32파운드포"),
    // 장비
    ("Tarred Hull", "타르 칠"),
    ("Copper Sheathing", "구리 피복"),
    ("Iron Plating", "철판 피복"),
    ("Oak Planking", "참나무 판재"),
    ("Teak Decking", "티크 갑판"),
    ("Ironwood Decking", "철목 갑판"),
    ("Steel Bracing", "강철 보강재"),
    ("Great Keel", "대용골"),
    ("Extra Sails", "추가 돛"),
    ("Lateen Rig", "삼각돛"),
    ("Storm Sails", "폭풍 돛"),
    ("Deckhands", "갑판원"),
    ("Carpenters", "목수"),
    ("Shipwrights", "선박 수리공"),
    ("Master Shipwrights", "숙련 수리공"),
    ("Dockyard Crew", "조선소 수리단"),
    // 소모품
    ("Repair Kit", "수리 도구"),
    ("Spare Canvas", "예비 돛"),
    ("Sandbags", "모래주머니"),
    ("Shipwright's Chest", "수리공의 궤짝"),
    ("Dockyard Stores", "조선소 자재"),
    ("Casting Net", "투망"),
    ("Smoke Pots", "연막통"),
    ("Spyglass", "망원경"),
    // 교역품
    ("Timber", "목재"),
    ("Salt", "소금"),
    ("Spice", "향신료"),
    ("Silk", "비단"),
    ("Ivory", "상아"),
    ("Jade", "옥"),
    // 스킬
    ("Patch Up", "응급 수리"),
    ("Grapeshot", "포도탄"),
    ("Full Sail", "전속 항해"),
    ("Broadside", "일제 사격"),
    ("Iron Hull", "강철 선체"),
    ("Field Repairs", "함대 수리"),
    ("Chain Shot", "사슬탄"),
    ("Night Run", "야간 잠행"),
    ("Fire Ship", "화공선"),
    ("Grappling Hooks", "갈고리"),
    ("Boarding Party", "승선 돌격"),
    ("Powder Fire", "화약 불길"),
    ("Long Tom", "장거리 저격포"),
    ("Fair Wind", "순풍"),
    ("Close Order", "밀집 대형"),
    ("Signal Escort", "호위선 호출"),
    ("Ramming Speed", "충각 돌진"),
    ("Careen", "대수리"),
    ("Thunder Volley", "천둥 포격"),
    ("Sea Anchor", "바다 닻"),
    ("Ghost Sail", "유령 돛"),
    ("Hellfire", "지옥불"),
    ("Kraken Grip", "크라켄의 손아귀"),
    ("Call the Fleet", "함대 호출"),
    ("Royal Salute", "왕실 예포"),
    ("Powder Keg", "화약통"),
    ("Plunder", "약탈"),
    ("Bastion", "철벽 대형"),
    ("Trade Wind", "무역풍"),
    ("Sea Dash", "물살 가르기"),
    ("Powder Smoke", "포연"),
    ("Sealed Bulkheads", "격벽 봉쇄"),
    // NPC 배
    ("Dispatch Run", "물자 심부름"),
    ("Castaway Rescue", "선원 구출"),
    ("Captain Rescue", "선장 구출"),
    ("Bosun", "갑판장"),
    ("Gunner's Mate", "포술 부사관"),
    ("Quartermaster", "조타장"),
    ("Old Admiral", "노제독"),
    ("Sea Legend", "바다의 전설"),
    ("Greenhorn Mate", "풋내기 항해사"),
    ("Lookout", "망꾼"),
    ("Privateer Captain", "사략 선장"),
    ("Navigator", "항해장"),
    ("Storm Rider", "폭풍의 선장"),
    ("Tower Repair", "타워 수리"),
    ("Harbor Repair", "항구 수리"),
    ("Base Repair", "본진 수리"),
    ("Sea Raider", "해적선"),
    ("Sea Serpent", "바다뱀"),
    ("Kraken", "크라켄"),
    ("War Galleon", "전투 갤리온"),
    ("Harbor Warden", "수호함"),
    // 항구
    ("Base and harbors", "본진과 항구"),
    ("North Port", "북쪽 항구"),
    ("South Port", "남쪽 항구"),
    ("Gunsmith Isle", "대장장이 섬"),
    ("Rigging Isle", "돛 장인의 섬"),
    ("Frost Haven", "서리 포구"),
    ("Gull Rock", "갈매기 바위"),
    ("Amber Quay", "호박 부두"),
    ("Coral Cove", "산호 만"),
    ("Pearl Shoal", "진주 여울"),
    ("Ember Bay", "노을 만"),
];

/// 서버가 보낸 이름의 한국어 이름입니다. 표에 없으면 받은 이름 그대로입니다.
pub fn ko(name: &str) -> &str {
    let found = NAMES.iter().find(|(english, _)| *english == name);
    found.map_or(name, |(_, korean)| korean)
}

#[cfg(test)]
mod tests {
    use warship_rules::Tuning;

    use super::ko;

    #[test]
    fn every_name_the_server_sends_has_a_korean_name() {
        let tuning = Tuning::default();
        let mut names: Vec<&str> = Vec::new();
        names.extend(tuning.hulls.iter().map(|hull| hull.name));
        names.extend(tuning.weapons.iter().map(|weapon| weapon.name));
        names.extend(tuning.skills.iter().map(|skill| skill.name));
        names.extend(tuning.gear.iter().map(|gear| gear.name));
        names.extend(tuning.supplies.iter().map(|supply| supply.name));
        names.extend(tuning.trades.iter().map(|trade| trade.name));
        names.extend(tuning.creeps.iter().map(|creep| creep.name));
        names.extend(tuning.repairs.iter().map(|repair| repair.name));
        names.extend(tuning.captains.iter().map(|captain| captain.name));
        names.extend(tuning.map.ports.iter().map(|port| port.name));
        let missing: Vec<&str> = names.into_iter().filter(|name| ko(name) == *name).collect();
        assert_eq!(missing, Vec::<&str>::new());
    }

    #[test]
    fn a_name_outside_the_table_is_shown_as_it_is() {
        assert_eq!(ko("Sloop"), "슬루프");
        assert_eq!(ko("Unknown Thing"), "Unknown Thing");
    }
}

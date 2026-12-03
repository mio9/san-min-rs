//! 民族主義 —— 救國的第一步，是把四萬萬人化成一個國族。

use crate::FOUR_HUNDRED_MILLION;

/// 造成民族的天然力，聲明的順序就是孫文排的次序。(民族主義第一講)
///
/// 血統最大，生活次大，語言第三，宗教第四，風俗習慣第五。
/// 次序是義理的一部分，故不許重排；大小另以 [`Pillar::magnitude`] 表之。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Pillar {
    /// 血統：最大的一力。同種之人自然結合，不待教育。
    Bloodline,
    /// 生活：謀生方法相同者自然成一群（蒙古人以遊牧故，能統一歐亞）。
    Livelihood,
    /// 語言：通其語言則易於同化。
    Language,
    /// 宗教：同一信仰者相合。
    Religion,
    /// 風俗習慣：五者之中最小，然亦能結合民族。
    Customs,
}

/// 五力的次序是否自最大排至最小。次序是義理的一部分，故提出來可查。
pub const fn is_ranked() -> bool {
    let mut i = 1;
    while i < ORDER.len() {
        if ORDER[i].magnitude() >= ORDER[i - 1].magnitude() {
            return false;
        }
        i += 1;
    }
    true
}
/// 五力的次序，自最大至最小：血統 → 生活 → 語言 → 宗教 → 風俗習慣。
pub const ORDER: [Pillar; 5] = [
    Pillar::Bloodline,
    Pillar::Livelihood,
    Pillar::Language,
    Pillar::Religion,
    Pillar::Customs,
];

/// 五種天然力的有無。缺任何一種，便合不成一個民族。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NaturalForces {
    present: [bool; 5],
}

impl Pillar {
    /// 該力的等級：血統五，生活四，語言三，宗教二，風俗習慣一。
    pub const fn magnitude(self) -> u8 {
        5 - self as u8
    }
}

impl NaturalForces {
    /// 五力全備。
    pub const fn all() -> Self {
        NaturalForces { present: [true; 5] }
    }

    /// 去一力，以觀其不成民族。
    pub const fn missing(mut self, p: Pillar) -> Self {
        self.present[p as usize] = false;
        NaturalForces {
            present: self.present,
        }
    }

    pub const fn holds(&self, p: Pillar) -> bool {
        self.present[p as usize]
    }

    /// 五力俱全者才是王道造成的團體，才是民族。
    pub const fn forms_nation(&self) -> bool {
        let mut i = 0;
        while i < 5 {
            if !self.present[i] {
                return false;
            }
            i += 1;
        }
        true
    }
}

/// 中國是一個民族做一個國家，故稱「民族主義」於中國即是「國族主義」；
/// 一個國家之內有幾個民族的（如大英帝國），於義便不合。(民族主義第一講)
pub const fn nation_equals_state(peoples: &[&str]) -> bool {
    peoples.len() == 1
}

// ============================================================== 人口

/// 中國人口：乾隆以前曾調查過，此後便無統計，至今仍是四萬萬，不動。
pub const CHINA_POPULATION: f64 = 400_000_000.0;

/// 美國現在一萬萬，照百年十萬萬的漲法。
pub const USA_POPULATION: f64 = 100_000_000.0;

/// 百年之內各國人口增加的倍數。(民族主義第一講所引的統計)
pub const CENTURY_GROWTH: [(&str, f64); 6] = [
    ("美國", 10.0),
    ("俄國", 4.0),
    ("英國", 3.0),
    ("日本", 3.0),
    ("德國", 2.5),
    ("法國", 0.25),
];

/// 照倍數漲若干個百年。
pub fn project(population: f64, multiple: f64, centuries: u32) -> f64 {
    population * multiple.powi(centuries as i32)
}

/// 百年之後，這一國的人口是否超過靜止不變的四萬萬。
pub fn overtakes_china_in_one_century(now: f64, multiple: f64) -> bool {
    project(now, multiple, 1) > CHINA_POPULATION
}

/// 馬爾賽斯的學說：人口以幾何級數增加，物產以算術級數增加。(民族主義第二講)
///
/// 孫不取其「減少人口」的方子，因為中國地廣人稀；反而要獎勵生育。
pub const fn geometric(n: u32) -> u64 {
    1u64 << n
}

/// 同上，物產的算術級數。
pub const fn arithmetic(n: u32) -> u64 {
    n as u64 + 1
}

/// 法國獎勵生育的等級。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Reward {
    None,
    Prize,
    GrandPrize,
    /// 一胎雙生，格外有獎。
    ExtraPrize,
}

/// 生三子有獎，四五子大獎，雙胎格外有獎。(民族主義第二講)
pub const fn pronatal_reward(children: u8, twins: bool) -> Reward {
    if twins {
        Reward::ExtraPrize
    } else if children >= 4 {
        Reward::GrandPrize
    } else if children == 3 {
        Reward::Prize
    } else {
        Reward::None
    }
}

/// 男過三十不娶、女過二十不嫁者有罰。(同前)
pub const fn pronatal_penalty(age: u8, male: bool) -> bool {
    if male { age > 30 } else { age > 20 }
}

// ============================================================ 地位

/// 中國在列強眼中的地位。(民族主義第二講)
///
/// 聲明由輕至重：一國為主子 → 自寬稱半邊 → 各國都是主子、比殖民地更低。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// 殖民地：做一國的奴隸，主子尚有賑濟之責。
    Colony,
    /// 半殖民地：中國人自寬之語，實不如此。
    SemiColony,
    /// 次殖民地：孫文自造的名詞。做各國的奴隸，幾個國家都是主子，故誰也不認責任。
    SubColony,
}

impl Standing {
    /// 只有做一國奴隸時，主子於荒年尚有賑濟的責任。
    pub const fn master_owes_relief(self) -> bool {
        matches!(self, Standing::Colony)
    }

    /// 次殖民地比殖民地還低一級。
    pub const fn is_worse_than_colony(self) -> bool {
        matches!(self, Standing::SubColony)
    }
}

/// 中國自稱的地位 —— 自欺之語。
pub const FANCIED_STANDING: Standing = Standing::SemiColony;

/// 中國實際的地位。
pub const ACTUAL_STANDING: Standing = Standing::SubColony;

// ========================================================== 團結與戰爭

/// 中國人團結到哪一層。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Solidarity {
    /// 家族主義：只知一家。
    Family,
    /// 宗族主義：只知一姓。
    Clan,
    /// 國族主義：知有四萬萬人。
    Nation,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct People {
    pub population: u32,
    pub bound_by: Solidarity,
}

impl People {
    /// 一片散沙：各人很自由，卻合不成堅固的團體。
    ///
    /// 病因不是欠缺自由，是自由太多。(民族主義第三講)
    pub const fn is_scattered_sand(&self) -> bool {
        !matches!(self.bound_by, Solidarity::Nation)
    }

    /// 參加水和士敏土（革命主義），散沙便結成石頭。人數不動，團體全變。
    pub const fn consolidate(self) -> People {
        People {
            population: self.population,
            bound_by: Solidarity::Nation,
        }
    }
}

/// 中國人：四萬萬人，只知家族宗族。
pub const fn chinese() -> People {
    People {
        population: FOUR_HUNDRED_MILLION,
        bound_by: Solidarity::Family,
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WarAxis {
    /// 孫所否定的預言：白禍論、種族之爭。
    Race,
    /// 孫所預言的：同種之間的階級戰爭。
    Class,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct War {
    pub axis: WarAxis,
    /// 交戰兩方是否同種。
    pub foes_of_same_race: bool,
}

/// 將來的戰爭不是起於不同種之間，是起於同種之間 —— 被壓迫者對橫暴者。(民族主義第一講)
pub const fn predicted_world_war() -> War {
    War {
        axis: WarAxis::Class,
        foes_of_same_race: true,
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BlocCreed {
    /// 主張公理的一方。
    PublicReason,
    /// 主張強權的一方。
    PowerPolitics,
}

/// 兩個大方陣，各自把白種與黃種攙在一起，故戰爭不按種族劃線。(民族主義第一講)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Bloc {
    pub creed: BlocCreed,
    pub whites: bool,
    pub yellows: bool,
}

pub const BLOCS: [Bloc; 2] = [
    Bloc {
        creed: BlocCreed::PublicReason,
        whites: true,
        yellows: true,
    },
    Bloc {
        creed: BlocCreed::PowerPolitics,
        whites: true,
        yellows: true,
    },
];

/// 大同之治。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GreatUnion;

/// 濟弱扶傾、消滅帝國主義，才有大同；只講自強而不濟弱，得的是又一個帝國主義。(第六講)
pub const fn civilize(weak_aided: bool, imperialism_removed: bool) -> Option<GreatUnion> {
    if weak_aided && imperialism_removed {
        Some(GreatUnion)
    } else {
        None
    }
}

// ============================================================== 自由

pub struct Act {
    pub actor: u32,
    pub invades_other: bool,
}

/// 彌勒氏：一個人的自由，以不侵犯他人的自由為範圍，才是真自由。(民族主義第三講)
pub const fn is_true_freedom(a: &Act) -> bool {
    !a.invades_other
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Disease {
    /// 外國人批評中國人不懂自由 —— 與批評中國人是一片散沙互相矛盾。
    LacksFreedom,
    /// 孫所斷的病：自由太過，所以散成一片散沙。
    TooMuchFreedom,
}

/// 中國人的病不是欠缺自由。(民族主義第三講)
pub const fn chinese_disease() -> Disease {
    Disease::TooMuchFreedom
}

// ============================================================ 苦力比喻

/// 苦力的比喻（民族主義第四講）。
/// 苦力每天用竹槓挑東西；買呂宋彩票藏在竹槓內。中了頭彩（十萬元），
/// 喜到上天，便把竹槓投入海中。世界主義是彩票（可以發財），民族主義是竹槓（一個謀生的工具）。
/// 中了頭彩便丟竹槓，祖宗們便以為世界從此長太平；沒有民族主義，世界主義就不能發達。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Canepole {
    /// 關頭彩票是否藏在竹槓內（世界主義是否藏在民族主義之內）。
    pub has_ticket: bool,
    /// 竹槓是否投入海中（民族主義是否被丟棄）。
    pub thrown_away: bool,
}

impl Canepole {
    /// 世界主義實藏在民族主義之內：藏彩票的竹槓才握有世界主義的基礎。
    pub const fn holds_basis_for_worldism(&self) -> bool {
        self.has_ticket && !self.thrown_away
    }
}

/// 世界主義是從民族主義發生出來的，兩者缺一不可。
pub const fn worldism_needs_nationalism() -> bool {
    true
}

/// 中了頭彩而沒有丟竹槓：民族主義還在，中國仍可以得回那個頭彩。
pub const fn strong_power_can_recover_the_prize(
    lottery_won: bool,
    canepole_thrown_away: bool,
) -> bool {
    lottery_won && !canepole_thrown_away
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_forces_are_ranked_bloodline_first() {
        assert_eq!(Pillar::Bloodline.magnitude(), 5);
        assert_eq!(Pillar::Customs.magnitude(), 1);
        assert!(Pillar::Bloodline.magnitude() > Pillar::Livelihood.magnitude());
        assert!(is_ranked(), "ORDER 必須自最大排至最小，不可重排");
    }

    #[test]
    fn a_nation_needs_all_five_forces() {
        assert!(NaturalForces::all().forms_nation());
        for p in ORDER {
            let weakened = NaturalForces::all().missing(p);
            assert!(!weakened.forms_nation(), "缺{p:?}仍稱民族");
            assert!(!weakened.holds(p));
        }
    }

    #[test]
    fn one_people_one_state_is_the_chinese_case() {
        assert!(nation_equals_state(&["中國民族"]));
        assert!(!nation_equals_state(&[
            "英格蘭",
            "蘇格蘭",
            "愛爾蘭",
            "印度"
        ]));
    }

    #[test]
    fn china_stands_still_while_others_grow() {
        assert_eq!(project(CHINA_POPULATION, 1.0, 4), CHINA_POPULATION);
    }

    #[test]
    fn america_outstrips_china_within_a_century() {
        let usa = CENTURY_GROWTH[0];
        assert_eq!(usa.0, "美國");
        assert!(overtakes_china_in_one_century(USA_POPULATION, usa.1));
        let france = CENTURY_GROWTH[5];
        assert!(!overtakes_china_in_one_century(50_000_000.0, france.1));
    }

    #[test]
    fn population_outruns_produce_as_malthus_said() {
        assert!(geometric(10) > arithmetic(10));
    }

    #[test]
    fn france_bribes_births_and_taxed_bachelors() {
        assert_eq!(pronatal_reward(3, false), Reward::Prize);
        assert_eq!(pronatal_reward(5, false), Reward::GrandPrize);
        assert_eq!(pronatal_reward(2, false), Reward::None);
        assert_eq!(pronatal_reward(1, true), Reward::ExtraPrize);
        assert!(pronatal_penalty(31, true));
        assert!(!pronatal_penalty(29, true));
        assert!(pronatal_penalty(21, false));
        assert!(!pronatal_penalty(19, false));
    }

    #[test]
    fn semi_colony_is_the_euphemism_and_sub_colony_the_truth() {
        assert_ne!(FANCIED_STANDING, ACTUAL_STANDING);
        assert!(ACTUAL_STANDING.is_worse_than_colony());
        assert!(!Standing::Colony.is_worse_than_colony());
    }

    #[test]
    fn a_single_master_owes_relief_and_many_owe_none() {
        assert!(Standing::Colony.master_owes_relief());
        assert!(
            !ACTUAL_STANDING.master_owes_relief(),
            "幾個國家都是主子，便誰也不認賑濟之責"
        );
    }

    #[test]
    fn sand_becomes_stone_without_losing_a_soul() {
        let before = chinese();
        assert!(before.is_scattered_sand());
        let after = before.consolidate();
        assert!(!after.is_scattered_sand());
        assert_eq!(before.population, after.population);
    }

    #[test]
    fn the_next_war_is_a_class_war_not_a_race_war() {
        let w = predicted_world_war();
        assert_eq!(w.axis, WarAxis::Class);
        assert!(w.foes_of_same_race);
    }

    #[test]
    fn both_blocs_mix_the_races() {
        for b in BLOCS {
            assert!(b.whites && b.yellows, "{:?} 只含一色", b.creed);
        }
    }

    #[test]
    fn great_union_requires_aiding_the_weak() {
        assert!(civilize(true, true).is_some());
        assert!(civilize(false, true).is_none());
        assert!(civilize(true, false).is_none());
    }

    #[test]
    fn freedom_without_a_boundary_is_not_freedom() {
        assert!(is_true_freedom(&Act {
            actor: 1,
            invades_other: false
        }));
        assert!(!is_true_freedom(&Act {
            actor: 1,
            invades_other: true
        }));
    }

    #[test]
    fn the_chinese_disease_is_too_much_liberty() {
        assert_eq!(chinese_disease(), Disease::TooMuchFreedom);
    }
    #[test]
    fn the_canepole_holds_the_tickets_basis_for_worldism() {
        assert!(
            Canepole {
                has_ticket: true,
                thrown_away: false
            }
            .holds_basis_for_worldism()
        );
        assert!(
            !Canepole {
                has_ticket: true,
                thrown_away: true
            }
            .holds_basis_for_worldism()
        );
        assert!(
            !Canepole {
                has_ticket: false,
                thrown_away: false
            }
            .holds_basis_for_worldism()
        );
    }

    #[test]
    fn a_won_prize_without_the_canepole_thrown_away_recovers_the_prize() {
        assert!(strong_power_can_recover_the_prize(true, false));
        assert!(!strong_power_can_recover_the_prize(true, true));
        assert!(!strong_power_can_recover_the_prize(false, false));
        assert!(worldism_needs_nationalism());
    }
}

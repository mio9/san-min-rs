//! 民生主義 —— 民生就是人民的生活、社會的生存、國民的生計、群眾的生命。
//!
//! 民生主義就是社會主義，又名共產主義，即是大同主義。(第一講)
//! 注意：本義只有食、衣兩篇講完；住、行兩篇因商團叛亂與北伐中輟，未講。

use crate::FOUR_HUNDRED_MILLION;

/// 人生四個需要：食、衣、住、行。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Need {
    Food,
    Clothing,
    Shelter,
    Transit,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Remedy {
    /// 吃飯問題關係國家之生死存亡：德國因海口被封、全國餓死而敗於歐戰。
    GrainSecurity,
    /// 收回海關、自由增減稅率，使土布與洋布同價而後賤於洋布。
    TariffAutonomy,
}

/// 四種需要各有一個辦法；住、行兩篇未講，故無從給出辦法。
pub fn remedy(need: Need) -> Remedy {
    match need {
        Need::Food => Remedy::GrainSecurity,
        Need::Clothing => Remedy::TariffAutonomy,
        Need::Shelter => unimplemented!("住：民生主義未講之篇"),
        Need::Transit => unimplemented!("行：民生主義未講之篇"),
    }
}

/// 國民黨定的民生主義辦法。只有兩個，而且要緊的就是這兩個。(第二講)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Measure {
    /// 平均地權。
    AverageLandRights,
    /// 節制資本。
    RegulateCapital,
}

pub const TWO_MEASURES: [Measure; 2] = [Measure::AverageLandRights, Measure::RegulateCapital];

/// 兩個辦法完全做到，民生問題才算解決；缺一便是未解決。
pub fn solves_livelihood(adopted: &[Measure]) -> bool {
    TWO_MEASURES.iter().all(|m| adopted.contains(m))
}

/// 社會歷史的重心是什麼。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Centre {
    /// 馬克思所定：物質是歷史的重心（自比牛頓定地心引力）。
    Matter,
    /// 孫所定：民生才是社會歷史的中心。(第二講)
    Livelihood,
}

pub const fn centre_of_history() -> Centre {
    Centre::Livelihood
}

pub const fn marx_centre_of_history() -> Centre {
    Centre::Matter
}

/// 社會主義內部的兩派。(第二講)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Method {
    /// 激烈派：馬克思主張農工專制，用革命手段。
    RevolutionaryDictatorship,
    /// 別一派：政治運動與妥協的和平辦法。
    PeacefulCompromise,
}

/// 民生主義不圖一階級的幸福，圖四萬萬人的幸福 —— 這才是博愛。
pub const fn benefits_all_the_people(beneficiaries: u32) -> bool {
    beneficiaries >= FOUR_HUNDRED_MILLION
}

// ============================================================== 機器

/// 做工所用的力。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Power {
    Human,
    /// 天然力：汽力、電力，機器代之。
    Natural,
}

/// 發明了機器，人類便不用人力而用天然力做工，生產力忽然增加，社會問題因此發生。(第一講)
pub const fn power_after_machines(machines_invented: bool) -> Power {
    if machines_invented {
        Power::Natural
    } else {
        Power::Human
    }
}

/// 社會問題是不是隨機器而來。
pub const fn social_problem_arises(machines_invented: bool) -> bool {
    machines_invented
}

// ============================================================ 四種社會經濟進化

/// 歐美近年來之經濟進化可分作四種（民生主義第一講）。
///
/// 第一是社會與工業之改良；第二是運輸與交通事業收歸公有；第三是直接徵稅；
/// 第四是分配之社會化。這四種都是用改良的方法進化出來的；
/// 不是階級戰爭（馬克思以為），是由於社會上大多數的經濟利益相調和。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Advance {
    /// 社會與工業之改良：政府改良工人教育、保護衛生、改良工廠機器。
    SocietyIndustry,
    /// 運輸與交通事業收歸公有：電車、火車、輪船、郵政、電政皆由政府辦理。
    Transport,
    /// 直接徵稅：累進稅率，多征資本家的所得稅和遺產稅。
    DirectTax,
    /// 分配之社會化：消費合作社、市政府供貨（水電、麵包、牛奶、牛油等食物）。
    Distribution,
}

/// 四種社會經濟進化的全體。
pub const FOUR_ADVANCES: [Advance; 4] = [
    Advance::SocietyIndustry,
    Advance::Transport,
    Advance::DirectTax,
    Advance::Distribution,
];

// ============================================================== 稅負

/// 稅率：「值百抽幾」，以值一百元的貨為本。
pub type Rate = f64;

/// 值百抽五：不平等條約鎖死的進口海關稅，中國自己動不得。
pub const TREATY_CUSTOMS: Rate = 5.0;

/// 值百抽二點五：外國貨入內地，一次釐金的稅率。
pub const LIKIN_GATE: Rate = 2.5;

/// 美國護護本國工業，對英國貨曾行值百抽五十。
pub const AMERICAN_PROTECTION: Rate = 50.0;

/// 日本對中國貨值百抽三十。
pub const JAPANESE_TARIFF_ON_CHINESE_GOODS: Rate = 30.0;

/// 一匹布從口岸到市面所納的稅。
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Burden {
    pub customs: Rate,
    /// 過幾道關卡便抽幾次釐金。
    pub likin_gates: u8,
}

impl Burden {
    /// 合共值百抽幾。
    pub const fn total(self) -> Rate {
        self.customs + self.likin_gates as Rate * LIKIN_GATE
    }
}

/// 洋紗洋布：海關值百抽五，入內地再抽一次釐金，合共值百抽七點五。
pub const FOREIGN: Burden = Burden {
    customs: TREATY_CUSTOMS,
    likin_gates: 1,
};

/// 土布：本國貨也要納值百抽五，而且過一道關抽一道釐金，動輒十幾二十道。
///
/// 故「中國不獨沒有保護稅法，並且是加重土貨的稅去保護洋貨」。
pub const fn native(likin_gates: u8) -> Burden {
    Burden {
        customs: TREATY_CUSTOMS,
        likin_gates,
    }
}

/// 手工織布敵不過洋布：不是手工笨，是稅負重。
pub const fn handicraft_is_killed_by_tax(likin_gates: u8) -> bool {
    native(likin_gates).total() > FOREIGN.total()
}

/// 稅負直接加在價上：同值的貨，土布到市面便貴，人民自然買洋布。
pub const fn shelf_price(cost: Rate, b: Burden) -> Rate {
    cost * (100.0 + b.total()) / 100.0
}

/// 收回海關之後，進口稅由我自己定。
pub const fn import_price(cost: Rate, duty: Rate) -> Rate {
    cost * (100.0 + duty) / 100.0
}

/// 稅率由誰定。(民族主義、民生主義 alike：不打破條約便由不得中國)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Tariff {
    /// 由條約定：值百抽五，動不得。
    ByTreaty,
    /// 由我自己定：可增可減。
    BySelf,
}

/// 打破不平等條約、收回海關，才有自主的稅率。
pub const fn tariff_authority(treaty_broken: bool, customs_recovered: bool) -> Tariff {
    if treaty_broken && customs_recovered {
        Tariff::BySelf
    } else {
        Tariff::ByTreaty
    }
}

/// 抵制洋貨能不能持久，只看土貨是否不貴於洋貨。
///
/// 一家穿洋布歲費三十元，穿土布歲費五六十元，與經濟原則相反，
/// 出於愛國心一時為之則可，持久則不能。同價是正當辦法，賤於洋布則穩勝。
pub const fn boycott_is_stable(cheapest_foreign: Rate, native: Rate) -> bool {
    native <= cheapest_foreign
}

// ============================================================== 穿衣

/// 衣服的作用。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Role {
    /// 護體。
    Protect,
    /// 彰身（美觀）。
    Adorn,
    /// 等差：分辨等級，階級削平之後便無所用。
    Rank,
    /// 方便：不礙作工。
    Convenience,
}

/// 衣服作用的歷史上四種：護體、彰身、等差，加上民眾需要的方便。
pub const FOUR_ROLES: [Role; 4] = [Role::Protect, Role::Adorn, Role::Rank, Role::Convenience];

/// 民眾需要的完全衣服：能護體、能美觀、又不礙作工。
pub const PERFECT_FOR_THE_PEOPLE: [Role; 3] = [Role::Protect, Role::Adorn, Role::Convenience];

/// 是否完美之衣。
pub fn is_perfect(worn: &[Role]) -> bool {
    PERFECT_FOR_THE_PEOPLE.iter().all(|r| worn.contains(r))
}

/// 階級削平之後，「等差」一作用便廢。(民權發達故也)
///
/// 例外：大多數國家的陸海軍，仍用衣飾為等級之符號。(民生主義第四講）
/// shortcut: 此函式只反映普羅大眾；完美之衣的定義仍不含等差。
pub const fn rank_role_survives(classes_undone: bool) -> bool {
    !classes_undone
}

/// 穿衣的材料四種。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Fiber {
    Silk,
    Hemp,
    Cotton,
    Wool,
}

pub const FOUR_FIBERS: [Fiber; 4] = [Fiber::Silk, Fiber::Hemp, Fiber::Cotton, Fiber::Wool];

/// 一項材料的進出。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Trade {
    /// 出口的是原料（如帶皮的散毛）。
    pub exports_raw: bool,
    /// 進口的是製成品（如絨呢）。
    pub imports_finished: bool,
}

/// 出口原料、進口製成品，利權便落在外國手裏。
pub const fn drains_profit(t: &Trade) -> bool {
    t.exports_raw && t.imports_finished
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_measures_are_indivisible() {
        assert!(solves_livelihood(&TWO_MEASURES));
        assert!(!solves_livelihood(&[Measure::AverageLandRights]));
        assert!(!solves_livelihood(&[Measure::RegulateCapital]));
        assert!(!solves_livelihood(&[]));
    }

    #[test]
    fn livelihood_not_matter_is_the_centre_of_history() {
        assert_eq!(centre_of_history(), Centre::Livelihood);
        assert_eq!(marx_centre_of_history(), Centre::Matter);
        assert_ne!(centre_of_history(), marx_centre_of_history());
    }

    #[test]
    fn fraternity_benefits_everyone_not_one_class() {
        assert!(benefits_all_the_people(FOUR_HUNDRED_MILLION));
        assert!(
            !benefits_all_the_people(FOUR_HUNDRED_MILLION / 2),
            "只圖一半人，不是博愛"
        );
    }

    #[test]
    fn machines_move_labour_from_hands_to_nature_and_bring_the_social_question() {
        assert_eq!(power_after_machines(true), Power::Natural);
        assert_eq!(power_after_machines(false), Power::Human);
        assert!(social_problem_arises(true));
        assert!(!social_problem_arises(false));
    }

    #[test]
    fn foreign_cloth_pays_seven_and_a_half_in_all() {
        assert_eq!(FOREIGN.total(), 7.5);
    }

    #[test]
    fn native_cloth_is_taxed_to_death_by_likin_gates() {
        assert_eq!(native(1).total(), FOREIGN.total());
        assert!(!handicraft_is_killed_by_tax(1), "同等稅負時手工不死");
        assert_eq!(native(2).total(), 10.0);
        assert!(handicraft_is_killed_by_tax(2));
        assert!(handicraft_is_killed_by_tax(20));
        assert!(shelf_price(100.0, native(4)) > shelf_price(100.0, FOREIGN));
    }

    #[test]
    fn tariff_is_not_chinas_until_treaties_and_customs_are_both_recovered() {
        assert_eq!(tariff_authority(false, false), Tariff::ByTreaty);
        assert_eq!(tariff_authority(true, false), Tariff::ByTreaty);
        assert_eq!(tariff_authority(false, true), Tariff::ByTreaty);
        assert_eq!(tariff_authority(true, true), Tariff::BySelf);
    }

    #[test]
    fn patriotism_alone_cannot_pay_twice_as_much_for_cloth() {
        assert!(!boycott_is_stable(30.0, 55.0), "土布貴近一倍，抵制不能持久");
        assert!(boycott_is_stable(30.0, 30.0), "同價是正當辦法");
        assert!(boycott_is_stable(30.0, 20.0), "土布更賤則穩勝");
    }

    #[test]
    fn a_protective_tariff_makes_the_boycott_stable() {
        let foreign = import_price(30.0, AMERICAN_PROTECTION);
        assert_eq!(foreign, 45.0);
        assert!(boycott_is_stable(foreign, 30.0));
        assert!(import_price(30.0, JAPANESE_TARIFF_ON_CHINESE_GOODS) > 30.0);
    }

    #[test]
    fn perfect_clothes_for_the_people_drop_the_rank_role() {
        assert!(is_perfect(&PERFECT_FOR_THE_PEOPLE));
        assert!(!is_perfect(&[Role::Protect, Role::Adorn, Role::Rank]));
        assert_eq!(FOUR_ROLES.len(), 4);
        assert!(rank_role_survives(false));
        assert!(!rank_role_survives(true));
    }

    #[test]
    fn four_fibers_and_the_wool_trade() {
        assert_eq!(FOUR_FIBERS.len(), 4);
        assert!(FOUR_FIBERS.contains(&Fiber::Wool));
        assert!(drains_profit(&Trade {
            exports_raw: true,
            imports_finished: true
        }));
        assert!(!drains_profit(&Trade {
            exports_raw: true,
            imports_finished: false
        }));
    }

    #[test]
    #[should_panic(expected = "未講之篇")]
    fn shelter_is_unfinished_business() {
        let _ = remedy(Need::Shelter);
    }

    #[test]
    #[should_panic(expected = "未講之篇")]
    fn transit_is_unfinished_business() {
        let _ = remedy(Need::Transit);
    }

    #[test]
    fn four_social_economic_advances_are_liberal_not_revolutionary() {
        assert_eq!(FOUR_ADVANCES.len(), 4);
        assert_eq!(FOUR_ADVANCES[0], Advance::SocietyIndustry);
        assert_eq!(FOUR_ADVANCES[1], Advance::Transport);
        assert_eq!(FOUR_ADVANCES[2], Advance::DirectTax);
        assert_eq!(FOUR_ADVANCES[3], Advance::Distribution);
    }
}

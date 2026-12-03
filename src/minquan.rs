//! 民權主義 —— 把「管理政府的力量」留在人民手裏，把「管理眾人之事」交給政府。

/// 政就是眾人之事，政權就是民權，是管理政府的力量。(民權主義第一講)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PopularRight {
    /// 選舉權：放官吏出去。
    Suffrage,
    /// 罷免權：把官吏調回來。
    Recall,
    /// 創製權：自己決定一種法律，交到政府去執行。
    Initiative,
    /// 復決權：修改舊法律，廢止之。
    Referendum,
}

/// 四個民權。缺一個便不是充分的民權。
pub const ALL_RIGHTS: [PopularRight; 4] = [
    PopularRight::Suffrage,
    PopularRight::Recall,
    PopularRight::Initiative,
    PopularRight::Referendum,
];

/// 治就是管理眾人之事，治權就是政府權，是政府本身的力量。(民權主義第一講)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GovernmentPower {
    Executive,
    Legislative,
    Judicial,
    /// 考試權：中國幾千年自有之制，拔取真才；英國後來師其意。
    Examination,
    /// 監察權：即彈劾權，糾察官吏。
    Censorate,
}

/// 五個治權，即五權憲法。
pub const ALL_POWERS: [GovernmentPower; 5] = [
    GovernmentPower::Executive,
    GovernmentPower::Legislative,
    GovernmentPower::Judicial,
    GovernmentPower::Examination,
    GovernmentPower::Censorate,
];

/// 孟德斯鳩的三權。美國行的只是這三個。
pub const MONTESQUIEU_THREE: [GovernmentPower; 3] = [
    GovernmentPower::Executive,
    GovernmentPower::Legislative,
    GovernmentPower::Judicial,
];

impl GovernmentPower {
    /// 監察權就是彈劾權。
    pub const fn is_impeachment(self) -> bool {
        matches!(self, GovernmentPower::Censorate)
    }

    /// 考試、監察二權是中國固有的，非外來。
    pub const fn is_chinese_legacy(self) -> bool {
        matches!(
            self,
            GovernmentPower::Examination | GovernmentPower::Censorate
        )
    }
}

/// 三權之外要添的，正是中國固有的那兩個。
pub const ADDITIONS: [GovernmentPower; 2] =
    [GovernmentPower::Examination, GovernmentPower::Censorate];

/// 人民手上的權與政府手上的能，合共九個；九個彼此平衡，民權問題才算真解決。
pub const fn total_powers() -> usize {
    ALL_RIGHTS.len() + ALL_POWERS.len()
}

/// 四個民權全數實行，才算是充分的民權、徹底的直接民權，才叫做全民政治 ——
/// 用四萬萬人來做皇帝。(民權主義第一講)
pub fn is_full_politics(held: &[PopularRight]) -> bool {
    ALL_RIGHTS.iter().all(|r| held.contains(r))
}

/// 選舉了議員之後便不能夠再問：這是間接民權，即代議政體。
pub fn is_indirect(held: &[PopularRight]) -> bool {
    !held.is_empty() && !is_full_politics(held)
}

/// 五權憲法：五個治權俱備，不是三權分立。
pub fn is_five_power_constitution(exercised: &[GovernmentPower]) -> bool {
    ALL_POWERS.iter().all(|p| exercised.contains(p))
}

/// 權與能分開的兩方。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Ruler {
    pub name: &'static str,
    /// 有權：做皇帝的地位。
    pub holds_sovereignty: bool,
    /// 有能：治事的本領。
    pub has_ability: bool,
}

/// 阿斗做皇帝：有權無能。
pub const ADOU: Ruler = Ruler {
    name: "阿斗",
    holds_sovereignty: true,
    has_ability: false,
};

/// 諸葛亮做丞相：有能無權。
pub const ZHUGE_LIANG: Ruler = Ruler {
    name: "諸葛亮",
    holds_sovereignty: false,
    has_ability: true,
};

/// 人民是工程師，政府是機器：一有權、一有能，互補而不相奪。(民權主義第三講)
pub const fn divides_power_from_ability(sovereign: Ruler, minister: Ruler) -> bool {
    sovereign.holds_sovereignty
        && !sovereign.has_ability
        && minister.has_ability
        && !minister.holds_sovereignty
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Government {
    /// 萬能：能力充到極點。
    pub omnipotent: bool,
    /// 是否由人民管理。
    pub managed_by_people: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// 最怕：萬能而人民不能管理。
    Feared,
    /// 最希望：萬能而為人民所用。
    Hoped,
    /// 人民能管理，政府卻無能可用。
    Weak,
    /// 無能又無人管理。
    Tolerated,
}

/// 政府不怕萬能，怕的是萬能而無人管理。(民權主義第一講)
pub const fn judge(g: Government) -> Verdict {
    match (g.omnipotent, g.managed_by_people) {
        (true, false) => Verdict::Feared,
        (true, true) => Verdict::Hoped,
        (false, true) => Verdict::Weak,
        (false, false) => Verdict::Tolerated,
    }
}

/// 政府越萬能，人民手上的權越要推足，否則失衡。
pub fn is_balanced(g: Government, rights_held: &[PopularRight]) -> bool {
    !g.omnipotent || is_full_politics(rights_held)
}

/// 不平等有兩種。革命要打破的是人為的那一種。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Inequality {
    /// 人為的不平等：政治地位上的壓迫，革命的對象。
    Artificial,
    /// 天生才性的不平等：打破不了，也不該打破。
    Natural,
}

/// 革命始意的對象。(民權主義第二講)
pub const REVOLUTION_TARGET: Inequality = Inequality::Artificial;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Equality {
    /// 「人人天生平等」：學者假造的平等，作為事實則不可能。
    Abstract,
    /// 真平等：政治地位上的平等。
    Political,
}

/// 真平等是政治地位上的平等，不是天生才性上的平等。(民權主義第二講)
pub const fn true_equality() -> Equality {
    Equality::Political
}

/// 「天賦人權」的用途。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Use {
    /// 對抗君主專制的武器，革命時候用它。
    Weapon,
    /// 一件可依據的事實。
    Fact,
}

/// 天賦人权是學者為打倒君主專制而造的話，是武器，不是事實。(民權主義第二講)
pub const fn role_of_natural_rights() -> Use {
    Use::Weapon
}

// ============================================================ 三種人

/// 先知先覺 / 後知後覺 / 不知不覺（民權主義第1講）。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Awakening {
    /// 先知先覺（發明家）：絕頂聰明，凡見一件事便能想出許多道理。
    Leading,
    /// 後知後覺（宣傳家）：次一等聰明，自己不能創造發明，只能跟隨摹仿。
    Aware,
    /// 不知不覺（實行家）：更次的聰明，凡事雖有人指教他，他也不能知，只能去行。
    Unconscious,
}

/// 三種人的全體。
pub const THREE_AWAKENINGS: [Awakening; 3] =
    [Awakening::Leading, Awakening::Aware, Awakening::Unconscious];

/// 各自在政治運動中所負責的事:先知先覺是發起人，後知後覺是贊成人，不知不覺是實行者。
/// 「世界上如果沒有先知先覺，便沒有發起人，沒有後知後覺便沒有贊成人，沒有不知不覺便沒有實行的人。」
pub const fn arousal_role(a: Awakening) -> &'static str {
    match a {
        Awakening::Leading => "發起人",
        Awakening::Aware => "贊成人",
        Awakening::Unconscious => "實行者",
    }
}

/// 天下事業的進步都是靠實行，所以世界上進步的責任都在第三種人的身上。
pub const fn is_responsible_for_progress(a: Awakening) -> bool {
    matches!(a, Awakening::Unconscious)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_rights_make_direct_democracy_and_any_less_is_delegates() {
        assert!(is_full_politics(&ALL_RIGHTS));
        let three = [
            PopularRight::Suffrage,
            PopularRight::Recall,
            PopularRight::Initiative,
        ];
        assert!(!is_full_politics(&three));
        assert!(is_indirect(&three), "缺復決權便是代議政體");
        assert!(!is_indirect(&[]));
    }

    #[test]
    fn nine_powers_balanced() {
        assert_eq!(total_powers(), 9);
    }

    #[test]
    fn five_powers_are_more_than_montesquieu_three() {
        assert!(is_five_power_constitution(&ALL_POWERS));
        assert!(
            !is_five_power_constitution(&MONTESQUIEU_THREE),
            "三權分立不是五權憲法"
        );
        for p in ADDITIONS {
            assert!(p.is_chinese_legacy(), "{p:?} 不是中國固有的");
            assert!(!MONTESQUIEU_THREE.contains(&p));
        }
        assert!(GovernmentPower::Censorate.is_impeachment());
        assert!(!GovernmentPower::Judicial.is_impeachment());
    }

    #[test]
    fn sovereignty_and_ability_are_held_apart() {
        assert!(divides_power_from_ability(ADOU, ZHUGE_LIANG));
        assert!(!divides_power_from_ability(ZHUGE_LIANG, ADOU));
        let both = Ruler {
            name: "兼有權能者",
            holds_sovereignty: true,
            has_ability: true,
        };
        assert!(!divides_power_from_ability(both, ZHUGE_LIANG));
    }

    #[test]
    fn the_feared_and_the_hoped_are_the_same_government() {
        assert_eq!(
            judge(Government {
                omnipotent: true,
                managed_by_people: false
            }),
            Verdict::Feared
        );
        assert_eq!(
            judge(Government {
                omnipotent: true,
                managed_by_people: true
            }),
            Verdict::Hoped
        );
        assert_eq!(
            judge(Government {
                omnipotent: false,
                managed_by_people: true
            }),
            Verdict::Weak
        );
        assert_eq!(
            judge(Government {
                omnipotent: false,
                managed_by_people: false
            }),
            Verdict::Tolerated
        );
    }

    #[test]
    fn an_omnipotent_government_demands_all_four_rights() {
        let omnipotent = Government {
            omnipotent: true,
            managed_by_people: true,
        };
        assert!(is_balanced(omnipotent, &ALL_RIGHTS));
        assert!(
            !is_balanced(omnipotent, &[PopularRight::Suffrage]),
            "萬能政府只靠選舉權管不住"
        );
        let weak = Government {
            omnipotent: false,
            managed_by_people: true,
        };
        assert!(is_balanced(weak, &[PopularRight::Suffrage]));
    }

    #[test]
    fn revolution_breaks_artificial_not_natural_inequality() {
        assert_eq!(REVOLUTION_TARGET, Inequality::Artificial);
        assert_ne!(REVOLUTION_TARGET, Inequality::Natural);
    }

    #[test]
    fn equality_is_political_and_natural_rights_is_only_a_lease() {
        assert_eq!(true_equality(), Equality::Political);
        assert_ne!(true_equality(), Equality::Abstract);
        assert_eq!(role_of_natural_rights(), Use::Weapon);
    }
    #[test]
    fn three_aroused_up_are_creator_supporter_executor() {
        assert_eq!(THREE_AWAKENINGS.len(), 3);
        assert_eq!(arousal_role(Awakening::Leading), "發起人");
        assert_eq!(arousal_role(Awakening::Aware), "贊成人");
        assert_eq!(arousal_role(Awakening::Unconscious), "實行者");
    }

    #[test]
    fn progress_belongs_to_the_third_kind_of_man() {
        assert!(is_responsible_for_progress(Awakening::Unconscious));
        assert!(!is_responsible_for_progress(Awakening::Leading));
        assert!(!is_responsible_for_progress(Awakening::Aware));
    }
}

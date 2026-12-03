#![doc = include_str!("../README.md")]
//! 三民主義 —— 孫文 1924 年演講、1925 年刊行（公版）。
//!
//! 這裡不存全文，只把義理寫成結構：主義是一條類型鏈，民族的力有次序，
//! 政權與治權分屬兩方，民生主義的稅負是一道算式。每條都是可執行、可測的。
//! 原稿全文見同目錄 `三民主義.txt`；本文只引章，不抄文。

pub mod minquan;
pub mod minsheng;
pub mod minzu;

/// 四萬萬 —— 三民主義要圖其幸福的對象（民生主義第一講）。
///
/// 此數為滿清乾隆時候調查得來的：乾隆後無調查，孫文仍承認「將及二百年，還是四萬萬」。
/// 博愛的口號是「圖四萬萬人幸福」，故此常數不變。（民權主義第二講）
pub const FOUR_HUNDRED_MILLION: u32 = 400_000_000;

/// 民生主義講稿的「目前」人口：三萬萬一千萬。（每年餓死千萬，民窮財盡。）
///
/// 與民族主義口號的「四萬萬」為同一口徑的不同歷史處理，兩者皆保留，不混用。
pub const CURRENT_POPULATION: u32 = 310_000_000;

// ================================================================ 主義

/// 主義就是一種思想、一種信仰、一種力量。(民族主義第一講)
///
/// 鏈上每一段都是另一種類型，所以跳不過去：沒有貫通的思想生不出信仰，
/// 沒有信仰的力量也無從成立主義。
pub struct Inquiry;

/// 研究道理之後最先發生的東西。未貫通則止於此。
pub struct Thought {
    penetrated: bool,
}

/// 思想貫通之後的狀態。
pub struct Belief;

/// 信仰生出的力量。
pub struct Momentum;

/// 完全成立的主義。只能由 `Momentum` 得出，故未生力量的東西不配叫主義。
pub struct Creed {
    _private: (),
}

impl Inquiry {
    /// 研究當中的道理，最先發生思想。
    pub fn study(self) -> Thought {
        Thought { penetrated: false }
    }
}

impl Thought {
    /// 把道理想通。
    pub fn with_penetration(mut self) -> Self {
        self.penetrated = true;
        self
    }

    /// 思想貫通了以後，便起信仰；沒有貫通，就沒有信仰。
    pub fn penetrate(self) -> Option<Belief> {
        self.penetrated.then_some(Belief)
    }
}

impl Belief {
    /// 有了信仰，就生出力量。
    pub fn energize(self) -> Momentum {
        Momentum
    }
}

impl Momentum {
    /// 然後完全成立。
    pub fn establish(self) -> Creed {
        Creed { _private: () }
    }
}

/// 三民主義就是救國主義：它是一條走得通的主義鏈，不是一句口號。
pub fn creed_of_three_principles() -> Creed {
    Inquiry
        .study()
        .with_penetration()
        .penetrate()
        .expect("三民主義的道理是貫通了的")
        .energize()
        .establish()
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Principle {
    /// 民族主義
    National,
    /// 民權主義
    Rights,
    /// 民生主義
    Livelihood,
}

impl Principle {
    pub const ALL: [Principle; 3] = [
        Principle::National,
        Principle::Rights,
        Principle::Livelihood,
    ];

    /// 主義所許的那一樣東西（民權主義第二講）。
    pub const fn promise(self) -> &'static str {
        match self {
            Principle::National => "國家自由",
            Principle::Rights => "人民在政治地位上平等",
            Principle::Livelihood => "圖四萬萬人幸福，就是博愛",
        }
    }
}

/// 法國大革命的口號，與三民主義一一相當。(民權主義第二講)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FrenchSlogan {
    /// 自由
    Liberty,
    /// 平等
    Equality,
    /// 博愛
    Fraternity,
}

impl FrenchSlogan {
    /// 自由對民族主義，平等對民權主義，博愛對民生主義。
    pub const fn principle(self) -> Principle {
        match self {
            FrenchSlogan::Liberty => Principle::National,
            FrenchSlogan::Equality => Principle::Rights,
            FrenchSlogan::Fraternity => Principle::Livelihood,
        }
    }
}

// ============================================================ 進化與壓力

/// 世界中的進化力：天然力，加上人為的政治力與經濟力。(民族主義第二講)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Force {
    /// 天然力：水災、瘟疫、風土，其來緩。
    Natural,
    /// 政治力：不平等條約、領事裁判權、駐軍，人為而烈。
    Political,
    /// 經濟力：漏巵、外匯、外銀行，人為而最烈。
    Economic,
}

impl Force {
    /// 政治力和經濟力都是人為的力。
    pub const fn is_artificial(self) -> bool {
        !matches!(self, Force::Natural)
    }

    /// 人為力比較天然力還要快而且烈。
    pub const fn violence(self) -> u8 {
        match self {
            Force::Natural => 1,
            Force::Political => 3,
            Force::Economic => 4,
        }
    }
}

/// 只有天然力壓迫的民族，可支持一百年。
pub const NATURAL_ONLY_YEARS: u32 = 100;

/// 添了政治力與經濟力，就很難渡過十年 —— 「在這十年之內，就是中國民族的生死關頭」。
pub const ARTIFICIAL_YEARS: u32 = 10;

/// 一個民族在這些壓力之下能否撐到 `years` 年。(民族主義第二講)
pub fn endures(pressures: &[Force], years: u32) -> bool {
    let limit = if pressures.iter().any(|f| f.is_artificial()) {
        ARTIFICIAL_YEARS
    } else {
        NATURAL_ONLY_YEARS
    };
    years <= limit
}

/// 造成團體的兩條路。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mandate {
    /// 王道：天然力造成的，是民族。
    Kingly,
    /// 霸道：武力造成的，是國家。
    Hegemonic,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Collective {
    /// 民族：以天然力結合，不靠武力也不散。
    Nation,
    /// 國家：以武力結合，一失武力即散（如香港、印度之屬英）。
    State,
}

/// 用王道造成的團體便是民族，用霸道造成的團體便是國家。(民族主義第一講)
pub const fn bind(by: Mandate) -> Collective {
    match by {
        Mandate::Kingly => Collective::Nation,
        Mandate::Hegemonic => Collective::State,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_creed_is_thought_then_belief_then_force() {
        let _creed = creed_of_three_principles();
    }

    #[test]
    fn unpenetrated_thought_raises_no_belief() {
        assert!(Inquiry.study().penetrate().is_none());
    }

    #[test]
    fn each_principle_takes_up_one_french_slogan() {
        let mapped: Vec<Principle> = [
            FrenchSlogan::Liberty,
            FrenchSlogan::Equality,
            FrenchSlogan::Fraternity,
        ]
        .iter()
        .copied()
        .map(FrenchSlogan::principle)
        .collect();
        for p in Principle::ALL {
            assert!(mapped.contains(&p), "{p:?} 無所屬的口號");
        }
    }

    #[test]
    fn natural_pressure_only_buys_a_century() {
        assert!(endures(&[Force::Natural], NATURAL_ONLY_YEARS));
        assert!(!endures(&[Force::Natural], NATURAL_ONLY_YEARS + 1));
    }

    #[test]
    fn political_and_economic_pressure_are_deadly_within_ten_years() {
        let all_three = [Force::Natural, Force::Political, Force::Economic];
        assert!(endures(&all_three, ARTIFICIAL_YEARS));
        assert!(!endures(&all_three, ARTIFICIAL_YEARS + 1));
        assert!(Force::Political.is_artificial() && Force::Economic.is_artificial());
        assert!(!Force::Natural.is_artificial());
        assert!(Force::Economic.violence() > Force::Natural.violence());
    }

    #[test]
    fn kingly_way_makes_a_nation_and_hegemonic_way_makes_a_state() {
        assert_eq!(bind(Mandate::Kingly), Collective::Nation);
        assert_eq!(bind(Mandate::Hegemonic), Collective::State);
    }

    #[test]
    fn the_two_population_figures_are_distinguished() {
        let current = CURRENT_POPULATION;
        let tribute = FOUR_HUNDRED_MILLION;
        assert!(current < tribute);
        assert_eq!(current, 310_000_000);
    }
}

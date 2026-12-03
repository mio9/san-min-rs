# 三民主義

孫文《三民主義》的 Rust 實現。這是一份以**類型與函數**表達義理的文件，來自於全文，但因性質有異必然會產生不同之處；
主義是一條只能按序走的類型鏈，民族的天然力有大小，政權與治權分屬兩方，民生主義的稅負是一道算式。每一條命題都配一個測試，所以「主義」二字在這種意義上可以 `cargo test`。

> https://www.threads.com/@mustang_yhl/post/DgZHwzjGFaM 孫中山相隔百年《三民主義》成功用RUST重寫

## 概覽

> 三民主義就是救國主義。（民族主義第一講）

| 主義 | 對象 | 一句話 | 模組 |
| --- | --- | --- | --- |
| 民族主義 | 國家自由 | 把四萬萬人從一片散沙化成一個國族，先獨立，再濟弱扶傾 | [`minzu`](src/minzu.rs) |
| 民權主義 | 人民在政治地位上平等 | 四個民權歸人民，五個治權歸政府，九個權彼此平衡 | [`minquan`](src/minquan.rs) |
| 民生主義 | 圖四萬萬人幸福（博愛） | 平均地權、節制資本；先有四萬萬人有飯穿布 | [`minsheng`](src/minsheng.rs) |

法國大革命的口號與三主義一一對應（民權主義第二講）：自由→民族，平等→民權，博愛→民生。

## 安裝與使用

無依賴，`edition = "2024"`，單一 crate。識別詞以英文（便於輸入與工具鏈），術語原文保留在文件註解與測試訊息中。

```shell
cargo build
cargo test
```

## 範例

### 主義鏈

```rust
use san_min::{creed_of_three_principles, Inquiry, Principle, FrenchSlogan};

// 主義就是一種思想、一種信仰、一種力量：缺一段便不配叫主義。
let _creed = creed_of_three_principles();
assert!(Inquiry.study().penetrate().is_none()); // 思想未貫通，便生不出信仰

// 三個主義各接一句法國口號
assert_eq!(FrenchSlogan::Liberty.principle(), Principle::National);
assert_eq!(FrenchSlogan::Equality.principle(), Principle::Rights);
assert_eq!(FrenchSlogan::Fraternity.principle(), Principle::Livelihood);
```

### 民族主義

```rust
use san_min::minzu::*;

// 血統最大，生活次大，語言第三，宗教第四，風俗習慣第五；缺一種便合不成民族。
assert!(Pillar::Bloodline.magnitude() > Pillar::Livelihood.magnitude());
assert!(is_ranked());
assert!(NaturalForces::all().forms_nation());
assert!(!NaturalForces::all().missing(Pillar::Customs).forms_nation());

// 人口：中國四萬萬不動，列強按百年倍數漲 —— 美國一萬萬十年後就超過中國。
assert!(overtakes_china_in_one_century(USA_POPULATION, 10.0));
assert!(!overtakes_china_in_one_century(50_000_000.0, 0.25)); // 法國只加四分一

// 「半殖民地」是自慰之詞，次殖民地才是實情：主子不止一個，便沒人認賑濟的責。
assert_eq!(FANCIED_STANDING, Standing::SemiColony);
assert_eq!(ACTUAL_STANDING, Standing::SubColony);
assert!(!ACTUAL_STANDING.master_owes_relief());

// 一片散沙：病在自由太多，不在沒有自由。
let sand = chinese();
assert!(sand.is_scattered_sand());
let stone = sand.consolidate();
assert!(!stone.is_scattered_sand());
assert_eq!(stone.population, sand.population); // 人數未動，動的只是團體

// 將來的世界大戰是階級戰爭，不是種族戰爭：兩個陣營裏都有白種人黃種人。
assert_eq!(predicted_world_war().axis, WarAxis::Class);
assert!(BLOCS.iter().all(|b| b.whites && b.yellows));

// 大同之治要濟弱扶傾、消滅帝國主義，兩者缺一便沒有。
assert!(civilize(true, false).is_none());
// 苦力比喻：世界主義是彩票，藏在民族主義的竹槓內。中了頭彩而不丟竹槓，仍可以得回那個頭彩。
let canepole = Canepole { has_ticket: true, thrown_away: false };
assert!(canepole.holds_basis_for_worldism());
assert!(strong_power_can_recover_the_prize(true, false));

```

### 民權主義

```rust
use san_min::minquan::*;

// 政權（管理政府的力量）四個，治權（政府自身的力量）五個。
assert_eq!(total_powers(), 9);
assert!(is_full_politics(&ALL_RIGHTS));
assert!(!is_full_politics(&ALL_RIGHTS[..3])); // 缺復決權
assert!(is_indirect(&ALL_RIGHTS[..3]));       // 便退回代議政體

// 五權憲法不是三權分立：所添的考試、監察兩權是中國固有的。
assert!(!is_five_power_constitution(&MONTESQUIEU_THREE));
assert!(ADDITIONS.iter().all(|p| p.is_chinese_legacy()));
assert!(GovernmentPower::Censorate.is_impeachment()); // 監察權就是彈劾權

// 人民是工程師，政府是機器：阿斗有權無能，諸葛亮有能無權。
assert!(divides_power_from_ability(ADOU, ZHUGE_LIANG));

// 最怕的與最希望的是同一個東西 —— 萬能政府，分別只在誰管理它。
assert_eq!(judge(Government { omnipotent: true, managed_by_people: false }), Verdict::Feared);
assert_eq!(judge(Government { omnipotent: true, managed_by_people: true }), Verdict::Hoped);
// 故政府越萬能，人民手上的權越要推足。
assert!(!is_balanced(
    Government { omnipotent: true, managed_by_people: true },
    &ALL_RIGHTS[..3]
));

// 革命打的是人為的不平等；真平等是政治地位上的平等。天賦人權是武器，不是事實。
assert_eq!(true_equality(), Equality::Political);
// 三種人：先知先覺（發起人）、後知後覺（贊成人）、不知不覺（實行者）；進步的責任在第三種人。
assert_eq!(arousal_role(Awakening::Unconscious), "實行者");
assert!(is_responsible_for_progress(Awakening::Unconscious));

```

### 民生主義

```rust
use san_min::minsheng::*;

// 洋貨：海關值百抽五，入內地一次釐金值百抽二點五，合共值百抽七點五。
assert_eq!(FOREIGN.total(), 7.5);
// 土布：本國貨也納海關稅，而且過一道關卡抽一道 —— 過兩道就已敵不過洋布。
assert!(handicraft_is_killed_by_tax(2));
assert!(!handicraft_is_killed_by_tax(1)); // 同稅負便敵得過：手工不笨，是稅重

// 愛國心抵不住一倍的價：先同價（正當辦法），再讓土布更賤，抵制才持久。
assert!(!boycott_is_stable(30.0, 55.0));
assert!(boycott_is_stable(30.0, 30.0));
assert!(boycott_is_stable(import_price(30.0, AMERICAN_PROTECTION), 30.0));

// 稅率由條約定，不收回海關便沒有自主的稅率。
assert_eq!(tariff_authority(false, false), Tariff::ByTreaty);
assert_eq!(tariff_authority(true, true), Tariff::BySelf);

// 兩個辦法：平均地權、節制資本。做一半不算解決。
assert!(solves_livelihood(&TWO_MEASURES));
assert!(!solves_livelihood(&[Measure::RegulateCapital]));

// 以民生為社會歷史的中心，不以其物質為重心（此處與馬克思分歧）。
assert_ne!(centre_of_history(), marx_centre_of_history());

// 衣服四作用：護體、彰身、等差、方便。階級削平則等差廢，民眾的完衣三者而已。
assert!(is_perfect(&PERFECT_FOR_THE_PEOPLE));
assert!(!rank_role_survives(true));
// 四種社會經濟進化：工業改良、收歸公有運輸、直接徵稅、分配社會化；都是改良的方法。
assert_eq!(FOUR_ADVANCES.len(), 4);
assert_eq!(FOUR_ADVANCES[2], Advance::DirectTax);

// 兩個人口數字：博愛口號是四萬萬（乾隆時調查），民生主義講稿的「目前」是三萬萬一千萬。
use san_min::{FOUR_HUNDRED_MILLION, CURRENT_POPULATION};
assert!(CURRENT_POPULATION < FOUR_HUNDRED_MILLION);

```

## 尚未實現

民生主義只講完食與衣；住、行兩篇因商團叛亂與北伐中輟，書中無其說。此缺口以 `unimplemented!` 表示，問它會 panic，不會得到答案：

```rust,should_panic
use san_min::minsheng::{remedy, Need};
remedy(Need::Shelter); // 住：民生主義未講之篇
```

## 測試

`cargo test`：48 個單元測試＋5 個 doctest。本 README 的每個 `rust` 區塊本身即 doctest（`src/lib.rs` 以 `include_str!` 引入），改 API 而不改這份文件，測試會失敗。

```text
unpenetrated_thought_raises_no_belief          natural_pressure_only_buys_a_century
kingly_way_makes_a_nation_..._makes_a_state    political_and_economic_pressure_are_deadly...
the_five_forces_are_ranked_bloodline_first     population_outruns_produce_as_malthus_said
semi_colony_is_the_euphemism_..._the_truth     sand_becomes_stone_without_losing_a_soul
the_next_war_is_a_class_war_not_a_race_war     great_union_requires_aiding_the_weak
the_chinese_disease_is_too_much_liberty        france_bribes_births_and_taxed_bachelors
four_rights_make_direct_democracy_...          nine_powers_balanced
five_powers_are_more_than_montesquieu_three    sovereignty_and_ability_are_held_apart
the_feared_and_the_hoped_..._same_government   an_omnipotent_government_demands_all_four_rights
revolution_breaks_artificial_not_natural_...   equality_is_political_..._only_a_lease
the_two_measures_are_indivisible               livelihood_not_matter_is_the_centre_of_history
foreign_cloth_pays_seven_and_a_half_in_all     native_cloth_is_taxed_to_death_by_likin_gates
tariff_is_not_chinas_until_..._both_recovered  patriotism_alone_cannot_pay_twice_as_much...
a_protective_tariff_makes_the_boycott_stable   perfect_clothes_..._drop_the_rank_role
three_aroused_up_are_creator_supporter_executor     progress_belongs_to_the_third_kind_of_man
the_canepole_holds_the_tickets_basis_for_worldism  a_won_prize_without_the_canepole_recovers
four_social_economic_advances_are_liberal          the_two_population_figures_are_distinguished
```

## 不含

以下幾項常被歸於孫文，但**未見於本篇原文**，故無對應型別：

- 《大學》「格物致知誠意正心修身齊家治國平天下」作為民族文化路線終點
- 人類分為九等之說
- 「互助」為物種法則（原文論強權與公理，無此語）

## 出處與授權

`三民主義.txt` 取自[維基文庫《三民主義》](https://zh.wikisource.org/zh-hant/%E4%B8%89%E6%B0%91%E4%B8%BB%E7%BE%A9)，孫文（1866–1925）著，1924 年演講、1925 年刊行，屬公版。文件中的章次引語（如「民族主義第二講」）即指該本的分篇，可逐條回查原文。

## 專案結構

```text
src/lib.rs        主義的定義、主義鏈、三力與存亡、王道霸道、口號對應
src/minzu.rs      民族主義
src/minquan.rs    民權主義
src/minsheng.rs   民生主義
三民主義.txt       原文（17 篇，約 17.7 萬字）
```

# 三民主義 (`san-min`)

孫文 1924 年演講、1925 年刊行的《三民主義》，寫成 Rust 的**類型與函數**。

這裏存放的不是全文，是義理：主義是一條只能按序走的類型鏈，民族的天然力是有大小的枚舉，
政權與治權分屬兩方，民生主義的稅負是一道算式。每一條命題都配一個測試，所以「主義」二字
在這種意義上是可以 `cargo test` 的。

* 全書原文：同目錄 [`三民主義.txt`](三民主義.txt)（17 篇：自序、民族主義六講、民權主義六講、民生主義四講）。原文是依據，程式碼只引章，不抄文。
* 無依賴、`edition = "2024"`、單一 crate。識別詞用英文（便于輸入與工具鏈），術語原文保留在文件註解與測試訊息中。

## 為什麼不是把全文塞成資料

做過一版 `src/data.rs`：851 行的 `pub static SECTIONS`，把 17 篇原文放進 raw string。
那是一箇檔案的副本，不是一庫的論證 —— 它只能被讀，不能被問。

現在改成：原文留在 `三民主義.txt`（人讀、可 diff），程式碼只寫它的主張（機器可判定）。
於是一条主張对不对，_look_ 得出來也 `assert!` 得出來。

## 三民主義是什麼

> 三民主義就是救國主義。(民族主義第一講)

| | 對象 | 一句話 | 模組 |
| --- | --- | --- | --- |
| 民族主義 | 國家自由 | 把四萬萬人從一片散沙化成一個國族，先獨立，再濟弱扶傾 | [`minzu`](src/minzu.rs) |
| 民權主義 | 人民在政治地位上平等 | 四個民權歸人民，五個治權歸政府，九個權彼此平衡 | [`minquan`](src/minquan.rs) |
| 民生主義 | 圖四萬萬人幸福（博愛） | 平均地權、節制資本；先有四萬萬人有飯穿布 | [`minsheng`](src/minsheng.rs) |

法國大革命的口號即其一一对应（民權主義第二講）：自由→民族，平等→民權，博愛→民生。

## 用法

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

### 民族主義：五種力、百年之期、次殖民地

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
```

### 民權主義：九個權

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
```

### 民生主義：一匹布的稅負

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
```

## 未講之篇

民生主義只講完食與衣；住、行兩篇因商團叛亂與北伐中輟，書中無其說。這個缺口寫成了
`unimplemented!`，所以問它會panic，不會得到一個編造的答案：

```rust,should_panic
use san_min::minsheng::{remedy, Need};
remedy(Need::Shelter); // 住：民生主義未講之篇
```

## 命題即測試

`cargo test` → 42 個測試，0 依賴，`cargo clippy --all-targets` 無警告。測試名即是論點：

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
```

本 README 的每個 `rust` 區塊本身就是 doctest（`lib.rs` 以 `include_str!` 引入），改了 API 而沒改這份文件，測試會紅。

## 沒有寫進去的

寫不出來就不寫，以下幾項常被歸於孫文而**未見於本篇原文**，故無對應型別：

* 以《大學》「格物致知誠意正心修身齊家治國平天下」為民族文化的路線終點
* 人類分為九等之說
* 以「互助」為物種的法則（原文論強權與公理，無此語）

另外，民生主義的住、行兩篇沒有主張可寫，見上節。

## 出處與授權

`三民主義.txt` 取自 [维基文库《三民主義》](https://zh.wikisource.org/zh-hant/%E4%B8%89%E6%B0%91%E4%B8%BB%E7%BE%A9)，
孫文（1866–1925）著，1924 年演講、1925 年刊行，屬公版。文件中的章次引語（如「民族主義第二講」）
即指該本的分篇，可逐條回查原文。

```text
src/lib.rs        主義的定義、主義鏈、三力與存亡、王道霸道、口號對應
src/minzu.rs      民族主義
src/minquan.rs    民權主義
src/minsheng.rs   民生主義
三民主義.txt       原文（17 篇，約 17.7 萬字）
```

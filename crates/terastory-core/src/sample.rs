//! S0 の計測用の生成データ（docs/steps/S0.md の規模: 人物 50、約 2,000 行、写像 3,000）。
//!
//! 形は docs/data-model.md の解釈 A（Q24）と、1作品＝1フォルダの JSON（Q26）の仮決めに従う。
//! 正式な型ではない（S1 で作り直す）。乱数は自前の xorshift で、同じ種から同じデータを作る
//! （計測を再現できるようにするため。外部の乱数クレートに依存しない）。
//!
//! 写像の分布は2通り（`Mix`）。既定の `Realistic` は実際の物語に近い分布（写像の 75% が同じ時間位置の same、
//! 15% が近傍の見かけ・隠し、10% が遠い回想・開示）。`Stress` は従来の一様に近いランダム（負荷の確認用）。
//!
//! 文字列は日本語を中心に、ASCII・記号・サロゲートペア（𠮷）・絵文字を少し混ぜる
//! （フォントのフォールバックと文字幅の確認のため）。原作の文章は使わない（PLAN §9.1）。

use serde::{Deserialize, Serialize};
use std::path::Path;

/// 写像の分布。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mix {
    /// 実際の物語に近い分布（既定）。写像の 75% は同じ時間位置の same、15% は近傍（±1〜3 スロット）の
    /// 見かけ・誤読・隠し、10% は遠い（`FAR_MIN` スロット以上離れた）回想・開示・皮肉
    #[default]
    Realistic,
    /// 従来の一様に近いランダム（種類は6種から一様、写像先は ±3% の範囲と 4% の全体からの飛び）。`--stress`
    Stress,
}

/// Realistic の「遠い」写像の最小の距離（audience の項目の数で数えたスロット）。
pub const FAR_MIN: usize = 20;
/// Realistic の近傍の写像の種類。
pub const NEAR_KINDS: &[&str] = &["appearance", "misread", "hidden"];
/// Realistic の遠い写像の種類。
pub const FAR_KINDS: &[&str] = &["reveal", "irony"];

/// stage の項目（S 順の添字 `si`）が「同じ時間位置」とみなす audience の項目の添字（A 順）。
/// S 順を A 順へ等間隔に写す（単調）。
pub fn anchor_index(si: usize, n_stage: usize, n_audience: usize) -> usize {
    if n_stage == 0 || n_audience == 0 {
        return 0;
    }
    (si * n_audience / n_stage).min(n_audience - 1)
}

/// 生成の条件。
#[derive(Clone, Debug)]
pub struct Params {
    pub seed: u64,
    pub characters: usize,
    pub shots: usize,
    pub understandings: usize,
    pub world_items: usize,
    pub character_events: usize,
    pub interactions: usize,
    pub mappings: usize,
    pub foreshadow_pairs: usize,
    pub mix: Mix,
}

impl Default for Params {
    /// S0 の規模（docs/steps/S0.md）。Stress で配置すると約 2,000 行になる。
    /// 人物の出来事は v0.4.3 で 1,500 → 1,600（Realistic の same（75%＝2,250 本）を別々の stage の項目に置くため）。
    fn default() -> Self {
        Self {
            seed: 20_261_215,
            characters: 50,
            shots: 1_340,
            understandings: 500,
            world_items: 250,
            character_events: 1_600,
            interactions: 450,
            mappings: 3_000,
            foreshadow_pairs: 100,
            mix: Mix::Realistic,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Story {
    pub schema_version: String,
    pub title: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Character {
    pub id: String,
    pub name: String,
    /// `#rrggbb`
    pub color: String,
    /// 列の順序キー（小さいほど左）
    pub order: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DivisionLevel {
    Act,
    Chapter,
    Scene,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Division {
    pub id: String,
    pub level: DivisionLevel,
    pub title: String,
    pub body: String,
    /// 入れ子の親（Act は None）
    pub parent: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    pub id: String,
    /// A 軸の順序キー（Shot と Understanding で共通の軸）
    pub akey: u32,
    pub title: String,
    pub body: String,
    pub scene: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Understanding {
    pub id: String,
    pub akey: u32,
    pub title: String,
    pub body: String,
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ForeshadowPair {
    pub id: String,
    pub number: u32,
    /// 張る側の audience の項目（Shot か Understanding）
    pub setup: String,
    /// 回収する側（未回収なら None）
    pub payoff: Option<String>,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Audience {
    pub divisions: Vec<Division>,
    pub shots: Vec<Shot>,
    pub understandings: Vec<Understanding>,
    pub foreshadow: Vec<ForeshadowPair>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageKind {
    Event,
    Interaction,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageItem {
    pub id: String,
    /// S 軸の順序キー
    pub skey: u32,
    /// `world` か人物の ID
    pub lane: String,
    pub kind: StageKind,
    /// 相互作用の相手の人物（kind が interaction のとき）
    pub to: Option<String>,
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    pub items: Vec<StageItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mapping {
    pub id: String,
    pub stage: String,
    pub audience: String,
    /// same／appearance／misread／hidden／reveal／irony（色分けはしない。R-045）
    pub kind: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mappings {
    pub mappings: Vec<Mapping>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Characters {
    pub characters: Vec<Character>,
}

/// 1作品分（フォルダの中身）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Work {
    pub story: Story,
    pub characters: Characters,
    pub audience: Audience,
    pub stage: Stage,
    pub mapping: Mappings,
}

/// 決定的な乱数（xorshift64*）。
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() % n as u64) as usize }
    }
    fn pick<'a>(&mut self, xs: &'a [&'a str]) -> &'a str {
        xs.get(self.below(xs.len())).copied().unwrap_or("")
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
}

const SURNAMES: &[&str] = &[
    "朝倉", "篠原", "水瀬", "早乙女", "氷室", "真行寺", "橘", "葛城", "久遠", "白鷺", "月島", "霧谷",
    "灰原", "宵宮", "藤代", "千早", "柊", "望月", "八雲", "九条",
];
const GIVEN: &[&str] = &[
    "灯", "澪", "颯", "紬", "湊", "雫", "蓮", "凛", "葵", "朔", "陽菜", "律", "結衣", "奏", "暁",
    "楓", "瑠璃", "司", "茜", "透",
];
const PLACES: &[&str] = &[
    "校舎屋上", "崩れた町", "病院の廊下", "駅前の交差点", "教会の跡", "結界の奥", "夕暮れの河原",
    "放課後の教室", "雨の歩道橋", "古い映画館", "時計塔の下", "港の倉庫", "図書室", "夜の公園",
    "Café 𠮷野", "ビルの非常階段",
];
const ACTIONS: &[&str] = &[
    "での会話", "の夢", "に駆けつける", "で約束する", "を見送る", "の真相", "で再会する", "での対立",
    "で嘘をつく", "での告白", "を探す", "で倒れる", "の記憶", "で取引する", "から逃げる",
];
const UNDERSTANDING: &[&str] = &[
    "観客は敵だと思う", "なぜ彼女は黙っていたのか", "約束の意味が明かされる", "まさかの正体",
    "観客だけが真相を知る", "前の場面の見え方が変わる", "裏切りへの疑い", "時間が繰り返している？",
    "安堵と不安", "誰の記憶なのか",
];
const MAP_NOTES: &[&str] = &[
    "観客には敵対に見えるが、実際は守護", "順番が入れ替わって描かれる", "会話の中で間接的に示唆",
    "この時点では隠される", "後で開示される", "観客だけが知っている",
];
const MAP_KINDS: &[&str] = &["same", "appearance", "misread", "hidden", "reveal", "irony"];
const U_KINDS: &[&str] = &[
    "misunderstanding", "question", "disclosure", "surprise", "dramatic_irony", "reaction",
];

fn color_for(i: usize, n: usize) -> String {
    // 色相を等間隔に回し、明るさを2段に振る（隣の列が似た色にならないように）
    let h = (i as f64 * 360.0 / n.max(1) as f64 * 7.0) % 360.0;
    let l = if i.is_multiple_of(2) { 0.48 } else { 0.38 };
    let s = 0.62;
    let c = (1.0 - (2.0 * l - 1.0_f64).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let to = |v: f64| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", to(r), to(g), to(b))
}

fn body_text(rng: &mut Rng, title: &str) -> String {
    let mut s = format!("{title}。");
    for _ in 0..(1 + rng.below(3)) {
        s.push_str(rng.pick(PLACES));
        s.push_str(rng.pick(ACTIONS));
        s.push('。');
    }
    if rng.chance(5) {
        s.push_str("（メモ: 次の章で回収 ✨）");
    }
    s
}

/// 生成する。
pub fn generate(p: &Params) -> Work {
    let mut rng = Rng::new(p.seed);
    let characters: Vec<Character> = (0..p.characters)
        .map(|i| Character {
            id: format!("c{i:03}"),
            name: format!(
                "{}{}",
                SURNAMES.get(i % SURNAMES.len()).copied().unwrap_or(""),
                GIVEN.get((i * 7 + i / SURNAMES.len()) % GIVEN.len()).copied().unwrap_or("")
            ),
            color: color_for(i, p.characters),
            order: i as u32 * 1024,
        })
        .collect();

    // 区切り: 5 幕 × 5 章 × 10 場面
    let mut divisions = Vec::new();
    let mut scenes = Vec::new();
    for a in 0..5 {
        let act_id = format!("act{a}");
        divisions.push(Division {
            id: act_id.clone(),
            level: DivisionLevel::Act,
            title: format!("Act {}", a + 1),
            body: String::new(),
            parent: None,
        });
        for c in 0..5 {
            let ch_id = format!("ch{a}{c}");
            divisions.push(Division {
                id: ch_id.clone(),
                level: DivisionLevel::Chapter,
                title: format!("第{}章", a * 5 + c + 1),
                body: String::new(),
                parent: Some(act_id.clone()),
            });
            for s in 0..10 {
                let sc_id = format!("sc{a}{c}{s}");
                let title = format!("{}{}", rng.pick(PLACES), rng.pick(ACTIONS));
                let body = body_text(&mut rng, &title);
                divisions.push(Division {
                    id: sc_id.clone(),
                    level: DivisionLevel::Scene,
                    title,
                    body,
                    parent: Some(ch_id.clone()),
                });
                scenes.push(sc_id);
            }
        }
    }

    // A 軸: Shot と Understanding を混ぜて並べる（akey は 0 から 1 刻み × 16）
    let total_a = p.shots + p.understandings;
    let mut shots = Vec::with_capacity(p.shots);
    let mut understandings = Vec::with_capacity(p.understandings);
    let mut audience_ids: Vec<(String, bool)> = Vec::with_capacity(total_a); // (id, is_understanding)
    let mut remaining_u = p.understandings;
    let mut remaining_s = p.shots;
    for k in 0..total_a {
        let take_u = remaining_u > 0
            && (remaining_s == 0 || rng.below(remaining_s + remaining_u) < remaining_u);
        let akey = k as u32 * 16;
        if take_u {
            remaining_u -= 1;
            let id = format!("u{:04}", understandings.len());
            let title = rng.pick(UNDERSTANDING).to_string();
            understandings.push(Understanding {
                id: id.clone(),
                akey,
                body: body_text(&mut rng, &title),
                title,
                kind: rng.pick(U_KINDS).to_string(),
            });
            audience_ids.push((id, true));
        } else {
            remaining_s -= 1;
            let id = format!("a{:04}", shots.len());
            let who = characters
                .get(rng.below(characters.len()))
                .map(|c| c.name.clone())
                .unwrap_or_default();
            let title = format!("{who}、{}{}", rng.pick(PLACES), rng.pick(ACTIONS));
            let scene = scenes
                .get(shots.len() * scenes.len() / p.shots.max(1))
                .cloned()
                .unwrap_or_default();
            shots.push(Shot {
                id: id.clone(),
                akey,
                body: body_text(&mut rng, &title),
                title,
                scene,
            });
            audience_ids.push((id, false));
        }
    }

    // 伏線・回収の対（FS／PO）。張る側は前半、回収は後ろ
    let mut foreshadow = Vec::new();
    for n in 0..p.foreshadow_pairs {
        let i = rng.below(total_a.saturating_sub(10).max(1));
        let j = i + 1 + rng.below(total_a.saturating_sub(i + 1).max(1));
        let setup = audience_ids.get(i).map(|x| x.0.clone()).unwrap_or_default();
        let payoff = if rng.chance(90) {
            audience_ids.get(j.min(total_a.saturating_sub(1))).map(|x| x.0.clone())
        } else {
            None
        };
        foreshadow.push(ForeshadowPair {
            id: format!("fs{n:03}"),
            number: n as u32 + 1,
            setup,
            payoff,
            title: format!("{}の伏線", rng.pick(PLACES)),
        });
    }

    // Stage の項目
    let n_stage = p.world_items + p.character_events + p.interactions;
    let mut items = Vec::with_capacity(n_stage);
    let mut w_left = p.world_items;
    let mut e_left = p.character_events;
    let mut i_left = p.interactions;
    for k in 0..n_stage {
        let r = rng.below(w_left + e_left + i_left);
        let id = format!("s{k:04}");
        let skey = k as u32 * 16;
        if r < w_left {
            w_left -= 1;
            let title = format!("世界: {}", rng.pick(&["結界が広がる", "法則が変わる", "夜が明けない", "時間が巻き戻る", "街に雨が降る"]));
            items.push(StageItem {
                id,
                skey,
                lane: "world".into(),
                kind: StageKind::Event,
                to: None,
                body: body_text(&mut rng, &title),
                title,
            });
        } else if r < w_left + e_left {
            e_left -= 1;
            let c = characters.get(rng.below(characters.len())).map(|c| c.id.clone()).unwrap_or_default();
            let title = format!("{}{}", rng.pick(PLACES), rng.pick(ACTIONS));
            items.push(StageItem {
                id,
                skey,
                lane: c,
                kind: StageKind::Event,
                to: None,
                body: body_text(&mut rng, &title),
                title,
            });
        } else {
            i_left -= 1;
            let a = rng.below(characters.len());
            let mut b = rng.below(characters.len());
            if b == a {
                b = (a + 1 + rng.below(5)) % characters.len().max(1);
            }
            let title = format!("{}で{}", rng.pick(PLACES), rng.pick(&["口論", "協力", "取引", "告白", "対決", "すれ違い"]));
            items.push(StageItem {
                id,
                skey,
                lane: characters.get(a).map(|c| c.id.clone()).unwrap_or_default(),
                kind: StageKind::Interaction,
                to: characters.get(b).map(|c| c.id.clone()),
                body: body_text(&mut rng, &title),
                title,
            });
        }
    }

    let mappings = match p.mix {
        Mix::Stress => stress_mappings(&mut rng, &items, &audience_ids, p.mappings),
        Mix::Realistic => realistic_mappings(&mut rng, &items, &audience_ids, p.mappings),
    };

    Work {
        story: Story {
            schema_version: "0.0.0-s0".into(),
            title: "S0 生成データ（計測用）".into(),
            note: format!("terastory-core sample::generate seed={} mix={:?}", p.seed, p.mix),
        },
        characters: Characters { characters },
        audience: Audience {
            divisions,
            shots,
            understandings,
            foreshadow,
        },
        stage: Stage { items },
        mapping: Mappings { mappings },
    }
}

/// Stress: 従来の分布。stage の項目の約 92% に 1 本、残りを 2 本目に回して合計 n 本。
/// audience 側は stage の順に近い位置（±3%）を選び、ときどき（4%）全体から選んで反転を作る。種類は一様。
fn stress_mappings(rng: &mut Rng, items: &[StageItem], audience_ids: &[(String, bool)], n: usize) -> Vec<Mapping> {
    let total_a = audience_ids.len();
    let mut mappings = Vec::with_capacity(n);
    if total_a == 0 {
        return mappings;
    }
    let mut m = 0usize;
    let mut k = 0usize;
    while m < n && !items.is_empty() {
        let si = k % items.len();
        k += 1;
        if k <= items.len() && rng.chance(8) {
            continue; // 未写像（書き忘れの候補）
        }
        let Some(item) = items.get(si) else { break };
        let base = si * total_a / items.len();
        let spread = (total_a / 33).max(1);
        let ai = if rng.chance(4) {
            rng.below(total_a) // 回想・先取り（順序の反転）
        } else {
            (base + rng.below(spread * 2)).saturating_sub(spread).min(total_a - 1)
        };
        let Some((aid, _)) = audience_ids.get(ai) else { continue };
        let kind = rng.pick(MAP_KINDS).to_string();
        let note = if kind == "same" { String::new() } else { rng.pick(MAP_NOTES).to_string() };
        mappings.push(Mapping {
            id: format!("m{m:04}"),
            stage: item.id.clone(),
            audience: aid.clone(),
            kind,
            note,
        });
        m += 1;
    }
    mappings
}

/// Realistic: same（75%）は別々の stage の項目から同じ時間位置（`anchor_index`）へ1本ずつ。
/// 残り（近傍 15%・遠い 10%）は、same の無い項目に1本ずつ（前後どちらへも）、余りは same のある項目の
/// 2本目（後ろへだけ。配置の基準＝最も早い写像先を same のまま保つ）。
fn realistic_mappings(
    rng: &mut Rng,
    items: &[StageItem],
    audience_ids: &[(String, bool)],
    n: usize,
) -> Vec<Mapping> {
    let n_items = items.len();
    let total_a = audience_ids.len();
    if n_items == 0 || total_a == 0 {
        return Vec::new();
    }
    let n_same = (n * 75 / 100).min(n_items);
    let rest = n - n_same;
    let n_far = rest * 10 / 25;
    let n_near = rest - n_far;
    let has_same = |si: usize| (si + 1) * n_same / n_items > si * n_same / n_items;

    // (stage の添字, audience の添字, 種類)
    let mut out: Vec<(usize, usize, &str)> = Vec::with_capacity(n);
    let mut used: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    let mut orphans = Vec::new();
    for si in 0..n_items {
        if has_same(si) {
            let ai = anchor_index(si, n_items, total_a);
            used.insert((si, ai));
            out.push((si, ai, "same"));
        } else {
            orphans.push(si);
        }
    }
    // 近傍と遠いの並びを種で混ぜる（Fisher–Yates）
    let mut cats: Vec<bool> = std::iter::repeat_n(false, n_near).chain(std::iter::repeat_n(true, n_far)).collect();
    for i in (1..cats.len()).rev() {
        let j = rng.below(i + 1);
        cats.swap(i, j);
    }
    for (j, &far) in cats.iter().enumerate() {
        let (si, both_ways) = match orphans.get(j) {
            Some(&si) => (si, true),
            None if n_same > 0 => {
                // same があり、後ろに遠い写像の入る余地がある項目を一様に選ぶ（引き直し。
                // 先頭から順に探すと、末尾の項目を引いたときに同じ項目へ偏る）
                let roomy = |si: usize| has_same(si) && anchor_index(si, n_items, total_a) + FAR_MIN < total_a;
                let mut si = rng.below(n_items);
                let mut tries = 0;
                while !roomy(si) && tries < 64 {
                    si = rng.below(n_items);
                    tries += 1;
                }
                if !has_same(si) {
                    si = (0..n_items).find(|&k| has_same(k)).unwrap_or(si);
                }
                (si, false)
            }
            None => (rng.below(n_items), true),
        };
        let anchor = anchor_index(si, n_items, total_a);
        let pick_target = |rng: &mut Rng| {
            if far { far_target(rng, anchor, total_a, both_ways) } else { near_target(rng, anchor, total_a, both_ways) }
        };
        let mut ai = pick_target(rng);
        let mut tries = 0;
        while used.contains(&(si, ai)) && tries < 16 {
            ai = pick_target(rng);
            tries += 1;
        }
        used.insert((si, ai));
        let kind = if far { rng.pick(FAR_KINDS) } else { rng.pick(NEAR_KINDS) };
        out.push((si, ai, kind));
    }
    out.sort_by_key(|&(si, ai, _)| (si, ai));
    out.into_iter()
        .enumerate()
        .filter_map(|(m, (si, ai, kind))| {
            let item = items.get(si)?;
            let (aid, _) = audience_ids.get(ai)?;
            let note = if kind == "same" { String::new() } else { rng.pick(MAP_NOTES).to_string() };
            Some(Mapping {
                id: format!("m{m:04}"),
                stage: item.id.clone(),
                audience: aid.clone(),
                kind: kind.to_string(),
                note,
            })
        })
        .collect()
}

/// 近傍（1〜3 スロット）。`both_ways` が偽なら後ろへだけ（入らなければ前へ）。
fn near_target(rng: &mut Rng, anchor: usize, total_a: usize, both_ways: bool) -> usize {
    let d = 1 + rng.below(3);
    let back = both_ways && rng.chance(50);
    let later = anchor + d < total_a;
    let earlier = anchor >= d;
    if (back && earlier) || !later {
        anchor.saturating_sub(d)
    } else {
        anchor + d
    }
}

/// 遠い（`FAR_MIN` スロット以上）。`both_ways` が偽なら後ろ（回想・開示）を優先する。
fn far_target(rng: &mut Rng, anchor: usize, total_a: usize, both_ways: bool) -> usize {
    let later = anchor + FAR_MIN < total_a;
    let earlier = anchor >= FAR_MIN;
    let back = both_ways && earlier && (!later || rng.chance(30));
    if later && !back {
        anchor + FAR_MIN + rng.below(total_a - anchor - FAR_MIN)
    } else if earlier {
        rng.below(anchor - FAR_MIN + 1)
    } else if anchor * 2 < total_a {
        total_a - 1
    } else {
        0
    }
}

/// エラー（S0 は文字列で十分）。
pub type Error = String;

fn write_json<T: Serialize>(dir: &Path, name: &str, v: &T) -> Result<(), Error> {
    let mut s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    s.push('\n');
    std::fs::write(dir.join(name), s).map_err(|e| format!("{name}: {e}"))
}

fn read_json<T: for<'de> Deserialize<'de>>(dir: &Path, name: &str) -> Result<T, Error> {
    let s = std::fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"))?;
    serde_json::from_str(&s).map_err(|e| format!("{name}: {e}"))
}

/// 作品フォルダ（`<名前>.terastory/`）に書く。原子的な保存ではない（S0 の計測用。保存は S3）。
pub fn write_folder(work: &Work, dir: &Path) -> Result<(), Error> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    write_json(dir, "story.json", &work.story)?;
    write_json(dir, "characters.json", &work.characters)?;
    write_json(dir, "audience.json", &work.audience)?;
    write_json(dir, "stage.json", &work.stage)?;
    write_json(dir, "mapping.json", &work.mapping)?;
    Ok(())
}

/// 作品フォルダを読む（検証は S1）。
pub fn read_folder(dir: &Path) -> Result<Work, Error> {
    Ok(Work {
        story: read_json(dir, "story.json")?,
        characters: read_json(dir, "characters.json")?,
        audience: read_json(dir, "audience.json")?,
        stage: read_json(dir, "stage.json")?,
        mapping: read_json(dir, "mapping.json")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let p = Params::default();
        assert_eq!(generate(&p), generate(&p));
    }

    #[test]
    fn sizes_match_params() {
        let p = Params::default();
        let w = generate(&p);
        assert_eq!(w.characters.characters.len(), 50);
        assert_eq!(w.audience.shots.len(), p.shots);
        assert_eq!(w.audience.understandings.len(), p.understandings);
        assert_eq!(
            w.stage.items.len(),
            p.world_items + p.character_events + p.interactions
        );
        assert_eq!(w.mapping.mappings.len(), p.mappings);
        assert_eq!(w.audience.foreshadow.len(), p.foreshadow_pairs);
    }

    #[test]
    fn mappings_reference_existing_items() {
        let w = generate(&Params::default());
        let stage: std::collections::HashSet<_> = w.stage.items.iter().map(|i| &i.id).collect();
        let aud: std::collections::HashSet<_> = w
            .audience
            .shots
            .iter()
            .map(|s| &s.id)
            .chain(w.audience.understandings.iter().map(|u| &u.id))
            .collect();
        for m in &w.mapping.mappings {
            assert!(stage.contains(&m.stage), "{}", m.stage);
            assert!(aud.contains(&m.audience), "{}", m.audience);
        }
    }

    /// 写像ごとに (stage の添字, audience の添字, 種類) を返す（添字は S 順・A 順）。
    fn mapping_positions(w: &Work) -> Vec<(usize, usize, String)> {
        let mut aud: Vec<(&str, u32)> = w
            .audience
            .shots
            .iter()
            .map(|s| (s.id.as_str(), s.akey))
            .chain(w.audience.understandings.iter().map(|u| (u.id.as_str(), u.akey)))
            .collect();
        aud.sort_by_key(|a| a.1);
        let ai: std::collections::HashMap<&str, usize> = aud.iter().enumerate().map(|(i, a)| (a.0, i)).collect();
        let si: std::collections::HashMap<&str, usize> =
            w.stage.items.iter().enumerate().map(|(i, s)| (s.id.as_str(), i)).collect();
        w.mapping
            .mappings
            .iter()
            .map(|m| (si[m.stage.as_str()], ai[m.audience.as_str()], m.kind.clone()))
            .collect()
    }

    #[test]
    fn realistic_mix_ratios() {
        let p = Params::default();
        assert_eq!(p.mix, Mix::Realistic);
        let w = generate(&p);
        let n_stage = w.stage.items.len();
        let n_aud = w.audience.shots.len() + w.audience.understandings.len();
        let pos = mapping_positions(&w);
        let total = pos.len();
        assert_eq!(total, p.mappings);
        let dist = |s: usize, a: usize| a.abs_diff(anchor_index(s, n_stage, n_aud));
        let same = pos.iter().filter(|(s, a, k)| k == "same" && dist(*s, *a) == 0).count();
        let near = pos
            .iter()
            .filter(|(s, a, k)| NEAR_KINDS.contains(&k.as_str()) && (1..=3).contains(&dist(*s, *a)))
            .count();
        let far = pos
            .iter()
            .filter(|(s, a, k)| FAR_KINDS.contains(&k.as_str()) && dist(*s, *a) >= FAR_MIN)
            .count();
        // 75% / 15% / 10%（3,000 本なら 2,250 / 450 / 300）
        assert_eq!(same * 100, total * 75, "same={same}");
        assert_eq!(near * 100, total * 15, "near={near}");
        assert_eq!(far * 100, total * 10, "far={far}");
        // 同じ組（stage, audience）を二重に作らない
        let uniq: std::collections::HashSet<_> = pos.iter().map(|(s, a, _)| (*s, *a)).collect();
        assert_eq!(uniq.len(), total);
        // same のある項目では、最も早い写像先が same（配置の基準が同じ時間位置になる）
        let mut first: std::collections::HashMap<usize, (usize, &str)> = std::collections::HashMap::new();
        for (s, a, k) in &pos {
            let e = first.entry(*s).or_insert((*a, k.as_str()));
            if *a < e.0 {
                *e = (*a, k.as_str());
            }
        }
        let anchored_same = first.values().filter(|(_, k)| *k == "same").count();
        assert_eq!(anchored_same, same);
    }

    #[test]
    fn stress_mix_is_uniform() {
        let p = Params { mix: Mix::Stress, ..Params::default() };
        let w = generate(&p);
        assert_eq!(w.mapping.mappings.len(), p.mappings);
        let n_stage = w.stage.items.len();
        let n_aud = w.audience.shots.len() + w.audience.understandings.len();
        let pos = mapping_positions(&w);
        let total = pos.len();
        // 種類は6種からほぼ一様（same は 1/6 前後）
        let same = pos.iter().filter(|(_, _, k)| k == "same").count();
        assert!((total * 10 / 100..=total * 25 / 100).contains(&same), "same={same}");
        // 同じ時間位置の same は少ない（Realistic の 75% と違う）
        let aligned = pos
            .iter()
            .filter(|(s, a, k)| k == "same" && *a == anchor_index(*s, n_stage, n_aud))
            .count();
        assert!(aligned * 100 < total * 10, "aligned={aligned}");
        assert_ne!(generate(&p), generate(&Params::default()));
    }

    #[test]
    fn folder_round_trip() {
        let w = generate(&Params {
            shots: 40,
            understandings: 10,
            world_items: 5,
            character_events: 30,
            interactions: 10,
            mappings: 60,
            foreshadow_pairs: 3,
            ..Params::default()
        });
        let dir = std::env::temp_dir().join(format!("terastory-core-test-{}", std::process::id()));
        write_folder(&w, &dir).expect("write");
        let back = read_folder(&dir).expect("read");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(w, back);
    }
}

//! S0 の計測用の生成データ（docs/steps/S0.md の規模: 人物 50、約 2,000 行、写像 3,000）。
//!
//! 形は docs/data-model.md の解釈 A（Q24）と、1作品＝1フォルダの JSON（Q26）の仮決めに従う。
//! 正式な型ではない（S1 で作り直す）。乱数は自前の xorshift で、同じ種から同じデータを作る
//! （計測を再現できるようにするため。外部の乱数クレートに依存しない）。
//!
//! 文字列は日本語を中心に、ASCII・記号・サロゲートペア（𠮷）・絵文字を少し混ぜる
//! （フォントのフォールバックと文字幅の確認のため）。原作の文章は使わない（PLAN §9.1）。

use serde::{Deserialize, Serialize};
use std::path::Path;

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
}

impl Default for Params {
    /// S0 の規模（docs/steps/S0.md）。配置すると約 2,000 行になる。
    fn default() -> Self {
        Self {
            seed: 20_261_215,
            characters: 50,
            shots: 1_340,
            understandings: 500,
            world_items: 250,
            character_events: 1_500,
            interactions: 450,
            mappings: 3_000,
            foreshadow_pairs: 100,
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

    // 写像: stage の項目の約 92% に 1 本、残りを 2 本目に回して合計 p.mappings 本。
    // audience 側は stage の順に近い位置（±3%）を選び、ときどき大きく飛ばして反転を作る。
    let mut mappings = Vec::with_capacity(p.mappings);
    let mut m = 0usize;
    let mut k = 0usize;
    while m < p.mappings && !items.is_empty() {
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

    Work {
        story: Story {
            schema_version: "0.0.0-s0".into(),
            title: "S0 生成データ（計測用）".into(),
            note: format!("terastory-core sample::generate seed={}", p.seed),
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

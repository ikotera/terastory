//! 縦のタイムラインの配置の簡易版（Order by: Audience のみ。S0 の計測用）。
//!
//! docs/data-model.md §7 の規則を簡略にしたもの（S1 で規則どおりに作り直し、単体テストを揃える）:
//! 1. Audience の項目（Shot・Understanding）を A 順に1行ずつ置く（主の側）。
//! 2. Stage の項目は、写像先の audience の項目のうち最も早い行に置く。同じ列のその行が埋まっていたら、
//!    直後に行を足して置く。
//! 3. 写像の無い Stage の項目は、S 順で直前の Stage の項目の行の後ろに行を足して置く。
//!
//! 出力は画面がそのまま描ける形（列・行数・ノード・帯・エッジ）。フロントエンドは座標の計算と描画だけを行う。
//! 「行」は時間のスロット、「列」はレーンの意味で、画面の向き（縦・横。R-052）には依存しない。
//! 写像の種類と説明は文字のノードにせず、写像のエッジに持たせる（タイムラインには出さず、ポップアップにだけ出す）。

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::sample::{DivisionLevel, StageKind, Work};

/// 列の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    Divisions,
    Shots,
    Understanding,
    Mapping,
    World,
    Character,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Column {
    /// 人物の列は人物の ID、ほかは固定の名前
    pub key: String,
    /// 見出し（固定の列は辞書のキー、人物の列は人物の名前＝作品のデータ）
    pub title: String,
    pub kind: ColumnKind,
    /// 人物の色（`#rrggbb`）。人物以外は空
    pub color: String,
}

/// ノードの種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Shot,
    Understanding,
    World,
    Character,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    /// 元の項目の ID（Mapping 列のテキストは写像の ID）
    pub id: String,
    pub row: u32,
    pub col: u32,
    pub kind: NodeKind,
    pub title: String,
    pub body: String,
    /// FS／PO の札（例 `FS3 PO7`）。無ければ空
    pub badge: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub id: String,
    /// 0 = Act、1 = Chapter、2 = Scene
    pub level: u8,
    pub row_start: u32,
    /// 含む（最後の行）
    pub row_end: u32,
    pub title: String,
    pub body: String,
}

/// ノードの添字の対（相互作用: (from, to)）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub a: u32,
    pub b: u32,
    /// 相互作用では使わない（常に false）
    pub blue: bool,
}

/// 写像のエッジ（stage の項目のノード a → audience の項目のノード b）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapEdge {
    /// 写像の ID
    pub id: String,
    /// stage の項目のノード
    pub a: u32,
    /// audience の項目のノード
    pub b: u32,
    /// Understanding への写像なら true（ブルーの点線）、Shot への写像なら false（グレーの点線）
    pub blue: bool,
    /// same／appearance／misread／hidden／reveal／irony（画面ではポップアップにだけ出す）
    pub kind: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewModel {
    pub columns: Vec<Column>,
    pub rows: u32,
    pub nodes: Vec<Node>,
    pub bands: Vec<Band>,
    pub map_edges: Vec<MapEdge>,
    pub interactions: Vec<Edge>,
    /// 順序が反転している写像の組の数（A 順と S 順の食い違い。data-model §7）
    pub inversions: u64,
}

/// 固定の列の数（Acts/Chapters/Scenes・Shots・Understanding・Mapping・World）。人物の列はこの後ろ。
pub const FIXED_COLUMNS: u32 = 5;

/// 配置する（Order by: Audience）。
pub fn layout_by_audience(work: &Work) -> ViewModel {
    let mut columns = vec![
        fixed("divisions", "col.divisions", ColumnKind::Divisions),
        fixed("shots", "col.shots", ColumnKind::Shots),
        fixed("understanding", "col.understanding", ColumnKind::Understanding),
        fixed("mapping", "col.mapping", ColumnKind::Mapping),
        fixed("world", "col.world", ColumnKind::World),
    ];
    let mut chars: Vec<_> = work.characters.characters.iter().collect();
    chars.sort_by(|a, b| a.order.cmp(&b.order).then(a.id.cmp(&b.id)));
    let mut lane_col: HashMap<&str, u32> = HashMap::new();
    lane_col.insert("world", 4);
    for (i, c) in chars.iter().enumerate() {
        lane_col.insert(c.id.as_str(), FIXED_COLUMNS + i as u32);
        columns.push(Column {
            key: c.id.clone(),
            title: c.name.clone(),
            kind: ColumnKind::Character,
            color: c.color.clone(),
        });
    }

    // 1. audience の項目を A 順に（主）
    struct Aud<'a> {
        id: &'a str,
        akey: u32,
        is_u: bool,
        title: &'a str,
        body: &'a str,
    }
    let mut aud: Vec<Aud> = work
        .audience
        .shots
        .iter()
        .map(|s| Aud { id: &s.id, akey: s.akey, is_u: false, title: &s.title, body: &s.body })
        .chain(work.audience.understandings.iter().map(|u| Aud {
            id: &u.id,
            akey: u.akey,
            is_u: true,
            title: &u.title,
            body: &u.body,
        }))
        .collect();
    aud.sort_by(|a, b| a.akey.cmp(&b.akey).then(a.id.cmp(b.id)));
    let aud_index: HashMap<&str, usize> = aud.iter().enumerate().map(|(i, a)| (a.id, i)).collect();

    // 2・3. stage の項目を S 順に、(主の添字 p, 足した行 k) の場所へ。p = -1 は先頭より前
    let mut stage: Vec<_> = work.stage.items.iter().collect();
    stage.sort_by(|a, b| a.skey.cmp(&b.skey).then(a.id.cmp(&b.id)));
    let mut first_target: HashMap<&str, usize> = HashMap::new();
    for m in &work.mapping.mappings {
        if let Some(&ai) = aud_index.get(m.audience.as_str()) {
            first_target
                .entry(m.stage.as_str())
                .and_modify(|v| *v = (*v).min(ai))
                .or_insert(ai);
        }
    }
    let mut occupied: HashMap<(i64, u32, u32), ()> = HashMap::new(); // (p, k, col)
    let mut extra: HashMap<i64, u32> = HashMap::new(); // p → 足した行の数
    let mut placed: Vec<(i64, u32)> = Vec::with_capacity(stage.len());
    let mut prev: Option<(i64, u32)> = None;
    for it in &stage {
        let mut cols = vec![lane_col.get(it.lane.as_str()).copied().unwrap_or(4)];
        if it.kind == StageKind::Interaction
            && let Some(to) = &it.to
            && let Some(&c) = lane_col.get(to.as_str())
        {
            cols.push(c);
        }
        let (p, mut k) = match first_target.get(it.id.as_str()) {
            Some(&ai) => (ai as i64, 0u32),
            None => match prev {
                Some((pp, pk)) => (pp, pk + 1),
                None => (-1, 1),
            },
        };
        if p < 0 && k == 0 {
            k = 1;
        }
        while cols.iter().any(|&c| occupied.contains_key(&(p, k, c))) {
            k += 1;
        }
        for &c in &cols {
            occupied.insert((p, k, c), ());
        }
        let e = extra.entry(p).or_insert(0);
        *e = (*e).max(k);
        placed.push((p, k));
        prev = Some((p, k));
    }

    // 行番号を振る: p = -1 の足した行、続いて各 p の主の行と足した行
    let mut base: Vec<u32> = Vec::with_capacity(aud.len());
    let pre = extra.get(&-1).copied().unwrap_or(0);
    let mut row = pre; // p = -1 の k = 1..=pre が行 0..pre-1
    for p in 0..aud.len() as i64 {
        base.push(row);
        row += 1 + extra.get(&p).copied().unwrap_or(0);
    }
    let rows = row;
    let row_of = |p: i64, k: u32| -> u32 {
        if p < 0 {
            k.saturating_sub(1)
        } else {
            base.get(p as usize).copied().unwrap_or(0) + k
        }
    };

    // ノード
    let mut nodes = Vec::new();
    let mut node_of: HashMap<&str, u32> = HashMap::new();
    let mut badge: HashMap<&str, Vec<String>> = HashMap::new();
    for f in &work.audience.foreshadow {
        badge.entry(f.setup.as_str()).or_default().push(format!("FS{}", f.number));
        if let Some(po) = &f.payoff {
            badge.entry(po.as_str()).or_default().push(format!("PO{}", f.number));
        }
    }
    for (i, a) in aud.iter().enumerate() {
        node_of.insert(a.id, nodes.len() as u32);
        nodes.push(Node {
            id: a.id.to_string(),
            row: row_of(i as i64, 0),
            col: if a.is_u { 2 } else { 1 },
            kind: if a.is_u { NodeKind::Understanding } else { NodeKind::Shot },
            title: a.title.to_string(),
            body: a.body.to_string(),
            badge: badge.get(a.id).map(|v| v.join(" ")).unwrap_or_default(),
        });
    }
    let mut interactions = Vec::new();
    for (it, &(p, k)) in stage.iter().zip(&placed) {
        let r = row_of(p, k);
        let c = lane_col.get(it.lane.as_str()).copied().unwrap_or(4);
        let a = nodes.len() as u32;
        node_of.insert(it.id.as_str(), a);
        nodes.push(Node {
            id: it.id.clone(),
            row: r,
            col: c,
            kind: if c == 4 { NodeKind::World } else { NodeKind::Character },
            title: it.title.clone(),
            body: it.body.clone(),
            badge: String::new(),
        });
        if it.kind == StageKind::Interaction
            && let Some(to) = &it.to
            && let Some(&c2) = lane_col.get(to.as_str())
        {
            let b = nodes.len() as u32;
            nodes.push(Node {
                id: format!("{}~{}", it.id, to),
                row: r,
                col: c2,
                kind: NodeKind::Character,
                title: it.title.clone(),
                body: it.body.clone(),
                badge: String::new(),
            });
            interactions.push(Edge { a, b, blue: false });
        }
    }

    // 写像のエッジ（種類と説明はエッジに持たせる。Mapping のレーンに文字のノードは置かない）
    let mut map_edges = Vec::new();
    let aud_is_u: HashMap<&str, bool> = aud.iter().map(|a| (a.id, a.is_u)).collect();
    let mut pairs: Vec<(u32, u32)> = Vec::new(); // (A 位置, S 位置)
    let s_pos: HashMap<&str, u32> =
        stage.iter().enumerate().map(|(i, s)| (s.id.as_str(), i as u32)).collect();
    for m in &work.mapping.mappings {
        let (Some(&a), Some(&b)) = (node_of.get(m.stage.as_str()), node_of.get(m.audience.as_str())) else {
            continue;
        };
        map_edges.push(MapEdge {
            id: m.id.clone(),
            a,
            b,
            blue: aud_is_u.get(m.audience.as_str()).copied().unwrap_or(false),
            kind: m.kind.clone(),
            note: m.note.clone(),
        });
        if let (Some(&ap), Some(&sp)) = (aud_index.get(m.audience.as_str()), s_pos.get(m.stage.as_str())) {
            pairs.push((ap as u32, sp));
        }
    }

    // 帯（Act・Chapter・Scene）: Shot の行の範囲から
    let mut span: HashMap<&str, (u32, u32)> = HashMap::new();
    let parent: HashMap<&str, Option<&str>> = work
        .audience
        .divisions
        .iter()
        .map(|d| (d.id.as_str(), d.parent.as_deref()))
        .collect();
    for s in &work.audience.shots {
        let Some(&ni) = node_of.get(s.id.as_str()) else { continue };
        let r = nodes.get(ni as usize).map(|n| n.row).unwrap_or(0);
        let mut cur = Some(s.scene.as_str());
        while let Some(d) = cur {
            span.entry(d)
                .and_modify(|v| {
                    v.0 = v.0.min(r);
                    v.1 = v.1.max(r);
                })
                .or_insert((r, r));
            cur = parent.get(d).copied().flatten();
        }
    }
    let bands = work
        .audience
        .divisions
        .iter()
        .filter_map(|d| {
            let &(s, e) = span.get(d.id.as_str())?;
            Some(Band {
                id: d.id.clone(),
                level: match d.level {
                    DivisionLevel::Act => 0,
                    DivisionLevel::Chapter => 1,
                    DivisionLevel::Scene => 2,
                },
                row_start: s,
                row_end: e,
                title: d.title.clone(),
                body: d.body.clone(),
            })
        })
        .collect();

    ViewModel {
        columns,
        rows,
        nodes,
        bands,
        map_edges,
        interactions,
        inversions: count_inversions(pairs),
    }
}

fn fixed(key: &str, title: &str, kind: ColumnKind) -> Column {
    Column { key: key.into(), title: title.into(), kind, color: String::new() }
}

/// (a, s) の組で、a₁ < a₂ かつ s₁ > s₂ となる組の数（O(m log m)。BIT）。
pub fn count_inversions(mut pairs: Vec<(u32, u32)>) -> u64 {
    pairs.sort_unstable();
    let n = pairs.iter().map(|p| p.1).max().map_or(0, |m| m as usize + 2);
    let mut bit = vec![0u64; n + 1];
    let mut seen = 0u64;
    let mut inv = 0u64;
    let mut i = 0;
    while i < pairs.len() {
        // 同じ a の組どうしは反転に数えない
        let mut j = i;
        while j < pairs.len() && pairs.get(j).map(|p| p.0) == pairs.get(i).map(|p| p.0) {
            let s = pairs.get(j).map_or(0, |p| p.1) as usize + 1;
            let mut le = 0u64;
            let mut x = s;
            while x > 0 {
                le += bit.get(x).copied().unwrap_or(0);
                x -= x & x.wrapping_neg();
            }
            inv += seen - le;
            j += 1;
        }
        for k in i..j {
            let mut x = pairs.get(k).map_or(0, |p| p.1) as usize + 1;
            while x <= n {
                if let Some(v) = bit.get_mut(x) {
                    *v += 1;
                }
                x += x & x.wrapping_neg();
            }
            seen += 1;
        }
        i = j;
    }
    inv
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::{Mix, Params, generate};

    fn small() -> Work {
        generate(&Params {
            characters: 6,
            shots: 30,
            understandings: 10,
            world_items: 4,
            character_events: 20,
            interactions: 6,
            mappings: 40,
            foreshadow_pairs: 2,
            ..Params::default()
        })
    }

    #[test]
    fn deterministic() {
        let w = small();
        assert_eq!(layout_by_audience(&w), layout_by_audience(&w));
    }

    #[test]
    fn column_order_is_fixed_then_characters() {
        let vm = layout_by_audience(&small());
        let kinds: Vec<_> = vm.columns.iter().take(5).map(|c| c.kind).collect();
        assert_eq!(
            kinds,
            vec![
                ColumnKind::Divisions,
                ColumnKind::Shots,
                ColumnKind::Understanding,
                ColumnKind::Mapping,
                ColumnKind::World
            ]
        );
        assert_eq!(vm.columns.len(), 5 + 6);
    }

    #[test]
    fn no_two_nodes_share_a_cell() {
        let vm = layout_by_audience(&generate(&Params::default()));
        let mut seen = std::collections::HashSet::new();
        for n in &vm.nodes {
            assert!(seen.insert((n.row, n.col)), "重複: {} {}", n.row, n.col);
            assert!(n.row < vm.rows);
        }
    }

    #[test]
    fn audience_rows_follow_a_order() {
        let vm = layout_by_audience(&small());
        let rows: Vec<u32> = vm
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Shot | NodeKind::Understanding))
            .map(|n| n.row)
            .collect();
        assert!(rows.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn s0_scale_is_about_2000_rows() {
        let w = generate(&Params { mix: Mix::Stress, ..Params::default() });
        let vm = layout_by_audience(&w);
        assert!((1_900..=2_300).contains(&vm.rows), "rows = {}", vm.rows);
        assert_eq!(vm.map_edges.len(), 3_000);
    }

    #[test]
    fn realistic_scale_and_mapping_fields() {
        let w = generate(&Params::default());
        let n_aud = (w.audience.shots.len() + w.audience.understandings.len()) as u32;
        let vm = layout_by_audience(&w);
        assert!((n_aud..=2_300).contains(&vm.rows), "rows = {}", vm.rows);
        assert_eq!(vm.map_edges.len(), 3_000);
        // 写像の種類はエッジに載り、same 以外には説明がある
        assert!(vm.map_edges.iter().all(|e| !e.kind.is_empty() && (e.kind == "same") == e.note.is_empty()));
        // Mapping のレーン（列 3）に文字のノードを置かない
        assert!(vm.nodes.iter().all(|n| n.col != 3));
        // 写像の大半（same の 75%）は、stage の項目が写像先の audience の項目と同じ行にある
        let same_row = vm
            .map_edges
            .iter()
            .filter(|e| e.kind == "same")
            .filter(|e| {
                let (Some(a), Some(b)) = (vm.nodes.get(e.a as usize), vm.nodes.get(e.b as usize)) else { return false };
                a.row >= b.row && a.row <= b.row + 3
            })
            .count();
        assert!(same_row * 100 >= vm.map_edges.len() * 70, "same_row = {same_row}");
    }

    #[test]
    fn inversions() {
        assert_eq!(count_inversions(vec![(0, 0), (1, 1), (2, 2)]), 0);
        assert_eq!(count_inversions(vec![(0, 2), (1, 1), (2, 0)]), 3);
        assert_eq!(count_inversions(vec![(0, 1), (0, 0)]), 0);
        assert_eq!(count_inversions(vec![]), 0);
    }
}

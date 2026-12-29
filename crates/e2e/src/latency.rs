//! Đo độ trễ và phần tiếng bị mất, trên trang giả có độ trễ như trang thật.

use crate::env::Env;
use crate::groups::Group;
use crate::speech::{Say, WORD_MS};
use crate::{Res, lock, pause};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Instant;

/// (từ, khoảng nghỉ, im lặng cuối)
type Shape = (&'static str, usize, &'static [(usize, usize)], usize);
const SHAPES: [Shape; 3] = [
    ("ngắn", 5, &[], 0),
    ("dài", 14, &[(5, 350), (10, 450)], 0),
    ("dài+nghỉ", 12, &[(6, 700)], 300),
];
const COLUMNS: [&str; 10] = [
    "outsideTotal",
    "micOpen",
    "backlog",
    "drain",
    "micClose",
    "pageProcessing",
    "settle",
    "total",
    "firstWordLoss",
    "lastWordLoss",
];

struct Row {
    shape: usize,
    right: bool,
    wrong_words: usize,
    words: usize,
    gaps: u64,
    ms: BTreeMap<&'static str, f64>,
}

/// Giá trị ở vị trí `p` khi xếp từ nhỏ tới lớn.
fn at(rows: &[&Row], column: &str, p: f64) -> Option<f64> {
    let mut v: Vec<f64> = rows
        .iter()
        .filter_map(|r| r.ms.get(column).copied())
        .collect();
    v.sort_by(f64::total_cmp);
    let i = ((v.len() as f64 * p) as usize).min(v.len().checked_sub(1)?);
    Some(v[i].round())
}

fn show(v: Option<f64>) -> String {
    v.map_or("-".into(), |v| format!("{v:.0}"))
}

pub fn measure(e: &mut Env, group: &Group) -> Res {
    let name = group.name;
    let host = format!("{name}.localhost");
    let w = e.path("w.wav");
    let mut rows: Vec<Row> = Vec::new();
    let begun = Instant::now();
    while begun.elapsed().as_secs() < 44 {
        let k = rows.len();
        let (_, words, pauses, trail) = SHAPES[k % SHAPES.len()];
        let say = Say {
            words,
            pauses,
            trail,
            seed: k as u64,
        };
        let spoken = say.write(&w)?;
        let already = lock(&e.heard).len();
        let turn = Instant::now();
        let r = e.cli.run(&["file", &w, &host])?;
        let outside = (turn.elapsed().as_secs_f64() - spoken.secs) * 1000.0;
        let heard = lock(&e.heard)[already..].to_vec();

        let (want, got): (Vec<&str>, Vec<&str>) = (
            spoken.text.split_whitespace().collect(),
            r.out.split_whitespace().collect(),
        );
        let different = want.iter().zip(&got).filter(|(a, b)| a != b).count();
        let details = r.details();
        let mut ms = BTreeMap::from([("outsideTotal", outside)]);
        for column in COLUMNS {
            if let Some(v) = details["ms"].get(column).and_then(Value::as_f64) {
                ms.insert(column, v);
            }
        }
        let lost = |heard: usize| heard as f64 - WORD_MS as f64;
        if let (Some(first), Some(last)) = (heard.first(), heard.last()) {
            ms.insert("firstWordLoss", lost(first.first));
            ms.insert("lastWordLoss", lost(last.last));
        }
        if want != got {
            e.say(format!(
                "    sai: {} | {} {}",
                r.out,
                spoken.text,
                if r.out.is_empty() { &r.err } else { "" }
            ));
        }
        rows.push(Row {
            shape: k % SHAPES.len(),
            right: want == got,
            wrong_words: different + want.len().abs_diff(got.len()),
            words: want.len(),
            gaps: details["gaps"].as_u64().unwrap_or(0),
            ms,
        });
        pause(if k % 2 == 1 { 300 } else { 1200 });
        if e.tail_only && rows.len() >= 9 {
            break;
        }
    }
    report(e, name, page_delay(group), &rows);
    Ok(())
}

/// Phần chậm do chính trang giả đặt ra: tham số `final` trên địa chỉ.
fn page_delay(group: &Group) -> f64 {
    let page = group.pages.first().copied().unwrap_or_default();
    let value = page
        .split(['?', '&'])
        .find_map(|p| p.strip_prefix("final="));
    value.and_then(|v| v.parse().ok()).unwrap_or(0.0)
}

fn report(e: &Env, name: &str, page_delay: f64, rows: &[Row]) {
    let all: Vec<&Row> = rows.iter().collect();
    let right = rows.iter().filter(|r| r.right).count();
    let wrong_words: usize = rows.iter().map(|r| r.wrong_words).sum();
    let words: usize = rows.iter().map(|r| r.words).sum();
    let gaps: u64 = rows.iter().map(|r| r.gaps).sum();
    // Tên cố định, để đối chiếu được giữa các lần chạy.
    e.check(
        &format!("{name}: đủ chữ mọi lượt"),
        right == rows.len(),
        format!(
            "{right}/{} lượt đủ chữ, sai {wrong_words}/{words} từ",
            rows.len()
        ),
    );
    for column in COLUMNS {
        if at(&all, column, 0.5).is_none() {
            continue;
        }
        let last: Vec<String> = rows[rows.len().saturating_sub(3)..]
            .iter()
            .map(|r| show(r.ms.get(column).copied()))
            .collect();
        e.say(format!(
            "    {column:<15} trung vị {:>6}   p95 {:>6}   lượt cuối [{}]",
            show(at(&all, column, 0.5)),
            show(at(&all, column, 0.95)),
            last.join(", ")
        ));
    }
    let middle = at(&all, "outsideTotal", 0.5);
    e.say(format!(
        "    phần do Voice bridge thêm vào (tổng - {page_delay:.0}ms của trang): trung vị {}",
        show(middle.map(|m| m - page_delay))
    ));
    let by_shape: Vec<String> = SHAPES
        .iter()
        .enumerate()
        .map(|(i, (label, ..))| {
            let these: Vec<&Row> = rows.iter().filter(|r| r.shape == i).collect();
            format!("{label} {}", show(at(&these, "outsideTotal", 0.5)))
        })
        .collect();
    e.say(format!(
        "TOM {} {name:<8} đủ chữ {right}/{} | sai {wrong_words}/{words} từ | hụt {gaps} | từ nói xong tới có chữ: {}  tất cả {}/{} | mất đầu/cuối xấu nhất {}/{}",
        if e.suite.old { "cũ " } else { "mới" },
        rows.len(),
        by_shape.join("  "),
        show(middle),
        show(at(&all, "outsideTotal", 0.95)),
        show(at(&all, "firstWordLoss", 0.0)),
        show(at(&all, "lastWordLoss", 0.0)),
    ));
}

//! Nhóm `history`: nói xong là không mất câu, dù thứ gì tắt giữa chừng. Micro giả thật sự phát tiếng, engine thật, đĩa thật.

use crate::env::{Env, Place, tail};
use crate::groups::{Group, ends_like, nothing_spoken_is_kept, plug_microphone, speak};
use crate::speech::Listener;
use crate::{Res, pause};
use serde_json::{Value, json};
use std::path::Path;
use std::time::{Duration, Instant};

pub fn keeping(e: &mut Env, _: &Group) -> Res {
    if e.suite.python() {
        e.say("    (bỏ qua: bản Python không có lịch sử)");
        return Ok(());
    }
    plug_microphone(e)?;
    let first = one_sentence(e, 70)?;
    let kept = entries(e)?;
    e.check(
        "câu vừa nói nằm trong lịch sử, kèm bản thu",
        kept.len() == 1 && kept[0]["text"] == first && has_audio(&kept[0]),
        json!(kept).to_string(),
    );
    stopped_while_speaking(e, "-KILL", "bị giết")?;
    stopped_while_speaking(e, "-TERM", "bị tắt")?;
    chrome_closed_while_speaking(e)?;
    keep_nothing(e)
}

fn entries(e: &Env) -> Res<Vec<Value>> {
    let page = e.ask(&json!({"op": "history"}))?;
    let entries = page["entries"].as_array();
    Ok(entries.ok_or_else(|| page.to_string())?.clone())
}

fn has_audio(entry: &Value) -> bool {
    entry["audioSeconds"].as_f64().is_some_and(|s| s > 1.0)
}

/// Chữ trong ô nhập của trang chat mà engine đã giữ hộ.
pub fn drafts(e: &Env) -> Res<Vec<String>> {
    let drafts = entries(e)?.into_iter().filter(|e| e["kind"] == "draft");
    Ok(drafts.map(|e| e["text"].to_string()).collect())
}

/// Bản thu trên đĩa của câu mới nhất.
pub fn newest_audio(e: &Env) -> Res<Vec<i16>> {
    audio(e, entries(e)?.first().ok_or("lịch sử trống")?)
}

fn audio(e: &Env, entry: &Value) -> Res<Vec<i16>> {
    let bytes = std::fs::read(e.path(&format!("history/audio/{}.pcm", entry["id"])))?;
    let samples = bytes.as_chunks::<2>().0.iter();
    Ok(samples.map(|b| i16::from_le_bytes(*b)).collect())
}

/// Nghe thẳng bản thu trên đĩa, không qua engine hay trang nào.
fn recorded(e: &Env, entry: &Value) -> Res<String> {
    let samples = audio(e, entry)?;
    let mut listener = Listener::new(48_000);
    listener.feed(samples.iter().map(|v| f32::from(*v) / 32_768.0));
    Ok(listener.finish().0)
}

fn retry(e: &Env, entry: &Value) -> Res<String> {
    let r = e.cli.run(&["history", "retry", &entry["id"].to_string()])?;
    if r.out.is_empty() {
        return Err(r.err.into());
    }
    Ok(r.out)
}

/// Nói trọn một câu bằng micro; trả về chữ nhận được.
fn one_sentence(e: &Env, seed: u64) -> Res<String> {
    let mut said = speak(e, 7, seed)?;
    said.finish()?;
    let r = e.cli.run(&["stop"])?;
    if !ends_like(&said.text, &r.out) {
        return Err(format!("{} | {} {}", r.out, said.text, r.err).into());
    }
    pause(100);
    Ok(r.out)
}

fn stopped_while_speaking(e: &Env, signal: &str, how: &str) -> Res {
    let before = entries(e)?.len();
    let begun = Instant::now();
    let mut said = speak(e, 12, 71)?;
    pause(1500);
    let spoken_for = begun.elapsed().as_secs_f64();
    e.stop_daemon(signal)?;
    said.finish()?;
    e.start_daemon()?;
    e.wait_tabs()?;
    let kept = entries(e)?;
    let on_disk = kept[0]["audioSeconds"].as_f64().unwrap_or(0.0);
    e.check(
        &format!("engine {how} khi đang nói: mở lại vẫn còn phần đã nói"),
        kept.len() == before + 1 && kept[0]["kind"] == "interrupted" && on_disk > spoken_for - 0.5,
        format!("nói {spoken_for:.1} giây, còn {on_disk:.1} giây"),
    );
    let asked = until(e, |state| state["overlay"]["kind"] == "interrupted");
    let text = retry(e, &kept[0])?;
    // Câu bị cắt ngang nên từ đầu và từ cuối có thể nghe dở; phần giữa phải đúng.
    let words: Vec<&str> = text.split_whitespace().collect();
    let middle = words
        .get(1..words.len().saturating_sub(1))
        .unwrap_or_default();
    let now = entries(e)?;
    e.check(
        "  có hỏi khôi phục, và khôi phục ra đúng chữ đã nói",
        asked.is_ok()
            && middle.len() >= 3
            && said.text.contains(&middle.join(" "))
            && now[0]["text"] == text
            && now.len() == kept.len(),
        format!("{text} | {}", said.text),
    );
    Ok(())
}

fn chrome_closed_while_speaking(e: &mut Env) -> Res {
    let mut said = speak(e, 9, 72)?;
    pause(1200);
    e.stop_browser()?;
    said.finish()?;
    let r = e.cli.run(&["stop"])?;
    pause(100);
    let failed = entries(e)?.remove(0);
    e.check(
        "Chrome tắt khi đang nói: báo lỗi, cả câu vẫn nằm trong lịch sử",
        r.out.is_empty() && failed["kind"] == "failed" && has_audio(&failed),
        format!("{failed} {}", tail(&r.err, 80)),
    );
    // Engine cũng khởi động lại: bản thu phải tới từ đĩa, không phải từ bộ nhớ.
    e.stop_daemon("-TERM")?;
    e.start_daemon()?;
    e.open_browser(Place::Virtual, true)?;
    let (text, on_disk) = (retry(e, &failed)?, recorded(e, &failed)?);
    e.check(
        "  bản thu trên đĩa có đủ mọi từ",
        ends_like(&said.text, &without_one_tear(&on_disk)),
        format!("{on_disk} | {}", said.text),
    );
    e.check(
        "  mở lại Chrome rồi thử lại: ra đúng từng từ trong bản thu, không phải nói lại",
        text == on_disk && entries(e)?[0]["text"] == text,
        format!("{text} | {on_disk}"),
    );
    Ok(())
}

/// Chrome đang giữ micro mà chết thì PipeWire trên máy chậm khựng một nhịp, đứt đôi từ đang nói: 10 trong 32 lần trên máy CI, lần
/// nào lỗ cũng có sẵn trong bản thu. Tiếng đó chưa từng tới engine, nên bỏ qua đúng một chỗ như vậy.
fn without_one_tear(heard: &str) -> String {
    let mut words: Vec<&str> = heard.split_whitespace().collect();
    if let Some(at) = words.windows(2).position(|pair| pair[0] == pair[1]) {
        words.remove(at);
    }
    words.join(" ")
}

fn keep_nothing(e: &Env) -> Res {
    e.write_settings(&json!({"keepHistory": "nothing"}))?;
    e.stop_daemon("-TERM")?;
    e.start_daemon()?;
    e.wait_tabs()?;
    let folder = e.path("history");
    let erased = !Path::new(&folder).exists();
    let mut said = speak(e, 7, 73)?;
    let while_speaking = !Path::new(&folder).exists();
    said.finish()?;
    let r = e.cli.run(&["stop"])?;
    e.check(
        "chọn không lưu: câu cũ bị xóa, câu mới vẫn ra chữ mà không ghi gì ra đĩa",
        erased && while_speaking && !Path::new(&folder).exists() && ends_like(&said.text, &r.out),
        format!("{} | {} {}", r.out, said.text, tail(&r.err, 80)),
    );
    nothing_spoken_is_kept(e, &[&said.text])
}

fn until(e: &Env, wanted: impl Fn(&Value) -> bool) -> Res {
    let end = Instant::now() + Duration::from_secs(8);
    while !wanted(&e.ask(&json!({"op": "watch"}))?) {
        if Instant::now() > end {
            return Err("chờ quá 8 giây".into());
        }
        pause(50);
    }
    Ok(())
}

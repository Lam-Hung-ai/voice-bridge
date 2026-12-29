//! Các nhóm thử. Tên từng phép kiểm giữ đúng như `test/run.py`, để đối chiếu hai bộ thử với nhau.

use crate::env::{EXTENSION, Env, Place, Reply, head, join, tail, wait};
use crate::history;
use crate::keys;
use crate::latency;
use crate::lock;
use crate::nested;
use crate::opening;
use crate::paste;
use crate::speech::{Rng, Say, WORD_MS, write_wav};
use crate::{Res, pause};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tungstenite::Message;
use tungstenite::client::IntoClientRequest;
use voice_bridge_core::text::drop_final_stop;

pub struct Group {
    pub name: &'static str,
    pub about: &'static str,
    /// `tên.tệp?tham số`, tham số giải thích ở `test/www/d.html`.
    pub pages: &'static [&'static str],
    pub autoplay: bool,
    pub from_store: bool,
    /// Khác `Virtual` thì cần Hyprland đang chạy, nên phải gọi riêng.
    pub place: Place,
    pub test: fn(&mut Env, &Group) -> Res,
}

const fn group(
    name: &'static str,
    about: &'static str,
    pages: &'static [&'static str],
    test: fn(&mut Env, &Group) -> Res,
) -> Group {
    Group {
        name,
        about,
        pages,
        autoplay: true,
        from_store: false,
        place: Place::Virtual,
        test,
    }
}

pub const GROUPS: [Group; 26] = [
    group(
        "media_recorder",
        "MediaRecorder",
        &["a.a.html"],
        media_recorder,
    ),
    group(
        "audio_worklet",
        "AudioWorklet, nhấn giữ, shadow DOM",
        &["b.b.html"],
        audio_worklet,
    ),
    group("webrtc", "WebRTC", &["c.c.html"], webrtc),
    group(
        "track_processor",
        "MediaStreamTrackProcessor, đọc thẳng từng khối như Claude thật",
        &["tp.d.html?rec=ws&nghe=tp&conn=100&interim=1&final=70"],
        track_processor,
    ),
    group(
        "interruptions",
        "Trang tự ngắt, tab tải lại, hủy liên tục, hai lượt gối nhau, engine thứ hai",
        &[
            "ep.d.html?rec=ws&conn=150&interim=1&final=100&endpoint=900",
            "ws.d.html?rec=ws&conn=250&interim=1&final=700",
        ],
        interruptions,
    ),
    group(
        "broken_pages",
        "Nút hỏng và chuyển trang, trang chỉ nhận cú bấm thật, chữ về muộn",
        &[
            // Engine thử theo thứ tự này: trang hỏng trước, trang tốt ngay sau.
            "dead.d.html?dead=1",
            "ok.d.html?rec=mr&final=300",
            "strict.d.html?strict=1&rec=mr",
            "fix.d.html?rec=ws&interim=1&final=50&fix=1000",
        ],
        broken_pages,
    ),
    group(
        "restarts",
        "Engine chết, tự nạp mã mới, hai profile, Ctrl+C giữa lượt",
        &["ok.d.html?rec=mr&final=300"],
        restarts,
    ),
    group(
        "end_signal",
        "Học tin báo hết chữ, mạng chậm, trang thôi gửi tin đó, chữ đến sau cả tin đó",
        &["kt.d.html?rec=ws&conn=100&interim=1&final=80&nhanh=1&bao=1"],
        end_signal,
    ),
    group(
        "mic",
        "start/stop với micro giả, rút micro giữa lượt",
        &["ok.d.html?rec=ws&conn=100&interim=1&final=100"],
        microphone,
    ),
    Group {
        autoplay: false,
        ..group(
            "locked_audio",
            "Chrome còn khóa âm thanh: không cờ autoplay, không ai bấm vào trang",
            &[
                "w1.d.html?rec=ws&conn=100&interim=1&final=100",
                "w2.d.html?rec=mr&final=300",
            ],
            locked_audio,
        )
    },
    Group {
        from_store: true,
        ..group(
            "consent",
            "Cài từ Store: chưa bấm đồng ý thì không có gì vào trang",
            &["ok.d.html?rec=mr&final=300"],
            consent,
        )
    },
    group(
        "words",
        "Trang dùng ngôn ngữ khác, từ khóa sai, và trang đòi đăng nhập",
        &[
            "de.d.html?rec=ws&conn=100&interim=1&final=200&nut=Diktat%20starten&dung=Diktat%20beenden&gui=Nachricht%20senden",
            "es.d.html?rec=ws&conn=100&interim=1&final=200&nut=Iniciar%20dictado&dung=Detener%20dictado&gui=Enviar%20mensaje",
            "en.d.html?rec=ws&conn=100&interim=1&final=200",
            "out.d.html?rec=mr&final=200&dangnhap=Log%20in",
            "la.d.html?rec=mr&final=200&nut=Xyzzy",
            "claude.d.html?rec=mr&final=200&ra=1&dangxuat=1",
        ],
        words,
    ),
    group(
        "sign_in",
        "Chưa đăng nhập: trang mời đăng nhập, hoặc bật hộp chặn khi hết lượt dùng thử",
        &[
            // Engine thử theo thứ tự này: hai trang bị chặn trước, rồi trang tốt. Trang `guest` chưa đăng nhập nên bị xếp cuối.
            "wall.d.html?rec=mr&final=200&wall=click",
            "end.d.html?rec=mr&final=200&wall=stop",
            "guest.d.html?rec=mr&final=200&guest=Sign%20in",
            "ok.d.html?rec=mr&final=200&help=Sign%20in%20to%20another%20account",
            "late.d.html?rec=mr&final=200&guest=Log%20in&slow=3000",
        ],
        sign_in,
    ),
    group(
        "history",
        "Không mất câu: engine bị giết, Chrome tắt, và chọn không lưu gì",
        &["ok.d.html?rec=mr&final=300"],
        history::keeping,
    ),
    group(
        "endurance",
        "Lượt ngắn liên tiếp, rò rỉ bộ nhớ và tệp mở",
        &[
            "m1.d.html?rec=mr&final=100",
            "m2.d.html?rec=ws&interim=1&final=70",
        ],
        endurance,
    ),
    group(
        "stalls",
        "Trang bị đứng từng lúc giữa lượt nói",
        &[
            "s1.d.html?rec=ws&interim=1&final=70",
            "s2.d.html?rec=mr&final=100",
            "s3.d.html?rec=ws&nghe=tp&interim=1&final=70",
        ],
        stalls,
    ),
    group(
        "long_stall",
        "Trang đứng một lần, lâu hơn cả lớp đệm",
        &[
            "w1.d.html?rec=ws&interim=1&final=70",
            "w3.d.html?rec=ws&nghe=tp&interim=1&final=70",
        ],
        long_stall,
    ),
    group(
        "first_turn",
        "Câu đầu tiên sau khi mở trang, lúc trang còn bận",
        &[
            "claude.d.html?rec=ws&nghe=tp&pre=90&conn=150&interim=1&final=70",
            "grok.d.html?rec=ws&pre=130&conn=200&interim=1&final=120",
        ],
        first_turn,
    ),
    // Độ trễ của trang theo số đo trên trang thật: docs/05-so-do-do-tre.md
    group(
        "claude",
        "Độ trễ, trang chậm như Claude thật",
        &["claude.d.html?rec=ws&nghe=tp&pre=90&conn=150&interim=1&final=70"],
        latency::measure,
    ),
    group(
        "grok",
        "Độ trễ, trang chậm như Grok thật",
        &["grok.d.html?rec=ws&pre=130&conn=200&interim=1&final=120"],
        latency::measure,
    ),
    group(
        "chatgpt",
        "Độ trễ, trang chậm như ChatGPT thật",
        &["chatgpt.d.html?rec=mr&pre=120&final=950"],
        latency::measure,
    ),
    group(
        "gemini",
        "Độ trễ, trang chậm như Gemini thật",
        &["gemini.d.html?rec=ws&pre=130&conn=250&interim=1&final=650&endpoint=1200"],
        latency::measure,
    ),
    Group {
        place: Place::RealDesktop,
        ..group(
            "hyprland",
            "Cửa sổ ẩn trên Hyprland thật",
            &[
                "ws.d.html?rec=ws&conn=150&interim=1&final=100",
                "strict.d.html?rec=mr&strict=1&final=300",
            ],
            hyprland,
        )
    },
    Group {
        place: Place::NestedDesktop,
        ..group(
            "paste",
            "Dán chữ và clipboard, trong một Hyprland riêng",
            &["paste.a.html"],
            paste::pasting,
        )
    },
    Group {
        place: Place::NestedDesktop,
        ..group(
            "keys",
            "Phím nói từ lúc nhấn tới lúc có chữ, trong một Hyprland riêng",
            &["ok.d.html?rec=ws&conn=100&interim=1&final=300"],
            keys::talking,
        )
    },
    Group {
        place: Place::NestedDesktop,
        ..group(
            "opening",
            "Engine tự mở trang chat trong trình duyệt thật, trong một Hyprland riêng",
            &["ok.d.html?rec=mr&final=300"],
            opening::on_demand,
        )
    },
];

/// Trang đã nghỉ hẳn: nút về như cũ, ô nhập trống.
const IDLE: &str = "document.querySelector('#mic')?.getAttribute('aria-label')==='Dictation' && !document.querySelector('#ed').textContent";

fn seconds(since: Instant) -> f64 {
    since.elapsed().as_secs_f64()
}

fn sentence(words: usize, pauses: &[(usize, usize)], seed: u64) -> Say<'_> {
    Say {
        words,
        pauses,
        trail: 0,
        seed,
    }
}

// ---------- ba kiểu trang ----------

fn three_turns(e: &Env, name: &str, learn: bool) -> Res {
    let (w, host) = (e.path("w.wav"), format!("{name}.localhost"));
    let want = sentence(8, &[(4, 400)], 0).write(&w)?.text;
    if learn {
        let r = e.cli.run(&["learn", &host, &w])?;
        let ok = r.err.contains("\"ms\"") || !r.out.is_empty();
        let note = if r.out.is_empty() {
            head(&r.err, 150)
        } else {
            ""
        };
        e.check(&format!("{name}: học nút"), ok, note);
    }
    for i in 1..=3 {
        let r = e.cli.run(&["file", &w, &host])?;
        e.check_text(&format!("{name}: đủ chữ, lượt {i}"), &r, &want);
    }
    Ok(())
}

fn media_recorder(e: &mut Env, _: &Group) -> Res {
    three_turns(e, "a", false)?;
    let quiet = e.path("q.wav");
    write_wav(&quiet, &vec![0; 48_000])?;
    let r = e.cli.run(&["file", &quiet, "a.localhost"])?;
    let ok = r.err.contains("không có tiếng nói") && r.out.is_empty();
    e.check("im lặng thì báo, không trả chữ bịa", ok, &r.err);
    Ok(())
}

fn audio_worklet(e: &mut Env, _: &Group) -> Res {
    three_turns(e, "b", true)?;
    let faint = e.path("q.wav");
    let (_, loud) = sentence(3, &[], 5).samples();
    let gain = 10_f64.powf(-28.0 / 20.0); // -28 dB
    let samples: Vec<i16> = loud.iter().map(|s| (f64::from(*s) * gain) as i16).collect();
    write_wav(&faint, &samples)?;
    let r = e.cli.run(&["file", &faint, "b.localhost"])?;
    // Trang giả không nghe ra giọng nhỏ thế này; điều cần thử là engine vẫn đưa nó tới trang.
    let reached = !r.out.is_empty() || r.err.contains("không nghe ra lời nào");
    let ok = reached && !r.err.contains("không có tiếng nói");
    e.check(
        "giọng rất nhỏ không bị coi là im lặng",
        ok,
        head(&r.err, 80),
    );
    Ok(())
}

fn webrtc(e: &mut Env, _: &Group) -> Res {
    three_turns(e, "c", true)
}

/// Trang này phải nhận thêm vài khối âm thanh sau cú bấm dừng rồi mới đóng micro. Nói xong mà ngừng gửi thì lượt nào cũng chậm thêm 100 ms.
fn track_processor(e: &mut Env, _: &Group) -> Res {
    three_turns(e, "tp", false)?;
    let w = e.path("w.wav");
    let mut waits = Vec::new();
    for seed in 0..5 {
        let spoken = sentence(5, &[], seed).write(&w)?;
        let r = e.cli.run(&["file", &w, "tp.localhost"])?;
        if r.out != spoken.text {
            e.say(format!("    sai: {} | {}", r.out, spoken.text));
        }
        waits.push(r.details()["ms"]["micClose"].as_u64().unwrap_or(9999));
    }
    waits.sort_unstable();
    e.check(
        "bấm dừng là trang đóng được micro ngay",
        waits[2] < 50,
        format!("{waits:?} ms"),
    );
    Ok(())
}

// ---------- interruptions ----------

fn interruptions(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    status_contract(e)?;

    let want = sentence(9, &[(3, 1400), (6, 1500)], 0).write(&w)?.text;
    let r = e.cli.run(&["file", &w, "ep.localhost"])?;
    e.check_text(
        "trang tự ngắt giữa câu (nghỉ 1,4 giây): vẫn đủ chữ",
        &r,
        &want,
    );
    e.check("  không gửi tin nhắn nào", e.js("ep", "sent")? == 0, "");

    let spoken = sentence(8, &[(4, 300)], 2).write(&w)?;
    let want = &spoken.text;
    let ws = ["file", &w, "ws.localhost"];
    let turn = e.cli.background(&ws);
    pause(900);
    e.js_forget("ws", "location.reload()")?;
    let r = join(turn)?;
    e.check_text("tab tải lại giữa lượt: tự phát lại, đủ chữ", &r, want);
    if e.suite.python() {
        e.cli.tool("pw-cli", &["destroy", "voice-bridge"])?;
        let r = e.cli.run(&ws)?;
        e.check_text("micro ảo bị xóa: tự tạo lại, đủ chữ", &r, want);
    } else {
        // Bản Rust không có micro ảo; đường âm thanh của nó là một track tự tạo nằm trong trang.
        e.js("ws", "duong=[];MediaStreamTrackGenerator=class extends MediaStreamTrackGenerator{constructor(o){super(o);duong.push(this)}};0")?;
        e.cli.run(&ws)?;
        let closed = e.js("ws", "duong.length&&duong.every(t=>t.readyState==='ended')")? == true;
        let before = e.js("ws", "duong.length")?.as_u64();
        let r = e.cli.run(&ws)?;
        let after = e.js("ws", "duong.length")?.as_u64();
        e.check_text(
            "đường âm thanh của lượt trước đã đóng: tự dựng cái mới, đủ chữ",
            &r,
            want,
        );
        e.check(
            "  xong lượt là đóng hẳn, không dùng lại",
            closed && after > before,
            format!("{before:?} -> {after:?}"),
        );
    }

    let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let mut rng = Rng::new(now.as_nanos() as u64);
    cancel_after(e, &ws, (0..5).map(|_| rng.between(50.0, 500.0) as u64))?;
    let r = e.cli.run(&ws)?;
    e.check_text("bấm rồi hủy liên tục 5 lần, lượt sau vẫn đúng", &r, want);
    cancel_after(e, &ws, [50, 70, 100, 130, 160, 190, 220, 250].into_iter())?;
    let r = e.cli.run(&ws)?;
    e.check_text(
        "hủy đúng lúc trang vừa bị bấm mà chưa mở micro: trang không kẹt",
        &r,
        want,
    );
    pause(1200);
    let ok = e.js("ws", IDLE)? == true && e.js("ws", "sent")? == 0;
    e.check("  sau đó trang nghỉ, ô nhập trống, không gửi gì", ok, "");

    let turn = e.cli.background(&ws);
    pause(800);
    e.cli.run(&["start"])?;
    let stopped = e.cli.run(&["stop"])?;
    let r = join(turn)?;
    e.check(
        "bấm phím nói khi đang chạy một file: không cắt ngang, không trả chữ của file",
        r.out == *want && stopped.out.is_empty() && stopped.err.contains("chưa bắt đầu"),
        format!("{} | {}{}", r.out, stopped.out, head(&stopped.err, 60)),
    );

    e.js("ws", "q.cham=1")?;
    let r = e.cli.run(&ws)?;
    e.js("ws", "delete q.cham")?;
    e.check_text("trang thêm dấu chấm cuối: đã bỏ", &r, want);
    if !e.suite.python() {
        final_stop(e); // gọi thẳng hàm Rust; bản Python có bài riêng trong test/run.py
    }
    unknown_addresses(e)?;

    // Lượt 2 bắt đầu khi trang còn xử lý lượt 1.
    let v = e.path("v.wav");
    let want_2 = sentence(5, &[], 9).write(&v)?.text;
    let second = ["file", &v, "ws.localhost"];
    let turn = e.cli.background(&ws);
    pause((spoken.secs * 1000.0) as u64);
    // Lượt 1 thu xong nhưng trang còn đang xử lý: đúng lúc cần thử. Chờ cứng một khoảng thì máy bận là hụt.
    let begun = Instant::now();
    while e.status()?["recording"] == true && seconds(begun) < 5.0 {
        pause(20);
    }
    let r2 = e.cli.run(&second)?;
    let r1 = join(turn)?;
    e.check(
        "nói lượt 2 khi lượt 1 chưa xong: cả hai đủ chữ",
        r1.out == *want && r2.out == want_2,
        format!(
            "{} / {} | {want} / {want_2} {}",
            r1.out,
            r2.out,
            tail(&r2.err, 90)
        ),
    );
    if !e.suite.python() {
        nothing_spoken_is_kept(e, &[want, &want_2])?; // bản Python in câu đã nói ra màn hình
    }
    let refused = e.cli.run(&["serve"])?;
    let r = e.cli.run(&second)?;
    e.check(
        "chạy daemon thứ hai: bị từ chối, cái đang chạy không hỏng",
        refused.err.contains("đang chạy") && r.out == want_2,
        format!("{} | {}", tail(&refused.err, 60), r.out),
    );
    if !e.suite.python() {
        // Hai bản dùng chung socket và cổng, nên phải nhường nhau.
        let backup = e.cli.using(e.suite.root.join("voice_bridge.py"));
        match backup.run(&["serve"]) {
            Ok(refused) => e.check(
                "bản Python dự phòng cũng bị từ chối khi bản Rust đang chạy",
                refused.err.contains("đang chạy"),
                tail(&refused.err, 60),
            ),
            Err(why) => e.say(format!(
                "    (bỏ qua: không chạy được bản Python dự phòng: {why})"
            )),
        }
    }
    Ok(())
}

/// Ba từ liền nhau của câu đã nói mà có trong nhật ký hay số đo là đã lộ nội dung.
pub fn nothing_spoken_is_kept(e: &Env, spoken: &[&str]) -> Res {
    let mut kept = e.shared.log_of("daemon");
    let stats = std::fs::read_to_string(e.path("stats"))?;
    let turns = stats.lines().count();
    kept.push_str(&stats);
    let mut logs = 0;
    for file in std::fs::read_dir(e.path("logs")).into_iter().flatten() {
        kept.push_str(&std::fs::read_to_string(file?.path())?);
        logs += 1;
    }
    let words: Vec<Vec<&str>> = spoken.iter().map(|s| s.split(' ').collect()).collect();
    let leaked: Vec<String> = words
        .iter()
        .flat_map(|w| w.windows(3))
        .map(|w| w.join(" "))
        .filter(|w| kept.contains(w))
        .collect();
    e.check(
        "câu đã nói không có trong nhật ký hay số đo",
        leaked.is_empty() && turns > 0 && !kept.is_empty(),
        format!(
            "{turns} lượt, {logs} tệp nhật ký, {} byte; lộ: {leaked:?}",
            kept.len()
        ),
    );
    Ok(())
}

/// Bắt đầu một lượt rồi hủy sau chừng ấy ms, lần lượt từng mốc.
fn cancel_after(e: &Env, turn: &[&str], delays: impl Iterator<Item = u64>) -> Res {
    for ms in delays {
        let job = e.cli.background(turn);
        pause(ms);
        e.cli.run(&["cancel"])?;
        join(job)?;
    }
    Ok(())
}

fn status_contract(e: &Env) -> Res {
    let sample = e.suite.root.join("tests/contract/status.json");
    let want: Value = serde_json::from_slice(&std::fs::read(sample)?)?;
    // Tab hiện ra trước, tình trạng của nó tới sau một chút.
    let begun = Instant::now();
    let got = loop {
        let got = e.status()?;
        let tabs = got["tab"].as_object().into_iter().flatten();
        if tabs.fold(true, |all, (_, t)| all && !t["start"].is_null()) || seconds(begun) > 10.0 {
            break got;
        }
        pause(100);
    };
    let kinds = |v: &Value| -> BTreeMap<String, &'static str> {
        let fields = v.as_object().into_iter().flatten();
        fields
            .filter(|(k, _)| !matches!(k.as_str(), "type" | "extensionVersion"))
            .map(|(k, v)| {
                let kind = match v {
                    _ if k == "tab" => "pages",
                    Value::Null => "null",
                    Value::Bool(_) => "bool",
                    Value::Number(_) => "number",
                    Value::String(_) => "string",
                    Value::Array(_) => "array",
                    Value::Object(_) => "object",
                };
                (k.clone(), kind)
            })
            .collect()
    };
    let fields = |v: &Value| -> BTreeSet<String> {
        v.as_object()
            .into_iter()
            .flatten()
            .map(|(k, _)| k.clone())
            .collect()
    };
    let mut shape = fields(&want["tab"]["claude.ai"]);
    if e.suite.python() {
        shape.remove("signIn"); // bản dự phòng không phân biệt được là cần đăng nhập
    }
    let tabs: Vec<&Value> = got["tab"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(_, t)| t)
        .collect();
    e.check(
        "trả lời status khớp mẫu mà ứng dụng desktop dựa vào",
        kinds(&got) == kinds(&want) && !tabs.is_empty() && tabs.iter().all(|t| fields(t) == shape),
        head(&got.to_string(), 200),
    );
    Ok(())
}

fn final_stop(e: &Env) {
    let wrong: Vec<String> = [
        ("Xong. Rồi.", "Xong. Rồi"),
        ("Thật à?", "Thật à?"),
        ("Hay!", "Hay!"),
        ("Để xem...", "Để xem..."),
        ("cam, táo, v.v.", "cam, táo, v.v."),
        ("bản 3.5.", "bản 3.5"),
        ("好的。", "好的"),
        (".", "."),
        ("", ""),
    ]
    .into_iter()
    .filter(|(given, want)| drop_final_stop(given) != *want)
    .map(|(given, _)| format!("{given} -> {}", drop_final_stop(given)))
    .collect();
    e.check(
        "  giữ ?, !, ..., v.v. và dấu chấm giữa câu",
        wrong.is_empty(),
        wrong.join("; "),
    );
    let long = "a.".repeat(8000) + "x";
    let begun = Instant::now();
    std::hint::black_box(drop_final_stop(std::hint::black_box(&long)));
    let ms = begun.elapsed().as_millis();
    e.check(
        "  chữ dài bất thường không làm server đứng",
        ms < 100,
        format!("{ms}ms"),
    );
}

fn unknown_addresses(e: &Env) -> Res {
    let mut accepted = Vec::new();
    for bad in [
        "https://claude.ai.evil.com/",
        "http://evil.com/",
        "http://evil.com/.localhost:1/",
        "http://ws.localhost.evil.com:1/",
        "--app=x",
    ] {
        if !e.cli.run(&["open", bad])?.err.contains("không biết trang") {
            accepted.push(bad);
        }
    }
    let known = e.pages.iter().find(|(name, _)| name == "ws");
    let url = &known.ok_or("nhóm này không có trang ws")?.1;
    let r = e.cli.run(&["open", url])?;
    e.check(
        "open: từ chối địa chỉ lạ, vẫn nhận trang thử trên máy này",
        accepted.is_empty() && r.out.contains("đã mở sẵn"),
        format!("{} {}", accepted.join(" "), r.out),
    );
    Ok(())
}

// ---------- broken_pages ----------

fn broken_pages(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    let spoken = sentence(8, &[(4, 300)], 3).write(&w)?;
    let want = &spoken.text;
    let begun = Instant::now();
    let r = e.cli.run(&["file", &w])?;
    e.check(
        "trang đầu hỏng nút: tự chuyển trang khác, đủ chữ",
        r.out == *want && r.details()["failover"] == "dead.localhost -> ok.localhost",
        format!(
            "{:.1} giây sau khi nói xong; {}",
            seconds(begun) - spoken.secs,
            tail(&r.err, 60)
        ),
    );
    let begun = Instant::now();
    let r = e.cli.run(&["file", &w])?;
    e.check(
        "  lượt sau tránh trang hỏng, không phải chờ nữa",
        r.out == *want
            && r.details()["host"] == "ok.localhost"
            && r.details()["failover"].is_null(),
        format!("{:.1} giây", seconds(begun) - spoken.secs),
    );
    let begun = Instant::now();
    let r = e.cli.run(&["file", &w, "strict.localhost"])?;
    e.check(
        "trang chỉ nhận cú bấm thật: báo lỗi rõ, không treo",
        r.err.contains("không mở micro"),
        format!("{:.0} giây; {}", seconds(begun), head(&r.err, 80)),
    );
    // Lượt đầu có thể thiếu đuôi: trang phải tự nhận ra chữ muộn và chờ lâu hơn ở các lượt sau.
    e.cli.run(&["file", &w, "fix.localhost"])?;
    pause(1200);
    let (mut turns, mut last) = (1, Reply::default());
    while turns < 6 && last.out != *want {
        turns += 1;
        last = e.cli.run(&["file", &w, "fix.localhost"])?;
        pause(1000);
    }
    e.check(
        "trang sửa chữ muộn 1 giây: phát hiện và tự chờ lâu hơn",
        last.out == *want,
        format!("đủ chữ từ lượt {turns}"),
    );
    Ok(())
}

// ---------- sign_in ----------

fn sign_in(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    let want = sentence(6, &[], 3).write(&w)?.text;
    let r = e.cli.run(&["file", &w])?;
    e.check(
        "hai trang đầu bật hộp đăng nhập (lúc bấm, và lúc nghe xong): tự chuyển trang khác, đủ chữ",
        r.out == want && r.details()["failover"] == "wall.localhost -> ok.localhost",
        format!("{} {}", r.details()["failover"], tail(&r.err, 80)),
    );
    let needs_sign_in = |e: &Env, name: &str| -> Res<bool> {
        let state = e.ask(&json!({"op": "watch"}))?;
        let host = format!("{name}.localhost");
        let sources = state["sources"].as_array().cloned().unwrap_or_default();
        Ok(sources
            .iter()
            .any(|s| s["host"] == host && s["status"] == "needsSignIn"))
    };
    let marked = nested::until("hai trang báo cần đăng nhập", || {
        (needs_sign_in(e, "wall").ok()? && needs_sign_in(e, "end").ok()?).then_some(())
    });
    e.check(
        "  cả hai được đánh dấu cần đăng nhập, không phải lỗi micro",
        marked.is_ok(),
        format!("{marked:?}"),
    );
    for name in ["wall", "end"] {
        let r = e.cli.run(&["file", &w, &format!("{name}.localhost")])?;
        e.check(
            &format!("gọi thẳng trang {name}: nói rõ là cần đăng nhập, không gửi tin nhắn"),
            r.err.contains("đòi đăng nhập") && e.js(name, "sent")? == 0,
            head(&r.err, 80),
        );
    }
    let open = e.js("wall", "document.querySelectorAll('dialog:modal').length")?;
    e.check(
        "  hộp đăng nhập còn nguyên để người dùng đăng nhập: trang không bị tải lại",
        open.as_u64() > Some(0),
        open.to_string(),
    );

    let late = nested::until("trang có nút đăng nhập hiện muộn", || {
        needs_sign_in(e, "late").ok()?.then_some(())
    });
    e.check(
        "nút đăng nhập hiện sau nút đọc chính tả: trang báo lại là cần đăng nhập",
        late.is_ok(),
        format!("{late:?}"),
    );

    // Có nút đọc chính tả mà chưa đăng nhập: không được dùng.
    let r = e.cli.run(&["file", &w, "guest.localhost"])?;
    let (sent, clicked) = (e.js("guest", "sent")?, e.js("guest", "turns")?);
    e.check(
        "trang cho đọc thử khi chưa đăng nhập: báo cần đăng nhập, không bấm nút, không đưa tiếng vào",
        r.err.contains("đòi đăng nhập")
            && needs_sign_in(e, "guest")?
            && sent == 0
            && clicked == 0,
        format!("{sent} {clicked} {}", head(&r.err, 80)),
    );
    e.js("guest", "guest.click()")?;
    e.js_forget(
        "guest",
        "postMessage({voiceBridge:'in',m:{type:'probe'}},location.origin);0",
    )?;
    pause(1500);
    let state = e.ask(&json!({"op": "watch"}))?;
    let sources = state["sources"].as_array().cloned().unwrap_or_default();
    let after = sources.into_iter().find(|s| s["host"] == "guest.localhost");
    let after = after.map_or(Value::Null, |s| s["status"].clone());
    e.check(
        "  đăng nhập xong là dùng được ngay, không bị coi là vừa hỏng",
        after == "ready",
        after.to_string(),
    );
    let r = e.cli.run(&["file", &w, "guest.localhost"])?;
    e.check_text(
        "  đăng nhập xong thì dùng được, không phải tải lại trang",
        &r,
        &want,
    );
    e.check(
        "liên kết có chữ \"sign in\" trong câu dài hơn không làm trang bị coi là chưa đăng nhập",
        !needs_sign_in(e, "ok")?,
        "",
    );
    Ok(())
}

// ---------- end_signal ----------

/// Tin báo hết chữ: tự học, dùng được, và không bao giờ làm mất chữ khi mạng chậm hoặc trang đổi cách làm.
fn end_signal(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    let want = sentence(8, &[(4, 300)], 6).write(&w)?.text;
    let turn = ["file", &w, "kt.localhost"];
    let settled = |d: &Value| d["ms"]["settle"].as_f64().unwrap_or(f64::MAX);
    // Bản Python bỏ khóa này đi vì chưa biết tên mới, nên với nó chỉ thử được chữ và thời gian.
    let python = e.suite.python();
    let by_silence = |d: &Value| python || d["settledBy"] == "stillText";
    let by_signal = |d: &Value| python || d["settledBy"] == "endSignal";
    let go = |name: &str, right: &dyn Fn(&Value) -> bool, want: &str| -> Res {
        let r = e.cli.run(&turn)?;
        let d = r.details();
        pause(1100); // cho trang theo dõi xong và học
        let mut note = format!("{}, chờ {}ms", d["settledBy"], d["ms"]["settle"]);
        if r.out != want {
            note += &format!("; {} | {want} {}", r.out, head(&r.err, 90));
        }
        e.check(name, r.out == want && right(&d), note);
        Ok(())
    };
    for i in 1..=3 {
        go(&format!("học, lượt {i}"), &by_silence, &want)?;
    }
    for i in 1..=2 {
        let name = format!("đã học, lượt {i}: chốt ngay khi có tin");
        go(&name, &|d| by_signal(d) && settled(d) < 200.0, &want)?;
    }
    e.js("kt", "q.final=1100")?;
    go(
        "mạng chậm 1,1 giây, chữ cũ đứng yên: vẫn đợi đủ câu",
        &by_signal,
        &want,
    )?;
    e.js("kt", "q.final=80;q.bao=0")?;
    go("trang thôi gửi tin: vẫn đủ chữ", &by_silence, &want)?;
    go(
        "  lượt sau quay về cách cũ",
        &|d| settled(d) < 1300.0,
        &want,
    )?;
    e.js("kt", "q.bao=1")?;
    for _ in 0..4 {
        e.cli.run(&turn)?;
    }
    e.js("kt", "q.sau=400")?;
    e.cli.run(&turn)?;
    pause(1200);
    let r = e.cli.run(&["last"])?;
    e.check(
        "chữ đến sau tin báo hết: phát hiện được",
        r.details()["lateText"].is_string(),
        tail(&r.err, 90),
    );
    go("  và thôi tin tin đó", &by_silence, &format!("{want} tam"))
}

// ---------- restarts ----------

fn restarts(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    let want = &sentence(8, &[(4, 300)], 3).write(&w)?.text;
    let turn = ["file", &w, "ok.localhost"];

    let job = e.cli.background(&turn);
    pause(900);
    e.stop_daemon("-KILL")?;
    join(job)?;
    let begun = Instant::now();
    while e.js("ok", IDLE)? != true && seconds(begun) < 15.0 {
        pause(200);
    }
    e.check(
        "daemon chết giữa lượt: trang tự đóng micro và dọn",
        seconds(begun) < 14.0,
        format!("{:.1} giây", seconds(begun)),
    );
    let _ = std::fs::remove_file(e.socket()); // bị giết nên không kịp tự xóa
    e.start_daemon()?;
    let waited = e.wait_tabs()?;
    let r = e.cli.run(&turn)?;
    let note = format!("nối lại {waited:.1} giây; {}", r.out);
    e.check("daemon bật lại: tự nối lại, đủ chữ", r.out == *want, note);

    let path = e.path("ext/manifest.json");
    let mut manifest: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    manifest["version"] = json!("0.9");
    std::fs::write(&path, manifest.to_string())?;
    e.stop_daemon("-TERM")?;
    e.start_daemon()?;
    pause(3000);
    e.wait_tabs()?;
    let r = e.cli.run(&turn)?;
    let version = e.status()?["extensionVersion"].clone();
    e.check(
        "mã tiện ích trên đĩa đổi: tự nạp bản mới",
        r.out == *want && version == "0.9",
        format!("{version}; {}", r.out),
    );

    // Profile Chrome thứ hai cũng cài tiện ích nhưng không có trang nào.
    let mut hello = format!("ws://127.0.0.1:{}", e.port).into_client_request()?;
    let origin = format!("chrome-extension://{EXTENSION}").parse()?;
    hello.headers_mut().insert("origin", origin);
    let (mut other, _) = tungstenite::connect(hello)?;
    let tabs = json!({"type": "tabs", "tabs": [], "hosts": [], "version": "0.9", "protocol": 3});
    other.send(Message::text(tabs.to_string()))?;
    pause(300);
    let r = e.cli.run(&turn)?;
    e.check_text(
        "hai profile cùng nối: lệnh tới đúng profile có trang",
        &r,
        want,
    );
    let _ = other.close(None);
    drop(other);
    let r = e.cli.run(&turn)?;
    e.check_text("đóng một profile: vẫn chạy", &r, want);
    if !e.suite.python() {
        another_window_of_the_same_page(e, &turn, want)?;
    }

    // Lượt nói bằng micro, để chắc chắn có tiến trình thu mà tắt.
    plug_microphone(e)?;
    e.cli.run(&["start", "ok.localhost"])?;
    pause(900);
    let busy = audio_tools(&e.socket());
    let begun = Instant::now();
    e.stop_daemon("-INT")?;
    let took = seconds(begun);
    pause(300);
    let left = audio_tools(&e.socket());
    e.check(
        "Ctrl+C giữa lượt: tắt gọn, không sót tiến trình",
        busy > 0 && left == 0,
        format!("{took:.1} giây; trước đó có {busy} tiến trình thu, phát; sót {left}"),
    );
    e.start_daemon()?;
    e.wait_tabs()?;

    if !e.suite.python() {
        dies_with_the_microphone_closed(e)?; // bản Python chạy qua `uv`, nên không biết giết đúng tiến trình nào
    }
    e.js_forget("sw", "chrome.runtime.reload()")?;
    pause(2000);
    let waited = e.wait_tabs()? + 2.0;
    let r = e.cli.run(&turn)?;
    let note = format!("{waited:.1} giây; {} {}", r.out, tail(&r.err, 90));
    e.check("nạp lại tiện ích: tab tự phục hồi", r.out == *want, note);
    Ok(())
}

/// Cửa sổ lạ mở sau, nên trước đây lệnh đi vào nó thay cho cửa sổ engine đã mở (L-08).
fn another_window_of_the_same_page(e: &Env, turn: &[&str], want: &str) -> Res {
    for token in ["", "=e2e-la"] {
        let stranger = e.open_tab(&format!("{}#voice-bridge{token}", e.first_page()?))?;
        pause(1500);
        let r = e.cli.run(turn)?;
        let seen = e.js_in(
            &stranger,
            "[window.turns, sessionStorage.voiceBridge, location.hash]",
        )?;
        e.check(
            "cùng trang mở thêm ở cửa sổ khác: giọng nói chỉ vào đúng cửa sổ của ta",
            r.out == want && seen[0] == 0 && seen[1] != "" && seen[2] == "",
            format!("mã {token:?}: {} | cửa sổ lạ: {seen}", r.out),
        );
        e.close_tab(&stranger)?;
    }
    Ok(())
}

/// Bị giết thì engine không kịp dọn gì. Chỉ giết đúng nó, không giết cả nhóm tiến trình của nó.
fn dies_with_the_microphone_closed(e: &Env) -> Res {
    e.cli.run(&["start", "ok.localhost"])?;
    pause(900);
    let busy = audio_tools(&e.socket());
    Command::new("kill")
        .args(["-KILL", &e.daemon_pid()?.to_string()])
        .status()?;
    pause(500);
    let left = audio_tools(&e.socket());
    e.check(
        "engine bị giết giữa lượt: micro tự đóng",
        busy > 0 && left == 0,
        format!("trước đó có {busy} tiến trình thu; sót {left}"),
    );
    e.stop_daemon("-KILL")?;
    e.start_daemon()?;
    e.wait_tabs()?;
    Ok(())
}

/// Số tiến trình thu, phát, giải mã đang chạy và thuộc về đúng engine của nhóm này.
fn audio_tools(socket: &str) -> usize {
    let ours = format!("VOICE_BRIDGE_SOCK={socket}");
    let has = |file: std::path::PathBuf, test: &dyn Fn(&[u8]) -> bool| {
        std::fs::read(file).is_ok_and(|b| b.split(|c| *c == 0).any(test))
    };
    let processes = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    processes
        .filter(|p| {
            has(p.path().join("environ"), &|v| v == ours.as_bytes())
                && has(p.path().join("cmdline"), &|v| {
                    [&b"pw-cat"[..], b"pw-record", b"ffmpeg"]
                        .iter()
                        .any(|t| v.ends_with(t))
                })
        })
        .count()
}

// ---------- mic ----------

/// Cắm một micro vào PipeWire riêng của nhóm thử.
pub fn plug_microphone(e: &Env) -> Res {
    plug(e, "fakemic", 1000)
}

/// `priority` cao nhất thì thành micro mặc định.
fn plug(e: &Env, name: &str, priority: u32) -> Res {
    let node = format!(
        "{{ factory.name=support.null-audio-sink node.name={name} media.class=Audio/Source/Virtual object.linger=true audio.position=[MONO] priority.session={priority} }}"
    );
    e.cli.tool("pw-cli", &["create-node", "adapter", &node])?;
    pause(600);
    Ok(())
}

/// Người đang nói vào micro vừa cắm.
pub struct Speaking {
    pub text: String,
    mouth: Child,
    /// Lệnh `start` mất bao nhiêu ms.
    lag: f64,
}

pub fn speak(e: &Env, words: usize, seed: u64) -> Res<Speaking> {
    let begun = Instant::now();
    e.cli.run(&["start"])?;
    let lag = seconds(begun) * 1000.0;
    pause(150);
    let speaking = say_aloud(e, words, seed)?;
    Ok(Speaking { lag, ..speaking })
}

/// Nói một câu vào micro giả. Không đụng gì tới engine.
pub fn say_aloud(e: &Env, words: usize, seed: u64) -> Res<Speaking> {
    say_into(e, "fakemic", words, seed)
}

fn say_into(e: &Env, microphone: &str, words: usize, seed: u64) -> Res<Speaking> {
    let w = e.path("w.wav");
    let text = sentence(words, &[(3, 350)], seed).write(&w)?.text;
    let runtime = e.path("rt");
    let mouth = Command::new("pw-cat")
        .args(["-p", "--target", "0", "-P", "{ node.name=mouth }"])
        .args(["--latency", "20ms", &w])
        .env("PIPEWIRE_RUNTIME_DIR", &runtime)
        .env("XDG_RUNTIME_DIR", &runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let begun = Instant::now();
    let mut told = false;
    loop {
        let ports = e.cli.tool("pw-link", &["-o"])?;
        if let Some(port) = ports.split_whitespace().find(|p| p.starts_with("mouth")) {
            let mut link = e.cli.command("pw-link");
            let linked = link
                .args([port, &format!("{microphone}:input_MONO")])
                .output()?;
            if linked.status.success() {
                return Ok(Speaking {
                    text,
                    mouth,
                    lag: 0.0,
                });
            }
            // Đã gặp một lần, chưa lặp lại được: ghi lại đủ để lần sau biết cổng nào vắng mặt.
            if !told {
                told = true;
                e.say(format!(
                    "  nối lại micro giả: {} | {port} | lối vào: {}",
                    String::from_utf8_lossy(&linked.stderr).trim(),
                    e.cli.tool("pw-link", &["-i"])?.replace('\n', " "),
                ));
            }
        }
        if seconds(begun) > 5.0 {
            return Err(if told {
                "không nối được tiếng vào micro giả".into()
            } else {
                "pw-cat không hiện ra trong PipeWire".into()
            });
        }
    }
}

impl Speaking {
    /// Đợi nói xong. Chưa nối được dây thì `pw-cat` không bao giờ tự thoát.
    pub fn finish(&mut self) -> Res {
        if wait(&mut self.mouth, Duration::from_secs(15)) {
            return Ok(());
        }
        self.mouth.kill()?;
        self.mouth.wait()?;
        Err("pw-cat phát mãi không xong".into())
    }
}

/// Đầu file phát ra trước khi nối dây xong, nên chỉ so từ thứ hai trở đi.
pub fn ends_like(said: &str, heard: &str) -> bool {
    let rest = heard.split_once(' ').map_or("", |(_, rest)| rest);
    !heard.is_empty() && said.ends_with(rest)
}

/// Chọn micro khác micro mặc định trong cài đặt. Rút nó ra thì vẫn nói được, bằng micro mặc định.
fn a_chosen_microphone_is_used(e: &Env) -> Res {
    plug(e, "deskmic", 1)?;
    let default = e.cli.tool("pactl", &["get-default-source"])?;
    let choose = |microphone: Value| -> Res {
        e.write_settings(&json!({"microphone": microphone}))?;
        let reply = e.ask(&json!({"op": "applySettings"}))?;
        (reply["type"] == "ok")
            .then_some(())
            .ok_or_else(|| reply.to_string().into())
    };
    let heard_from = |microphone: &str, seed: u64| -> Res<(bool, String)> {
        e.cli.run(&["start"])?;
        pause(150);
        let mut s = say_into(e, microphone, 5, seed)?;
        s.finish()?;
        let r = e.cli.run(&["stop"])?;
        let note = format!("{microphone}: {} | {}", r.out, s.text);
        Ok((ends_like(&s.text, &r.out), note))
    };
    choose(json!({"id": "deskmic", "name": "Micro để bàn"}))?;
    let chosen = heard_from("deskmic", 37)?;
    let other = heard_from("fakemic", 38)?; // nói vào micro mặc định thì không được nghe thấy
    e.check(
        "chọn micro khác micro mặc định: chỉ nghe micro đã chọn",
        default == "fakemic" && chosen.0 && !other.0,
        format!("{} · {}", chosen.1, other.1),
    );
    e.cli.tool("pw-cli", &["destroy", "deskmic"])?;
    pause(300);
    let unplugged = heard_from("fakemic", 39)?;
    e.check(
        "micro đã chọn bị rút từ trước: vẫn nói được, bằng micro mặc định",
        unplugged.0,
        unplugged.1,
    );
    choose(Value::Null)
}

/// Đoạn có tiếng cuối cùng dài bao nhiêu ms, xét từng ô 2 ms.
fn last_word_ms(samples: &[i16]) -> usize {
    let loud = |cell: &&[i16]| cell.iter().any(|v| v.unsigned_abs() > 1000);
    let cells = samples.rchunks(96).skip_while(|cell| !loud(cell));
    cells.take_while(loud).count() * 2
}

/// Đường micro thật: start/stop, với một "micro" cắm vào PipeWire riêng.
fn microphone(e: &mut Env, _: &Group) -> Res {
    let count = |s: &str| s.split_whitespace().count();
    let r = e.cli.run(&["start"])?;
    e.check(
        "không có micro: báo ngay",
        r.err.contains("không có micro"),
        &r.err,
    );
    plug_microphone(e)?;
    let default = e.cli.tool("pactl", &["get-default-source"])?;
    let sources = e.cli.tool("pactl", &["list", "short", "sources"])?;
    // Bản Rust không được để lại micro ảo nào; bản Python có một cái, và nó không được làm mặc định.
    let virtual_mic = sources.contains("voice-bridge");
    e.check(
        "có micro thật thì micro ảo không giành làm mặc định",
        default == "fakemic" && virtual_mic == e.suite.python(),
        format!("mặc định: {default}; có micro ảo: {virtual_mic}"),
    );
    let mut stuck = 0;
    for ms in [0, 0, 0, 0, 10, 20, 40] {
        let pressed = e.cli.background(&["start"]);
        pause(ms);
        e.cli.run(&["stop"])?;
        join(pressed)?;
        pause(500);
        stuck += usize::from(e.status()?["recording"] == true);
        e.cli.run(&["cancel"])?;
    }
    if !e.suite.python() {
        e.check(
            "nhấn và nhả gần như cùng lúc: micro không bao giờ kẹt mở",
            stuck == 0,
            format!("kẹt {stuck}/7"),
        );
    }
    pause(2000);
    for i in 0..4 {
        let mut s = speak(e, 7, 20 + i)?;
        s.finish()?;
        let r = e.cli.run(&["stop"])?;
        let ok = ends_like(&s.text, &r.out) && count(&r.out) + 1 >= count(&s.text);
        let ms = &r.details()["ms"];
        let note = format!("{} | {} | lệnh start {:.0}ms {ms}", r.out, s.text, s.lag);
        e.check(&format!("start/stop lượt {}", i + 1), ok, head(&note, 330));
    }
    let mut dropped = speak(e, 7, 30)?;
    pause(1000);
    e.cli.run(&["cancel"])?;
    dropped.finish()?;
    let mut s = speak(e, 7, 31)?;
    s.finish()?;
    let r = e.cli.run(&["stop"])?;
    e.check(
        "hủy rồi nói lại",
        ends_like(&s.text, &r.out),
        format!("{} | {}", r.out, s.text),
    );
    if !e.suite.python() {
        // Trang kiểu Claude trả nốt chữ sau khi đã bấm dừng. Lượt sau thấy chữ đó thì dễ tưởng là người dùng gõ dở, rồi đem lưu.
        for (how, last_words_after) in [("ngay sau khi hủy", 100), ("rất muộn", 2500)] {
            e.js("ok", &format!("q.final = {last_words_after}; 0"))?;
            let mut dropped = speak(e, 7, 33)?;
            pause(1300);
            e.cli.run(&["cancel"])?;
            dropped.finish()?;
            pause(last_words_after + 700);
            let left = e.js("ok", "ed.textContent")?;
            e.js("ok", "q.final = 100; 0")?;
            let mut s = speak(e, 4, 34)?;
            s.finish()?;
            let r = e.cli.run(&["stop"])?;
            let drafts = crate::history::drafts(e)?;
            e.check(
                &format!(
                    "trang trả nốt chữ của câu đã hủy {how}: không để lại trong ô nhập hay lịch sử"
                ),
                drafts.is_empty() && left == "" && ends_like(&s.text, &r.out),
                format!(
                    "ô nhập {left}, bản nháp {drafts:?}, câu sau {} | {}",
                    r.out, s.text
                ),
            );
        }
        // Chiều ngược lại: vừa hủy xong mà người dùng tự gõ vào trang đó thì chữ ấy phải được giữ.
        let mut dropped = speak(e, 4, 35)?;
        dropped.finish()?;
        e.cli.run(&["cancel"])?;
        pause(1000);
        e.js("ok", "ed.focus(); 0")?;
        e.type_for_real("ok", "toi go do")?;
        let mut s = speak(e, 4, 36)?;
        s.finish()?;
        let r = e.cli.run(&["stop"])?;
        let drafts = crate::history::drafts(e)?;
        e.check(
            "người dùng gõ dở vào trang ngay sau khi hủy: chữ đó được giữ trong lịch sử",
            drafts == ["\"toi go do\""] && ends_like(&s.text, &r.out),
            format!("bản nháp {drafts:?}, câu sau {} | {}", r.out, s.text),
        );
        let mut s = speak(e, 4, 40)?;
        s.finish()?;
        e.cli.run(&["cancel"])?;
        pause(200);
        let r = e.cli.run(&["retry"])?;
        let kept = last_word_ms(&crate::history::newest_audio(e)?);
        // Máy nhận dạng vẫn thường đoán ra từ bị cụt vài chục ms, nên phải đo thẳng bản thu.
        e.check(
            "hủy đúng lúc dứt lời rồi lấy lại: còn đủ từ cuối",
            ends_like(&s.text, &r.out) && kept + 6 >= WORD_MS,
            format!("{} | {} | từ cuối còn {kept} ms", r.out, s.text),
        );
    }
    if !e.suite.python() {
        a_chosen_microphone_is_used(e)?;
    }
    let mut s = speak(e, 10, 32)?;
    pause(1200);
    e.cli.tool("pw-cli", &["destroy", "fakemic"])?;
    pause(2500);
    let r = e.cli.run(&["stop"])?;
    s.mouth.kill()?;
    s.mouth.wait()?;
    // Từ đầu và từ cuối có thể nghe dở; phần giữa phải đúng.
    let words: Vec<&str> = r.out.split_whitespace().collect();
    let middle = words
        .get(1..words.len().saturating_sub(1))
        .unwrap_or_default();
    e.check(
        "rút micro giữa lượt: giữ phần đã nói, có cảnh báo",
        r.err.contains("micro bị ngắt") && !words.is_empty() && s.text.contains(&middle.join(" ")),
        format!("{} | {} | {}", r.out, s.text, head(&r.err, 90)),
    );
    Ok(())
}

// ---------- stalls ----------

/// Trang nặng chặn luồng chính của chính nó, nên âm thanh đi qua luồng đó tới muộn rồi tới dồn.
/// Đệm phải đủ dày để không hụt, và phần tới dồn không được tràn bộ đệm của Chromium: `docs/04`, mục "Bộ đệm giữa track và WebAudio".
fn stalls(e: &mut Env, _: &Group) -> Res {
    const LEARNING: u64 = 3;
    let w = e.path("w.wav");
    let count = |text: &str| text.split_whitespace().count();
    for (name, kind) in [
        ("s1", "WebAudio"),
        ("s2", "MediaRecorder"),
        ("s3", "MediaStreamTrackProcessor"),
    ] {
        e.js(
            name,
            "setInterval(()=>{const t=performance.now();while(performance.now()-t<130);},700);0",
        )?;
        let (mut right, mut missing, mut leads) = (0, 0, Vec::new());
        for seed in 0..LEARNING + 5 {
            let spoken = sentence(12, &[(4, 300), (8, 400)], seed).write(&w)?;
            let r = e.cli.run(&["file", &w, &format!("{name}.localhost")])?;
            missing += count(&spoken.text).saturating_sub(count(&r.out));
            right += u32::from(seed >= LEARNING && r.out == spoken.text);
            leads.push(r.details()["targetBufferMs"].as_f64().unwrap_or(0.0));
        }
        e.check(
            &format!("{kind}, trang đứng 130 ms mỗi 0,7 giây: tự học đệm dày hơn, đủ chữ"),
            right == 5 && missing == 0,
            format!("{right}/5 sau {LEARNING} lượt học, thiếu {missing} từ, đệm {leads:?}"),
        );
    }
    Ok(())
}

// ---------- long_stall ----------

/// Đứng lâu hơn cả lớp đệm: phải hở một chỗ, nhưng không được hở thêm. Trong lúc trang đứng, tiếng vẫn dồn về; chừng ấy đã là đệm rồi.
/// Hở ngắn thì máy nhận dạng thật vẫn nghe ra một từ, hở dài thì thành hai.
fn long_stall(e: &mut Env, _: &Group) -> Res {
    const STALL: usize = 400;
    let w = e.path("w.wav");
    // WebAudio đọc theo nhịp của loa, nên trang đứng thì nó tự hở. Đọc thẳng từng khối (Claude) thì chỉ hở nếu ta chèn im lặng vào.
    for (name, kind, longest) in [
        ("w1", "WebAudio", STALL),
        ("w3", "MediaStreamTrackProcessor", 120),
    ] {
        let host = format!("{name}.localhost");
        sentence(4, &[], 1).write(&w)?;
        e.cli.run(&["file", &w, &host])?; // câu đầu sau khi mở trang có cách xử lý riêng, xem nhóm `first_turn`
        let (mut holes, mut right) = (Vec::new(), 0);
        for after in [500, 570, 640] {
            let want = sentence(10, &[], after).write(&w)?.text;
            e.js(name, &format!("q.after={after};q.stall={STALL}"))?;
            let already = lock(&e.heard).len();
            let r = e.cli.run(&["file", &w, &host])?;
            right += u32::from(r.out == want);
            let hole = lock(&e.heard)[already..].iter().map(|h| h.hole).max();
            holes.push(hole.unwrap_or(usize::MAX));
        }
        e.check(
            &format!("{kind}, đứng {STALL} ms giữa câu: không chèn thêm im lặng vào chỗ hở"),
            holes.iter().all(|hole| *hole < longest) && (kind == "WebAudio" || right == 3),
            format!("khoảng lặng dài nhất {holes:?} ms, đủ chữ {right}/3"),
        );
    }
    Ok(())
}

// ---------- words ----------

fn words(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    let want = sentence(6, &[], 3).write(&w)?.text;
    let status = |e: &Env, name: &str| -> Res<Value> {
        let state = e.ask(&json!({"op": "watch"}))?;
        let sources = state["sources"].as_array().cloned().unwrap_or_default();
        let host = format!("{name}.localhost");
        let found = sources.into_iter().find(|s| s["host"] == host);
        Ok(found.map_or(Value::Null, |s| s["status"].clone()))
    };
    for (name, language) in [("de", "Đức"), ("es", "Tây Ban Nha")] {
        let r = e.cli.run(&["file", &w, &format!("{name}.localhost")])?;
        e.check(
            &format!(
                "trang tiếng {language}: nhận đúng nút nhờ từ khóa của ứng dụng, không gửi tin nhắn"
            ),
            r.out == want && e.js(name, "sent")? == 0,
            format!("{} {}", r.out, tail(&r.err, 80)),
        );
    }

    // Trang chờ 15 giây rồi mới báo là không dùng được.
    let known = |name: &str| {
        nested::until("trang báo tình trạng", || {
            let status = status(e, name).ok()?;
            (status != "opening" && !status.is_null()).then_some(status)
        })
    };
    let (out, odd) = (known("out")?, known("la")?);
    e.check(
        "phân biệt trang đòi đăng nhập với trang có nút lạ",
        out == "needsSignIn" && odd == "noDictation",
        format!("{out} {odd}"),
    );
    e.js("out", "vao.click()")?;
    let r = e.cli.run(&["file", &w, "out.localhost"])?;
    e.check_text(
        "  đăng nhập xong thì dùng được, không phải tải lại trang",
        &r,
        &want,
    );

    // Claude xóa sạch `sessionStorage` khi chuyển sang trang đăng nhập, và lần nữa khi quay về: dấu nhận ra cửa sổ của ta mất theo.
    let asked = nested::until("Claude đòi đăng nhập", || {
        (status(e, "claude").ok()? == "needsSignIn").then_some(())
    });
    e.js_forget("claude", "vao.click()")?;
    let back = nested::until("Claude dùng được", || {
        (status(e, "claude").ok()? == "ready").then_some(())
    });
    let r = e.cli.run(&["file", &w, "claude.localhost"])?;
    e.check(
        "trang xóa hết dấu vết khi đăng xuất và đăng nhập: vẫn nhận ra cửa sổ của ta",
        asked.is_ok() && back.is_ok() && r.out == want,
        format!("{asked:?} {back:?} {} {}", r.out, tail(&r.err, 80)),
    );

    // Trang mở quá lâu thì engine bảo tải lại. Đang có chữ người dùng gõ dở thì trang phải từ chối.
    let refresh =
        "window.marked=1;postMessage({voiceBridge:'in',m:{type:'refresh'}},location.origin);0";
    e.js("en", "ed.textContent='đang gõ dở';0")?;
    e.js_forget("en", refresh)?;
    pause(1500);
    let kept = e.js("en", "[window.marked, ed.textContent]")?;
    e.js("en", "ed.textContent='';0")?;
    e.js_forget("en", refresh)?;
    pause(1500);
    e.wait_tabs()?;
    let reloaded = e.js("en", "window.marked||0")?;
    let r = e.cli.run(&["file", &w, "en.localhost"])?;
    e.check(
        "làm mới trang: không đụng tới chữ đang gõ dở, và tải lại xong vẫn dùng được",
        kept == json!([1, "đang gõ dở"]) && reloaded == 0 && r.out == want,
        format!("{kept} {reloaded} {}", r.out),
    );

    // Danh sách sai hết cỡ: mọi từ đều chỉ vào nút gửi, đúng lúc ô nhập đang có chữ.
    let sent = [
        "message",
        "mensaje",
        "enviar",
        "submit",
        "nachricht",
        "send",
        "e",
    ];
    let wrong = |dictate: &[&str]| {
        let dictate: Vec<&str> = dictate.iter().copied().chain(sent).collect();
        json!({"dictate": dictate, "stop": sent, "done": sent}).to_string()
    };
    e.stop_daemon("-TERM")?;
    e.set("VOICE_BRIDGE_WORDS", &wrong(&["dictado"]));
    e.start_daemon()?;
    e.wait_tabs()?;
    pause(1000);
    for name in ["en", "es", "de"] {
        let host = format!("{name}.localhost");
        // Extension nhớ nút từ lượt trước nên không cần tới từ khóa. Trang đang dọn lượt trước thì chưa xóa được.
        nested::until("xóa công thức đã học", || {
            let r = e.cli.run(&["forget", &host]).ok()?;
            (r.out == "đã quên").then_some(())
        })?;
        let r = e.cli.run(&["file", &w, &host])?;
        let understood = name != "de"; // không còn từ nào để nhận nút tiếng Đức
        e.check(
            &format!("từ khóa sai, trang {name}: không bao giờ bấm nút gửi"),
            e.js(name, "sent")? == 0 && (r.out == want) == understood,
            format!("{} {}", r.out, tail(&r.err, 120)),
        );
    }
    Ok(())
}

// ---------- first_turn ----------

/// Trang vừa mở còn chạy mã khởi động, nên đứng lâu hơn mọi lúc khác, đúng khi tiếng dồn sẵn được đưa vào.
fn first_turn(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    let begun = Instant::now();
    let (mut turns, mut right, mut torn) = (0, 0, 0);
    while seconds(begun) < 30.0 {
        for site in ["claude", "grok"] {
            let want = sentence(5, &[], turns).write(&w)?.text;
            let r = e.cli.run(&["file", &w, &format!("{site}.localhost")])?;
            let details = r.details();
            let gaps = details["gaps"].as_u64().unwrap_or(0);
            turns += 1;
            right += usize::from(r.out == want);
            torn += usize::from(gaps > 0);
            if r.out != want || gaps > 0 {
                e.say(format!(
                    "    {site}: {} | {want} | hụt {gaps}, đệm {} {}",
                    r.out,
                    details["pageBufferMs"],
                    if r.out.is_empty() { &r.err } else { "" }
                ));
            }
        }
        e.stop_browser()?;
        e.open_browser(Place::Virtual, true)?;
    }
    e.check(
        "câu đầu tiên sau khi mở trang: đủ chữ",
        right as u64 == turns,
        format!("{right}/{turns} lượt, {torn} lượt hụt tiếng"),
    );
    // Đứng một lần giữa câu, lâu hơn lớp đệm dày nhất. Từ dài 140 ms, nghỉ 70 ms: hai lần lệch nhau nửa nhịp thì ít nhất một lần
    // rơi trúng giữa từ. Rơi vào chỗ nghỉ thì chữ vẫn đúng và không cần phát lại.
    let mut replays = [0; 2];
    let (mut right, mut heard) = (0, Vec::new());
    for after in [500, 605] {
        for (site, replays) in ["claude", "grok"].into_iter().zip(&mut replays) {
            e.js(site, &format!("q.after={after};q.stall=600"))?;
            let want = sentence(10, &[], turns).write(&w)?.text;
            let r = e.cli.run(&["file", &w, &format!("{site}.localhost")])?;
            let replayed = r.details()["replayed"] == true;
            *replays += u32::from(replayed);
            right += u32::from(r.out == want);
            heard.push(format!("{site} {after}: {} (phát lại: {replayed})", r.out));
        }
        e.stop_browser()?;
        e.open_browser(Place::Virtual, true)?;
    }
    e.check(
        "trang vừa mở đứng 600 ms giữa câu: phát lại, đủ chữ",
        right == 4 && replays.iter().all(|n| *n > 0),
        heard.join(" | "),
    );
    Ok(())
}

// ---------- locked_audio ----------

/// Bơm trong trang khi Chrome còn khóa âm thanh: không cờ autoplay, không ai bấm vào trang.
fn locked_audio(e: &mut Env, _: &Group) -> Res {
    e.set("VOICE_BRIDGE_INPUT", "page"); // bản Python phải bật; bản Rust chỉ có cách này
    plug_microphone(e)?;
    let w = e.path("w.wav");
    let say = Say {
        trail: 600,
        ..sentence(8, &[(4, 300)], 0)
    };
    let spoken = say.write(&w)?;
    e.js("w1", "g=Object.getOwnPropertyDescriptor(MediaStreamTrackGenerator.prototype,'writable');Object.defineProperty(MediaStreamTrackGenerator.prototype,'writable',{configurable:true,get(){throw Error('hong thu')}});0")?;
    let begun = Instant::now();
    let r = e.cli.run(&["file", &w, "w1.localhost"])?;
    let late = seconds(begun) - spoken.secs;
    let log = e.shared.log_of("daemon");
    e.check(
        "không dựng được đường âm thanh trong trang: báo đúng lỗi, không chờ hết giờ",
        log.contains("hong thu") && late < 6.0,
        format!("{late:.1} giây sau khi nói xong; {}", tail(&log, 90)),
    );
    // Trang tự tải lại nên hết hỏng, và lượt đó được phát lại: không phải nói lại.
    e.check_text("  trang tự tải lại rồi phát lại, đủ chữ", &r, &spoken.text);
    // Lỗi về trước cả khi ffmpeg đọc xong tệp, nên lượt đó còn giữ chỗ khoảng 0,1 giây.
    let begun = Instant::now();
    while e.status()?["recording"] == true {
        if seconds(begun) > 5.0 {
            return Err("lượt đã báo lỗi mà engine vẫn giữ chỗ thu".into());
        }
        pause(50);
    }
    for name in ["w1", "w2"] {
        for i in 1..=3 {
            let r = e.cli.run(&["file", &w, &format!("{name}.localhost")])?;
            e.check_text(&format!("{name}: đủ chữ, lượt {i}"), &r, &spoken.text);
        }
        let touched = e.js(name, "navigator.userActivation.hasBeenActive")?;
        let title = format!("{name}: chưa hề có thao tác thật, nên bài thử có ý nghĩa");
        e.check(&title, touched == false, "");
    }
    Ok(())
}

// ---------- consent ----------

fn consent(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    let want = sentence(6, &[], 4).write(&w)?.text;
    let turn = ["file", &w, "ok.localhost"];
    let shown = |id: &str| {
        e.js(
            "welcome",
            &format!("!document.querySelector('#{id}').hidden"),
        )
    };
    // Đợi extension xử lý xong cú bấm.
    let click = |id: &str| -> Res {
        e.js(
            "welcome",
            &format!("document.querySelector('#{id}').click()"),
        )?;
        pause(500);
        Ok(())
    };

    e.check(
        "cài xong thì tự mở trang xin đồng ý",
        shown("agree")? == true && shown("withdraw")? == false,
        "",
    );
    let untranslated = "[...document.querySelectorAll('[data-text]')].filter(x=>!x.textContent).map(x=>x.dataset.text).join()";
    let missing = e.js("welcome", untranslated)?;
    e.check("trang đó đủ chữ", missing == "", missing.to_string());

    // Bản Python không biết xét việc này; với nó chính extension từ chối, bằng câu khác.
    let reason = if e.suite.python() {
        "chưa đồng ý"
    } else {
        "bấm đồng ý"
    };
    let refused = |name: &str| -> Res {
        let r = e.cli.run(&turn)?;
        let ok = r.out.is_empty() && r.err.contains(reason);
        e.check(name, ok, format!("{} {}", r.out, r.err));
        Ok(())
    };
    refused("chưa đồng ý: engine từ chối và chỉ cách bật")?;
    // Ứng dụng bản cũ không biết xét điều này, nên chính extension cũng phải chặn.
    let begin = r#"ws.onmessage({data:JSON.stringify({type:'begin',id:1,host:'ok.localhost',input:'page'})});0"#;
    e.js("sw", begin)?;
    pause(1500);
    e.check(
        "chưa đồng ý mà vẫn có lệnh bắt đầu: trang không bị đụng tới",
        e.js("ok", IDLE)? == true,
        "",
    );

    click("agree")?;
    e.check_text("đồng ý xong: chạy ngay, đủ chữ", &e.cli.run(&turn)?, &want);
    click("withdraw")?;
    refused("rút lại đồng ý: dừng ngay")?;
    Ok(())
}

// ---------- endurance ----------

struct Usage {
    engine_mb: u64,
    open_files: usize,
    page_mb: f64,
}

fn usage(e: &Env) -> Res<Usage> {
    let pid = e.daemon_pid()?.to_string();
    let children = e.cli.tool("pgrep", &["-P", &pid])?;
    let (mut pages, mut open_files) = (0, 0);
    for p in children.split_whitespace().chain([pid.as_str()]) {
        // Tiến trình con có thể vừa thoát.
        let statm = std::fs::read_to_string(format!("/proc/{p}/statm")).unwrap_or_default();
        pages += statm
            .split_whitespace()
            .nth(1)
            .and_then(|n| n.parse().ok())
            .unwrap_or(0_u64);
        open_files += std::fs::read_dir(format!("/proc/{p}/fd")).map_or(0, Iterator::count);
    }
    let heap = e.js(
        "m1",
        "globalThis.gc?.(),Math.round(performance.memory.usedJSHeapSize/1e5)/10",
    )?;
    Ok(Usage {
        engine_mb: pages * 4 / 1024,
        open_files,
        page_mb: heap.as_f64().unwrap_or_default(),
    })
}

/// Chạy lặp: có lượt nào hỏng, có rò bộ nhớ, tệp mở, node âm thanh không.
fn endurance(e: &mut Env, _: &Group) -> Res {
    let w = e.path("w.wav");
    let (mut turns, mut right, mut totals, mut before) = (0, 0, Vec::new(), None);
    let begun = Instant::now();
    while seconds(begun) < 36.0 {
        let want = sentence(3, &[], turns).write(&w)?.text;
        let host = if turns % 2 == 1 { "m1" } else { "m2" };
        let r = e.cli.run(&["file", &w, &format!("{host}.localhost")])?;
        turns += 1;
        if r.out == want {
            right += 1;
            totals.push(r.details()["ms"]["total"].as_f64().unwrap_or_default());
        } else {
            e.say(format!("    sai: {} | {want} {}", r.out, r.err));
        }
        if turns == 4 {
            before = Some(usage(e)?);
        }
    }
    pause(1200);
    let before = before.ok_or("chưa chạy đủ 4 lượt")?;
    let after = usage(e)?;
    let nodes = e
        .cli
        .tool("pw-link", &["-o"])?
        .matches("voice-bridge-player")
        .count();
    let left = audio_tools(&e.socket());
    totals.sort_by(f64::total_cmp);
    let middle = totals.get(totals.len() / 2).copied().unwrap_or_default();
    // Tên cố định, số lượt ghi ở phần chú thích: máy nhanh chậm khác nhau thì số lượt khác nhau.
    e.check(
        "lượt ngắn liên tiếp không nghỉ, hai trang xen kẽ",
        right == turns,
        format!("{right}/{turns}; tổng trễ trung vị {middle:.0}ms"),
    );
    e.check(
        "không rò rỉ",
        after.engine_mb < before.engine_mb + 15
            && after.open_files <= before.open_files + 2
            && nodes + left == 0,
        format!(
            "engine {}->{}MB, tệp mở {}->{}, heap trang {}->{}MB, node âm thanh thừa {nodes}, tiến trình thừa {left}",
            before.engine_mb,
            after.engine_mb,
            before.open_files,
            after.open_files,
            before.page_mb,
            after.page_mb
        ),
    );
    Ok(())
}

// ---------- hyprland ----------

fn hyprland(e: &mut Env, _: &Group) -> Res {
    let focused = || -> Res<Value> {
        let window = e.cli.tool("hyprctl", &["activewindow", "-j"])?;
        let window: Value = serde_json::from_str(&window).unwrap_or_default();
        Ok(window["address"].clone())
    };
    let w = e.path("w.wav");
    let want = sentence(8, &[(4, 300)], 4).write(&w)?.text;
    let before = focused()?;
    pause(1000);
    e.say(format!("    {}", e.status()?));
    for name in ["ws", "strict", "ws", "strict"] {
        let r = e.cli.run(&["file", &w, &format!("{name}.localhost")])?;
        e.check_text(&format!("{name}: đủ chữ"), &r, &want);
    }
    e.check(
        "cửa sổ đang dùng không bị đổi",
        !before.is_null() && focused()? == before,
        "",
    );
    let r = e.cli.run(&["open", &e.pages[0].1])?;
    e.check(
        "mở lại trang đã mở thì bỏ qua",
        r.out.contains("đã mở sẵn"),
        &r.out,
    );
    Ok(())
}

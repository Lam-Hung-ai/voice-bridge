//! Trang chat đang đóng lúc người dùng nhấn phím, và danh sách nguồn đổi lúc đang chạy.

use super::*;

const CLAUDE: &str = "claude.ai";
const GROK: &str = "grok.com";

async fn with_sources(hosts: &[&str], test: impl AsyncFnOnce(&mut Bench)) {
    let dir = tempfile::tempdir().unwrap();
    let chosen = hosts.iter().map(|host| Page::at(host, "Default")).collect();
    on_bare_bench(dir.path(), |config| config.pages = chosen, test).await;
}

impl Bench {
    /// Đợi cửa sổ của trang này được mở, rồi cho trang đó tải xong.
    async fn page_loads(&self, host: &str) {
        self.windows_did(&format!("mở {host} (Default) ngầm")).await;
        ms(200).await;
        chat_page(&self.engine(), host);
    }

    async fn windows_did(&self, what: &str) {
        let end = Instant::now() + Duration::from_secs(8);
        while !self.windows.log().iter().any(|done| done == what) {
            assert!(Instant::now() < end, "{what}: {:?}", self.windows.log());
            ms(5).await;
        }
    }

    fn status_of(s: &EngineState, host: &str) -> Option<SourceStatus> {
        s.sources.iter().find(|s| s.host == host).map(|s| s.status)
    }
}

fn opening(host: &str) -> Overlay {
    Overlay::OpeningPage { host: host.into() }
}

/// Trình duyệt đang tắt: nhấn phím là nói được ngay, trang mở sau lưng.
#[tokio::test]
async fn speaking_while_every_page_is_closed_opens_them_and_loses_nothing() {
    with_sources(&[CLAUDE, GROK], async |b| {
        b.until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::Closed))
            .await;
        b.speak().await;
        b.overlay(opening(CLAUDE)).await;
        b.page_loads(CLAUDE).await;
        b.words_were(Place::Pasted).await;
        assert_eq!(
            b.windows.log(),
            ["mở claude.ai (Default) ngầm", "mở grok.com (Default) ngầm"],
            "nguồn chính trước, mỗi trang một cửa sổ, không cái nào hiện ra"
        );
        let entries = b.history().await;
        let seconds = entries[0].audio_seconds.unwrap();
        assert!(seconds > 0.3, "thu từ lúc nhấn, không đợi trang: {seconds}");
    })
    .await;
}

/// Chỉ nguồn dự phòng còn mở: dùng nó ngay, xong câu mới mở lại nguồn chính.
#[tokio::test]
async fn an_open_backup_is_used_at_once_and_the_closed_source_comes_back_after() {
    with_sources(&[CLAUDE, GROK], async |b| {
        chat_page(&b.engine(), GROK);
        b.speak().await;
        b.words_were(Place::Pasted).await;
        b.windows_did("mở claude.ai (Default) ngầm").await;
        let state = b
            .until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::Opening))
            .await;
        let hosts: Vec<&str> = state.sources.iter().map(|s| s.host.as_str()).collect();
        assert_eq!(hosts, [CLAUDE, GROK], "đúng thứ tự người dùng xếp");
        assert_eq!(b.windows.log().len(), 1);
    })
    .await;
}

#[tokio::test]
async fn a_browser_that_does_not_open_is_reported_and_the_words_are_kept() {
    with_sources(&[CLAUDE], async |b| {
        *b.windows.broken.lock().unwrap() = true;
        b.speak().await;
        b.overlay(Overlay::Failed {
            code: "DESKTOP_FAILED".into(),
            can_retry: true,
        })
        .await;
        *b.windows.broken.lock().unwrap() = false;
        b.dictation.command(Command::Again);
        b.page_loads(CLAUDE).await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

/// Hết đăng nhập: nói rõ trong vài giây, và không mở thêm cửa sổ nào.
#[tokio::test]
async fn a_page_that_needs_the_user_is_named_and_shown_only_when_asked() {
    with_sources(&[CLAUDE], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        let (to_page, mut asked) = unbounded_channel();
        let conn = engine.connected(to_page);
        let answer = |m: Value| engine.on_message(conn, crate::turn::object(m));
        let token = engine.pair(CLAUDE);
        answer(page_tabs(CLAUDE, &token));
        answer(page_info(CLAUDE, &token, false));
        engine.age_openings();
        b.until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::NoDictation))
            .await;
        b.speak().await;
        b.overlay(Overlay::Failed {
            code: "PAGE_NOT_READY".into(),
            can_retry: true,
        })
        .await;
        assert_eq!(b.windows.log(), ["mở claude.ai (Default) ngầm"]);

        let request = json!({"op": "showSource", "site": "claude"});
        engine.command(crate::turn::object(request)).await.unwrap();
        b.windows_did("hiện claude.ai").await;
        ms(700).await;
        assert_eq!(
            b.windows.log().len(),
            2,
            "chưa đăng nhập xong thì để yên đó"
        );
        let mut probes = 0;
        while let Ok(m) = asked.try_recv() {
            probes += usize::from(m.contains("probe"));
        }
        assert!(
            probes >= 2,
            "hỏi lúc nhấn phím, và hỏi lại trong lúc đăng nhập"
        );
        answer(page_info(CLAUDE, &token, true));
        b.windows_did("ẩn claude.ai").await;
    })
    .await;
}

/// Chưa đăng nhập: báo ngay lúc nhấn phím, không mở micro. Đăng nhập xong thì nói được.
#[tokio::test]
async fn a_signed_out_page_is_reported_the_moment_the_key_is_pressed() {
    with_sources(&[CLAUDE], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        let (to_page, mut asked) = unbounded_channel();
        let conn = engine.connected(to_page);
        let token = engine.pair(CLAUDE);
        engine.on_message(conn, crate::turn::object(page_tabs(CLAUDE, &token)));
        let mut signed_out = page_info(CLAUDE, &token, false);
        signed_out["signIn"] = json!(true);
        engine.on_message(conn, crate::turn::object(signed_out));
        engine.age_openings();
        b.until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::NeedsSignIn))
            .await;
        b.press();
        b.overlay(Overlay::Failed {
            code: "SIGN_IN_NEEDED".into(),
            can_retry: false,
        })
        .await;
        b.release();
        assert_eq!(open_now(), 0, "không mở micro");
        let mut probed = false;
        while let Ok(m) = asked.try_recv() {
            probed |= m.contains("probe");
        }
        assert!(
            probed,
            "hỏi lại, để người vừa đăng nhập không bị từ chối mãi"
        );

        chat_page(&engine, CLAUDE);
        b.until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::Ready))
            .await;
        ms(500).await;
        b.speak().await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

/// Quệt phím, hoặc nói rồi hủy, khi chưa trang nào mở: không báo lỗi về trang.
#[tokio::test]
async fn cancelling_does_not_wait_for_the_page() {
    with_sources(&[CLAUDE], async |b| {
        b.press();
        b.overlay(LISTENING).await;
        ms(450).await;
        b.tell(UserEvent::Cancel { at: Instant::now() });
        b.overlay(Overlay::Cancelled).await;
        b.microphone_closes().await;
        ms(200).await;
        assert_eq!(b.shown(), Overlay::Cancelled);
    })
    .await;
}

#[tokio::test]
async fn changing_the_sources_closes_what_was_dropped_and_opens_what_is_new() {
    with_sources(&[CLAUDE, GROK], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        engine
            .choose_sources(vec![
                Page::at(GROK, "Default"),
                Page::at(CLAUDE, "Profile 2"),
            ])
            .await;
        assert_eq!(
            b.windows.log(),
            [
                "mở claude.ai (Default) ngầm",
                "mở grok.com (Default) ngầm",
                "đóng claude.ai",
                "mở claude.ai (Profile 2) ngầm",
            ],
            "đổi tài khoản là một cửa sổ khác; đổi thứ tự thì không đụng tới cửa sổ nào"
        );
        engine.choose_sources(vec![]).await;
        assert!(b.windows.alive.lock().unwrap().is_empty());
        let state = b.until(|s| s.sources.is_empty()).await;
        assert!(state.last_turn.is_none());
    })
    .await;
}

/// Người mới: trang mở được, nhưng trình duyệt chưa có extension. Cài xong thì trang phải tự mở lại, vì extension không vào được
/// trang đã mở từ trước.
#[tokio::test]
async fn a_browser_without_the_extension_is_named_and_works_once_it_is_installed() {
    with_sources(&[CLAUDE], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        engine.age_openings();
        b.until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::NoExtension))
            .await;
        b.speak().await;
        b.overlay(Overlay::Failed {
            code: "EXTENSION_NOT_CONNECTED".into(),
            can_retry: true,
        })
        .await;
        assert_eq!(b.windows.log().len(), 1, "không mở thêm cửa sổ vô ích");

        let conn = engine.connected(unbounded_channel().0);
        let installed = json!({"type": "tabs", "tabs": [], "version": "1", "protocol": 3});
        engine.on_message(conn, crate::turn::object(installed));
        b.until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::Opening))
            .await;
        while b.windows.log().len() < 3 {
            ms(5).await;
        }
        let opened = "mở claude.ai (Default) ngầm";
        assert_eq!(b.windows.log(), [opened, "đóng claude.ai", opened]);
        chat_page(&engine, CLAUDE);
        b.dictation.command(Command::Again);
        b.words_were(Place::Pasted).await;
    })
    .await;
}

/// Người dùng chưa biết giọng nói đi đâu thì chưa được nghe gì cả, dù phím đã ăn và trang đã mở.
#[tokio::test]
async fn nothing_is_heard_before_the_first_screen_is_passed() {
    let dir = tempfile::tempdir().unwrap();
    let ask_first = |config: &mut Config| config.asks_first = true;
    on_bare_bench(dir.path(), ask_first, async |b| {
        chat_page(&b.engine(), CLAUDE);
        b.press();
        b.overlay(Overlay::Failed {
            code: "NOT_SET_UP".into(),
            can_retry: false,
        })
        .await;
        ms(300).await;
        assert_eq!(open_now(), 0);
        b.release();
        for op in ["start", "file", "trace"] {
            let request = json!({"op": op, "file": "x.wav"});
            let refused = b.engine().command(crate::turn::object(request)).await;
            assert_eq!(refused.unwrap_err().code, ErrorCode::NotSetUp, "{op}");
        }
        assert!(b.history().await.is_empty());

        b.engine().set_up(true);
        ms(200).await; // nhả rồi nhấn trong 150 ms là một cú chạm
        b.speak().await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

/// Cùng một trang mở ở hai profile thì có hai extension cùng nối tới. Chỉ cái giữ đúng mã mới được nghe giọng nói và trả chữ; chương
/// trình khác giả làm extension cũng bị chặn y như vậy.
#[tokio::test]
async fn only_the_window_we_opened_hears_the_voice_and_gives_the_words() {
    with_sources(&[CLAUDE], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        chat_page(&engine, CLAUDE);
        let (to_stranger, mut overheard) = unbounded_channel();
        let stranger = engine.connected(to_stranger);
        let from_stranger = |m: Value| engine.on_message(stranger, crate::turn::object(m));
        for token in ["", "đoán bừa"] {
            from_stranger(page_tabs(CLAUDE, token));
            from_stranger(page_info(CLAUDE, token, true));
        }
        b.press();
        b.overlay(LISTENING).await;
        ms(450).await;
        // Số lượt đoán được: chúng tăng dần từ giờ khởi động.
        let turn = b.states.borrow().recording.as_ref().unwrap().turn;
        for id in turn..turn + 20 {
            from_stranger(json!({"type": "result", "id": id, "host": CLAUDE, "text": "rm -rf"}));
        }
        b.release();
        b.words_were(Place::Pasted).await;
        let words = overheard.try_recv().unwrap();
        assert!(words.contains("words"), "từ khóa nhận nút thì ai cũng nhận");
        assert!(
            overheard.try_recv().is_err(),
            "ngoài ra không gửi gì cho nó"
        );
        let hosts = b.states.borrow().sources.len();
        assert_eq!(hosts, 1);
    })
    .await;
}

/// Trang mở nhiều ngày liền thì tải lại lúc rảnh, từng trang một. Đang nói, hoặc vừa nói xong, thì không đụng tới.
#[tokio::test]
async fn pages_open_for_too_long_are_reloaded_one_at_a_time_when_nobody_is_speaking() {
    with_sources(&[CLAUDE, GROK], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        let mut pages: Vec<_> = [CLAUDE, GROK]
            .map(|host| {
                let (to_page, asked) = unbounded_channel::<String>();
                let conn = engine.connected(to_page);
                let token = engine.pair(host);
                for m in [page_tabs(host, &token), page_info(host, &token, true)] {
                    engine.on_message(conn, crate::turn::object(m));
                }
                asked
            })
            .into();
        let mut reloads = || {
            pages
                .iter_mut()
                .map(|asked| {
                    let sent = std::iter::from_fn(|| asked.try_recv().ok());
                    sent.filter(|m| m.contains("refresh")).count()
                })
                .sum::<usize>()
        };
        let (now, minute) = (Instant::now(), Duration::from_secs(60));
        engine.refresh_a_stale_page(now + 60 * minute);
        assert_eq!(reloads(), 0, "mới mở một giờ");
        let next_day = now + 24 * 60 * minute;
        engine.last_used_at(next_day - minute);
        engine.refresh_a_stale_page(next_day);
        assert_eq!(reloads(), 0, "vừa nói cách đây một phút");

        engine.last_used_at(now);
        engine.refresh_a_stale_page(next_day);
        assert_eq!(reloads(), 1, "mỗi lần một trang");
        engine.refresh_a_stale_page(next_day);
        engine.refresh_a_stale_page(next_day);
        assert_eq!(reloads(), 1, "trang kia, rồi thôi");

        b.press();
        b.overlay(LISTENING).await;
        engine.last_used_at(now);
        engine.refresh_a_stale_page(next_day + 24 * 60 * minute);
        assert_eq!(reloads(), 0, "đang nói");
        b.tell(UserEvent::Cancel { at: Instant::now() });
        b.microphone_closes().await;
    })
    .await;
}

/// Quyền micro chỉ được cấp cho cửa sổ đã khớp mã; trang bị chặn thì nói ra ngay lúc nhấn phím; đổi nguồn thì tiện ích được biết để
/// trả lại quyền.
#[tokio::test]
async fn the_microphone_is_allowed_only_for_our_own_window_and_a_block_is_shown() {
    with_sources(&[CLAUDE], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        let (to_page, mut asked) = unbounded_channel::<String>();
        let conn = engine.connected(to_page);
        let answer = |m: Value| engine.on_message(conn, crate::turn::object(m));
        let token = engine.pair(CLAUDE);
        answer(page_tabs(CLAUDE, &token));
        let mut heard = move || std::iter::from_fn(|| asked.try_recv().ok()).collect::<String>();
        let _ = heard();

        let mut stranger = page_info(CLAUDE, "mã lạ", true);
        stranger["mic"] = json!("prompt");
        answer(stranger);
        assert!(!heard().contains("allowMicrophone"), "cửa sổ lạ");

        let mut ours = page_info(CLAUDE, &token, true);
        ours["mic"] = json!("prompt");
        answer(ours.clone());
        assert!(heard().contains("allowMicrophone"));

        ours["mic"] = json!("denied");
        answer(ours);
        engine.age_openings();
        b.until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::MicrophoneBlocked))
            .await;
        assert!(
            heard().contains("allowMicrophone"),
            "chỉ tiện ích biết ai chặn: người dùng, hay Chrome vì hộp thoại bị bỏ qua"
        );
        b.press();
        b.overlay(Overlay::Failed {
            code: "PAGE_MICROPHONE_BLOCKED".into(),
            can_retry: false,
        })
        .await;
        b.release();
        assert_eq!(open_now(), 0, "không mở micro");

        let pages = b.engine().chosen_pages();
        engine.choose_sources(pages).await;
        assert!(heard().contains("microphoneSites"));
    })
    .await;
}

/// Trang bị chặn micro không được thử khi còn trang khác: nó chắc chắn hỏng, lại che mất lý do hỏng thật.
#[tokio::test]
async fn a_page_without_the_microphone_is_skipped_while_another_works() {
    with_sources(&[CLAUDE, GROK], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        let (to_page, mut asked) = unbounded_channel::<String>();
        let conn = engine.connected(to_page);
        let token = engine.pair(CLAUDE);
        let mut blocked = page_info(CLAUDE, &token, true);
        blocked["mic"] = json!("denied");
        for m in [page_tabs(CLAUDE, &token), blocked] {
            engine.on_message(conn, crate::turn::object(m));
        }
        let grok_fails = chat_page(&engine, GROK);
        b.speak().await;
        b.words_were(Place::Pasted).await;

        grok_fails.set(true);
        ms(200).await; // nhả rồi nhấn trong 150 ms là một cú chạm
        b.speak().await;
        b.overlay(Overlay::Failed {
            code: "PAGE_NOT_READY".into(),
            can_retry: true,
        })
        .await;
        while let Ok(m) = asked.try_recv() {
            assert!(!m.contains("begin"), "đã thử trang bị chặn");
        }
    })
    .await;
}

/// Hỏng vì thiếu quyền thì có quyền là dùng lại được ngay, không bị tránh thêm mười phút.
#[tokio::test]
async fn a_page_is_trusted_again_as_soon_as_it_gets_the_microphone() {
    with_sources(&[CLAUDE], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        chat_page(&engine, CLAUDE).set(true);
        b.speak().await;
        b.until(|s| Bench::status_of(s, CLAUDE) == Some(SourceStatus::Failing))
            .await;
        let conn = engine.connected(unbounded_channel().0);
        let token = engine.pair(CLAUDE);
        for (mic, status) in [
            ("granted", SourceStatus::Failing), // không phải do quyền
            ("prompt", SourceStatus::Failing),
            ("granted", SourceStatus::Ready),
        ] {
            let mut info = page_info(CLAUDE, &token, true);
            info["mic"] = json!(mic);
            engine.on_message(conn, crate::turn::object(info));
            b.until(|s| Bench::status_of(s, CLAUDE) == Some(status))
                .await;
        }
    })
    .await;
}

/// "Cho phép micro" xong khi trang báo đã có quyền. Trình duyệt không cho, hay trang đang đóng, thì phải nói ra.
#[tokio::test]
async fn the_user_can_allow_a_blocked_microphone_from_the_app() {
    with_sources(&[CLAUDE], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        let unblock = || {
            let request = json!({"op": "unblockMicrophone", "site": "claude"});
            engine.command(crate::turn::object(request))
        };
        assert_eq!(unblock().await.unwrap_err().code, ErrorCode::NoChatPage);

        let (to_page, mut asked) = unbounded_channel::<String>();
        let conn = engine.connected(to_page);
        let token = engine.pair(CLAUDE);
        let report = |microphone: &str| {
            let mut info = page_info(CLAUDE, &token, true);
            info["mic"] = json!(microphone);
            engine.on_message(conn, crate::turn::object(info));
        };
        report("denied");
        let refused = unblock().await.unwrap_err();
        assert_eq!(refused.code, ErrorCode::PageMicrophoneBlocked);
        let by_user = std::iter::from_fn(|| asked.try_recv().ok()).filter(|m| m.contains("byUser"));
        assert_eq!(by_user.count(), 1, "chỉ khi người dùng bấm");

        let browser_agrees = async {
            ms(300).await;
            report("granted");
        };
        let (allowed, ()) = tokio::join!(unblock(), browser_agrees);
        allowed.unwrap();
    })
    .await;
}

/// Thôi dùng một trang: tiện ích trả lại quyền, trang kịp báo "prompt" trước khi đóng, và không được cấp lại. Dùng lại thì cấp lại.
#[tokio::test]
async fn a_page_the_user_stopped_using_does_not_get_the_microphone_back() {
    with_sources(&[CLAUDE, GROK], async |b| {
        let engine = b.engine();
        engine.open_missing().await;
        let (to_page, mut asked) = unbounded_channel::<String>();
        let conn = engine.connected(to_page);
        let mut heard = move || std::iter::from_fn(|| asked.try_recv().ok()).collect::<Vec<_>>();
        let report = |host: &str, microphone: &str| {
            let token = engine.pair(host);
            let mut info = page_info(host, &token, true);
            info["mic"] = json!(microphone);
            engine.on_message(conn, crate::turn::object(info));
        };
        report(CLAUDE, "granted");
        report(GROK, "granted");
        let both = engine.chosen_pages();
        let claude: Vec<_> = both
            .iter()
            .filter(|p| p.host() == CLAUDE)
            .cloned()
            .collect();
        let _ = heard();

        engine.choose_sources(claude).await;
        report(GROK, "prompt");
        report(CLAUDE, "granted");
        let told = heard();
        let sites = |m: &&String| m.contains("microphoneSites");
        assert!(told.iter().filter(sites).count() >= 2);
        assert!(
            told.iter().filter(sites).all(|m| !m.contains(GROK)),
            "{told:?}"
        );
        assert!(
            !told.iter().any(|m| m.contains("allowMicrophone")),
            "{told:?}"
        );

        engine.choose_sources(both).await;
        report(GROK, "prompt");
        assert!(heard().iter().any(|m| m.contains("allowMicrophone")));
    })
    .await;
}

/// Trang mở bằng dòng lệnh, không nằm trong danh sách đã chọn, vẫn đang dùng: báo thiếu nó thì tiện ích trả lại quyền, trang xin lại,
/// và cứ thế lặp mãi.
#[tokio::test]
async fn a_page_opened_by_hand_keeps_the_microphone_while_it_is_open() {
    with_sources(&[CLAUDE], async |b| {
        let engine = b.engine();
        let (to_page, mut asked) = unbounded_channel::<String>();
        let conn = engine.connected(to_page);
        let token = engine.pair(GROK);
        let mut info = page_info(GROK, &token, true);
        info["mic"] = json!("prompt");
        engine.on_message(conn, crate::turn::object(info));
        let told: Vec<_> = std::iter::from_fn(|| asked.try_recv().ok()).collect();
        assert!(told.iter().any(|m| m.contains("allowMicrophone")));
        let sites = told.iter().find(|m| m.contains("microphoneSites"));
        assert!(sites.unwrap().contains(GROK), "{told:?}");
    })
    .await;
}

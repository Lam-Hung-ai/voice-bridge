use super::*;
use std::array::from_fn;
use tempfile::{TempDir, tempdir};

const DAY: Duration = Duration::from_secs(24 * 3600);

fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_800_000_000 + seconds)
}

/// Từng từ một, xen khoảng lặng. Đều đều một mức thì bị coi là tiếng nền.
fn speech(frames: usize) -> Vec<Frame> {
    let loud = |n: usize| if n % 10 < 6 { 6000 } else { 60 };
    let frame = |n: usize| from_fn(|i| if (i + n) % 80 < 40 { loud(n) } else { -loud(n) });
    (0..frames).map(frame).collect()
}

fn spoken(text: &str) -> Outcome {
    Outcome::Spoken {
        text: text.into(),
        host: "claude.ai".into(),
        maybe_incomplete: false,
    }
}

const FAILED: Outcome = Outcome::Failed {
    code: ErrorCode::PageNotReady,
};

fn open(dir: &TempDir) -> Store {
    Store::open(&dir.path().join("history"), KeepHistory::FourteenDays).unwrap()
}

fn say(store: &mut Store, id: EntryId, seconds: u64) {
    store.begin(id, at(seconds)).unwrap();
    for frame in speech(10) {
        store.audio(id, &frame).unwrap();
    }
    store.end_audio(id);
}

fn texts(store: &Store) -> Vec<String> {
    let entries = store.page(None).unwrap().entries;
    entries
        .iter()
        .map(|e| e.text().unwrap_or("-").to_owned())
        .collect()
}

/// Mọi tệp còn trong thư mục, và mọi byte của chúng.
fn on_disk(dir: &Path) -> (Vec<String>, Vec<u8>) {
    let (mut names, mut bytes) = (Vec::new(), Vec::new());
    for path in files_in(dir).unwrap() {
        if path.is_dir() {
            let (inner, more) = on_disk(&path);
            names.extend(inner);
            bytes.extend(more);
        } else {
            names.push(path.file_name().unwrap().to_string_lossy().into_owned());
            bytes.extend(fs::read(&path).unwrap());
        }
    }
    names.sort();
    (names, bytes)
}

fn contains(bytes: &[u8], text: &str) -> bool {
    bytes.windows(text.len()).any(|w| w == text.as_bytes())
}

fn make_old(path: &Path, changed: SystemTime) {
    let file = OpenOptions::new().append(true).open(path).unwrap();
    file.set_modified(changed).unwrap();
}

#[test]
fn a_sentence_comes_back_with_its_words_and_its_sound() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    say(&mut store, 1, 0);
    assert!(texts(&store).is_empty(), "chưa xong thì chưa có gì để hiện");
    store.finish(1, at(0), &spoken("xin chào")).unwrap();
    let store = open(&dir); // đọc lại từ đĩa
    let entry = store.page(None).unwrap().entries.remove(0);
    assert_eq!(entry.id, 1);
    assert_eq!(entry.at, 1_800_000_000_000);
    assert_eq!(entry.audio_seconds, Some(0.2));
    assert_eq!(
        entry.content,
        EntryContent::Spoken {
            text: "xin chào".into(),
            host: "claude.ai".into(),
            maybe_incomplete: false
        }
    );
    let (when, recording) = store.load(1).unwrap();
    assert_eq!(when, at(0));
    assert!(recording.closed());
    assert_eq!(recording.frames(), speech(10));
}

#[test]
fn killed_while_speaking_the_words_so_far_can_be_recovered() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    say(&mut store, 1, 0);
    store.finish(1, at(0), &spoken("câu trước")).unwrap();
    store.begin(2, at(5)).unwrap();
    for frame in speech(30) {
        store.audio(2, &frame).unwrap();
    }
    drop(store);
    // Bị giết khi đang ghi dở một khung.
    let path = dir.path().join("history/audio/2.pcm");
    let half = private_options().append(true).open(path).unwrap();
    (&half).write_all(&[1; 777]).unwrap();

    let mut store = open(&dir);
    assert_eq!(store.recover().unwrap(), Some(2));
    assert_eq!(store.load(2).unwrap().1.frames(), speech(30));
    let entries = store.page(None).unwrap().entries;
    assert_eq!(entries[0].content, EntryContent::Interrupted);
    assert!(entries[0].audio_seconds.is_some());
    assert_eq!(entries[1].text(), Some("câu trước"));
    assert_eq!(open(&dir).recover().unwrap(), None, "chỉ hỏi một lần");

    store.finish(2, at(5), &spoken("câu cứu được")).unwrap();
    assert_eq!(texts(&store), ["câu cứu được", "câu trước"]);
}

#[test]
fn an_interrupted_silence_is_not_worth_asking_about() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    store.begin(1, at(0)).unwrap();
    store.audio(1, &[0; 960]).unwrap();
    let mut store = open(&dir);
    assert_eq!(store.recover().unwrap(), None);
    assert_eq!(on_disk(&dir.path().join("history")).0, [DATABASE]);
}

#[test]
fn a_failed_sentence_stays_until_a_retry_gets_its_words() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    say(&mut store, 1, 0);
    store.finish(1, at(0), &FAILED).unwrap();
    let entry = store.page(None).unwrap().entries.remove(0);
    let code = "PAGE_NOT_READY".to_owned();
    assert_eq!(entry.content, EntryContent::Failed { code });
    assert!(entry.audio_seconds.is_some(), "phải thử lại được");

    store.finish(1, at(0), &spoken("lần hai")).unwrap();
    assert_eq!(texts(&store), ["lần hai"]);
    store.finish(1, at(0), &FAILED).unwrap();
    assert_eq!(texts(&store), ["lần hai"], "thử lại hỏng không làm mất chữ");
    store.finish(1, at(0), &spoken("lần ba")).unwrap();
    assert_eq!(texts(&store), ["lần ba"]);
}

#[test]
fn a_cancelled_sentence_leaves_nothing_behind() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    store.begin(1, at(0)).unwrap();
    store.audio(1, &speech(1)[0]).unwrap();
    store.discard(1).unwrap();
    store.audio(1, &speech(1)[0]).unwrap(); // khung cuối tới sau lúc hủy
    assert_eq!(on_disk(&dir.path().join("history")).0, [DATABASE]);
    assert!(matches!(store.load(1), Err(StoreError::Gone)));

    store.restore(2, at(0), &speech(10)).unwrap(); // hoàn tác
    assert_eq!(store.load(2).unwrap().1.frames(), speech(10));
}

#[test]
fn long_lists_come_in_pages() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    for id in 1..=120 {
        store.finish(id, at(id), &spoken(&id.to_string())).unwrap();
    }
    let (mut seen, mut before) = (Vec::new(), None);
    loop {
        let page = store.page(before).unwrap();
        assert!(page.entries.len() <= ENTRIES_PER_PAGE);
        seen.extend(page.entries.iter().map(|e| e.id));
        before = seen.last().copied();
        if !page.more {
            break;
        }
    }
    assert_eq!(seen, (1..=120).rev().collect::<Vec<_>>());

    let long = "chữ ".repeat(LARGEST_PAGE / 6);
    for id in 201..=204 {
        store.finish(id, at(id), &spoken(&long)).unwrap();
    }
    let page = store.page(None).unwrap();
    assert!(page.more && page.entries.len() == 1);
}

#[test]
fn what_is_past_its_time_is_gone_from_the_disk_too() {
    let dir = tempdir().unwrap();
    let home = dir.path().join("history");
    let mut store = open(&dir);
    let secrets = ["cũ quá hạn", "còn hạn", "bản nháp cũ", "vừa nói"];
    store.finish(1, at(0), &spoken(secrets[0])).unwrap();
    store.draft(2, at(0), "claude.ai", secrets[2]).unwrap();
    say(&mut store, 3, 10 * 24 * 3600);
    store
        .finish(3, at(10 * 24 * 3600), &spoken(secrets[1]))
        .unwrap();
    say(&mut store, 4, 13 * 24 * 3600);
    store.finish(4, at(13 * 24 * 3600), &FAILED).unwrap();
    let now = at(0) + 14 * DAY + Duration::from_secs(1);
    say(&mut store, 5, 14 * 24 * 3600);
    store
        .finish(5, at(14 * 24 * 3600), &spoken(secrets[3]))
        .unwrap();
    for (name, changed) in [
        ("audio/3.pcm", at(10 * 24 * 3600)),
        ("audio/4.pcm", at(13 * 24 * 3600)),
        ("audio/5.pcm", at(14 * 24 * 3600)),
    ] {
        make_old(&home.join(name), changed);
    }
    for (name, changed) in [
        ("history.backup-v1.db", now - 2 * DAY),
        ("history.broken-1.db", now - 15 * DAY),
        ("history.broken-2.db", now - 2 * DAY),
        ("../drafts.txt", now - 15 * DAY),
    ] {
        fs::write(home.join(name), "nội dung cũ").unwrap();
        make_old(&home.join(name), changed);
    }

    assert!(store.purge(now).unwrap());
    assert!(!store.purge(now).unwrap(), "lần sau không còn gì để xóa");
    assert_eq!(texts(&store), [secrets[3], secrets[1]]);
    drop(store);
    let (names, bytes) = on_disk(&home);
    assert_eq!(names, ["5.pcm", "history.broken-2.db", DATABASE]);
    assert!(!dir.path().join(DRAFTS).exists());
    for (text, kept) in secrets.iter().zip([false, true, false, true]) {
        assert_eq!(contains(&bytes, text), kept, "{text}");
    }
}

#[test]
fn kept_forever_means_words_forever_but_sound_for_a_day() {
    let dir = tempdir().unwrap();
    let home = dir.path().join("history");
    let mut store = Store::open(&home, KeepHistory::Forever).unwrap();
    say(&mut store, 1, 0);
    store.finish(1, at(0), &spoken("giữ mãi")).unwrap();
    make_old(&home.join("audio/1.pcm"), at(0));
    fs::write(dir.path().join(DRAFTS), "nháp").unwrap();
    make_old(&dir.path().join(DRAFTS), at(0));
    store.purge(at(0) + 4000 * DAY).unwrap();
    let entry = store.page(None).unwrap().entries.remove(0);
    assert_eq!(entry.text(), Some("giữ mãi"));
    assert_eq!(entry.audio_seconds, None);
    assert!(dir.path().join(DRAFTS).exists());
}

#[test]
fn keeping_nothing_also_erases_what_was_kept_before() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    say(&mut store, 1, 0);
    drop(store);
    fs::write(dir.path().join(DRAFTS), "nháp").unwrap();
    fs::write(dir.path().join("turns.jsonl"), "số đo").unwrap();
    erase(&dir.path().join("history")).unwrap();
    erase(&dir.path().join("history")).unwrap(); // không có gì cũng không sao
    assert_eq!(on_disk(dir.path()).0, ["turns.jsonl"]);
}

/// Bản sau thêm một bước nâng cấp, và bước đó hỏng giữa chừng.
#[test]
fn a_failed_upgrade_leaves_the_old_data_as_it_was() {
    let dir = tempdir().unwrap();
    let home = dir.path().join("history");
    let mut store = open(&dir);
    store.finish(1, at(0), &spoken("dữ liệu cũ")).unwrap();
    drop(store);
    let before = fs::read(home.join(DATABASE)).unwrap();

    let half = "ALTER TABLE entries ADD COLUMN star INTEGER; UPDATE entries SET text = 'mất';";
    let broken = format!("{half} SELECT khong_co FROM entries;");
    let keep = KeepHistory::FourteenDays;
    let failed = Store::open_with(&home, keep, &[UPGRADES[0], &broken]);
    assert!(matches!(failed, Err(StoreError::Database(_))));
    assert_eq!(fs::read(home.join(DATABASE)).unwrap(), before);
    assert_eq!(texts(&open(&dir)), ["dữ liệu cũ"], "bản cũ vẫn mở được");
    let backup = home.join("history.backup-v1.db");
    assert!(contains(&fs::read(&backup).unwrap(), "dữ liệu cũ"));

    let good = "ALTER TABLE entries ADD COLUMN star INTEGER;";
    let upgraded = Store::open_with(&home, keep, &[UPGRADES[0], good]).unwrap();
    assert_eq!(texts(&upgraded), ["dữ liệu cũ"]);
    drop(upgraded);
    let reopened = Store::open_with(&home, keep, &[UPGRADES[0], good]).unwrap();
    assert_eq!(texts(&reopened), ["dữ liệu cũ"], "không nâng lần hai");
}

#[test]
fn data_from_a_newer_version_is_not_touched() {
    let dir = tempdir().unwrap();
    let home = dir.path().join("history");
    let next = "ALTER TABLE entries ADD COLUMN star INTEGER;";
    let keep = KeepHistory::FourteenDays;
    drop(Store::open_with(&home, keep, &[UPGRADES[0], next]).unwrap());
    let before = on_disk(&home);
    assert!(matches!(
        Store::open(&home, keep),
        Err(StoreError::Newer(2))
    ));
    assert_eq!(on_disk(&home), before);
}

#[test]
fn a_broken_file_is_set_aside_and_a_new_one_begins() {
    let dir = tempdir().unwrap();
    let home = dir.path().join("history");
    let mut store = open(&dir);
    for id in 1..300 {
        store
            .finish(id, at(id), &spoken("một câu dài vừa phải"))
            .unwrap();
    }
    drop(store);
    let mut torn = fs::read(home.join(DATABASE)).unwrap();
    let middle = torn.len() / 2;
    torn[4096..middle].fill(0x5a);
    for garbage in [
        b"khong phai SQLite, chi la mot tep hong thoi nhe".to_vec(),
        torn,
    ] {
        fs::write(home.join(DATABASE), &garbage).unwrap();
        fs::write(home.join("history.db-journal"), "nhật ký dở").unwrap();
        let mut store = open(&dir);
        assert!(texts(&store).is_empty());
        store.finish(1, at(0), &spoken("vẫn lưu được")).unwrap();
        drop(store);
        let aside: Vec<PathBuf> = files_in(&home)
            .unwrap()
            .into_iter()
            .filter(|p| p.to_string_lossy().contains(BROKEN))
            .collect();
        assert!(aside.iter().any(|p| fs::read(p).unwrap() == garbage));
        aside.iter().for_each(|p| fs::remove_file(p).unwrap());
        assert_eq!(texts(&open(&dir)), ["vẫn lưu được"]);
    }
}

#[test]
fn a_broken_file_takes_its_journal_along() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(DATABASE);
    fs::write(&path, "hỏng").unwrap();
    fs::write(dir.path().join("history.db-journal"), "dở").unwrap();
    let aside = set_aside(&path).unwrap();
    assert_eq!(on_disk(dir.path()).0.len(), 2);
    assert_eq!(fs::read_to_string(&aside).unwrap(), "hỏng");
    let journal = crate::config::beside(&aside, "-journal");
    assert_eq!(fs::read_to_string(journal).unwrap(), "dở");
}

#[test]
fn a_full_disk_costs_the_history_but_never_the_old_entries() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    store.finish(1, at(0), &spoken("câu cũ")).unwrap();
    let pages: i64 = store
        .db
        .pragma_query_value(None, "page_count", |row| row.get(0))
        .unwrap();
    let limit = |store: &Store, pages: i64| {
        store
            .db
            .query_row(&format!("PRAGMA max_page_count = {pages}"), [], |_| Ok(()))
            .unwrap();
    };
    limit(&store, pages);
    let long = spoken(&"dài ".repeat(4000));
    let failed = store.finish(2, at(1), &long);
    assert!(matches!(failed, Err(StoreError::Database(_))), "{failed:?}");
    assert_eq!(texts(&store), ["câu cũ"]);
    limit(&store, pages + 100); // có chỗ trở lại
    store.finish(2, at(1), &long).unwrap();
    assert_eq!(texts(&store).len(), 2);
}

/// `/dev/full` nhận mọi thứ rồi báo hết chỗ, đúng như đĩa đầy giữa câu.
#[cfg(target_os = "linux")]
#[test]
fn sound_that_did_not_fit_is_dropped_whole() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir);
    let full = |store: &Store, id| std::os::unix::fs::symlink("/dev/full", store.audio_path(id));
    for id in [1, 2] {
        full(&store, id).unwrap();
        store.begin(id, at(id)).unwrap();
        let frame = speech(1)[0];
        assert!(matches!(store.audio(id, &frame), Err(StoreError::Io(_))));
        store.audio(id, &frame).unwrap(); // báo một lần là đủ
    }
    store.finish(1, at(1), &spoken("vẫn ra chữ")).unwrap();
    assert!(matches!(
        store.finish(2, at(2), &FAILED),
        Err(StoreError::AudioLost)
    ));
    let entries = store.page(None).unwrap().entries;
    assert_eq!(entries[1].text(), Some("vẫn ra chữ"));
    assert!(entries.iter().all(|e| e.audio_seconds.is_none()));
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_it() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir().unwrap();
    let home = dir.path().join("history");
    let mut store = open(&dir);
    say(&mut store, 1, 0);
    drop(store);
    drop(Store::open_with(&home, KeepHistory::Forever, &[UPGRADES[0], ""]).unwrap());
    let mode = |path: PathBuf| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(home.clone()), 0o700);
    for file in [DATABASE, "audio/1.pcm", "history.backup-v1.db"] {
        assert_eq!(mode(home.join(file)), 0o600, "{file}");
    }
}

//! Kho lịch sử trên đĩa: chữ nằm trong SQLite, âm thanh mỗi câu một tệp. Mọi hàm ở đây chặn thread, nên chỉ gọi từ thread
//! riêng của [`super::History`].

use super::{EntryContent, EntryId, HistoryEntry, HistoryPage, Outcome};
use crate::config::DRAFTS;
use crate::settings::KeepHistory;
use rusqlite::{Connection, ErrorCode as SqlCode, OptionalExtension, Row, TransactionBehavior};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use thiserror::Error;
use voice_bridge_core::audio::{Frame, Recording, bytes_of, frames_in};
use voice_bridge_core::error_code::ErrorCode;

/// Âm thanh chỉ để thử lại, nên bỏ sớm hơn chữ. Câu chưa có chữ thì hết âm thanh là không còn gì để giữ.
const KEEP_AUDIO: Duration = Duration::from_secs(24 * 3600);
/// Mất điện thì mất tối đa chừng này: 2 giây.
const FRAMES_PER_SYNC: usize = 100;
/// Một lượt dài nhất 10 phút là 58 MB. Tệp lớn hơn không phải do ta ghi.
const LARGEST_AUDIO: u64 = 64 << 20;
const ENTRIES_PER_PAGE: usize = 50;
/// Trang nào có câu dài thì ít câu hơn, để cửa sổ luôn mở nhanh.
const LARGEST_PAGE: usize = 500_000;

const DATABASE: &str = "history.db";
const AUDIO: &str = "audio";
const BACKUP: &str = "history.backup-";
const BROKEN: &str = "history.broken-";

/// Mỗi bước nâng cấu trúc lên một phiên bản. Bước đã phát hành thì không sửa nữa, chỉ thêm bước mới.
const UPGRADES: &[&str] = &["
    CREATE TABLE entries (
        id INTEGER PRIMARY KEY,
        at INTEGER NOT NULL, -- lúc bắt đầu nói, ms từ 1970
        kind TEXT NOT NULL CHECK (kind IN ('recording', 'interrupted', 'failed', 'spoken', 'draft')),
        text TEXT,
        host TEXT,
        error TEXT,
        maybe_incomplete INTEGER NOT NULL DEFAULT 0 CHECK (maybe_incomplete IN (0, 1)),
        CHECK ((kind IN ('spoken', 'draft')) = (text IS NOT NULL)),
        CHECK ((kind = 'failed') = (error IS NOT NULL))
    ) STRICT;
"];

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("{0}")]
    Database(#[from] rusqlite::Error),
    #[error("tệp hỏng: {0}")]
    Corrupt(String),
    #[error("lịch sử do bản mới hơn của ứng dụng ghi (cấu trúc {0}), bản này không mở")]
    Newer(usize),
    #[error("không còn trong lịch sử")]
    Gone,
    #[error("bản thu không ghi được ra đĩa")]
    AudioLost,
    #[error("người dùng chọn không lưu lịch sử")]
    Off,
}

type Result<T> = std::result::Result<T, StoreError>;

pub struct Store {
    dir: PathBuf,
    db: Connection,
    /// `None`: giữ mãi.
    keep_text: Option<Duration>,
    recording: Option<OpenAudio>,
    /// Câu có bản thu không ghi trọn được. Bản thu cụt thì thà không có: phát lại nó ra câu thiếu mà không ai biết.
    audio_lost: Option<EntryId>,
}

struct OpenAudio {
    id: EntryId,
    file: File,
    frames: usize,
}

impl Store {
    pub fn open(dir: &Path, keep: KeepHistory) -> Result<Self> {
        Self::open_with(dir, keep, UPGRADES)
    }

    fn open_with(dir: &Path, keep: KeepHistory, upgrades: &[&str]) -> Result<Self> {
        private_dir(&dir.join(AUDIO))?;
        let path = dir.join(DATABASE);
        let db = match connect(&path, upgrades) {
            Err(e) if e.is_corrupt() => {
                let aside = set_aside(&path)?;
                log::warn!(
                    "lịch sử hỏng ({e}), đã để riêng ở {} và bắt đầu lại",
                    aside.display()
                );
                connect(&path, upgrades)?
            }
            opened => opened?,
        };
        Ok(Self {
            dir: dir.to_owned(),
            db,
            keep_text: keep.limit(),
            recording: None,
            audio_lost: None,
        })
    }

    /// Có hiệu lực từ lần dọn kế tiếp.
    pub fn set_keep(&mut self, keep: KeepHistory) {
        self.keep_text = keep.limit();
    }

    /// Lần chạy trước tắt giữa chừng thì để lại câu chưa xong. Trả về câu mới nhất còn nghe được.
    pub fn recover(&mut self) -> Result<Option<EntryId>> {
        let mut find = self
            .db
            .prepare("SELECT id FROM entries WHERE kind = 'recording' ORDER BY id")?;
        let left: Vec<EntryId> = find
            .query_map([], |row| id_in(row, "id"))?
            .collect::<rusqlite::Result<_>>()?;
        drop(find);
        let mut newest = None;
        for id in left {
            if self.recording(id).is_ok_and(|r| r.has_speech()) {
                self.db.execute(
                    "UPDATE entries SET kind = 'interrupted' WHERE id = ?1",
                    [column(id)],
                )?;
                newest = Some(id);
            } else {
                self.discard(id)?;
            }
        }
        Ok(newest)
    }

    pub fn begin(&mut self, id: EntryId, at: SystemTime) -> Result<()> {
        self.audio_lost = Some(id); // tới khi mở được tệp
        self.recording = Some(OpenAudio {
            id,
            file: private_file(&self.audio_path(id))?,
            frames: 0,
        });
        self.audio_lost = None;
        self.db.execute(
            "INSERT INTO entries (id, at, kind) VALUES (?1, ?2, 'recording')",
            (column(id), millis(at)),
        )?;
        Ok(())
    }

    /// Câu đã bỏ, hoặc tệp của nó đã hỏng, thì các khung tới sau không đi đâu cả.
    pub fn audio(&mut self, id: EntryId, frame: &Frame) -> Result<()> {
        let Some(open) = self.recording.as_mut().filter(|open| open.id == id) else {
            return Ok(());
        };
        open.frames += 1;
        let mut written = open.file.write_all(&bytes_of(frame));
        if written.is_ok() && open.frames.is_multiple_of(FRAMES_PER_SYNC) {
            written = open.file.sync_data();
        }
        if let Err(e) = written {
            self.recording = None;
            self.audio_lost = Some(id);
            remove(&self.audio_path(id))?;
            return Err(e.into());
        }
        Ok(())
    }

    pub fn end_audio(&mut self, id: EntryId) {
        self.recording.take_if(|open| open.id == id);
    }

    /// Lấy lại một câu đã bỏ mà bản thu còn trong bộ nhớ.
    pub fn restore(&mut self, id: EntryId, at: SystemTime, frames: &[Frame]) -> Result<()> {
        self.begin(id, at)?;
        for frame in frames {
            self.audio(id, frame)?;
        }
        self.end_audio(id);
        Ok(())
    }

    /// Ghi kết quả của một câu. Lúc bắt đầu nói mà chưa ghi được dòng nào thì ghi bù ở đây.
    pub fn finish(&mut self, id: EntryId, at: SystemTime, outcome: &Outcome) -> Result<()> {
        self.end_audio(id);
        match outcome {
            Outcome::Spoken {
                text,
                host,
                maybe_incomplete,
            } => self.db.execute(
                "INSERT INTO entries (id, at, kind, text, host, maybe_incomplete)
                 VALUES (?1, ?2, 'spoken', ?3, ?4, ?5)
                 ON CONFLICT (id) DO UPDATE SET kind = excluded.kind, text = excluded.text, host = excluded.host,
                    maybe_incomplete = excluded.maybe_incomplete, error = NULL",
                (column(id), millis(at), text, host, maybe_incomplete),
            )?,
            // Thử lại một câu đã có chữ mà hỏng thì giữ chữ cũ.
            Outcome::Failed { code } => self.db.execute(
                "INSERT INTO entries (id, at, kind, error) VALUES (?1, ?2, 'failed', ?3)
                 ON CONFLICT (id) DO UPDATE SET kind = excluded.kind, error = excluded.error WHERE text IS NULL",
                (column(id), millis(at), code.as_str()),
            )?,
        };
        let lost = self.audio_lost.take_if(|lost| *lost == id).is_some();
        if lost && matches!(outcome, Outcome::Failed { .. }) {
            return Err(StoreError::AudioLost); // không chữ, không tiếng: thật ra chẳng lưu được gì
        }
        Ok(())
    }

    pub fn discard(&mut self, id: EntryId) -> Result<()> {
        self.end_audio(id);
        self.audio_lost.take_if(|lost| *lost == id);
        remove(&self.audio_path(id))?;
        self.db
            .execute("DELETE FROM entries WHERE id = ?1", [column(id)])?;
        Ok(())
    }

    /// Chữ người dùng gõ dở trong ô nhập của trang chat.
    pub fn draft(&self, id: EntryId, at: SystemTime, host: &str, text: &str) -> Result<()> {
        self.db.execute(
            "INSERT INTO entries (id, at, kind, text, host) VALUES (?1, ?2, 'draft', ?3, ?4)",
            (column(id), millis(at), text, host),
        )?;
        Ok(())
    }

    /// Mới nhất trước. `before`: câu cuối của trang trước.
    pub fn page(&self, before: Option<EntryId>) -> Result<HistoryPage> {
        let mut find = self.db.prepare(
            "SELECT id, at, kind, text, host, error, maybe_incomplete FROM entries
             WHERE kind <> 'recording' AND id < ?1 ORDER BY id DESC LIMIT ?2",
        )?;
        let before = before.map_or(i64::MAX, column);
        let rows = find.query_map((before, ENTRIES_PER_PAGE as i64 + 1), |row| self.entry(row))?;
        let mut page = HistoryPage::default();
        let mut size = 0;
        for entry in rows {
            let entry = entry?;
            size += entry.text().map_or(0, str::len);
            // Câu đầu tiên luôn được lấy, để không bao giờ kẹt ở một trang trống.
            let full = page.entries.len() == ENTRIES_PER_PAGE || size > LARGEST_PAGE;
            if full && !page.entries.is_empty() {
                page.more = true;
                break;
            }
            page.entries.push(entry);
        }
        Ok(page)
    }

    fn entry(&self, row: &Row<'_>) -> rusqlite::Result<HistoryEntry> {
        let id = id_in(row, "id")?;
        let text = |name| {
            Ok::<_, rusqlite::Error>(row.get::<_, Option<String>>(name)?.unwrap_or_default())
        };
        let content = match row.get_ref("kind")?.as_str()? {
            "spoken" => EntryContent::Spoken {
                text: text("text")?,
                host: text("host")?,
                maybe_incomplete: row.get("maybe_incomplete")?,
            },
            "draft" => EntryContent::Draft {
                text: text("text")?,
                host: text("host")?,
            },
            "failed" => EntryContent::Failed {
                code: text("error")?,
            },
            _ => EntryContent::Interrupted,
        };
        let audio = fs::metadata(self.audio_path(id)).map_or(0, |m| m.len());
        Ok(HistoryEntry {
            id,
            at: row.get::<_, i64>("at")?.max(0) as u64,
            audio_seconds: (audio > 0).then_some(audio as f64 / BYTES_PER_SECOND),
            content,
        })
    }

    /// Lúc nói, và bản thu.
    pub fn load(&self, id: EntryId) -> Result<(SystemTime, Recording)> {
        let at = self
            .db
            .query_row(
                "SELECT at FROM entries WHERE id = ?1",
                [column(id)],
                |row| row.get::<_, i64>("at"),
            )
            .optional()?
            .ok_or(StoreError::Gone)?;
        let at = UNIX_EPOCH + Duration::from_millis(at.max(0) as u64);
        Ok((at, self.recording(id)?))
    }

    fn recording(&self, id: EntryId) -> Result<Recording> {
        let file = File::open(self.audio_path(id)).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => StoreError::Gone,
            _ => e.into(),
        })?;
        let mut bytes = Vec::new();
        file.take(LARGEST_AUDIO).read_to_end(&mut bytes)?;
        let mut recording = Recording::new();
        for frame in frames_in(&bytes) {
            recording.push(&frame);
        }
        recording.close();
        Ok(recording)
    }

    /// Xóa những gì quá hạn. `true`: danh sách đã đổi.
    pub fn purge(&mut self, now: SystemTime) -> Result<bool> {
        let audio_limit = now - KEEP_AUDIO;
        let text_limit = self.keep_text.map(|keep| now - keep);
        let deleted = self.db.execute(
            "DELETE FROM entries WHERE at < ?1 OR (text IS NULL AND at < ?2)",
            (text_limit.map(millis), millis(audio_limit)),
        )?;
        for path in files_in(&self.dir.join(AUDIO))? {
            remove_if_older(&path, audio_limit)?;
        }
        for path in files_in(&self.dir)? {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if name.starts_with(BACKUP) {
                remove_if_older(&path, audio_limit)?;
            } else if name.starts_with(BROKEN)
                && let Some(limit) = text_limit
            {
                remove_if_older(&path, limit)?;
            }
        }
        if let Some(limit) = text_limit {
            remove_if_older(&old_drafts(&self.dir), limit)?;
        }
        Ok(deleted > 0)
    }

    fn audio_path(&self, id: EntryId) -> PathBuf {
        self.dir.join(AUDIO).join(format!("{id}.pcm"))
    }
}

impl StoreError {
    fn is_corrupt(&self) -> bool {
        match self {
            Self::Corrupt(_) => true,
            Self::Database(e) => matches!(
                e.sqlite_error_code(),
                Some(SqlCode::NotADatabase | SqlCode::DatabaseCorrupt)
            ),
            _ => false,
        }
    }

    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Gone => ErrorCode::RecordingGone,
            _ => ErrorCode::HistoryUnavailable,
        }
    }
}

/// Người dùng chọn không lưu gì: xóa cả những gì đã lưu từ trước.
pub fn erase(dir: &Path) -> io::Result<()> {
    remove(&old_drafts(dir))?;
    match fs::remove_dir_all(dir) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Trước ngày 28/12/2026 bản nháp nằm ở một tệp riêng, không bao giờ bị xóa.
fn old_drafts(dir: &Path) -> PathBuf {
    dir.with_file_name(DRAFTS)
}

fn connect(path: &Path, upgrades: &[&str]) -> Result<Connection> {
    // Tự tạo tệp trước: SQLite tạo thì ai trên máy cũng đọc được. Các tệp phụ nó tạo sau đó theo quyền của tệp này.
    private_file_kept(path)?;
    let mut db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(2))?;
    db.pragma_update(None, "secure_delete", true)?; // xóa là ghi đè bằng số 0, không để chữ nằm lại trong tệp
    db.pragma_update(None, "temp_store", "memory")?;
    let check: String = db.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(StoreError::Corrupt(check));
    }
    upgrade(&mut db, path, upgrades)?;
    Ok(db)
}

/// Tất cả hoặc không gì cả: hỏng giữa chừng thì dữ liệu cũ còn nguyên.
fn upgrade(db: &mut Connection, path: &Path, upgrades: &[&str]) -> Result<()> {
    let version: usize =
        db.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))? as usize;
    if version > upgrades.len() {
        return Err(StoreError::Newer(version));
    }
    if version == upgrades.len() {
        return Ok(());
    }
    if version > 0 {
        let backup = path.with_file_name(format!("{BACKUP}v{version}.db"));
        private_file(&backup)?;
        db.execute("VACUUM INTO ?1", [backup.to_string_lossy()])?;
    }
    let change = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for step in &upgrades[version..] {
        change.execute_batch(step)?;
    }
    change.pragma_update(None, "user_version", upgrades.len() as u32)?;
    change.commit()?;
    Ok(())
}

/// Để riêng tệp hỏng, không xóa. Tệp `-journal` phải đi cùng: để lại thì SQLite đem nó áp vào tệp mới.
fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let aside = path.with_file_name(format!("{BROKEN}{}.db", millis(SystemTime::now())));
    fs::rename(path, &aside)?;
    let journal = |p: &Path| crate::config::beside(p, "-journal");
    match fs::rename(journal(path), journal(&aside)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(aside),
    }
}

const BYTES_PER_SECOND: f64 = 96_000.0;

fn millis(at: SystemTime) -> i64 {
    at.duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// SQLite chỉ có số nguyên có dấu. Mã của một câu luôn nhỏ hơn 2^53.
fn column(id: EntryId) -> i64 {
    i64::try_from(id).unwrap_or(i64::MAX)
}

fn id_in(row: &Row<'_>, name: &str) -> rusqlite::Result<EntryId> {
    Ok(row.get::<_, i64>(name)?.unsigned_abs())
}

fn files_in(dir: &Path) -> io::Result<Vec<PathBuf>> {
    fs::read_dir(dir)?.map(|entry| Ok(entry?.path())).collect()
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn remove_if_older(path: &Path, limit: SystemTime) -> io::Result<()> {
    match fs::metadata(path).and_then(|m| m.modified()) {
        Ok(changed) if changed < limit => remove(path),
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Chỉ chủ tài khoản vào được. Trên Windows, thư mục dữ liệu vốn đã riêng từng tài khoản.
fn private_dir(dir: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

fn private_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

/// Tệp trống. Đã có thì làm trống.
fn private_file(path: &Path) -> io::Result<File> {
    private_options().truncate(true).open(path)
}

/// Đã có thì giữ nguyên.
fn private_file_kept(path: &Path) -> io::Result<()> {
    private_options().truncate(false).open(path).map(drop)
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;

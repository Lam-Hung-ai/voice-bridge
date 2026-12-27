//! Cài đặt nhìn từ giao diện: đọc, đổi từng mục, ghi ra tệp, rồi báo cho engine, khay và mọi cửa sổ.

use crate::commands::CommandError;
use crate::overlay;
use crate::tray::TrayMenu;
use crate::updates;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tauri_plugin_autostart::AutoLaunchManager;
use tokio::sync::Mutex;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::shortcut::Shortcut;
use voice_bridge_engine::client::Client;
use voice_bridge_engine::mic::{self, Microphone};
use voice_bridge_engine::settings::{
    self, ChatSource, InterfaceLanguage, KeepHistory, Language, OverlayPosition, Settings, TERMS,
};

/// Sự kiện gửi cho giao diện; dữ liệu giống lệnh `preferences`.
const CHANGED: &str = "preferences";
/// Riêng ngôn ngữ thì khung nổi cũng cần, mà nó không được đọc các cài đặt khác.
const LANGUAGE_CHANGED: &str = "interface-language";

pub struct Preferences {
    file: PathBuf,
    /// Ngôn ngữ của hệ điều hành, dạng `vi-VN`.
    system_language: Option<String>,
    /// Giữ khóa suốt lúc ghi tệp, để hai lần đổi sát nhau không ghi đè lên nhau.
    current: Mutex<Settings>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreferencesView {
    pub language: Language,
    pub talk_key: String,
    /// `null`: micro mặc định của hệ thống. Micro đã chọn có thể đang rút ra.
    pub microphone: Option<Microphone>,
    pub overlay_position: OverlayPosition,
    pub keep_history: KeepHistory,
    pub check_for_updates: bool,
    /// Nguồn chính đứng đầu.
    pub sources: Vec<ChatSource>,
    /// Đã qua màn hình đầu.
    pub set_up: bool,
    /// Hệ điều hành giữ, không nằm trong tệp cài đặt: người dùng tắt được nó ở ngoài ứng dụng.
    pub start_at_login: bool,
}

/// Mỗi lần chỉ đổi một mục, nên giao diện cũ không vô tình ghi đè mục nó chưa biết.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum PreferencesChange {
    Language(Language),
    TalkKey(String),
    /// Chỉ có ID; tên thì Rust tự tra.
    Microphone(Option<String>),
    OverlayPosition(OverlayPosition),
    KeepHistory(KeepHistory),
    CheckForUpdates(bool),
    Sources(Vec<ChatSource>),
    /// Người dùng đọc màn hình đầu, đồng ý, và chọn nguồn.
    SetUp(Vec<ChatSource>),
    StartAtLogin(bool),
}

impl Preferences {
    pub fn new(file: PathBuf, current: Settings, system_language: Option<String>) -> Self {
        Self {
            file,
            system_language,
            current: Mutex::new(current),
        }
    }

    pub async fn interface_language(&self) -> InterfaceLanguage {
        self.resolve(self.current.lock().await.language)
    }

    pub(crate) async fn current(&self) -> Settings {
        self.current.lock().await.clone()
    }

    fn resolve(&self, language: Language) -> InterfaceLanguage {
        language.resolve(self.system_language.as_deref())
    }
}

fn view<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> PreferencesView {
    PreferencesView {
        language: settings.language,
        talk_key: settings.talk_key.clone(),
        microphone: settings.microphone.clone(),
        overlay_position: settings.overlay_position,
        keep_history: settings.keep_history,
        check_for_updates: settings.check_for_updates,
        sources: settings.sources.clone().unwrap_or_default(),
        set_up: settings.is_set_up(),
        start_at_login: starts_at_login(app),
    }
}

#[tauri::command]
pub async fn preferences<R: Runtime>(
    app: AppHandle<R>,
    preferences: State<'_, Preferences>,
) -> Result<PreferencesView, CommandError> {
    let current = preferences.current.lock().await;
    Ok(view(&app, &current))
}

#[tauri::command]
pub async fn interface_language(
    preferences: State<'_, Preferences>,
) -> Result<InterfaceLanguage, CommandError> {
    Ok(preferences.interface_language().await)
}

/// Trả về khi đã ghi xong tệp. Engine chưa chạy thì nó tự đọc cài đặt mới lúc bật.
#[tauri::command]
pub async fn change_preferences<R: Runtime>(
    change: PreferencesChange,
    app: AppHandle<R>,
) -> Result<(), CommandError> {
    apply(&app, change).await
}

async fn apply<R: Runtime>(
    app: &AppHandle<R>,
    change: PreferencesChange,
) -> Result<(), CommandError> {
    let preferences = app.state::<Preferences>();
    let mut current = preferences.current.lock().await;
    let mut wanted = current.clone();
    match change {
        PreferencesChange::Language(language) => wanted.language = language,
        PreferencesChange::KeepHistory(keep) => wanted.keep_history = keep,
        PreferencesChange::CheckForUpdates(on) => wanted.check_for_updates = on,
        PreferencesChange::TalkKey(key) => {
            let key: Shortcut = key.parse().map_err(|_| ErrorCode::BadShortcut)?;
            wanted.talk_key = key.to_string();
        }
        PreferencesChange::Microphone(None) => wanted.microphone = None,
        PreferencesChange::Microphone(Some(id)) => wanted.microphone = Some(plugged_in(&id).await?),
        PreferencesChange::OverlayPosition(position) => wanted.overlay_position = position,
        PreferencesChange::Sources(sources) => wanted.sources = Some(one_per_site(sources)?),
        PreferencesChange::SetUp(sources) => {
            wanted.sources = Some(one_per_site(sources)?);
            wanted.agreed_to = TERMS;
        }
        PreferencesChange::StartAtLogin(on) => set_start_at_login(app, on)?,
    }
    if wanted != *current {
        save(&preferences.file, &wanted).await?;
        *current = wanted;
    }
    let shown = view(app, &current);
    let language = preferences.resolve(current.language);
    drop(current);
    overlay::place(app, shown.overlay_position);
    tell(app, &shown, language);
    updates::look_now(app);
    let engine = app.state::<Client>();
    if let Err(e) = engine.apply_settings().await {
        log::info!("engine chưa nhận cài đặt mới, nó sẽ tự đọc khi bật: {e}");
    }
    Ok(())
}

/// ID đi vào dòng lệnh thu tiếng, nên chỉ nhận micro mà chính ta vừa thấy.
async fn plugged_in(id: &str) -> Result<Microphone, CommandError> {
    let found = mic::list().await?.into_iter().find(|m| m.id == id);
    found.ok_or_else(|| ErrorCode::NoMicrophone.into())
}

/// Phải còn ít nhất một nguồn, và mỗi trang chỉ dùng một tài khoản.
fn one_per_site(sources: Vec<ChatSource>) -> Result<Vec<ChatSource>, CommandError> {
    let twice = |(n, source): (usize, &ChatSource)| {
        let before = sources.iter().take(n);
        before.into_iter().any(|other| other.site == source.site)
    };
    if sources.is_empty() || sources.iter().enumerate().any(twice) {
        return Err(ErrorCode::BadCommand.into());
    }
    Ok(sources)
}

async fn save(file: &Path, settings: &Settings) -> Result<(), CommandError> {
    let (file, settings) = (file.to_owned(), settings.clone());
    let saved = tauri::async_runtime::spawn_blocking(move || settings::save(&file, &settings));
    match saved.await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => {
            log::warn!("không ghi được cài đặt: {e}");
            Err(ErrorCode::SettingsNotSaved.into())
        }
        Err(e) => {
            log::error!("việc ghi cài đặt bị ngắt: {e}");
            Err(ErrorCode::SettingsNotSaved.into())
        }
    }
}

fn tell<R: Runtime>(app: &AppHandle<R>, shown: &PreferencesView, language: InterfaceLanguage) {
    let told = app
        .emit_to("main", CHANGED, shown)
        .and_then(|()| app.emit(LANGUAGE_CHANGED, language));
    if let Err(e) = told {
        log::warn!("không báo được cài đặt mới tới giao diện: {e}");
    }
    if let Some(menu) = app.try_state::<TrayMenu>()
        && let Err(e) = menu.update(language, shown.start_at_login)
    {
        log::warn!("không cập nhật được khay: {e}");
    }
}

/// Bấm ở khay.
pub fn toggle_start_at_login(app: &AppHandle) {
    let change = PreferencesChange::StartAtLogin(!starts_at_login(app));
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = apply(&app, change).await {
            log::warn!("không đổi được việc khởi động cùng máy: {e:?}");
        }
    });
}

fn starts_at_login<R: Runtime>(app: &AppHandle<R>) -> bool {
    let login = app.try_state::<AutoLaunchManager>();
    login.is_some_and(|login| login.is_enabled().unwrap_or(false))
}

fn set_start_at_login<R: Runtime>(app: &AppHandle<R>, on: bool) -> Result<(), CommandError> {
    let login = app
        .try_state::<AutoLaunchManager>()
        .ok_or(ErrorCode::Unsupported)?;
    let changed = if on { login.enable() } else { login.disable() };
    changed.map_err(|e| {
        log::warn!("không đổi được việc khởi động cùng máy: {e}");
        ErrorCode::DesktopFailed.into()
    })
}

/// Bản cài mới có thể nằm chỗ khác, nên đăng ký lại. Bản đang phát triển thì đừng chiếm chỗ của bản đã cài.
pub fn refresh_start_at_login(app: &AppHandle) -> bool {
    let on = starts_at_login(app);
    if on && !cfg!(debug_assertions) {
        // Không được thì đã ghi nhật ký, và bản đăng ký cũ vẫn còn đó.
        let _ = set_start_at_login(app, true);
    }
    on
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Lệnh không khai ở đây thì mọi cửa sổ đều gọi được. Đã khai thì cửa sổ phải có quyền trong capabilities/.
    let commands = tauri_build::AppManifest::new().commands(&[
        "engine_view",
        "interface_language",
        "talk",
        "history_page",
        "retry_entry",
        "browser_choices",
        "profile_picture",
        "show_source",
        "unblock_microphone",
        "microphones",
        "quit",
        "new_version",
        "open_page",
        "problem_report",
        "preferences",
        "change_preferences",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))?;
    Ok(())
}

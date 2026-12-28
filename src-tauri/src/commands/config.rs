//! The config manager of the settings page.
use std::path::PathBuf;

use tauri::State;

use crate::data::configs;
use crate::data::error::DataError;
use crate::AppState;

fn root(state: &State<'_, AppState>) -> PathBuf {
    state.folder.clone()
}

#[tauri::command]
pub fn config_current(state: State<'_, AppState>) -> Option<String> {
    configs::current(&root(&state))
}

#[tauri::command]
pub fn config_keep(state: State<'_, AppState>, text: String) -> Result<(), DataError> {
    configs::save_current(&root(&state), &text)
}

#[tauri::command]
pub fn config_list(state: State<'_, AppState>) -> Vec<String> {
    configs::list(&root(&state))
}

#[tauri::command]
pub fn config_save(
    state: State<'_, AppState>,
    name: String,
    text: String,
) -> Result<(), DataError> {
    configs::save(&root(&state), &name, &text)
}

#[tauri::command]
pub fn config_read(state: State<'_, AppState>, name: String) -> Result<String, DataError> {
    configs::read(&root(&state), &name)
}

#[tauri::command]
pub fn config_rename(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<(), DataError> {
    configs::rename(&root(&state), &from, &to)
}

#[tauri::command]
pub fn config_delete(state: State<'_, AppState>, name: String) -> Result<(), DataError> {
    configs::delete(&root(&state), &name)
}

/// Opens the program's folder in the file manager.
#[tauri::command]
pub fn config_folder(state: State<'_, AppState>) -> Result<(), DataError> {
    let opener = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(root(&state))
        .spawn()
        .map(drop)
        .map_err(|e| DataError::Storage(e.to_string()))
}

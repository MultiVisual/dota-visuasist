//! The community pages: opened by the loader's buttons, and once when the program is first connected.
use tauri::State;

use crate::data::error::DataError;
use crate::AppState;

const DISCORD: &str = "https://discord.com/invite/PhByFpv6pc";
const PROFILE: &str = "https://github.com/MultiVisual";
const REPOSITORY: &str = "https://github.com/MultiVisual/dota-visuasist";

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    Discord,
    Github,
}

/// The addresses are fixed here, so the page cannot ask for any other to be opened.
fn open(url: &str) -> Result<(), DataError> {
    let opener = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(url)
        .spawn()
        .map(drop)
        .map_err(|e| DataError::Storage(e.to_string()))
}

#[tauri::command]
pub fn open_link(link: Link) -> Result<(), DataError> {
    match link {
        Link::Discord => open(DISCORD),
        // The repository is opened last, so its tab stays in front.
        Link::Github => open(PROFILE).and_then(|()| open(REPOSITORY)),
    }
}

/// True only for the first caller ever: the mark is a file that is created once.
fn first_time(mark: &std::path::Path) -> bool {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(mark)
        .is_ok()
}

#[tauri::command]
pub fn greet(state: State<'_, AppState>) -> Result<(), DataError> {
    if first_time(&state.folder.join("links_opened")) {
        open(PROFILE)?;
        open(DISCORD)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn links_open_only_the_first_time() {
        let mark = std::env::temp_dir().join(format!("visuasist-mark-{}", std::process::id()));
        let _ = std::fs::remove_file(&mark);
        assert!(super::first_time(&mark));
        assert!(!super::first_time(&mark));
        let _ = std::fs::remove_file(&mark);
    }
}

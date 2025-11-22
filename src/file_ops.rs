use std::path::PathBuf;
use std::fs;
use rfd::FileDialog;

#[derive(Default)]
pub struct FileState {
    pub current_file: Option<PathBuf>,
    pub has_unsaved_changes: bool,
}

/// Open a file dialog and return the selected file path and content
pub fn open_file() -> Option<(PathBuf, String)> {
    let file = FileDialog::new()
        .add_filter("Markdown", &["md", "markdown", "txt"])
        .add_filter("All Files", &["*"])
        .set_title("Open Markdown File")
        .pick_file()?;
    
    match fs::read_to_string(&file) {
        Ok(content) => Some((file, content)),
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            None
        }
    }
}

/// Save content to a file
pub fn save_file(path: &PathBuf, content: &str) -> bool {
    match fs::write(path, content) {
        Ok(_) => {
            println!("File saved: {:?}", path);
            true
        }
        Err(e) => {
            eprintln!("Error saving file: {}", e);
            false
        }
    }
}

/// Open a save dialog and save the content to the selected file
pub fn save_file_as(content: &str) -> Option<PathBuf> {
    let file = FileDialog::new()
        .add_filter("Markdown", &["md"])
        .add_filter("Text", &["txt"])
        .set_title("Save Markdown File")
        .set_file_name("untitled.md")
        .save_file()?;
    
    if save_file(&file, content) {
        Some(file)
    } else {
        None
    }
}

/// Get a list of recently opened files (placeholder for future implementation)
pub fn get_recent_files() -> Vec<PathBuf> {
    // TODO: Implement recent files tracking with serde/serde_json
    // Store in user's config directory
    Vec::new()
}

/// Add a file to the recent files list (placeholder for future implementation)
pub fn add_recent_file(_path: &PathBuf) {
    // TODO: Implement recent files tracking
}

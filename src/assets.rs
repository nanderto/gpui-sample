use std::fs;
use std::path::PathBuf;
use gpui::{AssetSource, SharedString};

pub struct Assets {
    base: PathBuf,
}

impl Assets {
    pub fn new() -> Self {
        Self {
            base: PathBuf::from("assets"),
        }
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let full_path = self.base.join(path);
        match fs::read(&full_path) {
            Ok(data) => Ok(Some(std::borrow::Cow::Owned(data))),
            Err(e) => {
                eprintln!("Failed to load asset at {}: {}", full_path.display(), e);
                Err(e.into())
            }
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let full_path = self.base.join(path);
        fs::read_dir(&full_path)
            .map(|entries| {
                entries
                    .filter_map(|entry| {
                        entry
                            .ok()
                            .and_then(|entry| entry.file_name().into_string().ok())
                            .map(SharedString::from)
                    })
                    .collect()
            })
            .map_err(|e| {
                eprintln!("Failed to list directory {}: {}", full_path.display(), e);
                e.into()
            })
    }
}
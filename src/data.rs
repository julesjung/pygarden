use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::plant::Plant;

fn save_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    let project_dirs = directories::ProjectDirs::from("com", "Jules Jung", "PyGarden").unwrap();

    #[cfg(not(target_os = "windows"))]
    let project_dirs = directories::ProjectDirs::from("com", "julesjung", "pygarden").unwrap();

    project_dirs.data_dir().join("game.json")
}

#[derive(Deserialize, Serialize)]
pub struct Data {
    pub leaves: u64,
    pub plants: [[Option<Plant>; 8]; 3],
}

impl Default for Data {
    fn default() -> Self {
        Data {
            leaves: 100,
            plants: [const { [const { None }; 8] }; 3],
        }
    }
}

impl Data {
    pub fn load() -> Self {
        let path = save_path();
        let data = std::fs::read(path).unwrap_or_default();
        serde_json::from_slice(&data).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let data = serde_json::to_vec(self).unwrap();
        let path = save_path();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, data)
    }
}

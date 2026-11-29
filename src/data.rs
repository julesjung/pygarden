use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::plant::Plant;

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
    pub fn load<P>(path: P) -> Self
    where
        P: AsRef<Path>,
    {
        let data = std::fs::read(path).unwrap_or_default();

        serde_json::from_slice(&data).unwrap_or_default()
    }

    pub fn save<P>(&self, path: P) -> std::io::Result<()>
    where
        P: AsRef<Path>,
    {
        let data = serde_json::to_vec(self).unwrap();

        std::fs::write(path, data)
    }
}

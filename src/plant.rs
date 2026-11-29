use std::time::{Duration, SystemTime};

use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

use crate::resources::Assets;

const PLANT_WIDTH: f32 = 192.0;
const PLANT_HEIGHT: f32 = 256.0;

const GROWTH_TIMES: [Duration; 12] = [
    Duration::from_secs(5),
    Duration::from_secs(60),
    Duration::from_secs(900),
    Duration::from_secs(3600),
    Duration::from_secs(7200),
    Duration::from_secs(21600),
    Duration::from_secs(43200),
    Duration::from_secs(86400),
    Duration::from_secs(172800),
    Duration::from_secs(259200),
    Duration::from_secs(432000),
    Duration::from_secs(604800),
];

const PRODUCTION_TIMES: [Duration; 12] = [
    Duration::from_secs(60),
    Duration::from_secs(120),
    Duration::from_secs(1800),
    Duration::from_secs(3600),
    Duration::from_secs(5400),
    Duration::from_secs(7200),
    Duration::from_secs(7200),
    Duration::from_secs(10800),
    Duration::from_secs(14400),
    Duration::from_secs(21600),
    Duration::from_secs(21600),
    Duration::from_secs(25200),
];

const HARVEST_YIELDS: [u64; 12] = [
    100, 500, 4500, 10000, 35000, 150000, 300000, 1000000, 3000000, 15000000, 60000000, 100000000,
];

#[repr(usize)]
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub enum PlantKind {
    Oak = 0,
    Sakura = 1,
    Birch = 2,
    Pine = 3,
    Clovers = 4,
    Kelp = 5,
    Nenuphar = 6,
    Corals = 7,
    Acacia = 8,
    Cactus = 9,
    Palm = 10,
    Baobab = 11,
}

#[repr(usize)]
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
enum Growth {
    Sprout = 0,
    NoLeaves = 1,
    FullyGrown = 2,
}

#[derive(Deserialize, Serialize)]
pub struct Plant {
    kind: PlantKind,
    growth: Growth,
    since: SystemTime,
    progress: Option<f32>,
}

impl Plant {
    pub fn new(kind: PlantKind) -> Plant {
        Plant {
            kind,
            growth: Growth::Sprout,
            since: SystemTime::now(),
            progress: Some(0.0),
        }
    }

    pub fn update(&mut self) {
        if let Ok(elasped) = self.since.elapsed() {
            if let Growth::Sprout = self.growth {
                let progress = elasped.div_duration_f32(GROWTH_TIMES[self.kind as usize]);

                if progress >= 1.0 {
                    self.since += GROWTH_TIMES[self.kind as usize];
                    self.grow();
                } else {
                    self.progress = Some(progress)
                }
            }

            if let Growth::NoLeaves = self.growth {
                let progress = elasped.div_duration_f32(PRODUCTION_TIMES[self.kind as usize]);

                if progress >= 1.0 {
                    self.since += PRODUCTION_TIMES[self.kind as usize];
                    self.grow();
                    self.progress = None;
                } else {
                    self.progress = Some(progress);
                }
            }
        } else {
            self.since = SystemTime::now()
        }
    }

    pub fn grow(&mut self) {
        self.growth = match self.growth {
            Growth::Sprout => Growth::NoLeaves,
            Growth::NoLeaves => Growth::FullyGrown,
            Growth::FullyGrown => Growth::FullyGrown,
        };
    }

    pub fn harvest(&mut self) -> u64 {
        self.growth = Growth::NoLeaves;
        self.since = SystemTime::now();
        self.progress = Some(0.0);

        HARVEST_YIELDS[self.kind as usize]
    }

    pub fn ready(&self) -> bool {
        matches!(self.growth, Growth::FullyGrown)
    }

    pub fn draw(&self, assets: &Assets, x: f32, y: f32, hovered: bool) {
        let texture = assets.plant_textures.get(self.kind as usize).unwrap();

        let color = match hovered {
            false => WHITE,
            true => Color::from_rgba(255, 200, 200, 255),
        };

        draw_texture_ex(
            &texture,
            x,
            y,
            color,
            DrawTextureParams {
                source: Some(Rect::new(
                    PLANT_WIDTH * (self.growth as usize) as f32,
                    0.0,
                    PLANT_WIDTH,
                    PLANT_HEIGHT,
                )),
                ..Default::default()
            },
        );

        if let Some(progress) = self.progress {
            draw_texture(&assets.progress_bar_texture, x, y, WHITE);
            draw_rectangle(x + 42.0, y + 242.0, progress * 92.0, 4.0, WHITE);
        }
    }
}

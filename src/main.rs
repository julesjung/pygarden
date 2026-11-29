#![windows_subsystem = "windows"]

mod audio;
mod data;
mod plant;
mod resources;

use std::path::Path;

use directories::ProjectDirs;
use macroquad::prelude::*;
use macroquad::ui::{Skin, hash, root_ui, widgets};

use crate::audio::MusicPlayer;
use crate::data::Data;
use crate::plant::Plant;
use crate::resources::{Assets, ICON};

const PLANT_POSITIONS: [Vec2; 8] = [
    vec2(128.0, 64.0),
    vec2(320.0, 64.0),
    vec2(512.0, 64.0),
    vec2(704.0, 64.0),
    vec2(128.0, 320.0),
    vec2(320.0, 320.0),
    vec2(512.0, 320.0),
    vec2(704.0, 320.0),
];

const PLANT_PRICES: [u64; 12] = [
    100, 300, 3000, 10000, 50000, 200000, 500000, 1250000, 5000000, 20000000, 100000000, 1000000000,
];

fn window_conf() -> Conf {
    Conf {
        window_title: String::from("PyGarden"),
        window_width: 1024,
        window_height: 768,
        high_dpi: false,
        fullscreen: false,
        window_resizable: false,
        icon: Some(ICON),
        ..Default::default()
    }
}

fn draw_background(assets: &Assets, biome: usize) {
    clear_background(BLACK);

    let (x, y) = match biome {
        0 => (0.0, 0.0),
        1 => (0.0, 768.0),
        2 => (1024.0, 768.0),
        _ => (0.0, 0.0),
    };

    draw_texture_ex(
        &assets.background,
        0.0,
        0.0,
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(x, y, 1024.0, 768.0)),
            ..Default::default()
        },
    );
}

#[macroquad::main(window_conf)]
async fn main() {
    clear_background(BLACK);
    next_frame().await;

    let mut quit = false;
    let mut show_exit_dialog = false;
    let mut menu_opened = false;
    let mut hovered_plant: Option<usize> = None;
    let mut selected_plant: Option<usize> = None;
    let mut selected_biome = 0usize;
    let mut selected_plant_types: (usize, usize, usize) = (0, 0, 0);

    let plant_window_id = hash!();

    let assets = Assets::load().await;

    #[cfg(target_os = "windows")]
    let project_dirs = ProjectDirs::from("com", "Jules Jung", "PyGarden").unwrap();

    #[cfg(not(target_os = "windows"))]
    let project_dirs = ProjectDirs::from("com", "julesjung", "pygarden").unwrap();

    let data_dir = project_dirs.data_dir();
    std::fs::create_dir_all(data_dir).unwrap();
    let save_path = data_dir.join("game.json");

    let mut data = Data::load(&save_path);

    let mut music_player = MusicPlayer::new();

    let menu_skin = {
        let ui = root_ui();
        let window_style = ui
            .style_builder()
            .color(Color::new(1.0, 1.0, 1.0, 0.6))
            .build();

        Skin {
            window_style,
            ..ui.default_skin()
        }
    };

    loop {
        draw_background(&assets, selected_biome);

        for (index, (position, plant)) in PLANT_POSITIONS
            .iter()
            .zip(data.plants[selected_biome].iter())
            .enumerate()
        {
            let hovered = Some(index) == hovered_plant;

            match plant {
                Some(plant) => plant.draw(&assets, position.x, position.y, hovered),
                None => draw_placement(&assets, selected_biome, position.x, position.y, hovered),
            };
        }

        draw_leaf_counter(&assets, data.leaves);

        draw_menu(
            &mut data,
            &save_path,
            &menu_skin,
            &mut menu_opened,
            &mut show_exit_dialog,
        );

        if show_exit_dialog {
            widgets::Window::new(hash!(), vec2(412.0, 349.0), vec2(220.0, 70.0)).ui(
                &mut *root_ui(),
                |ui| {
                    ui.label(None, "Voulez-vous vraiment quitter ?");
                    ui.separator();
                    ui.same_line(60.0);
                    if ui.button(None, "Yes") {
                        quit = true;
                    }
                    ui.same_line(120.0);
                    if ui.button(None, "No") {
                        show_exit_dialog = false;
                    }
                },
            );
        }

        if let Some(index) = selected_plant {
            let window_position = PLANT_POSITIONS[index] + vec2(0.0, 256.0);

            root_ui().window(plant_window_id, window_position, vec2(256.0, 128.0), |ui| {
                match selected_biome {
                    0 => {
                        ui.combo_box(
                            hash!(),
                            "Type",
                            &["Chêne", "Cerisier du Japon", "Bouleau", "Sapin"],
                            &mut selected_plant_types.0,
                        );
                    }
                    1 => {
                        ui.combo_box(
                            hash!(),
                            "Type",
                            &["Trèfles", "Algues", "Nénuphar", "Coraux"],
                            &mut selected_plant_types.1,
                        );
                    }
                    2 => {
                        ui.combo_box(
                            hash!(),
                            "Type",
                            &["Acacia", "Cactus", "Palmier", "Baobab"],
                            &mut selected_plant_types.2,
                        );
                    }
                    _ => (),
                };

                let kind = unsafe {
                    std::mem::transmute(match selected_biome {
                        0 => selected_plant_types.0,
                        1 => 4 + selected_plant_types.1,
                        2 => 8 + selected_plant_types.2,
                        _ => 0,
                    })
                };

                if ui.button(None, PLANT_PRICES[kind as usize].to_string()) {
                    if let Some(new_count) = data.leaves.checked_sub(PLANT_PRICES[kind as usize]) {
                        data.plants[selected_biome][index] = Some(Plant::new(kind));
                        data.leaves = new_count;
                    }
                }
            });
        }

        for biome in &mut data.plants {
            for plant in biome {
                if let Some(plant) = plant {
                    plant.update();
                }
            }
        }

        music_player.update();

        hovered_plant = None;
        let position = mouse_position();

        if !root_ui().is_mouse_captured() && !root_ui().is_mouse_over(vec2(position.0, position.1))
        {
            for (index, plant_position) in PLANT_POSITIONS.iter().enumerate() {
                if is_in_bounding_box(plant_position, position.0, position.1) {
                    hovered_plant = Some(index);
                    break;
                }
            }

            if is_key_pressed(KeyCode::Escape) {
                menu_opened = !menu_opened;
            }

            if is_key_pressed(KeyCode::Right) {
                selected_biome = match selected_biome {
                    0 => 1,
                    1 => 2,
                    _ => 2,
                };
            }

            if is_key_pressed(KeyCode::Left) {
                selected_biome = match selected_biome {
                    2 => 1,
                    1 => 0,
                    _ => 0,
                };
            }

            if is_mouse_button_pressed(MouseButton::Left) {
                let ready = hovered_plant
                    .and_then(|index| data.plants[selected_biome][index].as_mut())
                    .filter(|plant| plant.ready());

                if let Some(plant) = ready {
                    data.leaves += plant.harvest();
                } else {
                    selected_plant = hovered_plant;

                    if let Some(index) = hovered_plant {
                        root_ui().move_window(
                            plant_window_id,
                            PLANT_POSITIONS[index] + vec2(0.0, 256.0),
                        );
                    }
                }
            }
        }

        if quit {
            break;
        }

        next_frame().await
    }
}

fn is_in_bounding_box(plant_position: &Vec2, x: f32, y: f32) -> bool {
    let plant_right = plant_position.x + 32.0;
    let plant_top = plant_position.y + 128.0;
    let plant_left = plant_right + 128.0;
    let plant_bottom = plant_top + 128.0;

    plant_right < x && x < plant_left && plant_top < y && y < plant_bottom
}

fn draw_placement(assets: &Assets, biome: usize, x: f32, y: f32, hovered: bool) {
    let texture = &assets.placements[biome];

    let color = match hovered {
        false => WHITE,
        true => Color::from_rgba(255, 200, 200, 255),
    };

    draw_texture(&texture, x, y, color);
}

fn draw_leaf_counter(assets: &Assets, count: u64) {
    draw_texture(&assets.leaf_counter, 832.0, 0.0, WHITE);

    let count = count.to_string();
    let size = measure_text(&count, Some(&assets.font), 26, 1.0);
    draw_text_ex(
        &count,
        1010.0 - size.width,
        23.5 + size.height / 2.0,
        TextParams {
            font: Some(&assets.font),
            font_size: 26,
            ..Default::default()
        },
    );
}

fn draw_menu<P>(data: &mut Data, save_path: P, skin: &Skin, opened: &mut bool, quit: &mut bool)
where
    P: AsRef<Path>,
{
    if *opened {
        let mut ui = root_ui();
        ui.push_skin(skin);
        widgets::Window::new(hash!(), vec2(0.0, 0.0), vec2(1024.0, 768.0))
            .titlebar(false)
            .ui(&mut ui, |ui| {
                if ui.button(None, "Continuer") {
                    *opened = false;
                }
                if ui.button(None, "Enregistrer") {
                    data.save(save_path).unwrap();
                }
                if ui.button(None, "Quitter") {
                    *quit = true;
                }
            });
        ui.pop_skin();
    }
}

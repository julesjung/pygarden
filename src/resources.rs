use macroquad::audio::{Sound, load_sound_from_bytes};
use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;

pub const ICON: Icon = Icon {
    small: *include_bytes!("../assets/icon16.rgba"),
    medium: *include_bytes!("../assets/icon32.rgba"),
    big: *include_bytes!("../assets/icon64.rgba"),
};

pub struct Assets {
    pub background: Texture2D,
    pub placements: [Texture2D; 3],
    pub plant_textures: [Texture2D; 12],
    pub progress_bar_texture: Texture2D,
    pub leaf_counter: Texture2D,
    pub tracks: [Track; 4],
    pub font: Font,
}

impl Assets {
    pub async fn load() -> Self {
        let logo = Texture2D::from_file_with_format(include_bytes!("../assets/logo.png"), None);

        let mut progress = 0;
        let total = 22;

        macro_rules! load {
            (texture2d $($arg:tt)*) => {{
                let texture = Texture2D::from_file_with_format(include_bytes!($($arg)*), None);
                texture.set_filter(FilterMode::Nearest);
                progress += 1;

                clear_background(BLACK);
                draw_texture(&logo, 256.0, 280.0, WHITE);
                draw_bar(256.0, 504.0, 512.0, 32.0, progress as f32 / total as f32);
                next_frame().await;

                texture
            }};

            (sound $($arg:tt)*) => {{
                let sound = load_sound_from_bytes(include_bytes!($($arg)*)).await.unwrap();
                progress += 1;

                clear_background(BLACK);
                draw_texture(&logo, 256.0, 280.0, WHITE);
                draw_bar(256.0, 504.0, 512.0, 32.0, progress as f32 / total as f32);
                next_frame().await;

                sound
            }};

            (track $duration:expr, $($arg:tt)*) => {{
                let sound = load!(sound $($arg)*);

                Track {
                    sound,
                    duration: $duration
                }
            }};

            (font $($arg:tt)*) => {{
                let font = load_ttf_font_from_bytes(include_bytes!($($arg)*)).unwrap();
                progress += 1;

                clear_background(BLACK);
                draw_texture(&logo, 256.0, 280.0, WHITE);
                draw_bar(256.0, 504.0, 512.0, 32.0, progress as f32 / total as f32);
                next_frame().await;

                font
            }};
        }

        clear_background(BLACK);
        draw_texture(&logo, 256.0, 280.0, WHITE);
        next_frame().await;

        let background = load!(texture2d "../assets/background.png");

        let placements = [
            load!(texture2d "../assets/placements/plains.png"),
            load!(texture2d "../assets/placements/water.png"),
            load!(texture2d "../assets/placements/savannah.png"),
        ];

        let plant_textures = [
            load!(texture2d "../assets/plants/oak.png"),
            load!(texture2d "../assets/plants/sakura.png"),
            load!(texture2d "../assets/plants/birch.png"),
            load!(texture2d "../assets/plants/pine.png"),
            load!(texture2d "../assets/plants/clovers.png"),
            load!(texture2d "../assets/plants/kelp.png"),
            load!(texture2d "../assets/plants/nenuphar.png"),
            load!(texture2d "../assets/plants/corals.png"),
            load!(texture2d "../assets/plants/acacia.png"),
            load!(texture2d "../assets/plants/cactus.png"),
            load!(texture2d "../assets/plants/palm.png"),
            load!(texture2d "../assets/plants/baobab.png"),
        ];

        let progress_bar_texture = load!(texture2d "../assets/progress_bar.png");
        let leaf_counter = load!(texture2d "../assets/leaf_counter.png");

        let tracks: [Track; 4] = [
            load!(track 265.008934, "../assets/music/les_feuilles_mortes_racontent_une_histoire.ogg"),
            load!(track 222.674104, "../assets/music/sommes_nous_suffisament_vivants.ogg"),
            load!(track 74.401791, "../assets/music/la_brise_dun_printemps_lointain.ogg"),
            load!(track 127.705351, "../assets/music/par_dela_lhorizon_qui_nous_separe.ogg"),
        ];

        let font = load!(font "../assets/fonts/dohyeon-regular.ttf");

        Assets {
            placements,
            plant_textures,
            background,
            progress_bar_texture,
            leaf_counter,
            tracks,
            font,
        }
    }
}

pub struct Track {
    pub sound: Sound,
    pub duration: f64,
}

fn draw_bar(x: f32, y: f32, w: f32, h: f32, t: f32) {
    draw_rectangle(
        x,
        y,
        w * t.clamp(0.0, 1.0),
        h,
        Color::from_rgba(61, 110, 112, 255),
    );
    draw_rectangle_lines(x, y, w, h, 2.0, WHITE);
}

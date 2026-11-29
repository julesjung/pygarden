use macroquad::audio::{PlaySoundParams, play_sound};
use macroquad::miniquad::date;
use macroquad::rand::{ChooseRandom, srand};
use macroquad::time::get_time;

use crate::resources::{Assets, Track};

pub struct MusicPlayer<'a> {
    playlist: Vec<&'a Track>,
    current_song: usize,
    started_at: f64,
}

impl<'a> MusicPlayer<'a> {
    pub fn new(assets: &'a Assets) -> Self {
        let mut playlist: Vec<&Track> = assets.tracks.iter().collect();

        srand(date::now() as u64);
        playlist.shuffle();

        let mut player = MusicPlayer {
            playlist,
            current_song: 0,
            started_at: 0.0,
        };
        player.play_current();
        player
    }

    pub fn update(&mut self) {
        if get_time() - self.started_at >= self.playlist[self.current_song].duration {
            self.current_song = (self.current_song + 1) % self.playlist.len();
            self.play_current();
        }
    }

    fn play_current(&mut self) {
        play_sound(
            &self.playlist[self.current_song].sound,
            PlaySoundParams {
                looped: false,
                volume: 1.0,
            },
        );
        self.started_at = get_time();
    }
}

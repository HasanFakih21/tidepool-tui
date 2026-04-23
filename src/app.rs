use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use rand::{SeedableRng, rngs::StdRng};
use ratatui::DefaultTerminal;

use crate::{config::Config, simulation::Aquarium, storage, ui};

pub struct App {
    pub aquarium: Aquarium,
    pub paused: bool,
    pub should_quit: bool,
    pub show_help: bool,
    pub status: String,
    pub save_state: SaveState,
    pub save_path: PathBuf,
    pub tick_rate: Duration,
    rng: StdRng,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveState {
    Enabled,
    DisabledByFlag,
    DisabledAfterLoadError,
}

impl SaveState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Enabled => "autosave",
            Self::DisabledByFlag => "no-save",
            Self::DisabledAfterLoadError => "save-disabled",
        }
    }

    pub fn is_enabled(self) -> bool {
        matches!(self, Self::Enabled)
    }
}

impl App {
    pub fn new(config: Config) -> Result<Self> {
        let save_path = storage::default_save_path();
        Self::new_with_save_path(config, save_path)
    }

    fn new_with_save_path(config: Config, save_path: PathBuf) -> Result<Self> {
        Self::new_with_quarantine(config, save_path, storage::quarantine)
    }

    fn new_with_quarantine<F>(config: Config, save_path: PathBuf, quarantine: F) -> Result<Self>
    where
        F: FnOnce(&Path) -> Result<PathBuf>,
    {
        let (aquarium, save_state, status) = if config.no_save {
            let mut aquarium = Aquarium::seeded(config.seed);
            aquarium.log("Ephemeral session: saving is disabled.");
            (
                aquarium,
                SaveState::DisabledByFlag,
                String::from("started fresh with saving disabled"),
            )
        } else if save_path.exists() {
            Self::load_or_quarantine(config.seed, &save_path, quarantine)
        } else {
            let mut aquarium = Aquarium::seeded(config.seed);
            aquarium.log("Fresh tidepool started.");
            (
                aquarium,
                SaveState::Enabled,
                String::from("fresh tidepool started with autosave"),
            )
        };

        let rng_seed = config.seed ^ aquarium.tick.rotate_left(13) ^ 0xA51D_5EED_CAFE_BABE;
        Ok(Self {
            aquarium,
            paused: false,
            should_quit: false,
            show_help: false,
            status,
            save_state,
            save_path,
            tick_rate: config.speed.duration(),
            rng: StdRng::seed_from_u64(rng_seed),
        })
    }

    fn load_or_quarantine<F>(
        seed: u64,
        save_path: &Path,
        quarantine: F,
    ) -> (Aquarium, SaveState, String)
    where
        F: FnOnce(&Path) -> Result<PathBuf>,
    {
        match storage::load(save_path) {
            Ok(mut aquarium) => {
                aquarium.log("Save restored. The fish remember you.");
                (
                    aquarium,
                    SaveState::Enabled,
                    String::from("save restored with autosave"),
                )
            }
            Err(load_error) => {
                let mut aquarium = Aquarium::seeded(seed);
                match quarantine(save_path) {
                    Ok(quarantined_path) => {
                        aquarium.log(format!(
                            "Save could not load; backup kept as {}.",
                            quarantined_path.display()
                        ));
                        aquarium.log("Fresh tidepool started with autosave.");
                        (
                            aquarium,
                            SaveState::Enabled,
                            format!(
                                "bad save quarantined: {}",
                                quarantined_path
                                    .file_name()
                                    .and_then(|name| name.to_str())
                                    .unwrap_or("backup")
                            ),
                        )
                    }
                    Err(quarantine_error) => {
                        aquarium.log(format!("Save could not load: {load_error:#}."));
                        aquarium.log(format!(
                            "Could not move bad save aside: {quarantine_error:#}."
                        ));
                        aquarium.log("Saving disabled so the existing file stays untouched.");
                        (
                            aquarium,
                            SaveState::DisabledAfterLoadError,
                            String::from("save disabled: existing save could not be loaded"),
                        )
                    }
                }
            }
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let mut last_tick = Instant::now();

        while !self.should_quit {
            terminal.draw(|frame| ui::draw(frame, self))?;

            let timeout = self
                .tick_rate
                .checked_sub(last_tick.elapsed())
                .unwrap_or(Duration::ZERO);

            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) => self.handle_key(key)?,
                    Event::Resize(_, _) => {}
                    _ => {}
                }
            }

            if last_tick.elapsed() >= self.tick_rate {
                self.tick();
                last_tick = Instant::now();
            }
        }

        self.save_on_exit()
    }

    pub fn tick(&mut self) {
        if !self.paused {
            self.aquarium.update(&mut self.rng);
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.kind == KeyEventKind::Release {
            return Ok(());
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return Ok(());
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('?') => {
                self.show_help = !self.show_help;
                self.status = if self.show_help {
                    String::from("help opened")
                } else {
                    String::from("help closed")
                };
            }
            KeyCode::Char('f') => {
                self.aquarium.add_food(&mut self.rng);
                self.status = String::from("fed the tidepool");
            }
            KeyCode::Char('p') => {
                self.aquarium.add_plant(&mut self.rng);
                self.status = String::from("planted sea grass");
            }
            KeyCode::Char('b') => {
                self.aquarium.add_bubbles(&mut self.rng, 24);
                self.aquarium.log("A bright rush of bubbles climbs upward.");
                self.status = String::from("released bubbles");
            }
            KeyCode::Char('n') => {
                self.aquarium.add_fish(&mut self.rng);
                self.status = String::from("welcomed a new fish");
            }
            KeyCode::Char('c') => {
                self.aquarium.cycle_theme();
                self.status = String::from("cycled color theme");
            }
            KeyCode::Char('s') => self.save_now()?,
            KeyCode::Char(' ') => {
                self.paused = !self.paused;
                self.status = if self.paused {
                    String::from("paused")
                } else {
                    String::from("resumed")
                };
            }
            _ => {}
        }
        Ok(())
    }

    fn save_now(&mut self) -> Result<()> {
        if !self.save_state.is_enabled() {
            self.status = format!("saving unavailable: {}", self.save_state.label());
            return Ok(());
        }

        storage::save(&self.save_path, &self.aquarium)?;
        self.status = format!("saved to {}", self.save_path.display());
        Ok(())
    }

    fn save_on_exit(&mut self) -> Result<()> {
        if self.save_state.is_enabled() {
            storage::save(&self.save_path, &self.aquarium)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use anyhow::anyhow;

    use super::*;
    use crate::config::TickSpeed;

    #[test]
    fn invalid_save_is_quarantined_before_new_autosave() {
        let dir = unique_temp_dir();
        let save_path = dir.join("aquarium.json");
        fs::write(&save_path, "{ invalid json").unwrap();
        let original_contents = fs::read_to_string(&save_path).unwrap();

        let mut app = App::new_with_save_path(test_config(false), save_path.clone()).unwrap();
        assert_eq!(app.save_state, SaveState::Enabled);
        assert!(app.status.starts_with("bad save quarantined"));

        app.save_on_exit().unwrap();

        let quarantined = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("aquarium.json.invalid-")
            })
            .unwrap();
        assert_eq!(fs::read_to_string(quarantined).unwrap(), original_contents);
        assert!(serde_json::from_str::<Aquarium>(&fs::read_to_string(save_path).unwrap()).is_ok());

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn quarantine_failure_disables_saving_to_protect_existing_save() {
        let dir = unique_temp_dir();
        let save_path = dir.join("aquarium.json");
        fs::write(&save_path, "{ invalid json").unwrap();
        let original_contents = fs::read_to_string(&save_path).unwrap();

        let mut app = App::new_with_quarantine(test_config(false), save_path.clone(), |_| {
            Err(anyhow!("simulated quarantine failure"))
        })
        .unwrap();
        assert_eq!(app.save_state, SaveState::DisabledAfterLoadError);

        app.save_on_exit().unwrap();

        assert_eq!(fs::read_to_string(save_path).unwrap(), original_contents);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn no_save_flag_disables_saving() {
        let dir = unique_temp_dir();
        let save_path = dir.join("aquarium.json");

        let mut app = App::new_with_save_path(test_config(true), save_path.clone()).unwrap();
        app.save_on_exit().unwrap();

        assert_eq!(app.save_state, SaveState::DisabledByFlag);
        assert!(!save_path.exists());

        fs::remove_dir_all(dir).unwrap();
    }

    fn test_config(no_save: bool) -> Config {
        Config {
            seed: 42,
            no_save,
            smoke_test: false,
            speed: TickSpeed::Normal,
        }
    }

    fn unique_temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tidepool-app-test-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }
}

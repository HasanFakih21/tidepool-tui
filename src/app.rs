use std::{
    path::PathBuf,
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
    pub no_save: bool,
    pub save_path: PathBuf,
    pub tick_rate: Duration,
    rng: StdRng,
}

impl App {
    pub fn new(config: Config) -> Result<Self> {
        let save_path = storage::default_save_path();
        let mut aquarium = if !config.no_save && save_path.exists() {
            match storage::load(&save_path) {
                Ok(mut aquarium) => {
                    aquarium.log("Save restored. The fish remember you.");
                    aquarium
                }
                Err(_) => Aquarium::seeded(config.seed),
            }
        } else {
            Aquarium::seeded(config.seed)
        };

        if config.no_save {
            aquarium.log("Ephemeral session: saving is disabled.");
        }

        let rng_seed = config.seed ^ aquarium.tick.rotate_left(13) ^ 0xA51D_5EED_CAFE_BABE;
        Ok(Self {
            aquarium,
            paused: false,
            should_quit: false,
            show_help: false,
            status: String::from("f feed | p plant | n fish | b bubbles | ? help | q quit"),
            no_save: config.no_save,
            save_path,
            tick_rate: config.speed.duration(),
            rng: StdRng::seed_from_u64(rng_seed),
        })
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
        if self.no_save {
            self.status = String::from("saving disabled for this session");
            return Ok(());
        }

        storage::save(&self.save_path, &self.aquarium)?;
        self.status = format!("saved to {}", self.save_path.display());
        Ok(())
    }

    fn save_on_exit(&mut self) -> Result<()> {
        if !self.no_save {
            storage::save(&self.save_path, &self.aquarium)?;
        }
        Ok(())
    }
}

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Gauge, List, ListItem, Paragraph, Wrap},
};

use crate::{
    app::{App, SaveState},
    simulation::{Aquarium, Fish, FishColor, WORLD_HEIGHT, WORLD_WIDTH},
};

#[derive(Clone, Copy)]
struct Theme {
    water: Color,
    water_dim: Color,
    reef: Color,
    accent: Color,
    good: Color,
    warning: Color,
    text: Color,
    panel_bg: Color,
}

pub fn draw(frame: &mut Frame<'_>, app: &App) {
    let area = frame.area();
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(3)])
        .split(area);
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(42), Constraint::Length(32)])
        .split(root[0]);

    let theme = theme(app.aquarium.theme_index);
    render_tank(frame, &app.aquarium, body[0], theme, app.paused);
    render_panel(frame, app, body[1], theme);
    render_help_bar(frame, app, root[1], theme);

    if app.show_help {
        render_help_overlay(frame, centered_rect(62, 62, area), theme);
    }
}

fn render_tank(frame: &mut Frame<'_>, aquarium: &Aquarium, area: Rect, theme: Theme, paused: bool) {
    let title = if paused {
        " Tidepool Observatory - paused "
    } else {
        " Tidepool Observatory "
    };
    let block = Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.panel_bg));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 12 || inner.height < 6 {
        frame.render_widget(
            Paragraph::new("make the terminal bigger\ntry at least 80x24")
                .alignment(Alignment::Center),
            inner,
        );
        return;
    }

    let mut grid = Canvas::new(inner.width as usize, inner.height as usize, theme.water_dim);
    paint_water(&mut grid, aquarium, theme);
    paint_plants(&mut grid, aquarium, theme);
    paint_food(&mut grid, aquarium, theme);
    paint_bubbles(&mut grid, aquarium, theme);
    paint_fish(&mut grid, aquarium, theme);

    let paragraph = Paragraph::new(grid.into_lines())
        .style(Style::default().bg(theme.panel_bg))
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, inner);
}

fn render_panel(frame: &mut Frame<'_>, app: &App, area: Rect, theme: Theme) {
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Length(8),
            Constraint::Min(7),
        ])
        .split(area);

    let care = app.aquarium.care_score().round() as u16;
    let clarity = app.aquarium.water_clarity.round() as u16;
    let stats = vec![
        Line::from(vec![
            Span::styled("fish   ", Style::default().fg(theme.water_dim)),
            Span::styled(
                app.aquarium.fish.len().to_string(),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("plants ", Style::default().fg(theme.water_dim)),
            Span::styled(
                app.aquarium.plants.len().to_string(),
                Style::default().fg(theme.good).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("tick   ", Style::default().fg(theme.water_dim)),
            Span::raw(app.aquarium.tick.to_string()),
        ]),
        Line::from(vec![
            Span::styled("save   ", Style::default().fg(theme.water_dim)),
            Span::styled(
                app.save_state.label(),
                Style::default().fg(save_state_color(app.save_state, theme)),
            ),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(stats)
            .block(panel_block("observatory", theme))
            .style(Style::default().fg(theme.text).bg(theme.panel_bg)),
        sections[0],
    );

    let gauges = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(2),
        ])
        .split(sections[1]);
    frame.render_widget(
        Gauge::default()
            .block(Block::default().title(" care "))
            .gauge_style(Style::default().fg(score_color(care, theme)))
            .percent(care.min(100)),
        gauges[0],
    );
    frame.render_widget(
        Gauge::default()
            .block(Block::default().title(" clarity "))
            .gauge_style(Style::default().fg(score_color(clarity, theme)))
            .percent(clarity.min(100)),
        gauges[1],
    );
    frame.render_widget(
        Paragraph::new(app.status.as_str())
            .style(Style::default().fg(theme.accent))
            .alignment(Alignment::Center),
        gauges[2],
    );

    let items = app
        .aquarium
        .event_log
        .iter()
        .rev()
        .map(|message| ListItem::new(message.as_str()).style(Style::default().fg(theme.text)));
    frame.render_widget(
        List::new(items)
            .block(panel_block("reef log", theme))
            .style(Style::default().bg(theme.panel_bg)),
        sections[2],
    );
}

fn render_help_bar(frame: &mut Frame<'_>, app: &App, area: Rect, theme: Theme) {
    let save_state = app.save_state.label();
    let text = Line::from(vec![
        Span::styled(" q ", key_style(theme)),
        Span::raw("quit "),
        Span::styled(" ? ", key_style(theme)),
        Span::raw("help "),
        Span::styled(" f ", key_style(theme)),
        Span::raw("feed "),
        Span::styled(" p ", key_style(theme)),
        Span::raw("plant "),
        Span::styled(" n ", key_style(theme)),
        Span::raw("fish "),
        Span::styled(" space ", key_style(theme)),
        Span::raw("pause "),
        Span::styled(
            format!(" {save_state} "),
            Style::default().fg(save_state_color(app.save_state, theme)),
        ),
    ]);
    frame.render_widget(
        Paragraph::new(text)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.water_dim)),
            )
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.text).bg(theme.panel_bg)),
        area,
    );
}

fn render_help_overlay(frame: &mut Frame<'_>, area: Rect, theme: Theme) {
    let help = vec![
        Line::styled(
            "Tidepool controls",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Line::raw(""),
        Line::raw("f      sprinkle food"),
        Line::raw("p      plant sea grass"),
        Line::raw("b      release bubbles"),
        Line::raw("n      add a fish"),
        Line::raw("c      cycle observatory lights"),
        Line::raw("space  pause or resume"),
        Line::raw("s      save now"),
        Line::raw("q/esc  quit"),
        Line::raw(""),
        Line::styled(
            "No fail state. Keep the water clear, add plants, and let it breathe.",
            Style::default().fg(theme.water_dim),
        ),
    ];
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(help)
            .block(panel_block("help", theme))
            .alignment(Alignment::Left)
            .style(Style::default().fg(theme.text).bg(theme.panel_bg)),
        area,
    );
}

fn paint_water(canvas: &mut Canvas, aquarium: &Aquarium, theme: Theme) {
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            let wave = (x as u64 + aquarium.tick / 2 + y as u64 * 3).is_multiple_of(19);
            let sparkle = (x as u64 * 3 + y as u64 * 7 + aquarium.tick).is_multiple_of(47);
            if y == 0 && wave {
                canvas.set(x, y, '~', theme.water);
            } else if sparkle {
                canvas.set(x, y, '.', theme.water);
            }
        }
    }
    for x in 0..canvas.width {
        if (x as u64 + aquarium.tick / 3).is_multiple_of(9) {
            canvas.set(x, canvas.height.saturating_sub(1), '_', theme.reef);
        }
    }
}

fn paint_plants(canvas: &mut Canvas, aquarium: &Aquarium, theme: Theme) {
    for plant in &aquarium.plants {
        let x = map_x(plant.x, canvas.width);
        let max_height = plant.height.min(canvas.height.saturating_sub(2) as u16) as usize;
        for offset in 0..max_height {
            let y = canvas.height.saturating_sub(2 + offset);
            let sway = ((plant.sway + offset as f64 * 0.8).sin() * 1.3).round() as isize;
            let sx = (x as isize + sway).clamp(0, canvas.width.saturating_sub(1) as isize) as usize;
            let glyph = if offset % 3 == 0 {
                '/'
            } else if offset % 3 == 1 {
                '|'
            } else {
                '\\'
            };
            canvas.set(
                sx,
                y,
                glyph,
                score_color(plant.health.round() as u16, theme),
            );
        }
    }
}

fn paint_food(canvas: &mut Canvas, aquarium: &Aquarium, theme: Theme) {
    for food in &aquarium.food {
        canvas.set(
            map_x(food.x, canvas.width),
            map_y(food.y, canvas.height),
            '*',
            theme.warning,
        );
    }
}

fn paint_bubbles(canvas: &mut Canvas, aquarium: &Aquarium, theme: Theme) {
    for bubble in &aquarium.bubbles {
        let glyph = if bubble.speed > 0.42 { 'o' } else { '.' };
        canvas.set(
            map_x(bubble.x, canvas.width),
            map_y(bubble.y, canvas.height),
            glyph,
            theme.water,
        );
    }
}

fn paint_fish(canvas: &mut Canvas, aquarium: &Aquarium, theme: Theme) {
    for fish in &aquarium.fish {
        let x = map_x(fish.x, canvas.width);
        let y = map_y(fish.y, canvas.height);
        let glyph = fish_glyph(fish);
        let start = x.saturating_sub(1);
        for (offset, ch) in glyph.chars().enumerate() {
            let tx = start + offset;
            if tx < canvas.width {
                canvas.set(tx, y, ch, fish_color(fish.color, theme));
            }
        }
    }
}

fn map_x(x: f64, width: usize) -> usize {
    if width <= 1 {
        return 0;
    }
    ((x / WORLD_WIDTH) * (width - 1) as f64)
        .round()
        .clamp(0.0, (width - 1) as f64) as usize
}

fn map_y(y: f64, height: usize) -> usize {
    if height <= 1 {
        return 0;
    }
    ((y / WORLD_HEIGHT) * (height - 1) as f64)
        .round()
        .clamp(0.0, (height - 1) as f64) as usize
}

fn fish_glyph(fish: &Fish) -> &'static str {
    if fish.vx >= 0.0 { "><>" } else { "<><" }
}

fn fish_color(color: FishColor, theme: Theme) -> Color {
    match color {
        FishColor::Gold => Color::Rgb(246, 184, 76),
        FishColor::Coral => Color::Rgb(255, 117, 102),
        FishColor::Mint => theme.good,
        FishColor::Pearl => Color::Rgb(230, 238, 232),
        FishColor::Blue => theme.accent,
    }
}

fn score_color(score: u16, theme: Theme) -> Color {
    match score {
        75..=100 => theme.good,
        50..=74 => theme.accent,
        _ => theme.warning,
    }
}

fn save_state_color(save_state: SaveState, theme: Theme) -> Color {
    match save_state {
        SaveState::Enabled => theme.good,
        SaveState::DisabledByFlag => theme.water_dim,
        SaveState::DisabledAfterLoadError => theme.warning,
    }
}

fn panel_block(title: &'static str, theme: Theme) -> Block<'static> {
    Block::default()
        .title(format!(" {title} "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.water_dim))
        .style(Style::default().bg(theme.panel_bg))
}

fn key_style(theme: Theme) -> Style {
    Style::default()
        .fg(theme.panel_bg)
        .bg(theme.accent)
        .add_modifier(Modifier::BOLD)
}

fn theme(index: usize) -> Theme {
    match index % 3 {
        1 => Theme {
            water: Color::Rgb(88, 199, 255),
            water_dim: Color::Rgb(74, 111, 150),
            reef: Color::Rgb(199, 123, 84),
            accent: Color::Rgb(255, 191, 105),
            good: Color::Rgb(105, 219, 156),
            warning: Color::Rgb(255, 111, 97),
            text: Color::Rgb(224, 237, 238),
            panel_bg: Color::Rgb(4, 14, 24),
        },
        2 => Theme {
            water: Color::Rgb(131, 218, 211),
            water_dim: Color::Rgb(67, 121, 125),
            reef: Color::Rgb(182, 148, 91),
            accent: Color::Rgb(244, 213, 141),
            good: Color::Rgb(148, 216, 172),
            warning: Color::Rgb(238, 108, 77),
            text: Color::Rgb(236, 239, 226),
            panel_bg: Color::Rgb(9, 25, 27),
        },
        _ => Theme {
            water: Color::Rgb(71, 176, 211),
            water_dim: Color::Rgb(53, 93, 128),
            reef: Color::Rgb(111, 84, 128),
            accent: Color::Rgb(247, 177, 87),
            good: Color::Rgb(91, 214, 166),
            warning: Color::Rgb(255, 126, 103),
            text: Color::Rgb(220, 235, 232),
            panel_bg: Color::Rgb(3, 13, 22),
        },
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

struct Canvas {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

#[derive(Clone)]
struct Cell {
    ch: char,
    fg: Color,
}

impl Canvas {
    fn new(width: usize, height: usize, default_fg: Color) -> Self {
        Self {
            width,
            height,
            cells: vec![
                Cell {
                    ch: ' ',
                    fg: default_fg,
                };
                width * height
            ],
        }
    }

    fn set(&mut self, x: usize, y: usize, ch: char, fg: Color) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = Cell { ch, fg };
        }
    }

    fn into_lines(self) -> Vec<Line<'static>> {
        self.cells
            .chunks(self.width)
            .map(|row| {
                Line::from(
                    row.iter()
                        .map(|cell| Span::styled(cell.ch.to_string(), Style::default().fg(cell.fg)))
                        .collect::<Vec<_>>(),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;
    use crate::config::{Config, TickSpeed};

    #[test]
    fn renders_one_frame_to_test_backend() {
        let app = App::new(Config {
            seed: 5,
            no_save: true,
            smoke_test: true,
            speed: TickSpeed::Normal,
        })
        .unwrap();
        let backend = TestBackend::new(90, 30);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal.draw(|frame| draw(frame, &app)).unwrap();
    }
}

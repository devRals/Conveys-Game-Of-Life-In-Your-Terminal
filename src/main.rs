use std::time::Duration;

use ratatui::{
    self, DefaultTerminal, Frame,
    crossterm::{
        self,
        event::{self, Event, KeyCode},
    },
    layout::Rect,
    text::Line,
    widgets::Paragraph,
};

struct Grid<T: Default> {
    rows: Vec<Vec<T>>,
    width: usize,
    height: usize,
}

impl<T: Default> Grid<T> {
    fn new(width: usize, height: usize) -> Grid<T> {
        Grid {
            width,
            height,
            rows: Grid::create_rows(width, height),
        }
    }

    fn create_rows(width: usize, height: usize) -> Vec<Vec<T>> {
        let mut rows = Vec::with_capacity(height);

        for _ in 0..height {
            rows.push(Grid::new_row(width))
        }

        rows
    }

    fn new_row(length: usize) -> Vec<T> {
        let mut row = Vec::with_capacity(length);
        for _ in 0..length {
            row.push(T::default());
        }

        row
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.rows = Grid::create_rows(width, height);
    }
}

struct GameOfLife {
    grid: Grid<bool>,
    update_tick_duration: u64,
    paused: bool,
    should_quit: bool,
    skip_tick: bool,
}

impl GameOfLife {
    fn new() -> std::io::Result<GameOfLife> {
        let (width, height) = crossterm::terminal::size()?;

        Ok(GameOfLife {
            grid: Grid::new(width as usize, (height * 2) as usize),
            update_tick_duration: 200,
            paused: false,
            should_quit: false,
            skip_tick: false,
        })
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        if !event::poll(Duration::from_millis(self.update_tick_duration))? {
            return Ok(());
        }

        let event = event::read()?;
        match event {
            Event::Key(key_event) => match key_event.code {
                KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
                KeyCode::Char('+') => {
                    self.update_tick_duration = self.update_tick_duration.saturating_sub(10);
                }
                KeyCode::Char('-') => {
                    self.update_tick_duration = self.update_tick_duration.saturating_add(10);
                }

                KeyCode::Char('p') | KeyCode::Char(' ') => self.paused = !self.paused,
                _ => {}
            },
            Event::Resize(width, height) => {
                self.reset_world(width, height);
            }
            _ => self.skip_tick = true,
        }

        Ok(())
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        while !self.should_quit {
            self.handle_events()?;

            if self.skip_tick {
                self.skip_tick = false;
                continue;
            }

            if !self.paused {
                self.update();
            }
            terminal.draw(|frame| self.render(frame, frame.area()))?;
        }

        Ok(())
    }

    fn reset_world(&mut self, width: u16, height: u16) {
        self.grid.resize(width as usize, (height * 2) as usize); // Doubling height because
        // cell characters uses the same terminal row twice
    }

    fn update(&mut self) {
        for row in &mut self.grid.rows {
            for cell in row {
                *cell = rand::random();
            }
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let mut lines = Vec::new();

        for y in (0..self.grid.height).step_by(2) {
            let mut line = String::new();

            for x in 0..self.grid.width {
                let top = self.grid.rows[y][x];
                let bottom = self.grid.rows[y + 1][x];

                line.push(match (top, bottom) {
                    (true, true) => '█',
                    (true, false) => '▀',
                    (false, true) => '▄',
                    (false, false) => ' ',
                });
            }

            lines.push(Line::from(line));
        }
        frame.render_widget(Paragraph::new(lines), area);
    }
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut game = GameOfLife::new()?;
    let mut terminal = ratatui::init();
    game.run(&mut terminal)?;
    ratatui::restore();

    Ok(())
}

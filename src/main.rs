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

#[derive(Clone)]
struct Grid {
    rows: Vec<Vec<bool>>,
    width: usize,
    height: usize,
}

impl Grid {
    fn new(width: usize, height: usize) -> Grid {
        Grid {
            width,
            height,
            rows: Grid::create_rows(width, height),
        }
    }

    fn create_rows(width: usize, height: usize) -> Vec<Vec<bool>> {
        let mut rows = Vec::with_capacity(height);

        for _ in 0..height {
            rows.push(Grid::new_row(width))
        }

        rows
    }

    fn new_row(length: usize) -> Vec<bool> {
        let mut row = Vec::with_capacity(length);
        for _ in 0..length {
            row.push(false);
        }

        row
    }

    fn cell_left_neighbour(&self, (x, y): (usize, usize)) -> bool {
        if x == 0 {
            return false;
        }
        let Some(row) = self.rows.get(y) else {
            return false;
        };
        row.get(x - 1).copied().unwrap_or(false)
    }

    fn cell_right_neighbour(&self, (x, y): (usize, usize)) -> bool {
        if x == self.width - 1 {
            return false;
        }
        let Some(row) = self.rows.get(y) else {
            return false;
        };
        row.get(x + 1).copied().unwrap_or(false)
    }

    fn cell_top_neighbour(&self, (x, y): (usize, usize)) -> bool {
        if y == 0 {
            return false;
        }
        let Some(row) = self.rows.get(y - 1) else {
            return false;
        };
        row.get(x).copied().unwrap_or(false)
    }

    fn cell_bottom_neighbour(&self, (x, y): (usize, usize)) -> bool {
        if y == self.height - 1 {
            return false;
        }
        let Some(row) = self.rows.get(y + 1) else {
            return false;
        };
        row.get(x).copied().unwrap_or(false)
    }

    fn cell_top_left_neighbour(&self, (x, y): (usize, usize)) -> bool {
        if y == 0 || x == 0 {
            return false;
        }
        let Some(row) = self.rows.get(y - 1) else {
            return false;
        };
        row.get(x - 1).copied().unwrap_or(false)
    }

    fn cell_top_right_neighbour(&self, (x, y): (usize, usize)) -> bool {
        if y == 0 || x == self.width - 1 {
            return false;
        }
        let Some(row) = self.rows.get(y - 1) else {
            return false;
        };
        row.get(x + 1).copied().unwrap_or(false)
    }

    fn cell_bottom_left_neighbour(&self, (x, y): (usize, usize)) -> bool {
        if y == self.height - 1 || x == 0 {
            return false;
        }
        let Some(row) = self.rows.get(y + 1) else {
            return false;
        };
        row.get(x - 1).copied().unwrap_or(false)
    }

    fn cell_bottom_right_neighbour(&self, (x, y): (usize, usize)) -> bool {
        if y == self.height - 1 || x == self.width - 1 {
            return false;
        }
        let Some(row) = self.rows.get(y + 1) else {
            return false;
        };
        row.get(x + 1).copied().unwrap_or(false)
    }

    fn count_cell_neightbours(&self, pos: (usize, usize)) -> u16 {
        let mut count = 0;
        if self.cell_left_neighbour(pos) {
            count += 1;
        }
        if self.cell_right_neighbour(pos) {
            count += 1;
        }
        if self.cell_bottom_neighbour(pos) {
            count += 1;
        }
        if self.cell_top_neighbour(pos) {
            count += 1;
        }
        if self.cell_top_left_neighbour(pos) {
            count += 1;
        }
        if self.cell_top_right_neighbour(pos) {
            count += 1;
        }
        if self.cell_bottom_left_neighbour(pos) {
            count += 1;
        }
        if self.cell_bottom_right_neighbour(pos) {
            count += 1;
        }
        count
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.rows = Grid::create_rows(width, height);
    }

    fn randomize(&mut self) {
        for row in &mut self.rows {
            for cell in row {
                *cell = rand::random();
            }
        }
    }
}

struct GameOfLife {
    grid: Grid,
    update_tick_duration: u64,
    paused: bool,
    should_quit: bool,
    skip_tick: bool,
}

impl GameOfLife {
    fn new() -> std::io::Result<GameOfLife> {
        let (width, height) = crossterm::terminal::size()?;
        let mut grid = Grid::new(width as usize, (height * 2) as usize);
        grid.randomize();

        Ok(GameOfLife {
            grid,
            update_tick_duration: 300,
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
                KeyCode::Char('r') => {
                    self.reset_world(self.grid.width as u16, self.grid.height as u16 / 2)
                }
                _ => {}
            },
            Event::Resize(width, height) => self.reset_world(width, height),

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
        self.grid.randomize();
    }

    fn update(&mut self) {
        let old_grid = &self.grid;
        let mut next_generation = Grid::new(old_grid.width, old_grid.height);

        for y in 0..old_grid.height {
            for x in 0..old_grid.width {
                let neighbour_count = old_grid.count_cell_neightbours((x, y));
                let cell = &mut next_generation.rows[y][x];
                let is_alive = old_grid.rows[y][x];

                if is_alive {
                    // Any live cell with fewer than two live neighbours dies, as if by underpopulation.
                    if neighbour_count < 2 {
                        *cell = false
                    }
                    // Any live cell with more than three live neighbours dies, as if by overpopulation.
                    else if neighbour_count > 3 {
                        *cell = false
                    }
                    // Any live cell with two or three live neighbours lives on to the next generation.
                    else {
                        *cell = true
                    }
                } else {
                    // Any dead cell with exactly three live neighbours becomes a live cell, as if by reproduction
                    if neighbour_count == 3 {
                        *cell = true
                    }
                }
            }
        }

        self.grid = next_generation;
    }

    // https://github.com/martynafford/game-of-life-ncurses/blob/master/src/main.cpp#L162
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

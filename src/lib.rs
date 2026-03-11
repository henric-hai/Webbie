use wasm_bindgen::prelude::*;

const GRID_WIDTH: i32 = 20;
const GRID_HEIGHT: i32 = 20;
const MAX_SNAKE_LEN: usize = 400;

#[wasm_bindgen]
#[repr(u8)]
#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
}

#[wasm_bindgen]
#[repr(u8)]
#[derive(Clone, Copy, PartialEq)]
pub enum Cell {
    Empty = 0,
    Snake = 1,
    Food = 2,
    Head = 3,
}

#[wasm_bindgen]
pub struct Game {
    width: i32,
    height: i32,
    snake_body: Vec<(i32, i32)>,
    direction: Direction,
    next_direction: Direction,
    food: (i32, i32),
    score: u32,
    game_over: bool,
    rng_state: u32,
    cells: Vec<Cell>,
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32) -> Game {
        let width = GRID_WIDTH;
        let height = GRID_HEIGHT;
        let mut game = Game {
            width,
            height,
            snake_body: Vec::with_capacity(MAX_SNAKE_LEN),
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: (0, 0),
            score: 0,
            game_over: false,
            rng_state: seed,
            cells: vec![Cell::Empty; (width * height) as usize],
        };
        let mid_x = width / 2;
        let mid_y = height / 2;
        game.snake_body.push((mid_x, mid_y));
        game.snake_body.push((mid_x - 1, mid_y));
        game.snake_body.push((mid_x - 2, mid_y));
        game.place_food();
        game.rebuild_cells();
        game
    }

    fn xorshift(&mut self) -> u32 {
        let mut s = self.rng_state;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.rng_state = s;
        s
    }

    fn place_food(&mut self) {
        loop {
            let r = self.xorshift();
            let x = (r % self.width as u32) as i32;
            let y = ((r >> 16) % self.height as u32) as i32;
            if !self.snake_body.contains(&(x, y)) {
                self.food = (x, y);
                return;
            }
        }
    }

    fn rebuild_cells(&mut self) {
        for c in self.cells.iter_mut() {
            *c = Cell::Empty;
        }
        for (i, &(x, y)) in self.snake_body.iter().enumerate() {
            let idx = (y * self.width + x) as usize;
            self.cells[idx] = if i == 0 { Cell::Head } else { Cell::Snake };
        }
        let (fx, fy) = self.food;
        self.cells[(fy * self.width + fx) as usize] = Cell::Food;
    }

    pub fn set_direction(&mut self, dir: Direction) {
        let dominated = matches!(
            (&self.direction, &dir),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        );
        if !dominated {
            self.next_direction = dir;
        }
    }

    pub fn tick(&mut self) -> bool {
        if self.game_over {
            return false;
        }

        self.direction = self.next_direction;
        let (hx, hy) = self.snake_body[0];
        let (nx, ny) = match self.direction {
            Direction::Up => (hx, hy - 1),
            Direction::Down => (hx, hy + 1),
            Direction::Left => (hx - 1, hy),
            Direction::Right => (hx + 1, hy),
        };

        // Wall collision
        if nx < 0 || nx >= self.width || ny < 0 || ny >= self.height {
            self.game_over = true;
            return false;
        }

        // Self collision (skip tail since it will move)
        for i in 0..self.snake_body.len() - 1 {
            if self.snake_body[i] == (nx, ny) {
                self.game_over = true;
                return false;
            }
        }

        self.snake_body.insert(0, (nx, ny));

        if (nx, ny) == self.food {
            self.score += 1;
            self.place_food();
        } else {
            self.snake_body.pop();
        }

        self.rebuild_cells();
        true
    }

    pub fn cells_ptr(&self) -> *const Cell {
        self.cells.as_ptr()
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn is_game_over(&self) -> bool {
        self.game_over
    }

    pub fn reset(&mut self, seed: u32) {
        self.rng_state = seed;
        self.snake_body.clear();
        self.direction = Direction::Right;
        self.next_direction = Direction::Right;
        self.score = 0;
        self.game_over = false;
        let mid_x = self.width / 2;
        let mid_y = self.height / 2;
        self.snake_body.push((mid_x, mid_y));
        self.snake_body.push((mid_x - 1, mid_y));
        self.snake_body.push((mid_x - 2, mid_y));
        self.place_food();
        self.rebuild_cells();
    }
}

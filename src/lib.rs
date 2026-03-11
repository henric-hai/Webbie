use wasm_bindgen::prelude::*;

const GRID_WIDTH: i32 = 20;
const GRID_HEIGHT: i32 = 20;
const MAX_SNAKE_LEN: usize = 400;
const MAX_BOMBS: usize = 5;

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
    Bomb = 4,
}

#[wasm_bindgen]
pub struct Game {
    width: i32,
    height: i32,
    snake_body: Vec<(i32, i32)>,
    direction: Direction,
    next_direction: Direction,
    food: (i32, i32),
    bombs: Vec<(i32, i32)>,
    score: u32,
    game_over: bool,
    hit_bomb: bool,
    bomb_x: i32,
    bomb_y: i32,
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
            bombs: Vec::with_capacity(MAX_BOMBS),
            score: 0,
            game_over: false,
            hit_bomb: false,
            bomb_x: -1,
            bomb_y: -1,
            rng_state: seed,
            cells: vec![Cell::Empty; (width * height) as usize],
        };
        let mid_x = width / 2;
        let mid_y = height / 2;
        game.snake_body.push((mid_x, mid_y));
        game.snake_body.push((mid_x - 1, mid_y));
        game.snake_body.push((mid_x - 2, mid_y));
        game.place_food();
        game.place_bomb();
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

    fn is_occupied(&self, x: i32, y: i32) -> bool {
        if self.snake_body.contains(&(x, y)) {
            return true;
        }
        if self.food == (x, y) {
            return true;
        }
        if self.bombs.contains(&(x, y)) {
            return true;
        }
        false
    }

    fn place_food(&mut self) {
        loop {
            let r = self.xorshift();
            let x = (r % self.width as u32) as i32;
            let y = ((r >> 16) % self.height as u32) as i32;
            if !self.is_occupied(x, y) {
                self.food = (x, y);
                return;
            }
        }
    }

    fn place_bomb(&mut self) {
        if self.bombs.len() >= MAX_BOMBS {
            return;
        }
        for _ in 0..50 {
            let r = self.xorshift();
            let x = (r % self.width as u32) as i32;
            let y = ((r >> 16) % self.height as u32) as i32;
            if !self.is_occupied(x, y) {
                self.bombs.push((x, y));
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
        for &(bx, by) in &self.bombs {
            self.cells[(by * self.width + bx) as usize] = Cell::Bomb;
        }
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

        // Wrap around edges
        let nx = ((nx % self.width) + self.width) % self.width;
        let ny = ((ny % self.height) + self.height) % self.height;

        // Bomb collision
        if let Some(idx) = self.bombs.iter().position(|&b| b == (nx, ny)) {
            self.hit_bomb = true;
            self.bomb_x = self.bombs[idx].0;
            self.bomb_y = self.bombs[idx].1;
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
            // Add a new bomb every 3 points
            if self.score % 3 == 0 {
                self.place_bomb();
            }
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

    pub fn was_bomb(&self) -> bool {
        self.hit_bomb
    }

    pub fn explode_x(&self) -> i32 {
        self.bomb_x
    }

    pub fn explode_y(&self) -> i32 {
        self.bomb_y
    }

    pub fn direction_val(&self) -> u8 {
        self.direction as u8
    }

    pub fn head_x(&self) -> i32 {
        self.snake_body[0].0
    }

    pub fn head_y(&self) -> i32 {
        self.snake_body[0].1
    }

    pub fn snake_len(&self) -> usize {
        self.snake_body.len()
    }

    pub fn snake_x(&self, idx: usize) -> i32 {
        self.snake_body[idx].0
    }

    pub fn snake_y(&self, idx: usize) -> i32 {
        self.snake_body[idx].1
    }

    pub fn reset(&mut self, seed: u32) {
        self.rng_state = seed;
        self.snake_body.clear();
        self.bombs.clear();
        self.direction = Direction::Right;
        self.next_direction = Direction::Right;
        self.score = 0;
        self.game_over = false;
        self.hit_bomb = false;
        self.bomb_x = -1;
        self.bomb_y = -1;
        let mid_x = self.width / 2;
        let mid_y = self.height / 2;
        self.snake_body.push((mid_x, mid_y));
        self.snake_body.push((mid_x - 1, mid_y));
        self.snake_body.push((mid_x - 2, mid_y));
        self.place_food();
        self.place_bomb();
        self.rebuild_cells();
    }
}

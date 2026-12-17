use crate::map::{CellState, Map, Tile};
use crate::settings::Difficulty;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Playing,
    Win,
    Lose,
}

pub struct Game {
    map: Map,
    /// The tile the left mouse button is held down on, if any.
    pressed: Option<(usize, usize)>,
    status: GameStatus,
    /// The mine that ended the game, if it was lost.
    exploded: Option<(usize, usize)>,
}

impl Game {
    pub fn new(difficulty: Difficulty) -> Self {
        Self {
            map: Map::new(difficulty),
            pressed: None,
            status: GameStatus::Playing,
            exploded: None,
        }
    }

    pub fn set_difficulty(&mut self, difficulty: Difficulty) {
        *self = Game::new(difficulty)
    }

    /// Starts a new game with the same difficulty.
    pub fn restart(&mut self) {
        *self = Game::new(self.difficulty());
    }

    fn is_over(&self) -> bool {
        self.status != GameStatus::Playing
    }

    pub fn press(&mut self, x: usize, y: usize) {
        if self.is_over() {
            return;
        }
        self.pressed = Some((x, y));
    }

    pub fn release(&mut self) {
        self.pressed = None;
    }

    /// Whether `(x, y)` should be drawn as "pushed in" while the button is held.
    /// Pressing a revealed number previews its whole 3x3 square (a chord);
    /// pressing a hidden tile only pushes in that one tile.
    pub fn is_pressed(&self, x: usize, y: usize) -> bool {
        let Some((px, py)) = self.pressed else {
            return false;
        };

        if self.map.tile(px, py).state == CellState::Revealed {
            x.abs_diff(px) <= 1 && y.abs_diff(py) <= 1
        } else {
            (x, y) == (px, py)
        }
    }

    pub fn width(&self) -> usize {
        self.map.width()
    }

    pub fn height(&self) -> usize {
        self.map.height()
    }

    /// Signed: if the player places more flags than there are mines.
    pub fn mines_left(&self) -> isize {
        self.map.mines() as isize - self.map.flags_placed() as isize
    }

    pub fn tile(&self, x: usize, y: usize) -> Tile {
        self.map.tile(x, y)
    }

    pub fn reveal(&mut self, x: usize, y: usize) {
        if self.is_over() {
            return;
        }

        self.map.reveal(x, y);

        // Checked after every reveal: a click or a chord on a wrong flag can hit a mine.
        if let Some(mine) = self.map.revealed_mine() {
            self.status = GameStatus::Lose;
            self.exploded = Some(mine);
            self.map.reveal_all_mines();
        } else if self.map.all_safe_revealed() {
            self.status = GameStatus::Win;
            self.map.flag_all_mines();
        }
    }

    pub fn toggle_flag(&mut self, x: usize, y: usize) {
        if self.is_over() {
            return;
        }
        self.map.toggle_flag(x, y);
    }

    pub fn difficulty(&self) -> Difficulty {
        self.map.difficulty()
    }

    pub fn status(&self) -> GameStatus {
        self.status
    }

    pub fn is_exploded(&self, x: usize, y: usize) -> bool {
        self.exploded == Some((x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Cell;

    /// Every `(x, y)` of the board.
    fn coords(game: &Game) -> Vec<(usize, usize)> {
        (0..game.height())
            .flat_map(|y| (0..game.width()).map(move |x| (x, y)))
            .collect()
    }

    /// A Beginner game after its first click, still in progress.
    /// (Rarely, a first click opens the whole board and wins straight away.)
    fn started_game() -> Game {
        loop {
            let mut game = Game::new(Difficulty::Beginner);
            game.reveal(4, 4);
            if game.status() == GameStatus::Playing {
                return game;
            }
        }
    }

    #[test]
    fn revealing_a_mine_loses_and_shows_all_mines() {
        let mut game = started_game();

        let mine = coords(&game)
            .into_iter()
            .find(|&(x, y)| game.tile(x, y).cell == Cell::Mine)
            .expect("the board has mines");
        game.reveal(mine.0, mine.1);

        assert_eq!(game.status(), GameStatus::Lose);
        assert!(game.is_exploded(mine.0, mine.1));
        for (x, y) in coords(&game) {
            let tile = game.tile(x, y);
            if tile.cell == Cell::Mine {
                assert_eq!(tile.state, CellState::Revealed);
            }
        }
    }

    #[test]
    fn revealing_every_safe_tile_wins_and_flags_all_mines() {
        let mut game = Game::new(Difficulty::Beginner);
        game.reveal(4, 4);

        for (x, y) in coords(&game) {
            if game.tile(x, y).cell != Cell::Mine {
                game.reveal(x, y);
            }
        }

        assert_eq!(game.status(), GameStatus::Win);
        assert_eq!(game.mines_left(), 0);
    }

    #[test]
    fn clicks_are_ignored_once_the_game_is_over() {
        let mut game = started_game();

        let mine = coords(&game)
            .into_iter()
            .find(|&(x, y)| game.tile(x, y).cell == Cell::Mine)
            .unwrap();
        game.reveal(mine.0, mine.1);

        let hidden = coords(&game)
            .into_iter()
            .find(|&(x, y)| game.tile(x, y).state == CellState::Hidden)
            .expect("a lost game still has hidden tiles");
        game.reveal(hidden.0, hidden.1);
        game.toggle_flag(hidden.0, hidden.1);

        assert_eq!(game.tile(hidden.0, hidden.1).state, CellState::Hidden);
    }

    #[test]
    fn restart_starts_a_fresh_game() {
        let mut game = Game::new(Difficulty::Intermediate);
        game.reveal(4, 4);
        game.restart();

        assert_eq!(game.status(), GameStatus::Playing);
        assert_eq!(game.difficulty(), Difficulty::Intermediate);
        assert!(
            coords(&game)
                .into_iter()
                .all(|(x, y)| game.tile(x, y).state == CellState::Hidden)
        );
    }
}

use gpui::prelude::FluentBuilder;
use gpui::*;

use super::theme::Theme;
use crate::map::{Cell, CellState, Tile};

/// Everything needed to draw one cell: its tile, plus what the game knows about it.
pub struct CellView {
    pub tile: Tile,
    /// Held down under the mouse button.
    pub pressed: bool,
    /// The mine that ended the game.
    pub exploded: bool,
    /// The game was lost: wrong flags are shown.
    pub lost: bool,
    /// The game is still being played: cells react to hover.
    pub playing: bool,
}

pub fn cell(id: usize, view: CellView, theme: &Theme) -> Stateful<Div> {
    let CellView {
        tile,
        pressed,
        exploded,
        lost,
        playing,
    } = view;

    // A hidden tile under a held mouse button is drawn like an opened, empty one.
    let revealed =
        tile.state == CellState::Revealed || (pressed && tile.state == CellState::Hidden);

    let (label, color) = match (tile.state, tile.cell) {
        (CellState::Revealed, Cell::Empty(0)) => (String::new(), None),
        (CellState::Revealed, Cell::Empty(n)) => (n.to_string(), Some(theme.number(n))),
        (CellState::Revealed, Cell::Mine) => ("*".into(), None),
        // After a loss, a flag on a tile that wasn't a mine was a mistake.
        (CellState::Flagged, Cell::Empty(_)) if lost => ("X".into(), Some(theme.wrong_flag)),
        (CellState::Flagged, _) => ("F".into(), None),
        (CellState::Marked, _) => ("?".into(), None),
        (CellState::Hidden, _) => (String::new(), None),
    };

    let bg = if exploded {
        theme.mine_exploded
    } else if revealed {
        theme.cell_revealed
    } else {
        theme.cell_hidden
    };

    div()
        .id(("cell", id))
        .flex()
        .items_center()
        .justify_center()
        .group("cell")
        .relative()
        .size_8()
        .border_b_1()
        .border_r_1()
        .border_color(theme.border)
        .bg(bg)
        .when_some(color, |this, color| this.text_color(color))
        .font_weight(FontWeight::BOLD)
        .child(label)
        // The hover overlay only exists while the game is being played.
        .when(playing, |this| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .group_hover("cell", |style| style.bg(theme.cell_hover)),
            )
        })
}

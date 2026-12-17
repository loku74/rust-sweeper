use gpui_kit::*;

/// Every colour used by the UI, named by role rather than by value.
///
/// Stored as a gpui *global*: set it once with `cx.set_global(Theme::dark())`,
/// read it anywhere with `Theme::get(cx)`.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Window background, behind everything.
    pub background: Hsla,
    /// Borders of the board, cells, buttons and tooltips.
    pub border: Hsla,
    /// Default text colour.
    pub text: Hsla,
    /// Background of floating surfaces like tooltips.
    pub surface: Hsla,

    pub button_bg: Hsla,
    pub button_hover: Hsla,

    pub cell_hidden: Hsla,
    pub cell_revealed: Hsla,
    /// Overlay drawn on top of a cell while it's hovered.
    pub cell_hover: Hsla,
    /// Background of the mine that ended a lost game.
    pub mine_exploded: Hsla,
    /// Text of a flag placed on a tile that wasn't a mine, shown after a loss.
    pub wrong_flag: Hsla,

    /// Colours for 1 to 8 neighbouring mines: `numbers[0]` is the colour of a 1.
    numbers: [Hsla; 8],
}

impl Global for Theme {}

impl Theme {
    pub fn dark() -> Self {
        Self {
            background: rgb(0x1e1e1e).into(),
            border: rgb(0x5a5a5a).into(),
            text: white().opacity(0.74),
            surface: rgb(0x2a2a2a).into(),

            button_bg: white().opacity(0.06),
            button_hover: white().opacity(0.1),

            cell_hidden: rgb(0x3c3c3c).into(),
            cell_revealed: rgb(0x262626).into(),
            cell_hover: white().opacity(0.08),
            mine_exploded: rgb(0x991b1b).into(),
            wrong_flag: rgb(0xf87171).into(),

            // Light shades, so they stay readable on a dark background.
            numbers: [
                rgb(0x60a5fa).into(), // blue
                rgb(0x4ade80).into(), // green
                rgb(0xf87171).into(), // red
                rgb(0xa78bfa).into(), // purple
                rgb(0xfbbf24).into(), // amber
                rgb(0x22d3ee).into(), // teal
                rgb(0xe5e5e5).into(), // near-white
                rgb(0x9ca3af).into(), // grey
            ],
        }
    }

    pub fn get(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    /// Colour of a revealed cell showing `n` neighbouring mines (1 to 8).
    pub fn number(&self, n: usize) -> Hsla {
        self.numbers[n.clamp(1, 8) - 1]
    }
}

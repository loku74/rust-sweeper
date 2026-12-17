# rust-sweeper

Minesweeper in Rust with [gpui-kit](https://crates.io/crates/gpui-kit).

<p>
  <img src="screenshots/playing.png" width="300" alt="Game in progress">
  <img src="screenshots/lost.png" width="300" alt="Lost game">
</p>

## Run

```sh
cargo run
```

## Controls

- **Left click**: reveal. Click a number whose flags match it to open its neighbours.
- **Right click**: flag → `?` → clear.
- **Difficulty button**: Beginner → Intermediate → Expert.

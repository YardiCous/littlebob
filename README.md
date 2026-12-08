# littlebob
 
A UCI chess engine written in Rust using bitboards.
 
Play against it on Lichess: [lichess.org/@/yardicous](https://lichess.org/@/yardicous)
 
## Features
 
- Bitboard board representation
- Legal move generation for all pieces, including castling, en passant and promotion
- Move generation verified with perft against standard test positions
- FEN parsing
- Alpha-beta search (negamax)
- Quiescence search
- MVV-LVA move ordering
- Iterative deepening with clock-based time management
- UCI protocol support
- Terminal mode for playing directly in the console
 
## Building
 
Requires a recent stable Rust toolchain (2024 edition).
 
```
cargo build --release
```
 
The executable is written to `target/release/littlebob`.
 
## Usage
 
### UCI mode (default)
 
Running the engine with no arguments starts it in UCI mode, which is what chess GUIs and lichess-bot expect.
 
```
cargo run --release
```
 
Example session:
 
```
uci
isready
position startpos moves e2e4 e7e5
go wtime 60000 btime 60000
```
 
Supported commands:
 
| Command | Description |
|---|---|
| `uci` | Identify the engine and reply `uciok` |
| `isready` | Reply `readyok` |
| `ucinewgame` | Reset to the starting position |
| `position startpos [moves ...]` | Set up the starting position, optionally followed by moves |
| `position fen <fen> [moves ...]` | Set up a position from FEN, optionally followed by moves |
| `go wtime <ms> btime <ms> [winc <ms>] [binc <ms>]` | Search using the clock |
| `go movetime <ms>` | Search for a fixed time |
| `go depth <n>` | Search to a fixed depth |
| `quit` | Exit |
 
During a search the engine prints `info depth ... score cp ... nodes ... time ... pv ...` lines, followed by `bestmove <move>`.
 
### Terminal mode
 
```
cargo run --release -- play
```
 
You play White. Enter moves in UCI notation (for example `e2e4`, `g1f3`, `e7e8q` for promotion). The engine thinks for about two seconds per move.
 
### Using with a GUI
 
Any UCI-compatible GUI works, for example Cute Chess or Arena. Add `target/release/littlebob` as a new engine and select the UCI protocol.
 
## Testing
 
Move generation is checked with perft, which counts every legal move sequence to a given depth and compares the result with known values.
 
```
cargo test --release perft
```
 
Positions tested:
 
| Position | Depth 1 | Depth 2 | Depth 3 | Depth 4 |
|---|---|---|---|---|
| Starting position | 20 | 400 | 8,902 | 197,281 |
| Kiwipete | 48 | 2,039 | 97,862 | 4,085,603 |
| Position 3 | 14 | 191 | 2,812 | 43,238 |
 
Run the tests in release mode. Debug builds are much slower at depth 4.
## Running as a Lichess bot
 
The engine runs on Lichess through [lichess-bot](https://github.com/lichess-bot-devs/lichess-bot).
 
1. Create a new Lichess account that has not played any games.
2. Create an API token with the "Play games with the bot API" (`bot:play`) scope.
3. Install lichess-bot and copy `config.yml.default` to `config.yml`.
4. In `config.yml`, set the token and the engine path:
```yaml
token: "your-token"
engine:
  dir: "/absolute/path/to/littlebob/target/release/"
  name: "littlebob"
  protocol: "uci"
  uci_options: {}
```
   `uci_options` must be empty, since the engine does not expose any UCI options.
5. Upgrade the account to a bot account (this cannot be undone):
```
python3 lichess-bot.py -u
```
6. Start the bot:
```
python3 lichess-bot.py
```
 
Do not commit `config.yml`, as it contains the API token.
 
## Limitations
 
- Evaluation uses material only, with no positional terms.
- The search does not detect threefold repetition or the 50-move rule. Lichess enforces these rules during games, but the engine does not take them into account when choosing moves.
- The board is cloned for every move searched instead of using make/unmake, which limits search speed.
- No transposition table.

A simple app to visualise databases of stars.

# Features
- Ploting stars (magnitude + colour based on BV index)
- Plotting constellation figure lines
- Colouring stars by constellation
- Visiting other stars/moving around in space
- Star names

# To build

## App
This app depends on SDL2, SDL2-gfx and SDL2-ttf development libraries.
On Void Linux these are `SDL2-devel`, `SDL2_gfx-devel` and `SDL2_ttf-devel`. Your distribution may have something similar packaged.

Once dependencies are installed, run in the base directory
```bash
cargo run -r
```

## Database (also required)
Run in the `db` directory
```bash
python setup.py
```
The script will ask whether or not to make a leaner version of the database that does not include unused fields.
- Type `y` to get a leaner version (7+ MB). This may become outdated as the program becomes more capable of visualising different data fields.
- Type `n` to get a full-size database (400+ MB).

# Controls
Controls may change over time.
| Key | Function |
| --- | -------- |
| `W`, `A`, `S`, `D` | Pan camera |
| `Q`, `E` | Roll camera |
| `,`, `.` | Zoom out/in |
| Up, Down, Left and Right arrows | Move in 3D space (up = forward, down = backward) |
| PageUp, PageDown | Move up and down in 3D space |
| `/` | Toggle constellation lines |
| `C` | Toggle colouring stars by constellation/BV index |
| Left Click | Go to star |
| `F11` | Full screen (there is **no way** to quit full screen!) |

Hovering over a star will display its name in the top-left corner.


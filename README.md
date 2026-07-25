# Conway's Game of Life (Terminal Edition)

A simple implementation of Conway's Game of Life written in Rust using Ratatui and Crossterm.

The application renders the simulation directly in the terminal using Unicode block characters (`█`, `▀`, and `▄`) to achieve double the vertical resolution of the terminal window.

## Features

- Conway's Game of Life simulation
- Automatic terminal resize support
- Double vertical rendering resolution
- Randomized world generation
- Pause and resume the simulation
- Adjustable simulation speed

## Controls

| Key           | Action                          |
| ------------- | ------------------------------- |
| `q` / `Esc`   | Quit the application            |
| `p` / `Space` | Pause or resume the simulation  |
| `r`           | Generate a new randomized world |
| `+`           | Increase simulation speed       |
| `-`           | Decrease simulation speed       |

## Conway's Rules

For every generation:

- Any live cell with fewer than two live neighbours dies (underpopulation).
- Any live cell with two or three live neighbours survives.
- Any live cell with more than three live neighbours dies (overpopulation).
- Any dead cell with exactly three live neighbours becomes alive (reproduction).

## Example

Here's a simple randomized cells of world example.

![game-of-life](./assets/demo.gif)

## Common Patterns in Conway's Game of Life

Although Conway's Game of Life consists of only four simple rules, surprisingly complex behavior can emerge from a handful of cells. Over the years, several common patterns have become famous.

### Still Lifes

Still lifes are patterns that never change between generations. Every cell already satisfies the rules required to survive.

The most common examples are:

```text
Block

██
██
```

```text
Beehive

 ██
█  █
 ██
```

```text
Loaf

 ██
█  █
 █ █
  █
```

### Oscillators

Oscillators repeatedly change their shape but eventually return to their original state after a fixed number of generations.

The simplest oscillator is the Blinker.

Generation 1:

```text
███
```

Generation 2:

```text
█
█
█
```

Generation 3:

```text
███
```

Other well-known oscillators include the Toad and Beacon.

```text
Toad

 ███
███

↓

██
 ██
 ██
  ██
```

### Spaceships

Spaceships are patterns that move across the grid while periodically returning to their original shape. Unlike oscillators, they change their position after each cycle.

The most famous example is the Glider.

```text
█ █
 ██
 █
```

After several generations, the Glider reproduces its original shape one cell diagonally from its starting position.

Larger spaceships also exist, such as:

- Lightweight Spaceship (LWSS)
- Middleweight Spaceship (MWSS)
- Heavyweight Spaceship (HWSS)

### Guns

Guns are patterns that periodically create other patterns indefinitely.

The most famous is the Gosper Glider Gun, which continuously emits Gliders while preserving its own structure.

```text
Gosper Glider Gun

[Produces an infinite stream of Gliders]
```

It was the first known pattern capable of unbounded growth in Conway's Game of Life.

### Methuselahs

Methuselahs are very small patterns that evolve for an unexpectedly large number of generations before eventually stabilizing.

A popular example is the R-pentomino.

```text
 ██
██
 █
```

Despite consisting of only five cells, it evolves for more than 1,000 generations before settling into a collection of still lifes, oscillators, and spaceships.

### Emergent Complexity

One of the most fascinating aspects of Conway's Game of Life is that all of these patterns emerge from only four simple rules. Small arrangements of cells can remain perfectly stable, oscillate forever, travel across the grid, or even construct infinitely growing systems.

The interaction between these simple components is what makes Conway's Game of Life such a popular example of emergent behavior and cellular automata.

## LICENSE

MIT

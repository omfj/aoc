# 🎄 Advent of Code

This repository contains my solutions to the [Advent of Code](https://adventofcode.com/) challenges.

## Setup

Add the inputs with the following naming convention:

```
data/inputs/<year>/day<day:2>.input.txt # ":2" meaning that 1 - 9 should be padded with a 0
```

## How to run

```
just run --year 2025 --day 1
```

## Fetch input

```
just fetch --year 2025 --day 1
```

Generate a solution with `just generate --year 2025 --day 1`. The year and day
default to the current date when omitted.

## Testing

```
just test
```

# GPS from Scratch in Rust: the code

This is the code for the book **GPS from Scratch in Rust: Find where you are, one small step at a time**, by Shashank
Mohan Jain. It begins with a ferry's horn and a watch. It ends with a program that reads a real recording of GPS
signals, works out where the receiver stood, and puts the answer on a street map.

You need Rust and nothing else. The programs use only Rust's standard library. You don't need a radio, and you don't
need to know anything about GPS.

## Start here

```
cd code/ch00-before-you-start
cargo run -q
```

It should print `Hello, Maya. Rust is ready.` If you don't have Rust yet, get it from https://rustup.rs.

## How it is laid out

- `code/chNN-*`: one folder for each chapter. Each folder works on its own.
- `data`: the satellite data, from NOAA. `data/README.md` says what each file is.
- `results`: what each program printed on the author's Mac.

The book is still being written. Each chapter's code arrives when the chapter is done, with a tag (`ch01`, `ch02` and
so on).

## Please note

This is learning code. Never use it to navigate where a mistake could hurt someone.

The code is under the MIT licence. The data comes from the NOAA CORS Network; NOAA does not endorse this book. Street
maps are © OpenStreetMap contributors.

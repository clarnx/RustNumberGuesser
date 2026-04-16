# Overview

I chose Rust in this module to be something that is more in touch with the metal than Python or JavaScript, without necessarily being at C. It is a small command-line number guessing game: the program will choose a number, I enter guesses, and the program will reply with too high / too low until I win or use all the guesses.

I made the rules stupid intentionally (it is always 1 100) to minimize time spent on guessing, in order to concentrate on strings, parsing, and a Vec to store guess history. I was primarily aiming to get accustomed to the borrow checker yelling at me and correcting minor errors without the game logic breaking down.

# Development Environment

I did this on a Mac (darwin). Rust was installed with `rustup` from the official site, and I used the default `rustc` / `cargo` toolchain that came with it.

The project is plain Rust 2021 edition. The only dependency is `rand` on crates.io for generating the secret number — I did not want to write my own RNG stuff while I am still learning the basics.

Editor-wise I used VS Code with rust-analyzer. Nothing fancy: `cargo build`, `cargo run`, and a lot of println debugging.

# Useful Websites

These are the pages I kept coming back to when I got stuck:

- [The Rust Book](https://doc.rust-lang.org/book/) — the ownership chapter confused me at first but it clicked more after typing real code
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — short samples that helped when I forgot loop syntax
- [std::io documentation](https://doc.rust-lang.org/std/io/index.html) — flushing stdout so the prompt shows up before I type
- [rand crate docs](https://docs.rs/rand/) — how to use `gen_range`

# Future Work

Stuff I would change if I had more time (or a later module):

- Ask what max number they want instead of hard-coding 100
- Add “play again” without restarting `cargo run`
- Try writing a couple unit tests once I read the testing chapter
- Maybe switch the hints to `match` later, but `if / else if` was easier for me to read right now

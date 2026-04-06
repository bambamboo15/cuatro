# <p align="center">⸬ cuatro ⸬</p>

A reimplementation of command line argument parsing for Windows, with the convenience of providing arguments in a format much easier to work with, intended to be a mildly superior alternative to `std::env::args()` on Windows.

```rust
use cuatro::Arg;

fn main() {
    // use `args_native` to get all arguments straight from command line
    for arg in cuatro::args_native() {
        // use `arg.as_arg()` to convert that argument into an `Arg` enum
        // which you can easily match on
        match arg.as_arg() {
            Arg::Flag("help") => {
                println!("you need help");
                return;
            }
            Arg::Option("yap", x) => {
                println!("yapping in progress: `{}`", x);
            }
            Arg::Positional(x) => {
                println!("positional argument: `{}`", x);
            }
            _ => {
                eprintln!("unknown argument: `{}`", arg);
                return;
            }
        }
    }
}
```

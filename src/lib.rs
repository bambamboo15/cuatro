//! A reimplementation of command line argument parsing for Windows, with the
//! convenience of providing arguments in a format much easier to work with.
//!
//! # Example
//!
//! ```
//! use cuatro::Arg;
//!
//! fn main() {
//!     // use `args_native` to get all arguments straight from command line
//!     for arg in cuatro::args_native() {
//!         // use `arg.as_arg()` to convert that argument into an `Arg` enum
//!         // which you can easily match on
//!         match arg.as_arg() {
//!             Arg::Flag("help") => {
//!                 println!("you need help");
//!                 return;
//!             }
//!             Arg::Option("yap", x) => {
//!                 println!("yapping in progress: `{}`", x);
//!             }
//!             Arg::Positional(x) => {
//!                 println!("positional argument: `{}`", x);
//!             }
//!             _ => {
//!                 eprintln!("unknown argument: `{}`", arg);
//!                 return;
//!             }
//!         }
//!     }
//! }
//! ```

/// The owned version of [`Arg`] that is provided by the [`Args`] iterator.
/// Use the [`Self::as_arg`] method to provide an [`Arg`] from this.
#[derive(Debug, Clone)]
pub struct ArgOwned {
    full: String,
    flag: Option<String>,
}

/// A positional, flag, or option argument.
#[derive(Debug, Clone)]
pub enum Arg<'a> {
    /// The argument is specified positionally and is not a switch (example `file.obj`).
    Positional(&'a str),
    /// The argument is a switch without a value (example `/nologo`).
    /// This will always be normalized to lowercase.
    Flag(&'a str),
    /// The argument is a switch with a value (example `/defaultlib:libcmt`).
    Option(&'a str, &'a str),
}

impl ArgOwned {
    /// Provides an [`Arg`] view into an [`ArgOwned`] structure for use in
    /// constructs such as match statements.
    pub fn as_arg(&self) -> Arg<'_> {
        if let Some(flag) = &self.flag {
            match self.full.split_once(':') {
                Some((_, value)) => Arg::Option(&flag, value),
                None => Arg::Flag(&flag),
            }
        } else {
            Arg::Positional(&self.full)
        }
    }
}

impl std::fmt::Display for ArgOwned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.full)
    }
}

/// Creates an argument iterator from a UTF-8 string.
///
/// # Example
///
/// This is useful when response files should be supported, which are positional
/// arguments preceded by an `@` symbol. In this case, the response file should
/// be opened, and all its contents interpreted as new command line arguments.
///
/// ```
/// // Imagine the user specified `@too_large_for_cmdline.res` positionally.
/// for arg in cuatro::args(std::fs::read("too_large_for_cmdline.res")) {
///     ...
/// }
/// ```
pub fn args(string: &str) -> Args<impl Iterator<Item = char>> {
    Args::new(string.chars())
}

/// Creates an argument iterator from the native command line, skipping the executable name.
pub fn args_native() -> Args<impl Iterator<Item = char>> {
    // SAFETY: `GetCommandLineW` is guaranteed to return a static null-terminated wide string.
    let cmd = unsafe {
        let mut ptr = GetCommandLineW();
        std::iter::from_fn(move || match *ptr {
            0 => None,
            char => {
                ptr = ptr.add(1);
                Some(char)
            }
        })
    };

    // TODO: Handle quotes inside `argv[0]`.
    let mut iter = char::decode_utf16(cmd).map(|r| r.unwrap());
    iter.find(|&b| b == ' ' || b == '\t');
    Args::new(iter)
}

pub struct Args<I> {
    iter: I,
    slash: usize,
    quote: bool,
}

impl<I> Args<I> {
    pub(crate) fn new(iter: I) -> Args<I> {
        Args {
            iter,
            slash: 0,
            quote: false,
        }
    }
}

impl<I> Iterator for Args<I>
where
    I: Iterator<Item = char>,
{
    type Item = ArgOwned;

    fn next(&mut self) -> Option<Self::Item> {
        let mut result = String::new();
        let mut c = self.iter.find(|&b| !b.is_ascii_whitespace())?;

        loop {
            // Stop when whitespace is met in an unquoted string or when the command line ends.
			// We consider any ASCII whitespace as normal whitespace even though the Windows
			// documentation only mentions space and tab, due to the carriage returns and
			// newlines present in response files.
            let terminated = !self.quote && c.is_ascii_whitespace();

            // Count the number of backslashes we saw.
            let slash = self.slash;
            self.slash = if c == '\\' { self.slash + 1 } else { 0 };

            if c == '"' {
                // If a quotation mark, then the number of backslashes appended is
                // one per two, so we remove `n - n / 2` characters from the string.
                result.truncate(result.len() - (slash - slash / 2));

                // Consume the final quotation mark with specified behavior.
                if slash % 2 == 0 {
                    self.quote = !self.quote;
                } else {
                    result.push('"');
                }
            } else if !terminated {
                result.push(c);
            }

            // Advance to the next character if not terminated.
            if !terminated && let Some(e) = self.iter.next() {
                c = e;
                continue;
            }

            // Parse the final result.
            return Some(ArgOwned {
                flag: result.strip_prefix(['-', '/']).map(|rest| {
                    match rest.split_once(':') {
                        Some((flag, _)) => flag,
                        None => rest,
                    }
                    .to_lowercase()
                }),
                full: result,
            });
        }
    }
}

unsafe extern "system" {
    unsafe fn GetCommandLineW() -> *const u16;
}

# AGENTS.md

## Code style

`rustfmt` defaults, no `rustfmt.toml`. Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` before committing (CI checks all three).

- One module per concern (`pulse.rs`, `paswitch.rs`, `commands.rs`), with the `mod` lines at the top of `main.rs`.
- Never `unwrap()` or `expect()` on anything from outside the program (`pactl` output, user input). Use `?`.
  Tests may unwrap.
- No fallbacks the types rule out: no `unwrap_or_default()` or `unwrap_or("")` on a value that is always there.
- New error types are a `thiserror` enum per module, each message a readable sentence, with the underlying
  error kept via `#[from]` / `#[source]`. `anyhow` only in `main`, adding `.context(...)` as errors pass up.
- A list read back from storage drops only the records that fail their check, with a warning on stderr for
  each, never the whole list.
- Dates, URL encoding, validation and protocol parsing come from the stdlib or a well-used crate (`chrono`,
  `serde_json`), stdlib first. A hand-written version gets the edge cases wrong.
- Check every command's exit status. `Command::output()` is `Ok` when the program exits 1: check
  `status.success()` and put stderr in the error.
- `match` on results, early `return Err(...)` for guards, `Ok(())` last.
- Name conditions before branching on them: `let is_default = sink.name == default;` then `if is_default {`.
- Enums for modes, carrying their data, rather than a flag next to an `Option`. No `_ =>` on our own enums,
  list every variant.
- No `mut` unless there's no other way. Take `&T`, return the new value. Short iterator chains (up to ~3 steps)
  over loops that push.
- Never change a value once it's made, and never through a `&mut` you were handed: a helper that takes
  `&mut Lines` and advances it is editing the caller's state. Build the new value and return it.
- Values first, then effects: work out every value the effects need together, then a blank line, then the
  `pactl` calls and prints. Only a value that needs an effect's result comes after it.
- A list is plural and each item singular, closures included: `groups.find_map(|group| ...)`, never `g`, `t`
  or `s`. An unused value is `_` and an error `err` (`.map_err(|err| ...)`). Never `i` / `j`, which don't say
  what's being walked. No abbreviations.
- A function's name is a verb and its object: `parse_sink_id`, `list_sinks`, `find_sink`. Not a bare noun
  (`sink_id`, `key_value`) or a noun and a preposition. `parse` for text turned into a value, `find` for a
  search that can miss, `read` for terminal input, `is_` / `has_` for a predicate.
- No banner comments over groups of functions. Functions that share a role go in their own module.
- Dispatch with `match`, never a map of functions keyed by name.
- Share a helper at its third copy, not its second. A bare `format!` isn't a helper, write it out.
- `pub` only on what another module uses. Delete what nothing uses, crates included. No wrapper that only
  passes its arguments on: call the real thing.
- Functions under ~50 lines. Pure logic in plain functions, the `pactl` and terminal calls in the command layer.
- clap derive, with a `///` doc on every argument. Otherwise comments are rare one-line notes on why, with no
  ticket or spec references (`#12:`), which go stale once the ticket closes.
- Tests in a `#[cfg(test)] mod tests` at the bottom of the file, named `test_<what_it_shows>`, one `assert_eq!`
  each.
- Every new test fails with the line it covers broken: break it, see it go red, then keep it.
- A rule written in two places (the clap `ArgGroup` and `Type::try_from`) gets a test that the two agree over
  every input, never one against a third copy in the test.
- No em-dashes in code, comments or docs. Use a comma, hyphen or full stop.
- Wrap Markdown prose at 80 columns. Tables, headings, URLs and code blocks stay on one line.
- Commit messages are one line, past tense, full stop, under about 60 characters: `Added a --version flag.`
  Say what changed, not how. A body only for the why the diff can't show.
- Review fixes fold into the commit they fix (`git commit --fixup`, then autosquash), not a `fix review`
  commit on the end.

This is a Blood package (`package.blood` + `.blood` files).
Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
Run `blood check` and `blood test` after edits (both auto-sync disk).

Read `docs/design.md` before changing the translator: it holds the rules and the Rust-to-Blood mapping.
A new feature needs a case in `tests/cases` (see `tests/run`). `tests/all` must pass before a push.

All code files must be 400-600 lines. 600 is the hard cap.

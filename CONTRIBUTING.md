# Contributing to Lince Explorer

Thanks for helping! A few notes:

- **Bugs**: open an issue with your Windows version, what you did, what you expected and what happened. A screenshot helps.
- **Ideas**: open an issue first so we can talk about it before you write code.
- **Pull requests**: keep them focused on one thing. Run `cargo test --release` and `cargo build --release` before sending.
  Code and comments in the project are in Spanish; either Spanish or English is fine in issues and pull requests.
- The window thread must never touch the disk: listing, searching, icons and copying run on other threads and come back as messages.
- New features should come with tests where the logic can be tested without a window (see `src/core`).

By contributing you agree that your contribution is licensed under the [MIT license](LICENSE).

# 🦀 Transitioning to Rust: The Learning Curve

> Companion repository for the **RustaceansKenya** session presented on April 24, 2026.
> **Presented by:** Michael Kinuthia (Software Engineer & Systems Architect)

Transitioning to Rust can feel challenging because it forces you to unlearn habits from garbage-collected languages (like Python/JS) or manually managed languages (like C/C++). This repository contains the live coding examples, starter projects, and learning roadmaps discussed during the session.

---

## 📂 Repository Structure

This repository is designed to be explored hands-on.

* **`/examples`**: Contains the isolated code snippets from the live demonstrations. Run these to intentionally see the borrow checker fail, and then see how to fix it.
  * `01_ownership.rs` - Demonstrating "The Move".
  * `02_borrowing.rs` - The clash between mutable and immutable references.
  * `03_cloning.rs` - How to escape tutorial hell by using `.clone()`.
* **`/starter_projects`**: Pre-configured `cargo` projects. Stop worrying about setup and start building.
  * `cli_calculator` - A great first project to learn enums, matching, and basic I/O.
  * `file_parser` - Learn standard library File I/O and basic `Result`/`Option` error handling.

---

## 🧠 The Core Philosophy

When you get stuck, remember these three rules:

1. **The Golden Rule:** Make it work. → Make it idiomatic. → Make it fast.
2. **The Escape Hatch:** When you are fighting lifetime annotations (`&'a str`) for more than 15 minutes, just use `.clone()` and move on. You can optimize for performance later.
3. **The Mindset Shift:** The compiler is not blocking you; it is your strict senior pair-programmer catching your bugs before production. Read the `help:` and `note:` tags in the errors!

---

## 🗺️ The 3-Month Learning Roadmap

**Month 1: Foundations**
* Complete the [Rustlings exercises](https://github.com/rust-lang/rustlings) locally.
* Read Chapters 1–10 of [The Rust Programming Language](https://doc.rust-lang.org/book/).
* Build 2 small CLI tools (use the `/starter_projects` in this repo!).
* Goal: Get comfortable with Ownership and Borrowing.

**Month 2: Practical Projects**
* Build a simple REST API (using `axum` or `actix-web`) or a fast file processor.
* Master error handling (`Result`, `Option`, and the `?` operator).
* Choose your ecosystem focus (WebBackend, Web3, CLI, Embedded).

**Month 3: Architecture & Deep Dives**
* Learn Lifetimes properly.
* Understand Smart Pointers (`Arc`, `Rc`, `RefCell`).
* Read open-source Rust code (find a crate you like and read its source).
* Dip your toes into `async/await`.

---

## 🛠️ Essential Tools & Resources

### The Tech Stack
* **`rust-analyzer`**: The essential LSP for your IDE. Do not write Rust without it.
* **`cargo clippy`**: The strict linter. Run it constantly to learn idiomatic Rust.
* **`cargo-edit`**: Manage dependencies (`cargo add serde`).
* **`cargo-watch`**: Auto-rebuild on file changes (`cargo watch -x run`).

### Reading & Doing
* 📘 **Books:** [The Rust Book](https://doc.rust-lang.org/book/) | [Rust for Rustaceans](https://nostarch.com/rust-rustaceans) | [Programming Rust](https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/)
* ⚡ **Interactive:** [Exercism Rust Track](https://exercism.org/tracks/rust) | [Rust by Example](https://doc.rust-lang.org/rust-by-example/)

---

## 🤝 Connect & Contribute

**Join the Community:**
* 🌐 Website: [rust.ke](https://rust.ke/)

**Connect with Michael:**
* 𝕏: [@MichaelKinuthia](https://twitter.com/mking708)
* GitHub: [michaelkinuthia](https://github.com/Michaelmk708)

> *Did you build something cool using one of the starter projects? Open a PR or share it in the Discord!*
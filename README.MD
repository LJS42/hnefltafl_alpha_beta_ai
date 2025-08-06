# Hnefatafl Alpha-Beta AI

An AI agent for the ancient Nordic board game **Hnefatafl**, implemented in **Rust**, featuring **alpha-beta pruning** search and **bitboard-based data structures**.

This project is designed for performance and parallelism, allowing fast move evaluation and scalable AI search.

---

## Features

-  **Alpha-Beta Pruning**: Efficient search through game trees to find optimal moves.
-  **Bitboard Representation**: All board states and moves are represented using fast, low-level bit operations.
-  **Parallel Evaluation**: Uses `rayon` to parallelize move evaluations across multiple threads.
-  **Rust Performance**: Safe and blazing-fast, thanks to Rust’s memory model.

---

## Core Algorithm

The core AI logic is implemented in:

```rust
ALPHA_BETA.rs

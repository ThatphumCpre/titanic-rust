This is a lightweight Rust recommender that scores dataset rows against simple heuristics to surface strong candidates.
Run it with `cargo run -- <dataset>` once you point it at a CSV such as `dataset/Titanic-Dataset.csv`.
The project keeps dependencies minimal so you can inspect or extend the scoring logic without chasing macros.
Look at `src/main.rs` to tweak the ranking rules and add whatever filters your workflow needs.
# Recommender Rust

A simple machine learning project implementing basic ML algorithms from scratch in native Rust.

## 🚧 Work in Progress

Learning to build ML fundamentals without external frameworks, using the Titanic dataset for binary classification.

## 🚀 Usage

```bash
cargo run
```

## 📦 Dependencies

- `csv` - CSV parsing
- `serde` - Data serialization

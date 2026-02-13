# Binance Rust Client

A basic Rust application that requests public BTC/USDT data from Binance.

## Features

- Fetches current ticker price for BTC/USDT.
- Fetches 24-hour price change statistics for BTC/USDT.

## Dependencies

- `reqwest`: For making HTTP requests.
- `tokio`: For async runtime.
- `serde` & `serde_json`: For JSON serialization/deserialization.

## How to Run

Make sure you have Rust and Cargo installed.

```bash
cargo run
```

## Note

This application uses `api.binance.us` as the base URL because `api.binance.com` may be restricted in some regions (like the environment this was developed in). You can change it back to `api.binance.com` in `src/main.rs` if needed.

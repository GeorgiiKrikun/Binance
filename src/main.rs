use serde::Deserialize;
use std::fmt;
use std::str::FromStr;
use clap::{Parser, ValueEnum};
use thiserror::Error;

const DEFAULT_EXCHANGE: &str = "binance.us";

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Invalid asset: {0}")]
    InvalidAsset(String),
    #[error("API error: {0}")]
    ApiError(String),
    #[error("Binance error: {msg} (code {code})")]
    Binance { code: i32, msg: String },
}

#[derive(Deserialize, Debug)]
pub struct BinanceError {
    pub code: i32,
    pub msg: String,
}

#[derive(ValueEnum, Clone, Debug, PartialEq)]
#[clap(rename_all = "UPPERCASE")]
pub enum Asset {
    BTC,
    ETH,
    USDT,
    USD,
    BNB,
    SOL,
}

impl fmt::Display for Asset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl FromStr for Asset {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "BTC" => Ok(Asset::BTC),
            "ETH" => Ok(Asset::ETH),
            "USDT" => Ok(Asset::USDT),
            "USD" => Ok(Asset::USD),
            "BNB" => Ok(Asset::BNB),
            "SOL" => Ok(Asset::SOL),
            _ => Err(format!("Unknown asset: {}", s)),
        }
    }
}

#[derive(Deserialize, Debug)]
pub struct TickerPrice {
    pub symbol: String,
    pub price: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Ticker24hr {
    pub symbol: String,
    pub price_change: String,
    pub price_change_percent: String,
    pub weighted_avg_price: String,
    pub prev_close_price: String,
    pub last_price: String,
    pub last_qty: String,
    pub bid_price: String,
    pub bid_qty: String,
    pub ask_price: String,
    pub ask_qty: String,
    pub open_price: String,
    pub high_price: String,
    pub low_price: String,
    pub volume: String,
    pub quote_volume: String,
    pub open_time: u64,
    pub close_time: u64,
    pub first_id: i64,
    pub last_id: i64,
    pub count: u64,
}

pub async fn get_ticker_price(exchange: &str, symbol: &str) -> Result<TickerPrice, AppError> {
    let url = format!("https://api.{}/api/v3/ticker/price?symbol={}", exchange, symbol);
    let client = reqwest::Client::builder()
        .user_agent("rust-client")
        .build()?;
    let response = client.get(url).send().await?;

    if !response.status().is_success() {
        let error_text = response.text().await?;
        if let Ok(binance_err) = serde_json::from_str::<BinanceError>(&error_text) {
            return Err(AppError::Binance {
                code: binance_err.code,
                msg: binance_err.msg,
            });
        }
        return Err(AppError::ApiError(error_text));
    }

    let ticker = response.json::<TickerPrice>().await?;
    Ok(ticker)
}

pub async fn get_24hr_stats(exchange: &str, symbol: &str) -> Result<Ticker24hr, AppError> {
    let url = format!("https://api.{}/api/v3/ticker/24hr?symbol={}", exchange, symbol);
    let client = reqwest::Client::builder()
        .user_agent("rust-client")
        .build()?;
    let response = client.get(url).send().await?;

    if !response.status().is_success() {
        let error_text = response.text().await?;
        if let Ok(binance_err) = serde_json::from_str::<BinanceError>(&error_text) {
            return Err(AppError::Binance {
                code: binance_err.code,
                msg: binance_err.msg,
            });
        }
        return Err(AppError::ApiError(error_text));
    }

    let stats = response.json::<Ticker24hr>().await?;
    Ok(stats)
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Base asset
    #[arg(short, long, default_value_t = Asset::BTC)]
    base: Asset,

    /// Quote asset
    #[arg(short, long, default_value_t = Asset::USDT)]
    quote: Asset,

    /// Exchange host
    #[arg(short, long, default_value_t = String::from(DEFAULT_EXCHANGE))]
    exchange: String,
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let args = Args::parse();
    let symbol = format!("{}{}", args.base, args.quote);

    println!("Fetching data for {} from {}...\n", symbol, args.exchange);

    match get_ticker_price(&args.exchange, &symbol).await {
        Ok(ticker) => {
            println!("--- Current Ticker Price ---");
            println!("Symbol: {}", ticker.symbol);
            println!("Price:  {} {}", ticker.price, args.quote);
        }
        Err(e) => eprintln!("Error fetching ticker price: {}", e),
    }

    println!("");

    match get_24hr_stats(&args.exchange, &symbol).await {
        Ok(stats) => {
            println!("--- 24-Hour Statistics ---");
            println!("Symbol:              {}", stats.symbol);
            println!("Price Change:        {}", stats.price_change);
            println!("Price Change %:      {}%", stats.price_change_percent);
            println!("Weighted Avg Price:  {}", stats.weighted_avg_price);
            println!("Last Price:          {}", stats.last_price);
            println!("24h High:            {}", stats.high_price);
            println!("24h Low:             {}", stats.low_price);
            println!("24h Volume ({}):    {}", args.base, stats.volume);
            println!("24h Volume ({}):   {}", args.quote, stats.quote_volume);
            println!("Trade Count:         {}", stats.count);
        }
        Err(e) => eprintln!("Error fetching 24hr stats: {}", e),
    }

    Ok(())
}

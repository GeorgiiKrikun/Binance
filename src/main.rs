use serde::Deserialize;
use std::fmt;
use std::str::FromStr;
use std::time::Duration;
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

#[derive(Deserialize, Debug, Clone, Default)]
pub struct TickerPrice {
    pub symbol: String,
    pub price: String,
}

#[derive(Deserialize, Debug, Clone, Default)]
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

#[derive(Debug, PartialEq, Clone)]
pub enum Decision {
    Buy,
    Sell,
    Wait,
}

impl fmt::Display for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Decision::Buy => write!(f, "BUY"),
            Decision::Sell => write!(f, "SELL"),
            Decision::Wait => write!(f, "WAIT"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct MarketData {
    pub ticker: TickerPrice,
    pub stats: Ticker24hr,
}

pub trait TradingStrategy: Send + Sync {
    fn decide(&self, data: &MarketData) -> Decision;
    fn name(&self) -> &str;
}

pub struct SimpleStrategy;

impl TradingStrategy for SimpleStrategy {
    fn name(&self) -> &str {
        "SimpleMovingAverage"
    }

    fn decide(&self, data: &MarketData) -> Decision {
        let current_price: f64 = data.ticker.price.parse().unwrap_or(0.0);
        let avg_price: f64 = data.stats.weighted_avg_price.parse().unwrap_or(0.0);

        if current_price == 0.0 || avg_price == 0.0 {
            return Decision::Wait;
        }

        if current_price < avg_price * 0.995 {
            Decision::Buy
        } else if current_price > avg_price * 1.005 {
            Decision::Sell
        } else {
            Decision::Wait
        }
    }
}

pub struct TradingEngine {
    pub strategy: Box<dyn TradingStrategy>,
    pub balance: f64,    // Quote asset balance
    pub position: f64,   // Base asset amount
    pub base: Asset,
    pub quote: Asset,
}

impl TradingEngine {
    pub fn new(strategy: Box<dyn TradingStrategy>, balance: f64, base: Asset, quote: Asset) -> Self {
        Self {
            strategy,
            balance,
            position: 0.0,
            base,
            quote,
        }
    }

    pub async fn tick(&mut self, exchange: &str) -> Result<(), AppError> {
        let symbol = format!("{}{}", self.base, self.quote);

        let ticker = get_ticker_price(exchange, &symbol).await?;
        let stats = get_24hr_stats(exchange, &symbol).await?;

        let data = MarketData { ticker, stats };
        let decision = self.strategy.decide(&data);
        let price: f64 = data.ticker.price.parse().unwrap_or(0.0);

        self.process_decision(decision, price);

        Ok(())
    }

    pub fn process_decision(&mut self, decision: Decision, price: f64) {
        let symbol = format!("{}{}", self.base, self.quote);
        println!("Processing {:?} for {} at price {} {}", decision, symbol, price, self.quote);

        match decision {
            Decision::Buy => {
                if self.balance > 0.0 && price > 0.0 {
                    let amount_to_buy = self.balance / price;
                    self.position += amount_to_buy;
                    println!("BUY: Executed. Bought {} {} at {} {}. New balance: 0.0 {}, position: {} {}",
                        amount_to_buy, self.base, price, self.quote, self.quote, self.position, self.base);
                    self.balance = 0.0;
                } else {
                    println!("BUY: Skipped. No balance or invalid price.");
                }
            }
            Decision::Sell => {
                if self.position > 0.0 && price > 0.0 {
                    let credit = self.position * price;
                    self.balance += credit;
                    println!("SELL: Executed. Sold {} {} at {} {}. New balance: {} {}, position: 0.0 {}",
                        self.position, self.base, price, self.quote, self.balance, self.quote, self.base);
                    self.position = 0.0;
                } else {
                    println!("SELL: Skipped. No position to sell.");
                }
            }
            Decision::Wait => {
                println!("WAIT: No action taken.");
            }
        }
    }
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

    /// Enable trading mode
    #[arg(short, long, default_value_t = false)]
    trade: bool,

    /// Amount of quote currency to allocate for trading
    #[arg(short, long, default_value_t = 100.0)]
    amount: f64,

    /// Trading interval in minutes
    #[arg(short, long, default_value_t = 10)]
    interval: u64,
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let args = Args::parse();
    let symbol = format!("{}{}", args.base, args.quote);

    if args.trade {
        println!("Starting trading engine for {} on {}...", symbol, args.exchange);
        println!("Allocated balance: {} {}", args.amount, args.quote);
        println!("Interval: {} minutes\n", args.interval);

        let strategy = Box::new(SimpleStrategy);
        let mut engine = TradingEngine::new(strategy, args.amount, args.base.clone(), args.quote.clone());

        let mut interval = tokio::time::interval(Duration::from_secs(args.interval * 60));

        loop {
            interval.tick().await;
            if let Err(e) = engine.tick(&args.exchange).await {
                eprintln!("Error in trading tick: {}", e);
            }
        }
    } else {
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
    }

    Ok(())
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_strategy_buy() {
        let strategy = SimpleStrategy;
        let data = MarketData {
            ticker: TickerPrice {
                symbol: "BTCUSDT".to_string(),
                price: "90.0".to_string(),
            },
            stats: Ticker24hr {
                symbol: "BTCUSDT".to_string(),
                weighted_avg_price: "100.0".to_string(),
                ..Default::default()
            },
        };
        assert_eq!(strategy.decide(&data), Decision::Buy);
    }

    #[test]
    fn test_simple_strategy_sell() {
        let strategy = SimpleStrategy;
        let data = MarketData {
            ticker: TickerPrice {
                symbol: "BTCUSDT".to_string(),
                price: "110.0".to_string(),
            },
            stats: Ticker24hr {
                symbol: "BTCUSDT".to_string(),
                weighted_avg_price: "100.0".to_string(),
                ..Default::default()
            },
        };
        assert_eq!(strategy.decide(&data), Decision::Sell);
    }

    #[test]
    fn test_simple_strategy_wait() {
        let strategy = SimpleStrategy;
        let data = MarketData {
            ticker: TickerPrice {
                symbol: "BTCUSDT".to_string(),
                price: "100.0".to_string(),
            },
            stats: Ticker24hr {
                symbol: "BTCUSDT".to_string(),
                weighted_avg_price: "100.0".to_string(),
                ..Default::default()
            },
        };
        assert_eq!(strategy.decide(&data), Decision::Wait);
    }

    #[test]
    fn test_engine_buy_execution() {
        let strategy: Box<dyn TradingStrategy> = Box::new(SimpleStrategy);
        let mut engine = TradingEngine::new(strategy, 100.0, Asset::BTC, Asset::USDT);

        engine.process_decision(Decision::Buy, 50.0);

        assert_eq!(engine.balance, 0.0);
        assert_eq!(engine.position, 2.0);
    }

    #[test]
    fn test_engine_sell_execution() {
        let strategy: Box<dyn TradingStrategy> = Box::new(SimpleStrategy);
        let mut engine = TradingEngine::new(strategy, 0.0, Asset::BTC, Asset::USDT);
        engine.position = 2.0;

        engine.process_decision(Decision::Sell, 60.0);

        assert_eq!(engine.balance, 120.0);
        assert_eq!(engine.position, 0.0);
    }
}

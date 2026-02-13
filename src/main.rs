use serde::Deserialize;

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

pub async fn get_ticker_price(symbol: &str) -> Result<TickerPrice, Box<dyn std::error::Error>> {
    let url = format!("https://api.binance.us/api/v3/ticker/price?symbol={}", symbol);
    let client = reqwest::Client::builder()
        .user_agent("rust-client")
        .build()?;
    let response = client.get(url).send().await?.json::<TickerPrice>().await?;
    Ok(response)
}

pub async fn get_24hr_stats(symbol: &str) -> Result<Ticker24hr, Box<dyn std::error::Error>> {
    let url = format!("https://api.binance.us/api/v3/ticker/24hr?symbol={}", symbol);
    let client = reqwest::Client::builder()
        .user_agent("rust-client")
        .build()?;
    let response = client.get(url).send().await?.json::<Ticker24hr>().await?;
    Ok(response)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let symbol = "BTCUSDT";

    println!("Fetching data for {} from Binance...\n", symbol);

    match get_ticker_price(symbol).await {
        Ok(ticker) => {
            println!("--- Current Ticker Price ---");
            println!("Symbol: {}", ticker.symbol);
            println!("Price:  {} USDT", ticker.price);
        }
        Err(e) => eprintln!("Error fetching ticker price: {}", e),
    }

    println!("");

    match get_24hr_stats(symbol).await {
        Ok(stats) => {
            println!("--- 24-Hour Statistics ---");
            println!("Symbol:              {}", stats.symbol);
            println!("Price Change:        {}", stats.price_change);
            println!("Price Change %:      {}%", stats.price_change_percent);
            println!("Weighted Avg Price:  {}", stats.weighted_avg_price);
            println!("Last Price:          {}", stats.last_price);
            println!("24h High:            {}", stats.high_price);
            println!("24h Low:             {}", stats.low_price);
            println!("24h Volume (BTC):    {}", stats.volume);
            println!("24h Volume (USDT):   {}", stats.quote_volume);
            println!("Trade Count:         {}", stats.count);
        }
        Err(e) => eprintln!("Error fetching 24hr stats: {}", e),
    }

    Ok(())
}

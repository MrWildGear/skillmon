use anyhow::Result;
use serde::Serialize;
use typeshare::typeshare;

use crate::db;
use crate::esi;
use crate::ts_types::i64_ts;

pub const SKILL_EXTRACTOR_TYPE_ID: i64 = 40519;
pub const LARGE_SKILL_INJECTOR_TYPE_ID: i64 = 40520;
const THE_FORGE_REGION_ID: i64 = 10000002;
const JITA_4_4_STATION_ID: i64 = 60003760;

/// Best Jita 4-4 order prices for one item.
#[typeshare]
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MarketQuote {
    pub type_id: i64_ts,
    /// Lowest sell order: what it costs to buy one now.
    pub sell: Option<f64>,
    /// Highest buy order: what selling one now pays.
    pub buy: Option<f64>,
}

#[typeshare]
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ExtractionMarketPrices {
    pub extractor: MarketQuote,
    pub injector: MarketQuote,
}

pub fn best_station_quote(
    type_id: i64,
    station_id: i64,
    orders: &[esi::MarketsRegionIdOrdersGetItem],
) -> MarketQuote {
    let at_station = orders
        .iter()
        .filter(|o| o.type_id == type_id && o.location_id == station_id);
    let (mut sell, mut buy): (Option<f64>, Option<f64>) = (None, None);
    for order in at_station {
        if order.is_buy_order {
            buy = Some(buy.map_or(order.price, |b| b.max(order.price)));
        } else {
            sell = Some(sell.map_or(order.price, |s| s.min(order.price)));
        }
    }
    MarketQuote { type_id, sell, buy }
}

async fn jita_quote(
    pool: &db::Pool,
    client: &reqwest::Client,
    rate_limits: &esi::RateLimitStore,
    type_id: i64,
) -> Result<MarketQuote> {
    let endpoint_path = format!(
        "markets/{}/orders?order_type=all&type_id={}",
        THE_FORGE_REGION_ID, type_id
    );
    let cache_key = format!("{}:0", endpoint_path);
    let orders = esi::fetch_cached::<Vec<esi::MarketsRegionIdOrdersGetItem>>(
        pool,
        client,
        &endpoint_path,
        &cache_key,
        rate_limits,
        0,
    )
    .await?
    .unwrap_or_default();
    Ok(best_station_quote(type_id, JITA_4_4_STATION_ID, &orders))
}

pub async fn jita_prices(
    pool: &db::Pool,
    rate_limits: &esi::RateLimitStore,
) -> Result<ExtractionMarketPrices> {
    let client = reqwest::Client::new();
    let (extractor, injector) = tokio::try_join!(
        jita_quote(pool, &client, rate_limits, SKILL_EXTRACTOR_TYPE_ID),
        jita_quote(pool, &client, rate_limits, LARGE_SKILL_INJECTOR_TYPE_ID),
    )?;
    Ok(ExtractionMarketPrices {
        extractor,
        injector,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(
        type_id: i64,
        location_id: i64,
        is_buy_order: bool,
        price: f64,
    ) -> esi::MarketsRegionIdOrdersGetItem {
        esi::MarketsRegionIdOrdersGetItem {
            type_id,
            location_id,
            is_buy_order,
            price,
            ..Default::default()
        }
    }

    #[test]
    fn best_quote_uses_only_the_station_and_type() {
        let orders = vec![
            order(1, 100, false, 50.0),
            order(1, 100, false, 40.0),
            order(1, 200, false, 10.0),
            order(1, 100, true, 30.0),
            order(1, 100, true, 35.0),
            order(1, 200, true, 99.0),
            order(2, 100, false, 1.0),
        ];
        let quote = best_station_quote(1, 100, &orders);
        assert_eq!(quote.sell, Some(40.0));
        assert_eq!(quote.buy, Some(35.0));
    }

    #[test]
    fn no_orders_gives_no_prices() {
        let quote = best_station_quote(1, 100, &[]);
        assert_eq!(quote.sell, None);
        assert_eq!(quote.buy, None);
    }
}

//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::functions::Metadata;

use crate::http::Url;
use crate::json::Source;
use crate::value::{Column, Type};

/// GB electricity interconnector flows
pub struct InterconnectorFlows;

impl Source for InterconnectorFlows {
    const COLUMNS: &'static [Column] = &[
        ("interconnectorName", Type::Varchar),
        ("generation", Type::Double),
        ("startTime", Type::Varchar),
        ("settlementDate", Type::Varchar),
        ("settlementPeriod", Type::BigInt),
        ("publishTime", Type::Varchar),
    ];
    const RECORDS: &'static [&'static str] = &["data"];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(
            Url::new("https://data.elexon.co.uk/bmrs/api/v1/generation/outturn/interconnectors")
                .with("settlementDateFrom", call.string_argument(0)?)
                .with("settlementDateTo", call.string_argument(1)?)
                .with("format", "json"),
        )
    }
}

/// GB half-hourly generation by fuel type
pub struct GenerationByFuel;

impl Source for GenerationByFuel {
    const COLUMNS: &'static [Column] = &[
        ("fuelType", Type::Varchar),
        ("generation", Type::Double),
        ("startTime", Type::Varchar),
        ("settlementDate", Type::Varchar),
        ("settlementPeriod", Type::BigInt),
        ("publishTime", Type::Varchar),
    ];
    const RECORDS: &'static [&'static str] = &["data"];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(Url::new("https://data.elexon.co.uk/bmrs/api/v1/datasets/FUELHH")
            .with("settlementDateFrom", call.string_argument(0)?)
            .with("settlementDateTo", call.string_argument(1)?)
            .with("format", "json"))
    }
}

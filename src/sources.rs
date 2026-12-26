//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::arrow_array::Array;
use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::Date64Type;
use dbdcx::functions::Metadata;

use crate::http::Url;
use crate::json::Source;
use crate::value::{Column, Type};

/// A date as `YYYY-MM-DD`; None if it is NULL.
fn date(call: &Metadata, position: usize) -> Result<Option<String>, Error> {
    let argument = call.constant_argument(position)?;
    if argument.is_null(0) {
        return Ok(None);
    }
    let date = argument.as_primitive::<Date64Type>().value_as_date(0);
    Ok(Some(date.ok_or("the date is out of range")?.to_string()))
}

/// GB electricity interconnector flows
pub struct InterconnectorFlows;

impl Source for InterconnectorFlows {
    const COLUMNS: &'static [Column] = &[
        ("interconnectorName", Type::Varchar),
        ("generation", Type::Double),
        ("startTime", Type::Timestamp),
        ("settlementDate", Type::Date),
        ("settlementPeriod", Type::BigInt),
        ("publishTime", Type::Timestamp),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(
            Url::new("https://data.elexon.co.uk/bmrs/api/v1/generation/outturn/interconnectors")
                .with(
                    "settlementDateFrom",
                    date(call, 0)?.ok_or("start_date must not be NULL")?,
                )
                .with("settlementDateTo", date(call, 1)?.ok_or("end_date must not be NULL")?)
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
        ("startTime", Type::Timestamp),
        ("settlementDate", Type::Date),
        ("settlementPeriod", Type::BigInt),
        ("publishTime", Type::Timestamp),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(Url::new("https://data.elexon.co.uk/bmrs/api/v1/datasets/FUELHH")
            .with(
                "settlementDateFrom",
                date(call, 0)?.ok_or("start_date must not be NULL")?,
            )
            .with("settlementDateTo", date(call, 1)?.ok_or("end_date must not be NULL")?)
            .with("format", "json"))
    }
}

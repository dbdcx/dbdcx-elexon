//! Elexon: British Electricity. sources.rs has what the functions ask for and their columns, and json.rs their
//! implementation.
//!
//! A port of functions of the DuckDB extension opendata (https://github.com/am2222/duckdb-opendata), MIT license,
//! Copyright 2026 The duckdb-opendata contributors.

mod http;
mod json;
mod sources;
mod value;

use json::Read;

dbdcx::export! {
    table "elexon_interconnector_flows" => Read<sources::InterconnectorFlows>,
    table "elexon_generation_by_fuel" => Read<sources::GenerationByFuel>,
}

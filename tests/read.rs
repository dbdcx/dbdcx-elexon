//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers:
//! the first two records of a real answer.

use std::cell::RefCell;
use std::sync::LazyLock;

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Date32Type, TimestampMicrosecondType};
use dbdcx::arrow_array::{Array, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx_driver::{Argument, Call, Extension, Host, HttpRequest, HttpResponse, Kind, Output, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("EXTENSION_WASM").expect("EXTENSION_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// Answers requests with a function that also gets the number of the requests before, and keeps them.
struct Source<F> {
    answer: F,
    requests: RefCell<Vec<HttpRequest>>,
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Source<F> {
    fn new(answer: F) -> Self {
        Self {
            answer,
            requests: RefCell::default(),
        }
    }
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Host for Source<F> {
    fn http(&self, request: HttpRequest) -> Result<HttpResponse> {
        let count = self.requests.borrow().len();
        self.requests.borrow_mut().push(request.clone());
        Ok((self.answer)(&request, count))
    }
}

fn respond(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/answers/{name}")).unwrap()
}

fn text(text: &str) -> Argument {
    Argument::Text(text.into())
}

fn run(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> Result<Output> {
    let mut call = Call::new(Kind::Table, function);
    call.arguments = arguments.into();
    let output = EXTENSION.run(&call, host)?;
    assert_eq!(output.live_http_requests, 0, "every request was dropped");
    Ok(output)
}

fn error(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> String {
    match run(function, arguments, host) {
        Ok(_) => panic!("{function} did not fail"),
        Err(error) => error.0,
    }
}

/// The values of a column as texts, `NULL` for NULL.
fn column(output: &Output, name: &str) -> Vec<String> {
    let values = |batch: RecordBatch| {
        let column = batch
            .column_by_name(name)
            .unwrap_or_else(|| panic!("a column {name}"))
            .clone();
        let value = move |row| {
            if column.is_null(row) {
                "NULL".to_owned()
            } else {
                match column.data_type() {
                    DataType::Timestamp(_, _) => column
                        .as_primitive::<TimestampMicrosecondType>()
                        .value_as_datetime(row)
                        .unwrap()
                        .to_string(),
                    DataType::Date32 => column
                        .as_primitive::<Date32Type>()
                        .value_as_date(row)
                        .unwrap()
                        .to_string(),
                    _ => column.as_string::<i32>().value(row).to_owned(),
                }
            }
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// Runs a function whose requests go to the URL and are answered with the file, and compares some columns.
fn reads(function: &str, arguments: impl Into<Vec<Argument>>, url: &str, answer: &str, columns: &[(&str, &[&str])]) {
    let source = Source::new(|_, _| respond(200, file(answer)));
    let output = run(function, arguments, &source).unwrap();
    for request in source.requests.borrow().iter() {
        assert!(
            request.method == "GET" && request.url.starts_with(url),
            "{}",
            request.url
        );
    }
    for (name, values) in columns {
        assert_eq!(column(&output, name), *values, "{name}");
    }
}

#[test]
fn reads_elexon_interconnector_flows() {
    reads(
        "elexon_interconnector_flows",
        [text("2026-12-01"), text("2026-12-02")],
        "https://data.elexon.co.uk/bmrs/api/v1/generation/outturn/interconnectors",
        "elexon_interconnector_flows.json",
        &[
            ("interconnectorName", &["Eleclink (INTELEC)", "Ireland(East-West)"]),
            ("startTime", &["2026-12-02 23:30:00", "2026-12-02 23:30:00"]),
            ("settlementDate", &["2026-12-02", "2026-12-02"]),
        ],
    );
}

#[test]
fn reads_elexon_generation_by_fuel() {
    reads(
        "elexon_generation_by_fuel",
        [text("2026-12-01"), text("2026-12-01")],
        "https://data.elexon.co.uk/bmrs/api/v1/datasets/FUELHH",
        "elexon_generation_by_fuel.json",
        &[
            ("fuelType", &["BIOMASS", "CCGT"]),
            ("startTime", &["2026-12-01 23:30:00", "2026-12-01 23:30:00"]),
            ("settlementDate", &["2026-12-01", "2026-12-01"]),
        ],
    );
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|_, count| match count {
        0 | 1 => respond(503, "busy"),
        _ => respond(200, file("elexon_interconnector_flows.json")),
    });
    run(
        "elexon_interconnector_flows",
        [text("2026-12-01"), text("2026-12-02")],
        &source,
    )
    .unwrap();
    let source = Source::new(|_, _| respond(503, "busy"));
    let message = error(
        "elexon_interconnector_flows",
        [text("2026-12-01"), text("2026-12-02")],
        &source,
    );
    assert!(message.contains("HTTP 503") && message.contains("busy"), "{message}");
    assert_eq!(source.requests.borrow().len(), 3);
    let source = Source::new(|_, _| respond(404, "gone"));
    assert!(
        error(
            "elexon_interconnector_flows",
            [text("2026-12-01"), text("2026-12-02")],
            &source
        )
        .contains("HTTP 404")
    );
    assert_eq!(source.requests.borrow().len(), 1);
}

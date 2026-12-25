# elexon

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The half-hourly electricity generation by fuel and the interconnector flows of Great Britain, from Elexon.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`elexon_interconnector_flows`](#elexon_interconnector_flows) | GB electricity interconnector flows |
| [`elexon_generation_by_fuel`](#elexon_generation_by_fuel) | GB half-hourly generation by fuel type |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://data.elexon.co.uk`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### elexon_interconnector_flows

`elexon_interconnector_flows(start_date, end_date)`: GB electricity interconnector flows.

```sql
SELECT * FROM elexon_interconnector_flows('2026-12-01', '2026-12-02') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `start_date` | varchar | required | first settlement date, e.g. 2026-12-01 |
| `end_date` | varchar | required | last settlement date; at most 7 days in all |

| Column | Type | |
| --- | --- | --- |
| `interconnectorName` | varchar | Interconnector, with its BMRS code, e.g. Eleclink (INTELEC). |
| `generation` | double | Average flow over the settlement period, MW: positive into Great Britain (import), negative out (export). |
| `startTime` | varchar | Start of the settlement period, ISO 8601 UTC. |
| `settlementDate` | varchar | Settlement date, in UK local time. |
| `settlementPeriod` | bigint | Half-hour of the settlement date, from 1 (00:00 to 00:30 UK local time). |
| `publishTime` | varchar | When the value was published, ISO 8601 UTC. |

### elexon_generation_by_fuel

`elexon_generation_by_fuel(start_date, end_date)`: GB half-hourly generation by fuel type.

```sql
SELECT * FROM elexon_generation_by_fuel('2026-12-01', '2026-12-01') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `start_date` | varchar | required | first settlement date, e.g. 2026-12-01 |
| `end_date` | varchar | required | last settlement date; at most 7 days in all |

| Column | Type | |
| --- | --- | --- |
| `fuelType` | varchar | Fuel type, e.g. CCGT (combined-cycle gas), OCGT (open-cycle gas), NUCLEAR, WIND, NPSHYD (hydro, not pumped storage), PS (pumped storage); INT* codes are interconnectors. |
| `generation` | double | Average output over the settlement period, MW. |
| `startTime` | varchar | Start of the settlement period, ISO 8601 UTC. |
| `settlementDate` | varchar | Settlement date, in UK local time. |
| `settlementPeriod` | bigint | Half-hour of the settlement date, from 1 (00:00 to 00:30 UK local time). |
| `publishTime` | varchar | When the value was published, ISO 8601 UTC. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One request returns all records.
Records are parsed one by one.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:elexon` builds `bazel-bin/elexon.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The functions are from [duckdb-opendata](https://github.com/am2222/duckdb-opendata), which is under the
[MIT license](../LICENSE-duckdb-opendata). The data:

| Source | License | Attribution |
| --- | --- | --- |
| [elexon](https://bmrs.elexon.co.uk/) | BMRS Data Licence Terms (commercial use allowed, attribution required) | Contains BMRS data © Elexon Limited copyright and database right [year] |

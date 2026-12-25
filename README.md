<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>Elexon: British Electricity</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The half-hourly electricity generation by fuel and the
interconnector flows of Great Britain, from Elexon. [More](docs/elexon.md).

```sql
SELECT * FROM elexon_interconnector_flows('2026-12-01', '2026-12-02') LIMIT 10
```

```sh
bazel build //:elexon   # bazel-bin/elexon.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.

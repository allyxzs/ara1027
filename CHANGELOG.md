# Changelog

## 1.0.0 — 2026-12-17

- First release of ARA 1027 Soil Atlas (Atlas de Solo / Atlas de Suelo).
- Local pedological parcel map in Rust, stdlib only, zero external crates:
  parcels with soil type, texture, land use, area (ha), grid position,
  pH and moisture; filters by type/use/texture; statistics (area by type
  and by use, largest parcel, soil-type diversity, area-weighted pH and
  moisture) and a parcel card.
- Trilingual interface (English default, Português, Español) with a visible
  selector and saved preference; trilingual READMEs.
- CLI `demo`, `atlas`, `grafico`, `serve`, `--version`, `--lang en|pt|es`;
  JSON API on `127.0.0.1:10270` only. No cloud, no CDN, no telemetry.
- Illustrative demo data; it does not replace an official pedological survey.

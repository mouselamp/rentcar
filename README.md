# Rentcar

A small fleet-management application built with [Laravel for Rust](https://laravel.com/rust), Inertia, React and
TypeScript. It is a portfolio project: a first application in Rust, written to learn the framework and to measure how
it performs against an existing PHP implementation of the same tasks.

All data is fictional. The interface is in Indonesian; code and documentation are in English.

## Features

- Sign-in, password change and profile
- Dashboard with fleet figures and charts
- Banks: list, search, create, edit, soft delete
- Vehicles: list, search, create and edit with conditional validation, soft delete
- Vehicle status report with expiry warnings, exported to PDF and XLSX
- Light and dark themes, desktop and phone layouts

There are no roles: every signed-in user can view, edit and delete everything.

## Screenshots

| Light | Dark |
|---|---|
| ![Dashboard](docs/screenshots/dashboard.png) | ![Dashboard in the dark theme](docs/screenshots/dashboard-dark.png) |

| Banks | Vehicle status report |
|---|---|
| ![List of banks](docs/screenshots/banks.png) | ![Vehicle status report with expiry warnings](docs/screenshots/report.png) |

<details>
<summary>Sign-in, vehicle form and phone layout</summary>

![Sign-in page](docs/screenshots/login.png)

![Form for a new vehicle](docs/screenshots/vehicle-form.png)

<img src="docs/screenshots/dashboard-phone.png" alt="Dashboard on a phone" width="390">

</details>

## Stack

| Part | Version |
|---|---|
| Rust | 1.99 or newer (CI uses 1.100.1) |
| `laravel-rust` | 0.3.0, pinned |
| PostgreSQL | CI uses 18 |
| Node | 22.18+, 24.11+ or 26+ |
| Inertia / React / TypeScript | 3.8.0 / 19.3.0 / 5.9.3 |
| Gotenberg | 8, only for PDF export |

Laravel for Rust is in beta, so the version is pinned on purpose.

## Running locally

You need Rust, Node, and PostgreSQL. This starts a throwaway PostgreSQL on port 15432, which is what `.env.example`
and the test guard expect:

```bash
docker run -d --name rentcar-postgres -p 127.0.0.1:15432:5432 \
  -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=rentcar_dev postgres:18-alpine
```

Then:

```bash
cd app
cp .env.example .env
cargo run -- key:generate
npm ci
npm run build
cargo run -- migrate
cargo run -- db:seed
cargo run -- serve
```

Open <http://127.0.0.1:8000> and sign in as `admin` with the password `password`. The account is for local use only.

PDF export needs Gotenberg:

```bash
docker run -d --name rentcar-gotenberg -p 127.0.0.1:3000:3000 gotenberg/gotenberg:8
```

## Tests

```bash
docker exec rentcar-postgres createdb -U postgres rentcar_test
cd app
cargo test
npm test
```

The Rust tests rebuild their database, so `src/testing.rs` refuses to run unless `DATABASE_URL` points to PostgreSQL
at `127.0.0.1:15432`, user `postgres`, with a database named `rentcar_dev` or `rentcar_test`. They always use
`rentcar_test` and numbered copies of it.

A first `cargo test` links many test binaries at once. On a machine with about 8 GB of RAM it can run out of memory;
use `cargo test -j 4` there.

## Database

Tables: `core_user`, `banks`, `manufactures`, `variants`, `vehicle_types`, `insurances`, `insurance_types`,
`vehicles`, `bookings`. Besides primary keys and unique codes, there are indexes on every foreign key, on
`vehicles(plate)` and on `bookings(vehicle_id, booking_at)`.

## Benchmark

Rentcar was compared with a private PHP application doing the same tasks, on one laptop with synthetic data. Time in
a headless browser until the data is on screen, median milliseconds:

| Action | PHP | PHP with persistent connections | Rentcar |
|---|---|---|---|
| Open the bank list | 382 | 260 | 61 |
| Search banks | 103 | 38 | 20 |
| Open the vehicle list | 374 | 223 | 35 |
| Vehicle status report | 239 | 147 | 45 |
| Sign-in request | 283 | 225 | 235 |

Read these with care: the two applications differ in queries, front end and features (the PHP one checks access rights
on every page), and the test database made new connections unusually slow, which penalises plain PHP. The bank-list
row also includes PHP's first download of its table plugin. The figures compare two implementations, not two
languages.

[Method, full results and limits](docs/benchmark.md)

### Benchmark data

The deterministic seeder that produced the Rust side of the data is included. It only runs against an empty database
named `rentcar_bench`:

```bash
docker exec rentcar-postgres createdb -U postgres rentcar_bench
cd app
export DATABASE_URL=postgres://postgres:postgres@127.0.0.1:15432/rentcar_bench
cargo run --release -- migrate
cargo run --release -- db:seed benchmark
RENTCAR_REFERENCE_DATE=2026-12-01 cargo run --release -- serve
```

## Licenses

- This project: [MIT](LICENSE)
- Application skeleton from Laravel: [MIT](app/LICENSE.md)
- Inter typeface: [SIL Open Font License 1.1](app/resources/fonts/OFL.txt)
- Lucide icons: [ISC](THIRD-PARTY-NOTICES.md)

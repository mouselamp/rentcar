# Benchmark: an existing PHP application compared with Rentcar

Rentcar covers a few of the same tasks as a private Laravel application. This page reports how the two
implementations performed on those tasks, measured on 22 and 23 December 2026.

It compares **two implementations**, not two languages. Queries, front ends and features differ (see
[What differs](#what-differs-between-the-two-applications)). Do not read it as "Rust is faster than PHP by N%".

## Targets

| Name | Test settings |
|---|---|
| PHP | A private copy of the other application: Laravel 13, PHP 8.5, nginx + PHP-FPM (`ondemand`, 3 workers), a new database connection on every request |
| PHP persistent | The same copy with persistent database connections and 3 static workers |
| Rust | Rentcar: `laravel-rust` 0.3.0, release build behind nginx, one process, database pool of up to 10 connections |

Each target was limited to 2 CPUs and 1 GiB (application 1.75 CPU / 896 MiB, nginx 0.25 CPU / 128 MiB). Only one
target received load at a time. PHP ran with OPcache on, debug mode off and no Xdebug; Laravel's configuration and
route caches were not used.

## Environment and data

- Intel Core i7-12700H, 7.8 GiB RAM visible to WSL2, Docker 29.6.1.
- PostgreSQL 15.0 running on the Windows host, reached from the containers through a relay. Opening a new connection
  and running the first `SELECT 1` took 59.7 ms (p50), against 1.99 ms on an open connection. This is far slower than
  one would expect from a typical Linux deployment, and it is a large part of the PHP results.
- Synthetic data: 10,000 vehicles, 200,000 bookings, 500 banks. All PHP targets held the same rows and IDs as Rust.
- Before measuring, 8 business checks were run against both PHP targets and compared with Rentcar; all 16 passed, with
  one accepted display difference (PHP shows an empty odometer as 0).
- The PHP copy was adapted for the test: soft-deleted vehicles are hidden, the report date is pinned and a filter
  defect is fixed. Only an account with a single role was measured.

## What a user sees

Time until the correct data is on screen, in headless Chrome, 30 repetitions per action. Milliseconds, median / p95.

| Action | PHP | PHP persistent | Rust |
|---|---|---|---|
| Open the bank list | 382 / 439 | 260 / 281 | 61 / 76 |
| Search banks | 103 / 123 | 38 / 50 | 20 / 29 |
| Open the vehicle list | 374 / 447 | 223 / 251 | 35 / 52 |
| Vehicle status report | 239 / 258 | 147 / 169 | 45 / 59 |
| Sign-in request only (POST) | 283 / 327 | 225 / 263 | 235 / 258 |
| Sign in until the dashboard is shown | 1,773 / 1,869 | 1,571 / 1,672 | 956 / 1,015 |

- On lists and reports, Rentcar took 81–91% less time than PHP, and 47–84% less than PHP persistent.
- Persistent connections with permanently running workers closed 38–79% of the gap on lists and reports (25% on the
  sign-in-to-dashboard row).
- Opening the bank list is the first list page of each run. PHP downloads its table plugin there (49 requests, about
  2.3 MB in total), while Rentcar had already loaded its bundle at sign-in (14 requests, 18 KB).
- The sign-in request is about the same on all three. Password hashing dominates it (bcrypt, cost 12 on both sides).
- **The two dashboards are not comparable.** They compute different things, so the last row mostly reflects that.
- Search time starts when the request is sent; the typing delay (400 ms and 300 ms) is a UI choice and is excluded.

## What the server sees

HTTP load with real sessions and CSRF tokens at concurrency 10, median of three runs: 135 trials over all
concurrency levels, none of the 932,871 requests failed. 531,013 of them were database-free health checks used as a
baseline (not shown below), and 2,208 were full sign-ins.

| Scenario | Requests/s: PHP / persistent / Rust | p95 ms | CPU-seconds per 1,000 requests |
|---|---|---|---|
| Bank list data | 26 / 90 / 698 | 438 / 141 / 43 | 22 / 17 / 1.4 |
| Vehicle list data | 22 / 74 / 543 | 663 / 169 / 30 | 17 / 15 / 1.9 |
| Vehicle status report | 16 / 33 / 479 | 727 / 386 / 27 | 37 / 34 / 2.5 |
| Sign in | 1.8 / 2.1 / 4.7 | 2,270 / 1,801 / 1,597 | 345 / 386 / 375 |

- CPU covers the application and nginx containers only. **PostgreSQL CPU was not measured.**
- For sign-in, one "request" is a full sign-in (page, POST, dashboard), and p95 covers the POST only. Requests per
  second therefore include the dashboard, which is not comparable.
- **Sign-in at concurrency 50 went against Rentcar:** the median POST took 5.3 s, against 4.4 s for PHP and 3.7 s for
  PHP persistent, with about 20% more CPU per sign-in than PHP, although Rentcar completed 2.7 times as many sign-ins
  per second.
- For the two lists, only the data request was measured. On the PHP side the surrounding HTML page is a separate
  request that is not included.
- Requests per second compare configurations, not code: PHP had 3 workers, Rentcar could use 10 database connections.
  Rentcar was probably held back too: on lists and reports its nginx ran at or near its 0.25 CPU limit at
  concurrency 10 and 50.

## Where the difference comes from

A query profile of the server at concurrency 1 (20 repetitions) splits the gap between PHP and Rust for lists and
reports. These are estimates of proportion, not performance figures.

| Part of the server-side gap | Share | Can PHP fix it without a rewrite? |
|---|---|---|
| New database connection on each request, and its side effects | 48–65% | Yes: persistent connections |
| Access-control and menu checks on every page (Rentcar has none) | 6–16% | Partly |
| Different queries and schema use | 14–23% | Partly |
| Remaining application time outside the database | 6–13% | Partly |

The profiler starts after the PHP framework has booted. Counting an estimated boot time, application time outside the
database is at most 18–34 ms per action: 11–17% of the server gap, or 29–41% if the connection cost is left out.

On the two list pages, more than half of the difference that remains in the browser with persistent connections lies
outside the profiled server time, most likely in the front end. This is an inference from two separate measurements.

## What differs between the two applications

| Topic | PHP application | Rentcar |
|---|---|---|
| Pages | Server-rendered pages with menus; lists load through a jQuery table plugin | Inertia + React |
| Access control | Role and menu checks on every page | Sign-in only |
| Bank search | Name | Code and name |
| Vehicle list | All vehicle columns plus owner names | 8 columns |
| Report | Relations loaded separately by the ORM | Joins |
| Sessions | Files | Cookies |

The access and menu checks make the Rust figures optimistic. If Rentcar spent the same database time on them, the
reduction in browser time would be 68–82% on lists and reports instead of 81–91%.

## Limits

- One laptop, WSL2, load generator and targets on the same machine. No network between browser and server.
- The browser driver intercepted every request to block outside traffic. This costs the PHP pages more, because they
  make more requests; the size of the effect is unknown.
- The clock used for timing runs about 3% slow under WSL, equally for all targets.
- Five consecutive trials in the first round were slower on all three targets at once. The cause is uncertain; the
  three-run medians are not affected.

## Reproducing

You can run Rentcar, its tests and its deterministic benchmark seeder from this repository (see the
[README](../README.md#benchmark-data)). The full comparison cannot be reproduced without access to the private
application, so its source, load scripts and raw results are not published.

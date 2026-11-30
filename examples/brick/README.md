# Brick example

sql-composer's brick example, as PHP pages on whp. A catalogue of building-brick sets is asked
three questions, each one of sql-composer's brick templates: what parts are in a set, which parts
best match a search, and which sets from a year on lie in a list of themes. `Brick\Catalogue`
asks them in plain PHP, through PDO and `Whp\Sqlc\prepare()`, and gives each row as an object of
its own class, `Brick\SetPart`, `Brick\Part` or `Brick\Set`, filled by `PDO::FETCH_CLASS`.

`whp-brick` is the host: the `whp` command with whp-pdo compiled in, its PostgreSQL driver and
`Whp\Sqlc\prepare()` among it. As it starts, it composes every template of sql-composer's brick
example, for every count of values each list takes, and keeps them; no request reads a template.
The templates are read where sql-composer keeps them, `examples/brick/sqlc` in a checkout of
sql-composer beside this one, or in the directory `BRICK_SQLC_DIR` names.

## The database

The pages read the database `sqlc_brick` on PostgreSQL at `127.0.0.1:28818`, as the user `kenny`,
built as sql-composer's brick example builds it, and search the schema `lego`, then the schema
that holds the extensions, `extensions`. They only read it.

## The pages

```sh
cargo run --release -p whp-brick -- run examples/brick/pages/set_parts.php
```

Each page in `pages/` writes its rows one line a row, a tab between values: first the word
`class` and the names of the row's properties, then each row's class and its values, in the order
of the statement's columns. `throws.php` writes what the catalogue throws instead.

The same pages run on PHP's own binary with PDO's PostgreSQL driver: there `Whp\Sqlc\prepare()`
is the plain PHP of whp's twin, `php/sqlc.php` at the root of this repository, which
`php/sqlc.php` here points at the composed statements committed beside it.

## The composed statements

`composed/` holds every brick template composed for PostgreSQL with one value for each list,
with its `manifest.json`; `counts/` holds the list of themes composed for the other counts the
pages use. From the root of this repository, with sql-composer checked out beside it:

```sh
cargo sqlc compose --source ../sql-composer/examples/brick/sqlc --target examples/brick/composed --skip-prepare
cargo run --release -p whp-brick --bin brick-compose -- examples/brick/counts sets/select_sets_by_themes.sqlc theme_ids 2 20
```

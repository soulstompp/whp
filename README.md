# whp

whp, the warren home page, runs PHP 8 templates as requests, in Rust, on the tokio stack.

It does what PHP has always done best. A request comes in, a page runs from top to bottom, the
page goes out, and everything the request made is thrown away. Every page whp runs gives PHP's own
bytes. A page that uses something whp does not run yet is refused, with what whp met and the line
it met it on; whp never runs a page differently.

What changes is for Rust developers. A request in whp is an iterator over its waits: it runs until
it must sleep, load a page, or wait on a plugin such as a database, hands that wait back, and goes
on when it is resumed. whp does no I/O of its own, so the timer, the loader, the store and the
runtime are whichever Rust libraries suit you. The `whp` command is one such host, on the tokio
stack, where a request that waits gives its thread to other requests. Heavy work moves into
plugins, plain Rust crates compiled in beside whp, and the page stays a template.

## Install

```sh
cargo install whp-tokio
```

This installs the `whp` command. It needs Rust 1.88 or newer on a Unix system (it is built and
tested on Linux), and nothing else: no PHP, no web server, no configuration. `cargo uninstall
whp-tokio` takes it out again. From a checkout of this repository, `cargo install --path
whp-tokio` does the same.

## A first page

Put this in `hello.php`:

```php
<?php $name = 'world'; ?>
<p>Hello, <?= htmlspecialchars($name) ?>!</p>
```

Run it as one request:

```console
$ whp run hello.php
<p>Hello, world!</p>
```

Or serve the directory it is in, and ask for it over HTTP:

```console
$ whp serve .
whp: serving /home/you/site at http://127.0.0.1:8080
$ curl http://127.0.0.1:8080/hello.php
<p>Hello, world!</p>
```

A page that needs something whp does not run yet is refused. This one asks for today's date, and
whp does not have PHP's date functions yet:

```php
<?php $today = date('Y-m-d'); ?>
<p>Printed on <?= $today ?>.</p>
```

```console
$ whp run today.php
whp refuses a call to date(), which whp does not have, at /home/you/site/today.php:1
$ echo $?
3
```

The refusal goes to stderr. Whatever the page printed before it is what PHP printed too: whp
stops where its page would have differed from PHP's.

## What a page can use

whp runs the PHP language of the latest PHP 8, and the functions PHP builds into every binary
family by family:

- HTML outside the tags, and `<?php`, `<?=` and `<?`.
- `null`, booleans, integers, floats, strings and arrays. A float prints as PHP prints it, in
  `echo` and in `var_dump` alike. Strings have their escapes and interpolation, heredocs and
  nowdocs; arrays are ordered maps, copied on assignment.
- The operators: arithmetic, comparison by PHP 8's rules for numeric strings, logic, bitwise
  operators, casts, `instanceof`, the null coalescing and nullsafe operators, and the pipe
  operator `|>`.
- `if`, `switch`, `match`, the loops with `break` and `continue`, the alternative syntax, and
  `declare(strict_types=1)`.
- Functions with type declarations, default values, references, variadics, named arguments and
  argument unpacking; closures, arrow functions, first-class callables and generators; `static`
  and `global` variables, and references wherever PHP takes them.
- Classes and objects: properties, methods, constants and static members, constructor property
  promotion, inheritance, abstract classes, interfaces, traits, enumerations, readonly
  properties and classes, the magic methods, `clone`, and destructors that run when PHP runs
  them. Exceptions with `try`, `catch` and `finally`; an uncaught one prints PHP's message.
- Namespaces and `use`, and `include`, `require` and their `_once` forms.
- The superglobals PHP fills (`$_GET`, `$_POST`, `$_COOKIE`, `$_SERVER` and the rest) and `$argv`
  and `$argc`, from the command line and from `whp serve`; PHP's built-in constants.
- Settings from a `php.ini`, from `-d`, and from `ini_set()`, read as PHP reads them.
- Warnings, notices and deprecations, printed as PHP prints them, with `error_reporting`,
  `display_errors`, `@`, `set_error_handler()` and `trigger_error()`.
- The base's functions for searching, comparing and replacing in strings, for arrays (sorting
  and the callbacks among them), maths, random numbers and PHP's random engines, hashing, JSON,
  password hashing, regular expressions (`preg_*`), printing values (`printf`, `var_dump`,
  `print_r`, `var_export`), and handling errors.

Refused today, each by name: the rest of the base, such as the other string functions (`ucwords`,
`bin2hex`, the URL and HTML-entity functions), dates and times, output buffering, headers and
cookies, files and streams, `serialize()`, SPL's classes, Reflection, fibers and weak references; `goto`, attributes, anonymous classes and
property hooks; and every extension outside PHP's core, such as `mbstring` or `session`, which a
plugin may supply. So is a warning or a setting whp does not give as PHP does yet. A refusal
names the construct it met, and never runs a page wrongly.

## One request, from start to end

- **A page is compiled once.** The first request that asks for a page reads and compiles it, and
  whp keeps it for as long as the process runs. Every later request runs the kept page and reads
  nothing from the disk, so a page whose file changes is read again only when whp starts again.
- **A request gives its thread back while it waits.** At `sleep()`, at `usleep()`, at an include
  of a page not yet kept, and at a plugin's call that waits, such as a database query, the
  request stops and hands its thread back to the tokio stack, which runs other requests
  meanwhile. The page so far goes out at each wait.
- **Nothing a request made outlives it.** What a request makes is let go all at once when its
  page has gone out, and what a call makes, when the call returns, so requests share nothing but
  the kept pages and what a plugin keeps on purpose, such as a pool of database connections. A
  string built with `.=` grows in place, and stays near its own length.
- **whp stops where PHP's memory would.** whp counts what PHP would hold, and a page whose count
  passes its `memory_limit` is refused, while the other requests go on being served. A page that
  runs past `max_execution_time` stops with PHP's own fatal error.

## Serving

`whp serve <dir> [--addr 127.0.0.1:8080]` serves the pages under `<dir>` over HTTP/1.1, each HTTP
request one request.

- A path finds its page as PHP's own server finds it: a `.php` file under `<dir>`, with the rest of
  the path its `PATH_INFO`, or a directory's `index.php`; a `..` never takes it above `<dir>`.
  Anything else gets 404 with an empty body: other files, and a missing page.
- The request line, the headers, the query string and the form in the body fill the
  superglobals, as PHP's server fills them.
- The page goes out as it is written, a part at every wait, as `text/html; charset=UTF-8` unless
  the settings say otherwise. A page refused partway breaks its response, so a client never takes
  the page so far for the whole page.
- Includes are found as PHP finds them, from `<dir>`.

## A request is an iterator over its waits

In PHP a request runs to its end inside the engine, which blocks at every `sleep()` and at every
page it loads. In whp you hold the request. The `whp` crate, the library under the command,
compiles pages and runs requests, and does no I/O of its own:

- a `Store` keeps the compiled pages: in a map, on a disk, behind a cache, wherever you keep
  them;
- `Request::resume` runs the request until it ends or must wait, writing its page to any
  `std::io::Write`, and gives back a `Step`: `Done`, or `Wait` with what it waits on;
- for a `Wait::Sleep`, you sleep, with any timer; for a `Wait::Page`, you load the page, with any
  loader, hand it over with `Request::loaded`, and resume; a page that cannot be loaded is refused
  at the include that asked for it, by `Request::failed`; for a `Wait::Later`, a plugin's future,
  you run it on any runtime and hand its answer over with `Request::answered`; for a
  `Wait::Append`, a line for a log file, you append it and say how that went;
- `Step::Done` carries an `Outcome`: the bytes of the page, of its blocks at their peak and at its
  end, its calls, and the status PHP's process would end with; a page whp will not run gives a
  `Refusal`, with what whp met, the page and the line;
- the request owns everything it made, so it moves between threads whole while it waits.

So any part of the host can be replaced with a better Rust library, and the page still gives
PHP's bytes. A host that does the waits in the simplest way:

```rust
use whp::{Page, Refusal, Request, Step, Store, Wait, compile_page};

/// A store holding one page, kept from the start.
struct One(&'static Page);

impl Store for One {
    fn kept(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Option<&'static Page> {
        Some(self.0)
    }
    fn load(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Result<&'static Page, Refusal> {
        Ok(self.0)
    }
}

let source = b"<p><?= 'Hello, ' . 'world' ?></p>\n";
let page: &'static Page = Box::leak(Box::new(compile_page(b"/hello.php", source).unwrap()));
let store = One(page);
let mut out = Vec::new();
let mut request = Request::new(&store, page);
loop {
    match request.resume(&mut out).unwrap() {
        Step::Done(_) => break,
        Step::Wait(Wait::Sleep(time)) => std::thread::sleep(time),
        Step::Wait(Wait::Page { path, from_dir, cwd, include_path }) => {
            let loaded = store.load_on(&path, &from_dir, &cwd, &include_path);
            let loaded = loaded.map_err(|r| request.failed(r));
            request.loaded(loaded.unwrap());
        }
        // A plugin's wait: a host with a runtime polls it and hands back its answer.
        Step::Wait(Wait::Later(later)) => panic!("{} waits on a runtime", later.function()),
        // A line for a log file: a host appends it and says how that went.
        Step::Wait(Wait::Append { .. }) => request.appended(Ok(())),
    }
}
assert_eq!(out, b"<p>Hello, world</p>\n");
```

`whp::run` drives one request to its end on the calling thread. The `whp-tokio` crate is the host
on the tokio stack, and the source of the `whp` command: each wait is an await there, so a
request that waits gives its thread to other requests.

## Iterators and plugins in Rust

- **Iterators, with no new syntax.** whp adds functions in its own `Whp\` namespace, never new
  keywords or globals, so every page the latest PHP 8 runs still runs unchanged. Each one, `map`,
  `filter` and `take`, takes its options and gives back a callable for PHP 8.5's pipe operator,
  and that callable walks any iterable lazily, as a generator:
  `$orders |> filter(fn($o) => $o->paid) |> map(fn($o) => $o->total) |> take(10)`.
- **In Rust under whp, in plain PHP elsewhere.** In whp these functions run in Rust. The same
  functions are in `php/` in plain PHP, under MIT OR Apache-2.0, so a page that requires
  `php/whp.php` runs on stock PHP too, only slower, and is never locked to whp. Under whp the
  require reads nothing more.
- **One `use` brings them in.** `use function Whp\{array_map, array_filter, map, filter, take};`
  puts them in place of the old functions for that one file. Where one takes an old name, it gives
  the old answer wherever the old one gave one (an array in, the same array out), and is lazy only
  where the old one refused, such as a generator in.
- **Plugins are Rust crates, compiled in.** A plugin declares an extension through `whp::plugin`:
  its functions, its classes, its constants and its settings, which a page uses as it uses PHP's
  own. A host lists the plugin as a Cargo dependency and passes it to `whp_tokio::main` in a
  binary of a few lines, so the heavy work moves into Rust with no C between them and nothing
  loaded at run time. The Classpath exception lets a plugin under any licence be compiled into
  whp.
- **PDO, as a plugin.** `whp-pdo` is PHP's PDO on sqlx, for SQLite and PostgreSQL, one Cargo
  feature a driver: a page written for PHP's PDO runs on whp unchanged, and each query is a wait,
  so its thread serves other requests meanwhile. Under the feature `sqlc`, `Whp\Sqlc\prepare()`
  gives a statement composed from sql-composer's templates, with its plain-PHP twin in `php/`.
  `cargo install whp-pdo --features pgsql` installs `whp-pdo-host`, the `whp` command with PDO
  compiled in, and `examples/brick` is sql-composer's brick example written as PHP pages over PDO
  and `Whp\Sqlc\prepare()`.

## Reference

### The command

| Command | What it does |
|---|---|
| `whp run <page.php> [<arg>...]` | runs the page as one request and writes it to stdout; the arguments after the page are the page's own, in `$argv` |
| `whp serve <dir> [--addr <addr>]` | serves `<dir>`'s pages over HTTP/1.1, at `127.0.0.1:8080` unless `--addr` says otherwise |
| `whp run -m` | prints the extensions whp has, the plugins compiled in among them, as `php -m` does |

Both `run` and `serve` take PHP's settings as PHP's command line takes them, before the page or
the directory: `-c <file or directory>`, `-n` and `-d name[=value]`, with `PHPRC` and
`PHP_INI_SCAN_DIR` read as PHP reads them. whp has no `php.ini` of its own. A setting whp does not
read as PHP does, or does not honour yet away from PHP's default, is refused by name before
anything runs.

`whp run` exits with the page's status when the page went out whole (0, or what its `exit`
gave), 3 when whp refused it, and 2 when it could not start: a wrong argument, or a directory it
cannot serve.

### Features

- **`round`** (whp-tokio) counts what each request does. `whp run` gains `--repeat N` (N
  requests, one after another), `--concurrent N` (then N at once, each giving the same page) and
  `--workers W` (the stack's worker threads); `whp serve` gains `--workers W`; and both take
  `--round <file.jsonl>`, one JSON line a request: how often the stack polled it and how often it
  resumed on another thread, its waits, the files it read, the bytes of its blocks at the peak and
  at its end, the process's block bytes and resident memory once it had gone, its calls, and its
  page's bytes.
- **`count`**, a feature of the `whp` library that `round` turns on, keeps the bytes every block
  of the process holds, read by `whp::live_block_bytes()`: 0 once every request has ended.
- **`sqlite`** (on by default), **`pgsql`** and **`sqlc`** (whp-pdo): the SQLite and PostgreSQL
  drivers, and `Whp\Sqlc\prepare()`.

### Tests

`cargo test` runs corpora of pages, each page beside the output PHP 8.5.13 gave for it, in the
official `php:8.5-cli` image (its digest is in `tests/pages/ORACLE`):

- `tests/pages`: every page gives PHP's bytes;
- `tests/refuse`: pages at the edges of what whp runs, each giving PHP's bytes, or refused at the
  line it marks with `// refused here`;
- `tests/warnings` and `tests/settings`: PHP's warnings, notices and deprecations, and its
  settings from files and flags;
- `tests/strings`, `tests/math`, `tests/random`, `tests/hash`, `tests/json`, `tests/password`,
  `tests/pcre` and `tests/text`: the base's functions, family by family, each against PHP's own
  answers;
- `tests/plugin`: a test plugin, each of its pages held to a plain-PHP twin on PHP's binary;
- `whp-pdo/pages`: PDO on SQLite; `whp-pdo/pages-pgsql` runs against a PostgreSQL server only
  when asked for with `--ignored`.

`tests/whp` holds the `Whp\` functions' pages, which give on whp the bytes their plain-PHP twin
gives on PHP's own binary.

### Compatibility

whp follows the latest PHP 8, now 8.5.13. With no `php.ini` it runs under PHP's built-in defaults:
among them `short_open_tag` on, so `<?` opens PHP, and `default_charset` UTF-8.

### No unsafe code

Every crate of whp's own forbids unsafe code, under every feature, and the compiler holds it.
Plugins and dependencies are their own.

## License

GPL-3.0-or-later with the Classpath exception (`LICENSE`, `LICENSE-EXCEPTION`); the plain-PHP
twin in `php/` is MIT OR Apache-2.0. Copyright © 2026 Kenneth Allen Flegal and DappleAI.

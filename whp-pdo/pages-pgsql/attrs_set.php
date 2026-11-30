<?php
// Which attributes setAttribute takes on a PostgreSQL connection, in the constructor's options and
// after, what getAttribute then reads, and the statement's own attributes.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
function ok($label, $r) { echo str_pad($label, 52), var_export($r, true), "\n"; }
function bad($label, Throwable $t) { echo str_pad($label, 52), get_class($t), ': ', $t->getMessage(), "\n"; }
$sets = [
    ['ATTR_AUTOCOMMIT', false], ['ATTR_AUTOCOMMIT', true], ['ATTR_PREFETCH', 10], ['ATTR_TIMEOUT', 5], ['ATTR_ERRMODE', PDO::ERRMODE_EXCEPTION],
    ['ATTR_SERVER_VERSION', '1'], ['ATTR_CLIENT_VERSION', '1'], ['ATTR_SERVER_INFO', 'x'], ['ATTR_CONNECTION_STATUS', 'x'],
    ['ATTR_CASE', PDO::CASE_LOWER], ['ATTR_CASE', PDO::CASE_NATURAL], ['ATTR_CURSOR_NAME', 'c'], ['ATTR_CURSOR', PDO::CURSOR_SCROLL],
    ['ATTR_ORACLE_NULLS', PDO::NULL_NATURAL], ['ATTR_PERSISTENT', true], ['ATTR_PERSISTENT', false],
    ['ATTR_FETCH_TABLE_NAMES', true], ['ATTR_FETCH_CATALOG_NAMES', true], ['ATTR_DRIVER_NAME', 'x'], ['ATTR_STRINGIFY_FETCHES', false],
    ['ATTR_MAX_COLUMN_LEN', 10], ['ATTR_EMULATE_PREPARES', true], ['ATTR_EMULATE_PREPARES', false], ['ATTR_EMULATE_PREPARES', 'yes'],
    ['ATTR_DEFAULT_FETCH_MODE', PDO::FETCH_BOTH], ['ATTR_DEFAULT_STR_PARAM', PDO::PARAM_STR_NATL], ['ATTR_DEFAULT_STR_PARAM', PDO::PARAM_STR_CHAR],
];
foreach ($sets as [$n, $v]) {
    $label = "set $n " . var_export($v, true);
    try { ok($label, $p->setAttribute(constant("PDO::$n"), $v)); } catch (Throwable $t) { bad($label, $t); }
}
try { ok('set Pdo\Pgsql::ATTR_DISABLE_PREPARES true', $p->setAttribute(Pdo\Pgsql::ATTR_DISABLE_PREPARES, true)); } catch (Throwable $t) { bad('set', $t); }
try { ok('get it', $p->getAttribute(Pdo\Pgsql::ATTR_DISABLE_PREPARES)); } catch (Throwable $t) { bad('get it', $t); }
try { ok('set Pdo\Pgsql::ATTR_DISABLE_PREPARES 0', $p->setAttribute(Pdo\Pgsql::ATTR_DISABLE_PREPARES, 0)); } catch (Throwable $t) { bad('set', $t); }
try { ok('get it', $p->getAttribute(Pdo\Pgsql::ATTR_DISABLE_PREPARES)); } catch (Throwable $t) { bad('get it', $t); }
try { ok('set Pdo\Pgsql::ATTR_RESULT_MEMORY_SIZE 1024', $p->setAttribute(Pdo\Pgsql::ATTR_RESULT_MEMORY_SIZE, 1024)); } catch (Throwable $t) { bad('set', $t); }
try { ok('get it', $p->getAttribute(Pdo\Pgsql::ATTR_RESULT_MEMORY_SIZE)); } catch (Throwable $t) { bad('get it', $t); }
try { ok('get ATTR_EMULATE_PREPARES', $p->getAttribute(PDO::ATTR_EMULATE_PREPARES)); } catch (Throwable $t) { bad('get', $t); }
try { ok('get ATTR_DEFAULT_STR_PARAM', $p->getAttribute(PDO::ATTR_DEFAULT_STR_PARAM)); } catch (Throwable $t) { bad('get ATTR_DEFAULT_STR_PARAM', $t); }
try { ok('set 1000000', $p->setAttribute(1000000, 1)); } catch (Throwable $t) { bad('set 1000000', $t); }
try { ok('get ATTR_CASE after', $p->getAttribute(PDO::ATTR_CASE)); } catch (Throwable $t) { bad('get', $t); }
echo "-- in the constructor's options\n";
foreach ([[PDO::ATTR_AUTOCOMMIT, false], [PDO::ATTR_TIMEOUT, 3], [PDO::ATTR_PREFETCH, 0], [PDO::ATTR_EMULATE_PREPARES, true],
          [Pdo\Pgsql::ATTR_DISABLE_PREPARES, true], [PDO::ATTR_STRINGIFY_FETCHES, true], [PDO::ATTR_CASE, PDO::CASE_UPPER],
          [PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_NUM], [PDO::ATTR_CURSOR, PDO::CURSOR_SCROLL],
          [PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT], [PDO::ATTR_PERSISTENT, false]] as [$a, $v]) {
    $label = "option $a => " . var_export($v, true);
    try {
        $q = new PDO($dsn, null, null, [$a => $v]);
        try { $got = $q->getAttribute($a); } catch (PDOException $e) { $got = $e->getMessage(); }
        ok($label, $got);
    } catch (Throwable $t) { bad($label, $t); }
}
echo "-- a statement's attributes\n";
$s = $p->prepare('select 1');
foreach (['ATTR_CURSOR_NAME', 'ATTR_CURSOR', 'ATTR_EMULATE_PREPARES', 'ATTR_PREFETCH', 'ATTR_FETCH_TABLE_NAMES'] as $n) {
    try { ok("statement get $n", $s->getAttribute(constant("PDO::$n"))); } catch (Throwable $t) { bad("statement get $n", $t); }
    try { ok("statement set $n", $s->setAttribute(constant("PDO::$n"), 1)); } catch (Throwable $t) { bad("statement set $n", $t); }
}
try { ok('statement get Pdo\Pgsql::ATTR_DISABLE_PREPARES', $s->getAttribute(Pdo\Pgsql::ATTR_DISABLE_PREPARES)); } catch (Throwable $t) { bad('statement get Pdo\Pgsql::ATTR_DISABLE_PREPARES', $t); }
try { ok('statement set Pdo\Pgsql::ATTR_DISABLE_PREPARES', $s->setAttribute(Pdo\Pgsql::ATTR_DISABLE_PREPARES, true)); } catch (Throwable $t) { bad('statement set Pdo\Pgsql::ATTR_DISABLE_PREPARES', $t); }
var_dump($s->errorCode(), $s->errorInfo());

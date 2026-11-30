<?php
// The attributes as setAttribute(), getAttribute() and the constructor's options take them:
// ATTR_TIMEOUT as SQLite's busy timeout, ATTR_ORACLE_NULLS and ATTR_CASE in every value (the
// case folded as the statement runs, the nulls as it fetches), Pdo\Sqlite's extended result
// codes, open flags and transaction modes, and every attribute of PDO's and Pdo\Sqlite's list.
$p = new PDO('sqlite::memory:');
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
function busy($p) { return $p->query('pragma busy_timeout')->fetchColumn(); }
d('busy by default', busy($p));
foreach ([5, 0, -1, '9', true, 3000000, 2 ** 40] as $v) {
    $p->setAttribute(PDO::ATTR_TIMEOUT, $v);
    d('timeout ' . var_export($v, true), busy($p));
}
foreach (['7.5', 2.5, null, 'x'] as $v) {
    try { $p->setAttribute(PDO::ATTR_TIMEOUT, $v); } catch (Throwable $t) { e('timeout ' . var_export($v, true), $t); }
}
try { $p->getAttribute(PDO::ATTR_TIMEOUT); } catch (Throwable $t) { e('get timeout', $t); }
d('timeout option', busy(new PDO('sqlite::memory:', null, null, [PDO::ATTR_TIMEOUT => 3])));
d('timeout option 0', busy(new PDO('sqlite::memory:', null, null, [PDO::ATTR_TIMEOUT => 0])));
$p->exec('pragma busy_timeout = 1234');
d('the pragma itself', busy($p));
foreach (['ORACLE_NULLS' => PDO::ATTR_ORACLE_NULLS, 'CASE' => PDO::ATTR_CASE] as $name => $a) {
    foreach ([0, 1, 2, 3, -1, '1', true, null, 'x', 1.0, []] as $v) {
        try { d("$name " . var_export($v, true), [$p->setAttribute($a, $v), $p->getAttribute($a)]); }
        catch (Throwable $t) { e("$name " . var_export($v, true), $t); }
    }
    $p->setAttribute($a, 0);
    try { new PDO('sqlite::memory:', null, null, [$a => 3]); } catch (Throwable $t) { e("$name option 3", $t); }
}
foreach ([0, 1, 2] as $n) {
    $p->setAttribute(PDO::ATTR_ORACLE_NULLS, $n);
    d("nulls $n", $p->query("select null as a, '' as b, x'' as c, ' ' as d, 0 as e, '0' as f")->fetch(PDO::FETCH_ASSOC));
    $p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
    d("nulls $n stringified", $p->query("select null, '', 1")->fetch(PDO::FETCH_NUM));
    $p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, false);
}
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_TO_STRING);
$s = $p->query("select null as a, '' as b");
$s->bindColumn(1, $a);
$s->bindColumn(2, $b, PDO::PARAM_INT);
$s->fetch(PDO::FETCH_BOUND);
d('nulls bound', [$a, $b]);
d('nulls fetchColumn', $p->query('select null')->fetchColumn());
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_NATURAL);
$s = $p->query('select null');
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_TO_STRING);
d('nulls as the fetch reads them', $s->fetchColumn());
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_NATURAL);
$s = $p->query('select 1 as Ab');
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_UPPER);
d('case as the query ran', $s->fetch(PDO::FETCH_ASSOC));
$s = $p->prepare('select 1 as Ab');
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_LOWER);
$s->execute();
d('case as execute ran', $s->fetch(PDO::FETCH_ASSOC));
d('case of letters not ASCII', $p->query('select 1 as "ÉtÉ", 2 as "A_b"')->fetch(PDO::FETCH_ASSOC));
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_UPPER);
d('case in getColumnMeta', $p->query('select 1 as ab')->getColumnMeta(0)['name']);
$s = $p->query('select 1 as ab');
d('bindColumn by the folded name', $s->bindColumn('AB', $y));
try { $s->bindColumn('ab', $x); } catch (Throwable $t) { e('bindColumn by the name written', $t); }
$s->fetch(PDO::FETCH_BOUND);
d('bound', $y);
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_NATURAL);
$s = $p->prepare('select 1 as a');
d('bindColumn by a name before it runs', $s->bindColumn('nope', $z));
$s->execute();
d('fetched', $s->fetch(PDO::FETCH_BOUND));
$p->exec('create table u (a unique, b not null, c check (c > 0))');
$p->exec('insert into u values (1, 1, 1)');
foreach ([0, 1, true, 5, -1] as $x) {
    d('extended ' . var_export($x, true), $p->setAttribute(Pdo\Sqlite::ATTR_EXTENDED_RESULT_CODES, $x));
    foreach (['insert into u values (1, 1, 1)', 'insert into u values (2, null, 1)', 'insert into u values (3, 1, -1)', 'selec'] as $q) {
        try { $p->exec($q); } catch (PDOException $t) { e($q, $t); var_dump($t->errorInfo); }
    }
}
$p->setAttribute(Pdo\Sqlite::ATTR_EXTENDED_RESULT_CODES, 0);
$q = new PDO('sqlite::memory:', null, null, [Pdo\Sqlite::ATTR_EXTENDED_RESULT_CODES => 1]);
$q->exec('create table u (a unique)');
$q->exec('insert into u values (1)');
try { $q->prepare('insert into u values (?)')->execute([1]); } catch (PDOException $t) { e('extended option, a statement', $t); }
$q = new PDO('sqlite::memory:', null, null, [Pdo\Sqlite::ATTR_OPEN_FLAGS => Pdo\Sqlite::OPEN_READONLY]);
d('read only', $q->query('select 1')->fetchColumn());
try { $q->exec('create table x (a)'); } catch (PDOException $t) { e('read only, a write', $t); }
$q = new PDO('sqlite::memory:', null, null, [Pdo\Sqlite::ATTR_OPEN_FLAGS => Pdo\Sqlite::OPEN_READWRITE | Pdo\Sqlite::OPEN_CREATE]);
d('read and write', $q->exec('create table x (a)'));
foreach ([0, 'x'] as $v) {
    try { new PDO('sqlite::memory:', null, null, [Pdo\Sqlite::ATTR_OPEN_FLAGS => $v]); } catch (PDOException $t) { e('open flags ' . var_export($v, true), $t); var_dump($t->getCode()); }
}
d('open flags set', $p->setAttribute(Pdo\Sqlite::ATTR_OPEN_FLAGS, 1));
d('transaction mode 3', $p->setAttribute(Pdo\Sqlite::ATTR_TRANSACTION_MODE, 3));
d('transaction mode 2', [$p->setAttribute(Pdo\Sqlite::ATTR_TRANSACTION_MODE, 2), $p->getAttribute(Pdo\Sqlite::ATTR_TRANSACTION_MODE)]);
d('transaction mode option', (new PDO('sqlite::memory:', null, null, [Pdo\Sqlite::ATTR_TRANSACTION_MODE => 1]))->getAttribute(Pdo\Sqlite::ATTR_TRANSACTION_MODE));
$p->setAttribute(Pdo\Sqlite::ATTR_TRANSACTION_MODE, 0);
d('unknown options', (new PDO('sqlite::memory:', null, null, [999 => 1, 'x' => 2, PDO::ATTR_EMULATE_PREPARES => 1, PDO::ATTR_AUTOCOMMIT => 0, PDO::ATTR_PREFETCH => 1, Pdo\Sqlite::ATTR_READONLY_STATEMENT => 1]))->getAttribute(PDO::ATTR_ERRMODE));
$names = ['AUTOCOMMIT', 'PREFETCH', 'TIMEOUT', 'SERVER_INFO', 'CONNECTION_STATUS', 'CURSOR_NAME', 'CURSOR', 'FETCH_TABLE_NAMES',
          'FETCH_CATALOG_NAMES', 'DRIVER_NAME', 'SERVER_VERSION', 'CLIENT_VERSION', 'MAX_COLUMN_LEN', 'EMULATE_PREPARES', 'DEFAULT_STR_PARAM'];
foreach ($names as $n) {
    $a = constant("PDO::ATTR_$n");
    foreach ([1, 0, 'x'] as $v) {
        try { echo "set $n ", var_export($v, true), ': ', var_export($p->setAttribute($a, $v), true), "\n"; } catch (Throwable $t) { e("set $n", $t); }
    }
}
foreach (['AUTOCOMMIT', 'PREFETCH', 'SERVER_INFO', 'CONNECTION_STATUS', 'CURSOR_NAME', 'CURSOR', 'FETCH_TABLE_NAMES', 'FETCH_CATALOG_NAMES', 'MAX_COLUMN_LEN', 'EMULATE_PREPARES', 'DEFAULT_STR_PARAM'] as $n) {
    try { $p->getAttribute(constant("PDO::ATTR_$n")); } catch (Throwable $t) { e("get $n", $t); }
}
foreach (['OPEN_FLAGS', 'READONLY_STATEMENT', 'EXTENDED_RESULT_CODES', 'BUSY_STATEMENT', 'EXPLAIN_STATEMENT'] as $n) {
    try { $p->getAttribute(constant("Pdo\\Sqlite::ATTR_$n")); } catch (Throwable $t) { e("get $n", $t); }
    echo "set $n: ", var_export($p->setAttribute(constant("Pdo\\Sqlite::ATTR_$n"), 0), true), "\n";
}
d('set 999', $p->setAttribute(999, 1));
try { $p->getAttribute(999); } catch (Throwable $t) { e('get 999', $t); }

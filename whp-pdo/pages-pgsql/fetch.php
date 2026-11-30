<?php
// The fetch modes PDO's core gives: ASSOC, NUM, BOTH, OBJ, COLUMN and CLASS, through fetch(),
// fetchAll(), fetchColumn() and fetchObject(), and the attributes that shape what they give.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$p->exec("create temp table t (id int primary key, n int, f float8, s text, z text, b text)");
$p->exec("insert into t values (1, 10, 1.5, 'one', null, '\\x00ff'), (2, 20, 0.1, 'two', 'zz', ''), (3, 20, -2.0, 'three', '3', null)");
$q = 'select id, n, f, s, z, b from t order by id';
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
d('default fetch', $p->query($q)->fetch());
foreach (['ASSOC', 'NUM', 'BOTH', 'OBJ'] as $m) d($m, $p->query($q)->fetch(constant("PDO::FETCH_$m")));
d('COLUMN 2', $p->query($q)->fetchAll(PDO::FETCH_COLUMN, 2));
d('COLUMN', $p->query($q)->fetchAll(PDO::FETCH_COLUMN));
d('fetchColumn 3', $p->query($q)->fetchColumn(3));
d('fetchAll NUM', $p->query($q)->fetchAll(PDO::FETCH_NUM));
d('fetchAll OBJ', $p->query('select id, s from t order by id')->fetchAll(PDO::FETCH_OBJ));
class Row { public $id; public $s; public $made;
    function __construct($tag = 'none') { $this->made = "ctor($tag) id=" . var_export($this->id, true); } }
d('CLASS', $p->query('select id, s from t order by id limit 2')->fetchAll(PDO::FETCH_CLASS, 'Row', ['a']));
d('CLASS|PROPS_LATE', $p->query('select id, s from t order by id limit 1')->fetchAll(PDO::FETCH_CLASS | PDO::FETCH_PROPS_LATE, 'Row', ['b']));
d('CLASS default args', $p->query('select id, s from t order by id limit 1')->fetchAll(PDO::FETCH_CLASS, 'Row'));
class Priv { private $id; protected $s; function show() { return [$this->id, $this->s]; } }
$rows = $p->query("select id, s from t order by id limit 1")->fetchAll(PDO::FETCH_CLASS, 'Priv');
d('CLASS private', $rows[0]->show());
class Typed { public int $id; public string $s; }
try { d('CLASS typed', $p->query("select '7' as id, 5 as s")->fetchAll(PDO::FETCH_CLASS, 'Typed')); } catch (Throwable $t) { e('CLASS typed', $t); }
class NoCtor { public $id; }
try { $p->query("select 1 as id")->fetchAll(PDO::FETCH_CLASS, 'NoCtor', ['a']); } catch (Throwable $t) { e('ctor args no ctor', $t); }
try { $p->query("select 1 as id")->fetchAll(PDO::FETCH_CLASS, 'Nope'); } catch (Throwable $t) { e('no such class', $t); }
abstract class Abs { public $id; }
try { $p->query("select 1 as id")->fetchAll(PDO::FETCH_CLASS, 'Abs'); } catch (Throwable $t) { e('abstract', $t); }
try { $p->query("select 1 as id")->fetch(PDO::FETCH_CLASS); } catch (PDOException $t) { e('fetch CLASS no class', $t); var_dump($t->errorInfo); }
d('fetchAll CLASS no class', $p->query("select 1 as id")->fetchAll(PDO::FETCH_CLASS));
class Boom { public $a; function __construct() { throw new Exception('boom'); } }
try { $p->query('select 1 as a')->fetchAll(PDO::FETCH_CLASS, 'Boom'); } catch (Exception $t) { e('ctor throws', $t); }
d('fetchObject', $p->query('select id, s from t order by id')->fetchObject('Row', ['fo']));
d('fetchObject plain', $p->query('select id, s from t order by id')->fetchObject());
d('fetchObject none', $p->query('select 1 as a where false')->fetchObject());
$st = $p->query('select id, s from t order by id');
d('setFetchMode CLASS', $st->setFetchMode(PDO::FETCH_CLASS, 'Row', ['set']));
d('fetch with it', $st->fetch());
d('fetch NUM over it', $st->fetch(PDO::FETCH_NUM));
$st = $p->query('select id, s from t order by id');
$st->setFetchMode(PDO::FETCH_COLUMN, 1);
d('setFetchMode COLUMN', $st->fetchAll());
foreach ([[PDO::FETCH_CLASS], [PDO::FETCH_NUM, 1], [PDO::FETCH_COLUMN]] as $args) {
    try { $p->query('select 1 as a')->setFetchMode(...$args); } catch (Throwable $t) { e('setFetchMode ' . count($args), $t); }
}
d('ASSOC duplicates', $p->query('select id as a, s as a from t order by id limit 1')->fetch(PDO::FETCH_ASSOC));
d('BOTH numeric names', $p->query('select id as "0", s as "1" from t order by id limit 1')->fetch(PDO::FETCH_BOTH));
$st = $p->query('select id from t where id = 1');
d('after end', [$st->fetch(), $st->fetch(), $st->fetchAll(), $st->fetchColumn()]);
d('empty fetchAll', $p->query('select id from t where false')->fetchAll());
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_ASSOC); d('default ASSOC', $p->query('select id from t order by id')->fetch());
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_BOTH);
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true); d('STRINGIFY', $p->query($q)->fetch());
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, false);
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_UPPER); d('CASE_UPPER', $p->query('select id, s as "MiXed" from t order by id')->fetch());
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_LOWER); d('CASE_LOWER OBJ', $p->query('select 1 as "AbC"')->fetch(PDO::FETCH_OBJ));
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_NATURAL);
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_TO_STRING); d('NULL_TO_STRING', $p->query("select null as a, '' as b")->fetch());
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_EMPTY_STRING); d('NULL_EMPTY_STRING', $p->query("select null as a, '' as b")->fetch());
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_NATURAL);
foreach ([999, -1] as $m) {
    try { $p->query($q)->fetch($m); } catch (Throwable $t) { e("fetch $m", $t); }
    try { $p->query($q)->fetchAll($m); } catch (Throwable $t) { e("fetchAll $m", $t); }
}
try { $p->query($q)->fetchAll(PDO::FETCH_LAZY); } catch (Throwable $t) { e('fetchAll LAZY', $t); }
try { $p->query($q)->fetchAll(PDO::FETCH_NUM, 1); } catch (Throwable $t) { e('fetchAll NUM extra', $t); }
try { $p->query($q)->fetchColumn(9); } catch (Throwable $t) { e('fetchColumn 9', $t); }
try { $p->query($q)->fetchColumn(-1); } catch (Throwable $t) { e('fetchColumn -1', $t); }
try { $p->query($q)->fetchAll(PDO::FETCH_COLUMN, 9); } catch (Throwable $t) { e('COLUMN 9', $t); }
d('columnCount', $p->query($q)->columnCount());

<?php
// PDO::prepare()'s options as SQLite's driver reads them: a forward-only cursor taken, any other
// no statement and no error; a statement class of its own for the statement; an explain mode;
// every other option passed over.
$p = new PDO('sqlite::memory:');
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
class St extends PDOStatement { public $tag; protected function __construct($t = 'd') { $this->tag = $t; } }
d('forward only', $p->prepare('select 1', [PDO::ATTR_CURSOR => PDO::CURSOR_FWDONLY]));
d('scroll', [$p->prepare('select 1', [PDO::ATTR_CURSOR => PDO::CURSOR_SCROLL]), $p->errorInfo()]);
d('a cursor PDO has not', $p->prepare('select 1', [PDO::ATTR_CURSOR => 7]));
d('a cursor of a string', $p->prepare('select 1', [PDO::ATTR_CURSOR => 'x']));
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT);
d('scroll, silent', [$p->prepare('select 1', [PDO::ATTR_CURSOR => PDO::CURSOR_SCROLL]), $p->errorInfo()]);
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
d('a statement class', $p->prepare('select 1', [PDO::ATTR_STATEMENT_CLASS => ['St', ['p']]]));
d('the connection keeps its own', [$p->getAttribute(PDO::ATTR_STATEMENT_CLASS), $p->prepare('select 1')]);
try { $p->prepare('select nope', [PDO::ATTR_ERRMODE => PDO::ERRMODE_SILENT]); } catch (Throwable $t) { e('an error mode, passed over', $t); }
$s = $p->prepare('select 1 as Ab', [PDO::ATTR_CASE => PDO::CASE_UPPER, PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_NUM, PDO::ATTR_STRINGIFY_FETCHES => true]);
$s->execute();
d('case, fetch mode and stringify, passed over', $s->fetch());
$s = $p->prepare('select null as a', [PDO::ATTR_ORACLE_NULLS => PDO::NULL_TO_STRING, PDO::ATTR_TIMEOUT => 1, PDO::ATTR_EMULATE_PREPARES => true, 999 => 1, 'x' => 2]);
$s->execute();
d('nulls and the rest, passed over', $s->fetch(PDO::FETCH_ASSOC));
d('an explain mode', $p->prepare('select 1', [Pdo\Sqlite::ATTR_EXPLAIN_STATEMENT => Pdo\Sqlite::EXPLAIN_MODE_PREPARED])->getAttribute(Pdo\Sqlite::ATTR_EXPLAIN_STATEMENT));

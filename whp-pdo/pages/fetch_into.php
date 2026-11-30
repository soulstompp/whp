<?php
// PDO::FETCH_INTO: each fetch writes the row's columns into the one object setFetchMode() was
// given, which the statement holds until another mode is set, and gives that object back; as
// code outside its class writes them, its typed properties taking their types; fetchAll()
// refuses the mode, and a fetch with no object is PDO's error.
$p = new PDO('sqlite::memory:');
$p->exec("create table t (id integer primary key, s text)");
$p->exec("insert into t values (1, 'one'), (2, 'two')");
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
class Row { public $id; public $s; public $made = 'no';
    function __construct($a = 'none') { $this->made = "ctor($a)"; } }
class Typed { public int $id = 0; public string $s = ''; }
$o = new Row('into');
$s = $p->query('select id, s from t');
d('setFetchMode', $s->setFetchMode(PDO::FETCH_INTO, $o));
$r = $s->fetch();
d('the same object', $r === $o);
d('written', $o);
$r = $s->fetch();
d('again', [$r === $o, $o->id, $o->s]);
d('past the last', $s->fetch());
$o = new stdClass;
$o->keep = 1;
$s = $p->query('select id, s from t');
$s->setFetchMode(PDO::FETCH_INTO, $o);
$s->fetch();
d('a stdClass', $o);
$o = new Typed;
$s = $p->query("select '7' as id, 5 as s");
$s->setFetchMode(PDO::FETCH_INTO, $o);
$s->fetch();
d('typed', $o);
$o = new Row;
$s = $p->query('select id from t');
$s->setFetchMode(PDO::FETCH_INTO, $o);
$id = spl_object_id($o);
unset($o);
$r = $s->fetch();
d('held by the statement', [spl_object_id($r) == $id, $r->id]);
unset($r);
$s->setFetchMode(PDO::FETCH_ASSOC);
$n = new stdClass;
d('let go as another mode is set', spl_object_id($n) == $id);
d('fetch after', $s->fetch());
unset($n);
$o = new Row;
$s = $p->query('select id from t');
$s->setFetchMode(PDO::FETCH_INTO, $o);
d('another mode for one fetch', [$s->fetch(PDO::FETCH_NUM), $s->fetch() === $o, $o->id]);
echo "-- walk\n";
$o = new Row;
$s = $p->query('select id, s from t');
$s->setFetchMode(PDO::FETCH_INTO, $o);
foreach ($s as $k => $v) { echo $k, ' ', var_export($v === $o, true), ' ', $o->id, ' ', $o->s, "\n"; }
try { $s->fetchAll(); } catch (Throwable $t) { e('fetchAll in it', $t); }
try { $p->query('select id from t')->fetchAll(PDO::FETCH_INTO); } catch (Throwable $t) { e('fetchAll given it', $t); }
try { $p->query('select id from t')->fetch(PDO::FETCH_INTO); } catch (Throwable $t) { e('fetch with no object', $t); var_dump($t->errorInfo); }
try { $p->query('select id from t')->setFetchMode(PDO::FETCH_INTO); } catch (Throwable $t) { e('setFetchMode with no object', $t); }
try { $p->query('select id from t')->setFetchMode(PDO::FETCH_INTO, 'Row'); } catch (Throwable $t) { e('a string', $t); }
try { $p->query('select id from t')->setFetchMode(PDO::FETCH_INTO, PDO::FETCH_NUM); } catch (Throwable $t) { e('an int', $t); }
try { $p->query('select id from t')->setFetchMode(PDO::FETCH_INTO, null); } catch (Throwable $t) { e('null', $t); }
try { $p->query('select id from t')->setFetchMode(PDO::FETCH_INTO, new Row, 1); } catch (Throwable $t) { e('one argument more', $t); }
$s = $p->query('select id from t union all select 2');
$s->setFetchMode(PDO::FETCH_NUM);
try { $s->setFetchMode(999); } catch (Throwable $t) { e('a mode PDO does not have', $t); }
d('the mode before kept', $s->fetch());

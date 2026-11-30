<?php
// PDO::FETCH_CLASS | PDO::FETCH_CLASSTYPE: each row an object of the class its first column
// names, found without regard to case, stdClass where it names none, its constructor run with
// the arguments given and its properties the rest of the row; PHP's Error for a class it cannot
// make an object of; with GROUP and UNIQUE, the class's column before the key's.
$p = new PDO('sqlite::memory:');
$p->exec("create table t (id integer primary key, s text)");
$p->exec("insert into t values (1, 'one'), (2, 'two')");
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
class Row { public $id; public $s; public $made = 'no';
    function __construct($a = 'none', $b = 'none') { $this->made = "ctor($a,$b) id=" . var_export($this->id, true); } }
class Other { public $id; public $s; public $x; }
abstract class Abs { }
interface Ifc { }
$ct = PDO::FETCH_CLASS | PDO::FETCH_CLASSTYPE;
d('fetchAll', $p->query("select 'Row' as cls, id, s from t")->fetchAll($ct));
d('a class given is passed over', $p->query("select 'Row', id from t limit 1")->fetchAll($ct, 'Other'));
d('constructor arguments', $p->query("select 'Row', id from t limit 1")->fetchAll($ct, 'Row', ['a', 'b']));
try { $p->query("select 'Row', id from t limit 1")->fetchAll($ct, 'Nope'); } catch (Throwable $t) { e('a class given that is none', $t); }
d('properties late', $p->query("select 'Row', id from t limit 1")->fetchAll($ct | PDO::FETCH_PROPS_LATE));
d('a class each row', $p->query("select case id when 1 then 'Row' else 'Other' end, id, s from t")->fetchAll($ct));
d('a class none has', $p->query("select 'Nope', id from t limit 1")->fetchAll($ct));
d('null', $p->query("select null, id from t limit 1")->fetchAll($ct));
d('an int', $p->query("select 5, id from t limit 1")->fetchAll($ct));
d('a blob', $p->query("select x'526f77', id from t limit 1")->fetchAll($ct));
d('its case', $p->query("select 'rOW', id from t limit 1")->fetchAll($ct));
d('a leading backslash', $p->query("select '\\Row', id from t limit 1")->fetchAll($ct));
d('one column', $p->query("select 'Row' from t limit 1")->fetchAll($ct));
try { $p->query("select 'Abs', id from t limit 1")->fetchAll($ct); } catch (Throwable $t) { e('an abstract class', $t); }
try { $p->query("select 'Ifc', id from t limit 1")->fetchAll($ct); } catch (Throwable $t) { e('an interface', $t); }
d('fetch', $p->query("select 'Row', id from t limit 1")->fetch($ct));
$s = $p->query("select 'Row', id from t");
d('setFetchMode', $s->setFetchMode($ct));
d('fetch in it', $s->fetch());
d('fetchAll in it', $s->fetchAll());
try { $p->query("select 'Row', id from t")->setFetchMode($ct, 'Row'); } catch (Throwable $t) { e('setFetchMode with a class', $t); }
echo "-- walk\n";
foreach ($p->query("select 'Row', id from t", $ct) as $k => $r) { echo "$k => ", get_class($r), ' ', $r->id, ' ', $r->made, "\n"; }
d('query', $p->query("select 'stdClass', 1 as a", $ct)->fetch());
d('GROUP', $p->query("select 'Row', s, id from t")->fetchAll(PDO::FETCH_GROUP | $ct));
d('UNIQUE', $p->query("select 'Row', s, id from t")->fetchAll(PDO::FETCH_UNIQUE | $ct));
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, $ct);
d('default', $p->query("select 'Row', id from t")->fetchAll());
d('default, one row', $p->query("select 'Other', id from t")->fetch());

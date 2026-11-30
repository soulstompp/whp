<?php
// bindColumn() and PDO::FETCH_BOUND: a column bound to the page's variable by place or by name,
// written at every fetch in any mode, each of PDO's types as SQLite's values take it; a name the
// result does not have, a place past its last, a column bound again, and a variable gone.
$p = new PDO('sqlite::memory:');
$p->exec('create table t (a integer, b text, c real)');
$p->exec("insert into t values (1, 'x', 1.5), (2, '12', null), (0, '0', 0.0)");
function show($label, Throwable $e) {
    echo $label, ': ', get_class($e), ' [', var_export($e->getCode(), true), '] ', $e->getMessage(), "\n";
}
$s = $p->prepare('select a, b, c from t');
var_dump($s->bindColumn('A', $a));
var_dump($s->bindColumn('b', $b, PDO::PARAM_INT));
var_dump($s->bindColumn(3, $c, PDO::PARAM_STR));
var_dump($s->bindColumn('zz', $none));
$s->execute();
var_dump($s->fetch(PDO::FETCH_ASSOC));
var_dump($a, $b, $c, $none);
var_dump($s->fetch(PDO::FETCH_BOUND));
var_dump($a, $b, $c);
var_dump($s->fetch(PDO::FETCH_BOUND));
var_dump($a, $b, $c);
var_dump($s->fetch(PDO::FETCH_BOUND));
var_dump($a, $b, $c);
foreach (['BOOL' => PDO::PARAM_BOOL, 'NULL' => PDO::PARAM_NULL, 'INT' => PDO::PARAM_INT, 'STR' => PDO::PARAM_STR, '99' => 99] as $tn => $t) {
    $s = $p->prepare('select a, b, c from t');
    $s->execute();
    $s->bindColumn(1, $x, $t);
    $s->bindColumn(2, $y, $t);
    $s->bindColumn(3, $z, $t);
    while ($s->fetch(PDO::FETCH_BOUND)) {
        echo "$tn\n";
        var_dump($x, $y, $z);
    }
}
$s = $p->prepare('select a, b from t');
$s->execute();
$s->bindColumn(1, $first);
$s->bindColumn(1, $second);
$s->fetch(PDO::FETCH_BOUND);
echo "bound again\n";
var_dump($first, $second);
$row = [null, null];
$s = $p->prepare('select a, b from t');
$s->bindColumn(1, $row[0]);
$s->bindColumn(2, $row[1]);
var_dump($row);
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_BOUND));
var_dump($row);
function bound($s) {
    $s->bindColumn(1, $local);
}
$s = $p->prepare('select a from t');
$s->execute();
bound($s);
var_dump($s->fetch(PDO::FETCH_BOUND));
$s->bindColumn(1, $u);
unset($u);
var_dump($s->fetch(PDO::FETCH_BOUND), isset($u));
$s = $p->prepare('select a, b from t');
try { $s->bindColumn(0, $x); } catch (ValueError $e) { show('place 0', $e); }
var_dump($s->bindColumn(3, $x));
$s->execute();
try { $s->fetch(PDO::FETCH_BOUND); } catch (ValueError $e) { show('a place past the last', $e); }
$s = $p->prepare('select a, b from t');
$s->execute();
var_dump($s->fetch(PDO::FETCH_BOUND));
$s->setFetchMode(PDO::FETCH_BOUND);
var_dump($s->fetch(), $s->fetch());
$s = $p->prepare('select a, b from t');
$s->bindColumn(2, $v);
$s->execute();
var_dump($s->fetchColumn(), $v);
var_dump($s->fetchObject(), $v);

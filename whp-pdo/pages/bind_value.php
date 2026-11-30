<?php
// bindValue(): each of PDO's types as SQLite takes it, what PDO makes of a value as it binds it
// and SQLite as the statement runs, places and names that are not in the statement, a place and
// a name in one statement, execute([…]) after binding, and the order rebinding leaves.
$p = new PDO('sqlite::memory:');
$p->exec('create table t (a integer, b text)');
$p->exec("insert into t values (1, 'x'), (2, 'y')");
function show($label, Throwable $e) {
    echo $label, ': ', get_class($e), ' [', var_export($e->getCode(), true), '] ', $e->getMessage(), "\n";
    if ($e instanceof PDOException) {
        echo '  ', implode(' | ', $e->errorInfo ?? []), "\n";
    }
}
$values = ['int' => 7, 'neg' => -3, 'float' => 1.5, 'whole float' => 2.0, 'true' => true,
    'false' => false, 'null' => null, 'text' => 'abc', 'digits' => '42', 'empty' => '',
    'leading digits' => '12abc', 'exponent' => '1e3', 'past an int' => '9223372036854775808'];
$types = ['NULL' => PDO::PARAM_NULL, 'INT' => PDO::PARAM_INT, 'STR' => PDO::PARAM_STR,
    'LOB' => PDO::PARAM_LOB, 'BOOL' => PDO::PARAM_BOOL, '99' => 99,
    'INT|INPUT_OUTPUT' => PDO::PARAM_INT | PDO::PARAM_INPUT_OUTPUT];
foreach ($types as $tn => $t) {
    foreach ($values as $vn => $v) {
        $s = $p->prepare('select typeof(?1), quote(?1)');
        var_dump($s->bindValue(1, $v, $t));
        $s->execute();
        $r = $s->fetch(PDO::FETCH_NUM);
        echo "$tn $vn: $r[0] $r[1]\n";
    }
}
$s = $p->prepare('select * from t where a = ?');
try { $s->bindValue(0, 1); } catch (ValueError $e) { show('place 0', $e); }
try { $s->bindValue(-1, 1); } catch (ValueError $e) { show('place -1', $e); }
var_dump($s->bindValue(2, 1));
try { $s->execute(); } catch (PDOException $e) { show('a place past the last', $e); }
var_dump($s->errorInfo());
$s = $p->prepare('select * from t where a = ?');
var_dump($s->bindValue(':a', 1));
try { $s->execute(); } catch (PDOException $e) { show('a name on a place', $e); }
$s = $p->prepare('select * from t where a = :a');
var_dump($s->bindValue(':zz', 1));
try { $s->execute(); } catch (PDOException $e) { show('a name not in it', $e); }
$s = $p->prepare('select * from t where a = :a');
var_dump($s->bindValue('a', 1, PDO::PARAM_INT));
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
$s = $p->prepare('select * from t where a = :a');
var_dump($s->bindValue(1, 2, PDO::PARAM_INT));
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
$s = $p->prepare('select * from t where a = ? and b = :b');
$s->bindValue(1, 1, PDO::PARAM_INT);
$s->bindValue(':b', 'x');
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
$s = $p->prepare('select * from t where a = ?');
$s->bindValue(1, 1, PDO::PARAM_INT);
$s->execute([2]);
var_dump($s->fetchAll(PDO::FETCH_NUM));
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
$s = $p->prepare('select typeof(?)');
$s->bindValue(1, 5, PDO::PARAM_STMT);
var_dump($s->execute(), $s->errorCode(), $s->errorInfo());
$s = $p->prepare('select ?, ?, :c');
$s->bindValue(2, 'b');
$s->bindValue(1, 'a');
$s->bindValue(':c', 'c');
$s->bindValue(2, 'B', PDO::PARAM_INT);
$s->bindValue('c', 'C');
$s->execute();
var_dump($s->fetch(PDO::FETCH_NUM));
$s = $p->prepare('select ?');
var_dump($s->bindValue('1', 2));
try { $s->execute(); } catch (PDOException $e) { show('a digit for a name', $e); }

<?php
// bindParam(): the page's variable kept by the statement, read each time it runs and converted
// there in its place, shown a reference while the statement keeps it and let go when the
// statement goes, or when another is bound in its place; a variable of a call that has returned;
// an element of an array, which the array's copies share.
$p = new PDO('sqlite::memory:');
$p->exec('create table t (a integer, b text)');
$p->exec("insert into t values (1, 'x'), (2, 'y')");
function line($r) {
    $o = [];
    foreach ($r as $k => $v) {
        $o[] = "$k=" . var_export($v, true);
    }
    return implode(" ", $o);
}
$s = $p->prepare('select a, b from t where a = ?');
$row = [1];
echo "before\n";
var_dump($row);
var_dump($s->bindParam(1, $row[0], PDO::PARAM_INT));
echo "bound\n";
var_dump($row);
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
$row[0] = 2;
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
$row[0] = '1';
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
echo "converted where it is\n";
var_dump($row);
$other = 2;
$s->bindParam(1, $other, PDO::PARAM_INT);
echo "another in its place\n";
var_dump($row);
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
$row2 = [1];
$s->bindParam(1, $row2[0], PDO::PARAM_INT);
var_dump($row2);
unset($s);
echo "the statement gone\n";
var_dump($row2);
function prepared($p) {
    $x = 2;
    $s = $p->prepare('select b from t where a = ?');
    $s->bindParam(1, $x, PDO::PARAM_INT);
    return $s;
}
$s = prepared($p);
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
$s = null;
$a = ['k' => 1];
$s = $p->prepare('select b from t where a = ?');
$s->bindParam(1, $a['k'], PDO::PARAM_INT);
$copy = $a;
$copy['k'] = 2;
$s->execute();
var_dump($s->fetchAll(PDO::FETCH_NUM));
var_dump($a, $copy);
$s = $p->prepare('select typeof(?1), ?1');
$x = 1;
$s->bindParam(1, $x);
echo "as text, at once\n";
var_dump($x);
foreach ([5, 2.5, true, false, null, 'z'] as $v) {
    $x = $v;
    $s->execute();
    echo line($s->fetch(PDO::FETCH_NUM)), ' ';
    var_dump($x);
}
unset($x);
$s->execute();
echo "unset\n";
var_dump($s->fetch(PDO::FETCH_NUM));
$s = $p->prepare('select typeof(?1), ?1');
foreach (['INT' => PDO::PARAM_INT, 'BOOL' => PDO::PARAM_BOOL, 'LOB' => PDO::PARAM_LOB, 'NULL' => PDO::PARAM_NULL] as $tn => $t) {
    foreach ([7, 1.5, true, '12abc', null] as $v) {
        $y = $v;
        $s->bindParam(1, $y, $t);
        echo "$tn bound: ";
        var_dump($y);
        $s->execute();
        echo "$tn ran: ", line($s->fetch(PDO::FETCH_NUM)), ' ';
        var_dump($y);
    }
}
$z = 3;
$s = $p->prepare('select ?');
$s->bindParam(1, $z, PDO::PARAM_STR, 10);
echo "a length given\n";
var_dump($z);
$s->execute();
var_dump($s->fetchColumn(), $z);
$s = $p->prepare('select ?');
$w = 4;
$s->bindParam(1, $w);
$s->execute(['five']);
echo "execute([…]) in its place\n";
var_dump($w, $s->fetchColumn());

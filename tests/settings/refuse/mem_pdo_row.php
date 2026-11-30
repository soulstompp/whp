<?php
echo "start ", memory_get_usage(), "\n"; // refused here
$db = new PDO('sqlite::memory:');
// A thousand statements, each giving the PDORow of FETCH_LAZY, the rows held at once.
$db->exec('create table t (a, b)');
$db->exec("insert into t values (1, 'x'), (2, 'y')");
$sts = [];
for ($i = 0; $i < 1000; $i++) {
    $sts[] = $db->query('select a, b from t');
}
echo "statements ", memory_get_usage(), "\n";
$rows = [];
foreach ($sts as $s) {
    $rows[] = $s->fetch(PDO::FETCH_LAZY);
}
echo "rows ", memory_get_usage(), "\n";
foreach ($sts as $s) {
    $s->fetch(PDO::FETCH_LAZY);
}
echo "rows again ", memory_get_usage(), "\n";
$rows = [];
echo "rows let go ", memory_get_usage(), "\n";
foreach ($sts as $s) {
    $rows[] = $s->fetch(PDO::FETCH_LAZY);
}
echo "rows made again ", memory_get_usage(), "\n";
$rows = [];
$sts = [];
echo "statements let go ", memory_get_usage(), "\n";

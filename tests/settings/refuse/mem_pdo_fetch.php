<?php
echo "start ", memory_get_usage(), "\n"; // refused here
$db = new PDO('sqlite::memory:');
// A thousand fetches of each kind, after one first: what each keeps, in bytes, rounded down.
$db->exec('create table t (a, b)');
$db->exec('insert into t with recursive c(i) as (select 1 union all select i + 1 from c where i < 1001) select i, 2 * i from c');
echo "made ", memory_get_usage(), "\n";
foreach (['FETCH_NUM' => PDO::FETCH_NUM, 'FETCH_LAZY' => PDO::FETCH_LAZY, 'FETCH_COLUMN' => PDO::FETCH_COLUMN] as $name => $mode) {
    $s = $db->query('select a, b from t');
    $r = $s->fetch($mode);
    $before = memory_get_usage();
    for ($i = 0; $i < 1000; $i++) {
        $r = $s->fetch($mode);
    }
    echo "kept by each $name fetch ", intdiv(memory_get_usage() - $before, 1000), "\n";
}
$s = $db->query('select a, b from t');
$s->bindColumn(1, $a, PDO::PARAM_INT);
$s->bindColumn(2, $b, PDO::PARAM_INT);
$s->fetch(PDO::FETCH_BOUND);
$before = memory_get_usage();
for ($i = 0; $i < 1000; $i++) {
    $s->fetch(PDO::FETCH_BOUND);
}
echo "kept by each FETCH_BOUND fetch ", intdiv(memory_get_usage() - $before, 1000), "\n";
$s = $db->query('select a, b from t');
$s->fetchColumn(1);
$before = memory_get_usage();
for ($i = 0; $i < 1000; $i++) {
    $r = $s->fetchColumn(1);
}
echo "kept by each fetchColumn ", intdiv(memory_get_usage() - $before, 1000), "\n";
$s = $db->prepare('select a, b from t where a = ?');
$s->execute([1]);
$s->fetch(PDO::FETCH_NUM);
$before = memory_get_usage();
for ($i = 0; $i < 1000; $i++) {
    $s->execute([$i + 1]);
    $r = $s->fetch(PDO::FETCH_NUM);
}
echo "kept by each execute and fetch ", intdiv(memory_get_usage() - $before, 1000), "\n";
$s = $db->query('select a, b from t', PDO::FETCH_NUM);
$n = 0;
foreach ($s as $r) {
    if (++$n == 1) {
        $before = memory_get_usage();
    }
}
echo "kept by each row of foreach ", intdiv(memory_get_usage() - $before, 1000), "\n";
$s = null;
$r = null;
echo "end ", memory_get_usage(), "\n";

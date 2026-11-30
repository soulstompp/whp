<?php
echo "start ", memory_get_usage(), "\n"; // refused here
$db = new PDO('sqlite::memory:');
// Statements of 200 columns and 200 parameters, many held at once, made of values made first.
$places = 'select ' . implode(', ', array_fill(0, 200, '?'));
$ints = range(1, 200);
$texts = [];
$names = [];
$named = [];
$words = [];
foreach (range(1, 200) as $p) {
    $texts[] = str_repeat('v', 100) . $p;
    $names[$p] = ":param_$p";
    $named[] = ":param_$p";
    $words[$p] = str_repeat('w', 50) . $p;
}
$named = 'select ' . implode(', ', $named);
$vars = array_fill(0, 201, 'x');
$aliases = [];
foreach (range(1, 200) as $c) {
    $aliases[] = "$c as column_with_a_longer_name_$c";
}
$aliases = 'select ' . implode(', ', $aliases) . ' from t';
$db->exec('create table t (a)');
$db->exec('insert into t values (1), (2), (3)');
$sts = [];
echo "made ", memory_get_usage(), "\n";
for ($i = 0; $i < 100; $i++) {
    $st = $db->prepare($places);
    $st->execute($ints);
    $sts[] = $st;
}
echo "positional, run ", memory_get_usage(), "\n";
for ($i = 0; $i < 100; $i++) {
    $sts[$i]->execute($texts);
}
echo "positional, run again with text ", memory_get_usage(), "\n";
for ($i = 0; $i < 100; $i++) {
    $st = $db->prepare($named);
    foreach ($names as $p => $name) {
        $st->bindValue($name, $words[$p]);
    }
    $st->execute();
    $sts[] = $st;
}
echo "named, bound by value ", memory_get_usage(), "\n";
for ($i = 0; $i < 100; $i++) {
    $st = $db->prepare($places);
    for ($p = 1; $p <= 200; $p++) {
        $st->bindParam($p, $vars[$p]);
    }
    $st->execute();
    for ($c = 1; $c <= 200; $c++) {
        $st->bindColumn($c, $vars[$c]);
    }
    $st->fetch(PDO::FETCH_BOUND);
    $sts[] = $st;
}
echo "bound by reference, columns bound ", memory_get_usage(), "\n";
for ($i = 0; $i < 100; $i++) {
    $st = $db->query($aliases);
    while ($st->fetch(PDO::FETCH_NUM)) {
    }
    $sts[] = $st;
}
echo "queried, every row read ", memory_get_usage(), "\n";
$sts = null;
echo "let go ", memory_get_usage(), "\n";
echo "peak ", memory_get_peak_usage(), "\n";

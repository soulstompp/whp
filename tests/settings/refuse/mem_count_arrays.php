<?php
echo "start ", memory_get_usage(), "\n"; // refused here
$list = [];
for ($i = 0; $i < 100000; $i++) {
    $list[] = $i;
}
echo "list ", memory_get_usage(), "\n";
$table = [];
for ($i = 0; $i < 50000; $i++) {
    $table["key$i"] = $i;
}
echo "table ", memory_get_usage(), "\n";
$nested = [];
for ($i = 0; $i < 2000; $i++) {
    $nested[] = [$i, [$i, $i + 1], ['a' => $i]];
}
echo "nested ", memory_get_usage(), "\n";
$sparse = [];
for ($i = 0; $i < 5000; $i++) {
    $sparse[$i * 7] = $i;
}
echo "sparse ", memory_get_usage(), "\n";
$copy = $list;
$copy[] = 1;
echo "copied ", memory_get_usage(), "\n";
$holes = $list;
for ($i = 0; $i < 100000; $i += 2) {
    unset($holes[$i]);
}
echo "holes ", memory_get_usage(), "\n";
$r = range(1, 30000);
echo "range ", memory_get_usage(), "\n";
$f = array_fill(0, 30000, 'v');
echo "fill ", memory_get_usage(), "\n";
unset($list, $copy, $holes);
echo "let go ", memory_get_usage(), "\n";
echo "peak ", memory_get_peak_usage(), "\n";

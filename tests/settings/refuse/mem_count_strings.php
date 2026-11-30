<?php
echo "start ", memory_get_usage(), "\n"; // refused here
$a = str_repeat('a', 10);
echo "short ", memory_get_usage(), "\n";
$b = str_repeat('b', 5000);
echo "page ", memory_get_usage(), "\n";
$c = str_repeat('c', 3000000);
echo "huge ", memory_get_usage(), "\n";
$d = $c . 'd';
echo "joined ", memory_get_usage(), "\n";
$e = '';
for ($i = 0; $i < 100000; $i++) {
    $e .= 'x';
}
echo "grown ", memory_get_usage(), "\n";
$kept = [];
$s = '';
for ($i = 0; $i < 300; $i++) {
    $kept[] = $s;
    $s .= 'abcdefghij';
}
echo "kept while growing ", memory_get_usage(), "\n";
$many = [];
for ($i = 0; $i < 20000; $i++) {
    $many[] = "k" . $i;
}
echo "many short ", memory_get_usage(), "\n";
$tiny = [];
for ($i = 0; $i < 200000; $i++) {
    $tiny[] = chr(65 + $i % 26) . chr(97 + $i % 26);
}
echo "tiny ", memory_get_usage(), "\n";
unset($tiny);
$parts = implode(',', $many);
echo "imploded ", memory_get_usage(), "\n";
$sub = substr($parts, 10, 50000);
echo "substr ", memory_get_usage(), "\n";
unset($c, $d, $parts);
echo "let go ", memory_get_usage(), "\n";
function make($n) { return str_repeat('m', $n); }
$m = make(70000);
echo "returned ", memory_get_usage(), "\n";
echo "peak ", memory_get_peak_usage(), "\n";

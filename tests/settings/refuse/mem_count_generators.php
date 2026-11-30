<?php
echo "start ", memory_get_usage(), "\n"; // refused here
function none() { yield 1; }
function locals($a, $b, $c) {
    $x = $a + $b;
    $y = $x * $c;
    $z = $y - $a;
    $s = "s" . $z;
    yield $x;
    yield $s;
}
function many() {
    $a = 1; $b = 2; $c = 3; $d = 4; $e = 5; $f = 6; $g = 7; $h = 8;
    $i = 9; $j = 10; $k = 11; $l = 12; $m = 13; $n = 14; $o = 15; $p = 16;
    yield $a + $b + $c + $d + $e + $f + $g + $h + $i + $j + $k + $l + $m + $n + $o + $p;
}
function inner() { yield 1; yield 2; }
function outer() { yield from inner(); }
function outermost() { yield from outer(); }
function returns($n) { yield $n; return $n * 2; }
$gs = [];
for ($i = 0; $i < 5000; $i++) {
    $g = many();
    $g->current();
    $gs[] = $g;
}
$g = null;
echo "many variables ", memory_get_usage(), "\n";
for ($i = 0; $i < 10000; $i++) {
    $g = locals($i, 2, 3);
    $g->current();
    $gs[] = $g;
}
$g = null;
echo "suspended with locals ", memory_get_usage(), "\n";
for ($i = 0; $i < 5000; $i++) {
    $g = locals($i, 2, 3, 4, 5, 6, 7);
    $gs[] = $g;
}
$g = null;
echo "with arguments past the parameters ", memory_get_usage(), "\n";
for ($i = 0; $i < 5000; $i++) {
    $gs[] = none();
}
echo "unstarted ", memory_get_usage(), "\n";
for ($i = 0; $i < 2000; $i++) {
    $g = outermost();
    $g->current();
    $gs[] = $g;
}
$g = null;
echo "a yield from chain ", memory_get_usage(), "\n";
for ($i = 0; $i < 2000; $i++) {
    $g = returns($i);
    foreach ($g as $v) {
    }
    $gs[] = $g;
}
$g = null;
echo "finished ", memory_get_usage(), "\n";
$f = function ($n) { $t = $n; yield $t; };
for ($i = 0; $i < 2000; $i++) {
    $g = $f($i);
    $g->current();
    $gs[] = $g;
}
$g = null;
echo "closures that yield ", memory_get_usage(), "\n";
// Made and let go one at a time, nothing is held for a generator gone.
for ($i = 0; $i < 20000; $i++) {
    $g = locals($i, 2, 3);
    $g->current();
}
$g = null;
echo "made and let go ", memory_get_usage(), "\n";
// Made while they are held, the count is taken again from what the request holds.
$t = str_repeat('c', 64 * 1024 * 1024);
echo "counted again ", memory_get_usage(), "\n";
unset($t);
$gs = null;
echo "let go ", memory_get_usage(), "\n";
echo "peak ", memory_get_peak_usage(), "\n";

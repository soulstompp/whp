<?php
echo "start ", memory_get_usage(), "\n"; // refused here
class P { public $a = 1; public $b = 2; public $c = 3; }

$ps = [];
for ($i = 0; $i < 20000; $i++) {
    $ps[] = new P;
}
echo "objects ", memory_get_usage(), "\n";
$qs = [];
for ($i = 0; $i < 5000; $i++) {
    $q = new stdClass;
    $q->x = $i;
    $q->y = "y$i";
    $qs[] = $q;
}
echo "made properties ", memory_get_usage(), "\n";
$refs = [];
$vals = array_fill(0, 10000, 0);
foreach ($vals as $k => &$v) {
    $refs[] = &$v;
}
unset($v);
echo "references ", memory_get_usage(), "\n";
$chain = null;
for ($i = 0; $i < 10000; $i++) {
    $n = new P;
    $n->a = $chain;
    $chain = $n;
}
unset($n);
echo "chain ", memory_get_usage(), "\n";
$ps = null;
echo "let go ", memory_get_usage(), "\n";
echo "peak ", memory_get_peak_usage(), "\n";

<?php
// A message raised inside a generator names the generator's own page and line, wherever it is
// resumed from: by foreach, by its methods, through yield from, and from an included page.
function g() {
    echo "start\n";
    $x = $u1;
    $v = yield 1;
    echo "sent $v\n";
    $y = $u2 . $v;
    yield 2;
    trigger_error("from inside", E_USER_WARNING);
    yield 3;
}
foreach (g() as $k => $v) {
    echo "$k => $v\n";
}
$g = g();
$g->current();
$g->send('s');
$g->next();
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'] === __FILE__ ? "here" : "elsewhere", "\n"; unset($e_l['file']); } var_dump($e_l);
function quiet() {
    $x = @$u3;
    yield $x;
}
foreach (quiet() as $v) {
    var_dump($v);
}
$e_l = error_get_last(); if ($e_l) { unset($e_l['file']); } var_dump($e_l);
function outer() {
    yield 0;
    yield from g();
}
foreach (outer() as $v) {
}
include 'inc/w_gen_inc.php';
foreach (inc_gen() as $v) {
    echo "inc $v\n";
}
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'] === __FILE__ ? "here" : "elsewhere", "\n"; unset($e_l['file']); } var_dump($e_l);
$f = function () { $z = $u4; yield $z; };
foreach ($f() as $v) {
}
$h = fn() => yield $u5;
foreach ($h() as $v) {
}
echo "end\n";

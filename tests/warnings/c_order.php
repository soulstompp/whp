<?php
// What PHP says as it reads the page's tokens comes first, in the order they stand; then what it
// says as it compiles, statement by statement, each declaration where it stands.
echo "first\n";
function f(int $a = null, $b = 1, $c) { return $a; }
$s = "\400";
class K { final private function p() {} public function x() { foreach ([1] as $i) { switch ($i) { case 1: continue; } } return 1; } }
$v = (integer) "1";
switch (1) { case 1; break; }
$n = "x"; echo "${n}\n";
class M { private function __get($n) { return "g$n"; } }
function g() { $q = "\777"; return 2; }
echo f(null, 2, 3) ?? "null", (new K)->x(), (new M)->z, g(), "\n";
function h($a = 1, int $b = null, $c) {}
function i(
    int $x = null,
    $y = 2,
    $z
) {}
class P { final private function q(int $r = null) {} private function __call(
    $n, $a) { return $n; } }
echo (new P)->m(), "\n";

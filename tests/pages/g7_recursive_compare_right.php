<?php
// An array that holds itself, compared with a constant written first: `==`, `!=`, `===` and
// `!==` compare it on the left side, where it is met again; `>` and `>=` too, `<`, `<=` and
// `<=>` not.
$a = [&$a];
foreach ([fn() => $a === [[]], fn() => [[]] === $a, fn() => $a == [[]], fn() => [[]] == $a,
          fn() => [[]] != $a, fn() => [[]] !== $a, fn() => [1] === $a, fn() => [[1]] === $a,
          fn() => [[[]]] == $a, fn() => $a === $a, fn() => [[]] < $a, fn() => [[]] > $a,
          fn() => [[]] <= $a, fn() => [[]] >= $a, fn() => [[]] <=> $a, fn() => $a > [[]]] as $f) {
    try { var_dump($f()); } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
$f = [[[1]]];
$g = [1];
$g[0] = &$g;
foreach ([fn() => $f == $g, fn() => [[[1]]] == $g, fn() => $g == [[[1]]], fn() => [[[1]]] === $g] as $h) {
    try { var_dump($h()); } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
$x = [[1]];
$y = [$x];
var_dump($x === $y, $y === $x, $x == $y);

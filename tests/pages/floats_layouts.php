<?php
// How print_r, var_dump and var_export lay out values: scalars, floats among them, empty and
// nested arrays, string keys and int keys, a key needing quotes, and what each returns.
$values = [
    null, true, false, 0, -7, 1.5, -0.0, 3.0, 0.1 + 0.2, 1e100, INF, -INF, "", "a'b\\c\"d\n",
    [], [1, 2], ["k" => 1.5, 2 => [true, null, []], "q'x" => "s"], [[[]]], [-1 => 'neg', 7 => 'x'],
];
foreach ($values as $i => $v) {
    echo "== $i print_r\n";
    print_r($v);
    echo "\n== $i var_dump\n";
    var_dump($v);
    echo "== $i var_export\n";
    var_export($v);
    echo "\n";
}
echo "== returns\n";
var_dump(print_r([1], true), var_export([1], true), print_r(1.5, true));
$r = print_r("x");
echo "\n";
var_dump($r);
$r = var_export("x");
echo "\n";
var_dump($r);
var_dump(1, "two", [3]);

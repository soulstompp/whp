<?php
// Each stage asks for an element only when it is asked for one: what each callable prints and
// what the source gives show the order, and take() pulls an endless source exactly n times.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter, take, array_map, array_filter};

function naturals() {
    echo "[source begins]\n";
    for ($i = 1; ; $i++) {
        echo "[source gives $i]\n";
        yield "n$i" => $i;
    }
}
$pipe = naturals()
    |> map(function ($x) { echo "  map $x\n"; return $x * 3; })
    |> filter(function ($x) { echo "  filter $x\n"; return $x % 2 == 0; })
    |> take(3);
echo "built\n";
foreach ($pipe as $k => $v) {
    echo "got $k => $v\n";
}
echo "done\n";
$lazy = array_map(function ($x) { echo "  old map $x\n"; return -$x; }, naturals());
echo "old built\n";
foreach ($lazy as $k => $v) {
    echo "old got $k => $v\n";
    if ($v <= -2) {
        break;
    }
}
$kept = array_filter(naturals(), function ($x) { echo "  old filter $x\n"; return $x > 2; });
echo "old filter built\n";
echo "first: ", $kept->current(), "\n";
$kept->next();
echo "second: ", $kept->current(), "\n";
$none = naturals() |> map(function ($x) { echo "never $x\n"; return $x; }) |> take(0);
foreach ($none as $v) {
    echo "never\n";
}
echo "end\n";

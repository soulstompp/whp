<?php
// A callable that sleeps inside a chain of three stages stops the request there, and it resumes
// where it stood.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter, take};

function slow() {
    foreach (['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4, 'e' => 5] as $k => $v) {
        usleep(300);
        yield $k => $v;
    }
}
$out = slow()
    |> map(function ($x) { usleep(500); return $x * 10; })
    |> filter(function ($x) { usleep(200); return $x != 30; })
    |> take(3);
foreach ($out as $k => $v) {
    echo "$k=$v\n";
}
echo implode(',', iterator_to_array([1, 2, 3] |> map('usleep'))), "\n";
function deep($n, $x) { if ($n == 0) { usleep(100); return $x; } return deep($n - 1, $x); }
foreach ([7, 8] |> map(fn($x) => deep(300, $x)) as $v) {
    echo $v, "\n";
}

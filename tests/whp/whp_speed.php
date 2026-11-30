<?php
// map |> filter |> take over n ints, n given on the command line (1,000 when none is): what the
// round times, with the built-ins and with the twin's PHP under another namespace.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter, take};

$n = (int) ($argv[1] ?? 1000);
$sum = 0;
foreach (range(1, $n) |> map(fn($x) => $x * 3) |> filter(fn($x) => $x % 2 == 0) |> take(intdiv($n, 2)) as $v) {
    $sum += $v;
}
echo $sum, "\n";

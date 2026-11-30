<?php
// Wave 10c: range over floats, a census. Each line: start, end, step, then the count, the last
// value and two sums over every value, which a single element otherwise placed changes.
$seed = 20261128;
function draw() { global $seed; $seed = ($seed * 1103515245 + 12345) % 2147483648; return intdiv($seed, 65536); }
$bounds = [0.0, 0.1, 0.2, 0.3, 0.25, 0.5, 0.7, 0.9, 1.0, 1.1, 1.5, 2.2, 3.0, 3.3, 7.7, 10.0, -0.1, -0.3, -1.1, -2.5, 0.05, 0.15, 0.45, 100.1, 1e-3, 5.55, 1e15, 1e15 + 0.5, -7.3, 12.34, 0.6, 0.8, 1.7, -0.0, 1e16, 1e16 + 4, 4503599627370496.0, 4503599627370497.0, 123456789.123, 2e15 + 0.25, 9007199254740992.0, 9007199254740994.0, 1e17, 1e17 + 16];
$steps = [0.1, 0.2, 0.3, 0.05, 0.25, 0.7, 1.1, 0.15, 0.01, 0.4, 0.45, 1.5, 0.3333, 0.12, 2.2, 0.07, 0.6, 0.9, 0.035, 1e-3, 0.125, 3.3, -0.1, -0.25, 0.0235, 0.333, 1.7, 3.0, 0.5, 2.5, 1.0, 4.0, 0.75];
$lines = 0;
for ($n = 0; $n < 4000; $n++) {
    $s = draw() % 3 == 0 ? (draw() - 16384) / 1000 : $bounds[draw() % count($bounds)];
    $e = draw() % 3 == 0 ? (draw() - 16384) / 1000 : $bounds[draw() % count($bounds)];
    $st = draw() % 4 == 0 ? (draw() % 5000 + 1) / 10000 : $steps[draw() % count($steps)];
    if ($s == $e || abs($st) > abs($e - $s) || abs($e - $s) / abs($st) > 100000 || ($st < 0 && $s < $e)) { continue; }
    $r = range($s, $e, $st);
    $sum = 0.0; $sq = 0.0;
    foreach ($r as $v) { $sum += $v; $sq += $v * $v; }
    echo var_export($s, true), ' ', var_export($e, true), ' ', var_export($st, true), ': ', count($r), ' ', var_export($r[count($r) - 1], true), ' ', var_export($sum, true), ' ', var_export($sq, true), "\n";
    $lines++;
}
echo $lines, " ranges\n";

<?php
// Wave 10c: range over floats given as numeric strings, digits and numbers, by steps given as
// strings and floats, a census: each line the count, the last value and the sum.
$seed = 77;
function draw($n) { global $seed; $seed = ($seed * 1103515245 + 12345) % 2147483648; return intdiv($seed, 65536) % $n; }
$vals = ['1.5', '0.1', '-2.25', '1e-1', '3.0', ' 2.5', '2.5 ', 0.3, -0.7, 1.1, '7', 7, -3];
$steps = ['0.1', '0.25', 0.3, 0.7, '1e-1', 0.15, 2.5, '1.5'];
for ($n = 0; $n < 3000; $n++) {
    $s = $vals[draw(count($vals))]; $e = $vals[draw(count($vals))]; $st = $steps[draw(count($steps))];
    try { $r = range($s, $e, $st); $c = count($r); $sum = 0.0; foreach ($r as $v) { $sum += $v; } echo $n, ': ', $c, ' ', var_export($r[$c - 1], true), ' ', var_export($sum, true), "\n"; }
    catch (ValueError $x) { echo $n, ' ', $x->getMessage(), "\n"; }
}

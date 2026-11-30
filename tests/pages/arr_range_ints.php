<?php
// Wave 10c: range over ints, numeric strings and single bytes, a census of bounds and steps drawn
// together, PHP's ValueErrors among them.
$seed = 11;
function draw($n) { global $seed; $seed = ($seed * 1103515245 + 12345) % 2147483648; return intdiv($seed, 65536) % $n; }
$vals = [0, 1, -1, 5, 10, 100, -100, 7, 3, 255, '5', '-3', ' 4', '010', 2.0, 3.0, 'a', 'z', 'A', 'Z', '0', '9', '!', '~', 1.5, '2.5'];
$steps = [1, 2, 3, 5, 7, -1, -2, -3, 10, 1.0, 2.0, -2.0, 0.5, 1.5, 0.25, '1', '2', '0.5'];
for ($n = 0; $n < 700; $n++) {
    $s = $vals[draw(count($vals))]; $e = $vals[draw(count($vals))]; $st = $steps[draw(count($steps))];
    $sb = is_string($s) && strlen($s) == 1; $eb = is_string($e) && strlen($e) == 1;
    if (($sb xor $eb) && (!is_numeric($sb ? $s : $e))) { continue; }
    if ($sb && $eb && (is_float($st) || (is_string($st) && str_contains($st, '.'))) && floor((float)$st) != (float)$st) { continue; }
    try { $r = range($s, $e, $st); echo var_export($s, true), ' ', var_export($e, true), ' ', var_export($st, true), ': ', implode(',', array_map_free($r)), "\n"; }
    catch (ValueError $x) { echo var_export($s, true), ' ', var_export($e, true), ' ', var_export($st, true), ': ', $x->getMessage(), "\n"; }
}
function array_map_free($r) { $o = []; foreach ($r as $v) { $o[] = var_export($v, true); } return $o; }

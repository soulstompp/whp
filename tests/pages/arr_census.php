<?php
// Wave 10c: a census of the differences, intersections, merges, replacements, unique values, flips,
// key cases, pads and chunks over arrays drawn from a pool of values PHP converts and compares
// every way, with keys that are ints, strings and numeric strings.
$seed = 99;
function draw($n) { global $seed; $seed = ($seed * 1103515245 + 12345) % 2147483648; return intdiv($seed, 65536) % $n; }
$pool = [0, 1, 2, '1', '01', '1.0', 1.0, 1.5, '1.5', true, false, null, '', 'a', 'A', 'b', -0.0, '-0', ' 1', '1 ', 10, '10', '1e1', PHP_INT_MAX, '9223372036854775807', 0.1 + 0.2, '0.3'];
$keys = [0, 1, 2, 3, 'a', 'b', 'c', '5', -1, 'A'];
function arr() { global $pool, $keys; $a = []; $n = draw(7); for ($i = 0; $i < $n; $i++) { $v = $pool[draw(count($pool))]; if (draw(3) == 0) { $a[] = $v; } else { $a[$keys[draw(count($keys))]] = $v; } } return $a; }
function sh($a) { $o = []; foreach ($a as $k => $v) { $o[] = var_export($k, true) . '=>' . var_export($v, true); } return '[' . implode(',', $o) . ']'; }
for ($n = 0; $n < 220; $n++) {
    $x = arr(); $y = arr(); $z = arr();
    echo $n, ' ', sh(array_diff($x, $y)), sh(array_diff($x, $y, $z)), sh(array_intersect($x, $y)), sh(array_intersect($x, $y, $z)), sh(array_diff_assoc($x, $y)), sh(array_intersect_assoc($x, $y, $z)), sh(array_diff_key($x, $y, $z)), sh(array_intersect_key($x, $y)), "\n";
    echo '  ', sh(array_merge($x, $y)), sh(array_replace($x, $y, $z)), sh(array_unique($x)), sh(array_unique($x, SORT_NUMERIC)), sh(array_flip(array_filter_keys($x))), sh(array_change_key_case($x, CASE_UPPER)), sh(array_pad($x, draw(9) - 4, 'p')), "\n";
    echo '  ', sh(array_merge_recursive(['k' => $x, 'j' => $y], ['k' => $y, 'j' => 's'], ['k' => $z])), sh(array_replace_recursive(['k' => $x, 'j' => [$y]], ['k' => $y, 'j' => [$z]])), sh(array_chunk($x, draw(3) + 1, draw(2) == 1)), "\n";
}
function array_filter_keys($a) { $o = []; foreach ($a as $k => $v) { if (is_int($v) || is_string($v)) { $o[$k] = $v; } } return $o; }

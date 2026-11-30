<?php
// Wave 10c: array_column, a census of rows drawn as arrays, objects and scalars, by column and index
// keys drawn together; draws whose index PHP deprecates or throws for are left out.
$seed = 3;
function draw($n) { global $seed; $seed = ($seed * 1103515245 + 12345) % 2147483648; return intdiv($seed, 65536) % $n; }
$vals = [0, 1, 2, '1', '01', 'a', 'b', '', true, false, 2.0, -0.0, 'x', '7', -5, [1], 'id'];
$ks = ['id', 'n', 0, 1, '1', 'x', 'a', ''];
function txt($v) { if (is_object($v) || is_array($v)) { $p = []; foreach ((array) $v as $k => $w) { $p[] = "$k:" . txt($w); } return (is_object($v) ? "{" : "[") . implode(",", $p) . (is_object($v) ? "}" : "]"); } return var_export($v, true); }
function sh($a) { $o = []; foreach ($a as $k => $v) { $o[] = var_export($k, true) . "=>" . txt($v); } return "[" . implode(",", $o) . "]"; }
for ($n = 0; $n < 600; $n++) {
    $rows = []; $c = draw(6);
    for ($i = 0; $i < $c; $i++) {
        if (draw(6) == 0) { $rows[] = $vals[draw(count($vals))]; continue; }
        $r = []; $m = draw(4);
        for ($j = 0; $j < $m; $j++) { $v = $vals[draw(count($vals))]; if (is_array($v) && draw(2) == 0) { $v = 'arr'; } $r[$ks[draw(count($ks))]] = $v; }
        $rows[] = draw(4) == 0 ? (object) $r : $r;
    }
    $col = [null, 'id', 'n', 0, '1', 'x'][draw(6)];
    $idx = [null, 'id', 'n', 0, 'a'][draw(5)];
    $ok = true;
    if ($idx !== null) { foreach ($rows as $row) { if (is_array($row) && array_key_exists($idx, $row) && !is_int($row[$idx]) && !is_string($row[$idx]) && !is_bool($row[$idx]) && !(is_float($row[$idx]) && floor($row[$idx]) == $row[$idx])) { $ok = false; } if (is_object($row)) { $ok = false; } } }
    if (!$ok) { continue; }
    echo $n, ' ', var_export($col, true), ' ', var_export($idx, true), ' ', sh(array_column($rows, $col, $idx)), "\n";
}

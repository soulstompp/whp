<?php
function show($a) { echo json_encode($a), "\n"; }
echo "1: "; $a = [1, 2, 3]; array_walk($a, function (&$v) { $v *= 2; }); show($a);
echo "2: "; $a = [1, 2]; array_walk($a, function ($v) { $v *= 2; }); show($a);
echo "3: "; $a = ['x' => 1, 'y' => 2]; array_walk($a, function (&$v, $k) { $v = "$k$v"; }); show($a);
echo "4: "; $a = [1, 2]; array_walk($a, function (&$v, $k, $p) { $v = $p . $v; }, '>'); show($a);
echo "5: "; $a = [1, 2]; var_dump(array_walk($a, fn($v) => $v));
echo "6: "; $a = ['a' => [1, 2], 'b' => [3]]; array_walk_recursive($a, function (&$v) { $v *= 10; }); show($a);
echo "7: "; $a = [1, 2]; $s = 0; array_walk($a, function ($v) use (&$s) { $s += $v; }); echo $s, "\n";
echo "9: "; $a = [3, 4]; array_walk($a, fn(&$v) => $v = $v + 1); show($a);
echo "10: "; $a = [1, 2]; foreach ($a as &$v) { $v = $v * 3; } unset($v); show($a);
echo "11: "; $a = [1, 2]; $o = new stdClass; $o->n = 0; array_walk($a, function ($v) use ($o) { $o->n += $v; }); echo $o->n, "\n";
echo "12: "; $a = [1, [2, 3]]; $keys = []; array_walk_recursive($a, function ($v, $k) use (&$keys) { $keys[] = $k; }); show($keys);
echo "13: "; $a = [1, 2]; $box = new stdClass; $box->s = ">"; array_walk($a, function ($v, $k, $o) { $o->s .= $v; }, $box); echo $box->s, "\n";

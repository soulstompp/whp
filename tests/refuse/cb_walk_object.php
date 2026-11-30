<?php
function show($a) { echo json_encode($a), "\n"; }
echo "8: "; $o = new ArrayObject([1, 2]); $out = []; array_walk($o, function ($v, $k) use (&$out) { $out[] = "$k:$v"; }); show($out); // refused here
$s = new stdClass; $s->a = 1; $s->b = 2; $seen = []; array_walk($s, function ($v, $k) use (&$seen) { $seen[] = "$k=$v"; }); show($seen);

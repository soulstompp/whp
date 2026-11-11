<?php
function s($x) { if (gettype($x) === 'array') { $o = []; foreach ($x as $k => $y) { $o[] = var_export($k, true) . "=>" . s($y); } return "[" . implode(",", $o) . "]"; } return var_export($x, true); }
$l = ['a', 'b', 'c', 'd'];
$m = [5 => 'a', 'x' => 'b', 9 => 'c', 'y' => 'd'];
echo "11: ", s(array_slice(array: $l, offset: 2, preserve_keys: true)), " ", s(array_slice($l, length: 1, offset: 3)), "\n"; // refused here

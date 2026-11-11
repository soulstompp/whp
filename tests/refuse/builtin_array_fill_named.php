<?php
function s($x) { if (gettype($x) === 'array') { $o = []; foreach ($x as $k => $y) { $o[] = var_export($k, true) . "=>" . s($y); } return "[" . implode(",", $o) . "]"; } return var_export($x, true); }
echo "6: ", s(array_fill(start_index: 1, count: 2, value: 'n')), " ", count(array_fill(0, 1000, 0)), "\n"; // refused here

<?php
function s($x) { if (gettype($x) === 'array') { $o = []; foreach ($x as $k => $y) { $o[] = var_export($k, true) . "=>" . s($y); } return "[" . implode(",", $o) . "]"; } return var_export($x, true); }
echo "1: ", s(array_fill(0, 3, 'a')), " ", s(array_fill(5, 2, 0)), " ", s(array_fill(0, 0, 1)), " ", s(array_fill(3, 1, null)), "\n";
echo "2: ", s(array_fill(-5, 3, 1)), " ", s(array_fill(-1, 3, 1)), " ", s(array_fill(-3, 0, 1)), "\n";
echo "3: ", s(array_fill(0, 2, [1, 2])), " ", s(array_fill(0, 2, 1.5)), " ", s(array_fill(0, 1, false)), "\n";
echo "4: ", s(array_fill(PHP_INT_MAX, 1, 'x')), " ", s(array_fill(PHP_INT_MIN, 2, 'y')), "\n";
echo "5: ", s(array_fill("2", "2", 'z')), " ", s(array_fill(1.0, 2, 'w')), " ", s(array_fill(true, 1, 'v')), "\n";
echo "6: ", count(array_fill(0, 1000, 0)), "\n";
echo "7: "; $a = array_fill(5, 2, 'a'); $a[] = 'b'; echo s($a), " "; $b = array_fill(-5, 2, 'a'); $b[] = 'b'; echo s($b), "\n";
echo "8: "; $a = array_fill(0, 0, 'a'); $a[] = 'b'; echo s($a), " "; $c = array_fill(-3, 1, 'a'); $c[] = 'b'; echo s($c), "\n";

<?php
function s($x) { if (gettype($x) === 'array') { $o = []; foreach ($x as $k => $y) { $o[] = var_export($k, true) . "=>" . s($y); } return "[" . implode(",", $o) . "]"; } return var_export($x, true); }
echo "1: ", s(array_reverse([1, 2, 3])), " ", s(array_reverse([])), " ", s(array_reverse(['a' => 1, 'b' => 2])), " ", s(array_reverse([5 => 'a', 'x' => 'b', 9 => 'c'])), "\n";
echo "2: ", s(array_reverse([1, 2, 3], true)), " ", s(array_reverse([5 => 'a', 'x' => 'b', 9 => 'c'], true)), " ", s(array_reverse([-5 => 'a', 3 => 'b'])), " ", s(array_reverse([1, 2], 1)), " ", s(array_reverse([1, 2], "")), "\n";
echo "3: ", s(array_reverse([[1, 2], [3]])), " ", s(array_reverse(['1' => 'a', '2' => 'b'])), "\n";
echo "4: "; $a = [1, 2, 3]; $r = &$a[1]; $b = array_reverse($a); $b[1] = 9; echo s($a), " ", s($b), "\n";
echo "5: "; $a = [1, 2, 3]; end($a); $b = array_reverse($a); echo s(current($b)), " ", s(current($a)), " "; $c = array_reverse($b); $c[] = 4; echo s($c), "\n";

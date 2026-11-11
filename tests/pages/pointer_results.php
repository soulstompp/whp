<?php
function v($x) { return var_export($x, true); }
function at_end() { $x = [1, 2, 3]; end($x); return $x; }
function hole_end() { $x = [1, 2, 3, 4]; unset($x[1]); end($x); return $x; }
function str_end() { $x = ['a' => 1, 'b' => 2, 'c' => 3]; end($x); return $x; }
echo "1: "; $a = at_end(); echo v(current(array_values($a))), " ", v(current(array_values(hole_end()))), " ", v(current(array_values(str_end()))), "\n";
echo "4: "; $a = at_end(); echo v(current(array_slice($a, 0))), " ", v(current(array_slice($a, 0, null, true))), " ", v(current(array_slice(str_end(), 0))), "\n";
echo "9: "; $a = at_end(); echo v(current($a + [])), " ", v(current([] + $a)), " ", v(current($a + $a)), " ", v(current($a + [9 => 9])), "\n";
echo "10: "; $a = at_end(); echo v(current((array) $a)), " ", v(current($a ?: [])), " ", v(current($a ?? [])), " ", v(current(true ? $a : [])), "\n";
echo "18: "; $a = at_end(); $b = array_values($a); next($b); echo v(current($a)), " ", v(current($b)), "\n";
echo "19: "; $a = at_end(); $b = array_values($a); $b[] = 4; echo v(current($b)), "\n";

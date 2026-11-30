<?php
function up(&$x) { $x++; }
function set(&$x, $v) { $x = $v; }
function app(&$s, $t) { $s .= $t; }
function push(&$a, $v) { $a[] = $v; }
function rebind(&$x) { $y = 100; $x = &$y; $x = 200; }
function unbind(&$x) { unset($x); $x = 300; }
function deflt(&$x = 5) { $x++; return $x; }
function chain(&$x) { up($x); up($x); }
function mk(&$x) { $x = "made" . 1; }
function nest(&$x) { $x['a']['b'] = 1; }
function two(&$a, &$b) { $a = 1; $b = 2; }
function order(&$a, $b) { echo $a, $b; }
function order2($a, $b) { echo $a, $b; }
function deep(&$x, $n) { if ($n > 0) { $x .= $n; deep($x, $n - 1); } }
echo "1: "; $n = 1; up($n); echo $n, "\n";
echo "2: "; $a = [1, 2]; up($a[0]); echo implode(",", $a), "\n";
echo "3: "; up($fresh); var_dump($fresh);
echo "4: "; $a = []; up($a['k']); var_dump($a);
echo "5: "; $s = "a"; app($s, "b"); app($s, "c"); echo $s, "\n";
echo "6: "; $l = []; push($l, 1); push($l, "x"); echo implode(",", $l), "\n";
echo "7: "; $v = 1; rebind($v); echo $v, "\n";
echo "8: "; $v = 1; unbind($v); echo $v, "\n";
echo "9: "; echo deflt(), "\n";
echo "10: "; $v = 1; echo deflt($v), $v, "\n";
echo "11: "; $v = 1; chain($v); echo $v, "\n";
echo "12: "; mk($m); echo $m, "\n";
echo "13: "; nest($q); echo $q['a']['b'], "\n";
echo "14: "; two($p, $p); echo $p, "\n";
echo "15: "; $x = 1; order($x, $x = 5); echo "\n";
echo "16: "; $x = 1; order2($x, $x = 5); echo "\n";
echo "17: "; $d = ""; deep($d, 4); echo $d, "\n";
echo "18: "; $a = [1]; $b = $a; up($b[0]); echo $a[0], $b[0], "\n";
echo "19: "; $a = ['x' => ['y' => 1]]; up($a['x']['y']); echo $a['x']['y'], "\n";
echo "20: "; $i = 0; $arr = [10, 20]; up($arr[$i++]); echo implode(",", $arr), $i, "\n";
echo "21: "; $v = 1; set($v, [1, 2]); echo count($v), "\n";
echo "22: "; function g(&$x) { return $x; } $v = 3; $w = g($v); $w = 4; echo $v, "\n";
echo "23: "; function h(&$x) { $x = [str_repeat("a", 3)]; } h($z); echo $z[0], "\n";

<?php
// A variable as an operator's first operand is read as the operator runs.
$a = "bad"; $b = "good";
echo $a . ($a = $b), "\n";
function foo() { global $a; $a = "good"; return $a; }
$a = "bad";
echo $a . foo(), "\n";
$x = 1;
echo $x - ($x++), " ", ($x = 1) - $x, "\n";
$x = 1;
echo $x - (++$x), "\n";
$x = 1; $y = 3;
echo $x - ($x = $y), "\n";
$a = 100; $b = 200;
echo $a + ($a = $b), "\n";
$arr = [100, 200]; $i = 0;
echo $arr[$i] + ($arr[$i] = 400), "\n";
$o = new stdClass; $o->v = 10;
echo $o->v + ($o->v = 200), "\n";
$m = 2;
echo $m * ($m = 5), " ", $m < ($m = 1) ? "lt" : "ge", "\n";
echo $undef . ($undef = "set"), "\n";

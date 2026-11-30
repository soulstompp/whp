<?php
$s = "abc";
var_dump($s[5]);
var_dump($s[-10]);
var_dump($s["1x"]);
var_dump($s["9x"]);
var_dump($s[" 1x"]);
var_dump($s["+1x"]);
var_dump($s["0x1"]);
var_dump($s["1 "]);
var_dump($s[1.5]);
var_dump($s[-1.5]);
var_dump($s[true]);
var_dump($s[false]);
var_dump($s[null]);
var_dump($s["-1x"]);
var_dump($s["-9x"]);
echo "{$s[5]}|$s[7]|\n";
$t = "x" . $s[9] . "y";
var_dump($t);
var_dump(@$s[5]);
$a = ['k' => 'xyz'];
var_dump($a['k'][4], $a['k']['2z']);
function at($s, $i) { return $s[$i]; }
var_dump(at("hey", 3));
echo "end\n";

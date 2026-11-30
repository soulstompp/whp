<?php
$x = 1; $a = [&$x, 2];
var_dump($a);
print_r($a); echo "\n";
var_export($a); echo "\n";
$b = [1, 2]; $r = &$b[1]; unset($r);
var_dump($b);
$n = ['k' => [1]]; $rr = &$n['k'];
var_dump($n);

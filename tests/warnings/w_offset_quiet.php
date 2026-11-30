<?php
$s = "abc";
var_dump($s["1x"] ?? 'd');
var_dump($s[5] ?? 'd');
var_dump($s["9x"] ?? 'd');
var_dump($s[1.5] ?? 'd');
var_dump($s[-1.5] ?? 'd');
var_dump($s[true] ?? 'd');
var_dump($s["1.5x"] ?? 'd');
var_dump(isset($s["1x"]), empty($s["1x"]), isset($s[5]));
$t = 'abc'; $t[-4] ??= 'x'; var_dump($t);
$t = 'abc'; $t[5] ??= 'x'; var_dump($t);
$t = 'abc'; $t['1x'] ??= 'x'; var_dump($t);
echo "end\n";

<?php
// Arrays cut from a string, near memory_limit: a piece of one byte, or none, PHP shares, so these
// fit; str_split's pieces are each a string of their own.
$s = str_repeat(',', 4000000);
echo count(explode(',', $s)), "\n";
$s = str_repeat('a', 4000000);
echo count(preg_split('//', $s, -1, PREG_SPLIT_NO_EMPTY)), "\n";
preg_match_all('/./', $s, $m);
echo count($m[0]), "\n";
unset($m);
echo preg_match_all('/./', $s), "\n";
$s = str_repeat('a', 2000000);
echo count(str_split($s)), "\n";
$s = str_repeat('ab,', 1000000);
echo count(explode(',', $s, -2)), " ", count(explode(',', $s, 3)), "\n";
$s = str_repeat('ab', 300000);
preg_match_all('/(a)(b)/', $s, $m, PREG_SET_ORDER);
echo count($m), "\n";
unset($m);
preg_match_all('/a/', $s, $m, PREG_OFFSET_CAPTURE);
echo count($m[0]), "\n";
unset($m);
echo count(preg_split('/b/', $s, -1, PREG_SPLIT_OFFSET_CAPTURE)), "\n";

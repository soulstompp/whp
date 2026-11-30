<?php
// preg_grep keeps an element held by a reference as that reference.
$str1 = 'a';
$str2 = 'b';
$array = ["1", 2, 1.1, false, null, $str1, &$str2];
$a = preg_grep('/./', $array);
var_dump($a);
$str1 = 'x';
$str2 = 'y';
var_dump($a);
var_dump(preg_grep('/b/', $array, PREG_GREP_INVERT));

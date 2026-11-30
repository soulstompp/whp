<?php
$s = str_repeat('ab', 1500000);
preg_match_all('/(a)(b)/', $s, $m, PREG_SET_ORDER); // refused here
echo count($m), "\n";

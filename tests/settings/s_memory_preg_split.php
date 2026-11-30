<?php
// preg_split() under memory_limit=32M: a million pieces fit; one more than 2^20 needs the
// array's room grown past what the limit leaves, PHP's fatal error at the call.
$s = str_repeat(',', 999999);
echo count(preg_split('/,/', $s)), "\n";
unset($s);
$t = str_repeat(',', 1048576);
$r = preg_split('/,/', $t);
echo "not reached\n";

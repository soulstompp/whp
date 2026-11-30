<?php
// explode() under memory_limit=32M: a million pieces fit; one more than 2^20 needs the array's
// room grown past what the limit leaves, PHP's fatal error at the call.
$s = str_repeat(',', 999999);
echo count(explode(',', $s)), "\n";
unset($s);
$t = str_repeat(',', 1048576);
$r = explode(',', $t);
echo "not reached\n";

<?php
// str_split() under memory_limit=28M: a hundred thousand pieces of a byte fit, a million fill
// PHP's chunks past the limit, PHP's fatal error at the call.
echo count(str_split(str_repeat('a', 100000))), "\n";
$r = str_split(str_repeat('a', 1000000));
echo "not reached\n";

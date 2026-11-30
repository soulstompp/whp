<?php
// explode() under memory_limit=64M: a million pieces of eight bytes fill PHP's chunks past the
// limit, PHP's fatal error at the call.
$s = str_repeat('aaaaaaaa,', 999999) . 'aaaaaaaa';
$r = explode(',', $s);
echo "not reached\n";

<?php
// The fatal error of running out of memory logged on stderr with no error_log, undated, and
// shown in the page between the prepend and append strings.
echo "a\n";
$x = $u1;
function grow($n) { return str_repeat('x', $n); }
$s = grow(40 * 1024 * 1024);
echo "not reached\n";

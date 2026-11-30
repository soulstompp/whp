<?php
// The fatal error of running out of memory logged to a file as every message is: after its
// date, with its stack trace, before the copy shown.
echo "a\n";
$x = $u1;
$s = str_repeat('x', 40 * 1024 * 1024);
echo "not reached\n";

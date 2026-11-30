<?php
echo "a\n";
function f() { static $o; return $o ??= new stdClass; }
$r = &f()->c; // refused here
echo "b\n";

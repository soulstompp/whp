<?php
function f() { static $a; static $a; }
echo "a\n";
f();
echo "b\n";

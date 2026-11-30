<?php
function f() { static $a; static $a; } // refused here
echo "a\n";
f();
echo "b\n";

<?php
function f() { static ${"x"}; } // refused here
echo "a\n";
echo "b\n";

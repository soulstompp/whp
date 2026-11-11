<?php
echo "a\n";
$n = "this"; $GLOBALS[$n] = 1; // refused here
echo "b\n";

<?php
$f = false;
echo "a\n";
$r = &$f[0]; // refused here
echo "b\n";

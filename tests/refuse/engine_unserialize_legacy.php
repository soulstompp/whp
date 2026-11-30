<?php
$e = new Random\Engine\Mt19937(3);
$s = $e->__serialize();
$s[1][625] = 1;
echo "mode 1\n";
$e->__unserialize($s); // refused here
echo strlen($e->generate()), "\n";

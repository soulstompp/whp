<?php
$r = new Random\Randomizer(new Random\Engine\Mt19937(1));
echo "read back\n";
$r->__unserialize([['other' => 1]]); // refused here
echo "done\n";

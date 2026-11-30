<?php
echo "draw\n";
$r = new Random\Randomizer(new Random\Engine\Mt19937(42));
echo $r->getInt(1, 6), "\n";

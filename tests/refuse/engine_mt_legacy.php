<?php
echo "legacy\n";
$e = new Random\Engine\Mt19937(1, 1); // refused here
echo strlen($e->generate()), "\n";

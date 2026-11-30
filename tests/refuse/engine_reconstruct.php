<?php
$e = new Random\Engine\Mt19937(1);
echo strlen($e->generate()), "\n";
$e->__construct(5); // refused here
echo strlen($e->generate()), "\n";

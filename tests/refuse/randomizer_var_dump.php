<?php
$r = new Random\Randomizer(new Random\Engine\PcgOneseq128XslRr64(3));
echo "shown\n";
var_dump($r); // refused here

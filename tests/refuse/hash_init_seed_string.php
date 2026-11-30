<?php
echo "before\n";
$c = hash_init("xxh32", 0, "", ["seed" => "1"]); // refused here
echo hash_final($c), "\n";

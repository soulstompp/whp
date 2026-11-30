<?php
echo "before\n";
$c = hash_init("snefru256"); // refused here
echo hash_final($c), "\n";

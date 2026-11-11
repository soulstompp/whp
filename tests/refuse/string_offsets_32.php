<?php
$s = 'abc'; $s['x'] ??= 'y'; var_dump($s); // refused here
echo "after\n";

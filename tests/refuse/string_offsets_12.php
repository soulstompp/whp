<?php
$s = 'abc'; $s['1.0'] = 'x'; var_dump($s); // refused here
echo "after\n";

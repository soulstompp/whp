<?php
$s = 'abc'; $s[[]] = 'x'; var_dump($s); // refused here
echo "after\n";

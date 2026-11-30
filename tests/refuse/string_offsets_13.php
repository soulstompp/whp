<?php
$s = 'abc'; $s[1.5] = 'x'; var_dump($s); // refused here
echo "after\n";

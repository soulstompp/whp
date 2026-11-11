<?php
$s = 'abc'; $s[0][0] = 'x'; var_dump($s); // refused here
echo "after\n";

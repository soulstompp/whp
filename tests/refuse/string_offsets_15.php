<?php
$s = 'abc'; $s[true] = 'x'; var_dump($s); // refused here
echo "after\n";

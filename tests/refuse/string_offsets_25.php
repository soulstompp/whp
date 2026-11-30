<?php
$s = 'abc'; $s[9223372036854775807] = 'x'; var_dump($s); // refused here
echo "after\n";

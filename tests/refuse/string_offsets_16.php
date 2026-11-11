<?php
$s = 'abc'; $s[null] = 'x'; var_dump($s); // refused here
echo "after\n";

<?php
$s = 'abc'; $s[1]['k'] = 'x'; var_dump($s); // refused here
echo "after\n";

<?php
$s = 'abc'; $s['99999999999999999999'] = 'x'; var_dump($s); // refused here
echo "after\n";

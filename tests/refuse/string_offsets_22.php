<?php
$s = 'abc'; $s[-5] ??= 'x'; var_dump($s);
echo "after\n";

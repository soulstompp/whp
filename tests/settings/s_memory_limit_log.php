<?php
echo "limit ", ini_get('memory_limit'), "\n";
$s = str_repeat('x', 40 * 1024 * 1024);
echo "made ", strlen($s), "\n";
$t = $s . 'y';
echo "made two ", strlen($t), "\n";

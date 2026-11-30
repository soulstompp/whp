<?php
echo "set ", var_export(ini_set('memory_limit', $argv[1]), true), " now ", ini_get('memory_limit'), "\n";
$s = str_repeat('x', 20 * 1024 * 1024);
echo "made ", strlen($s), "\n";

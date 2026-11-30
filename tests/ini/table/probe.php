<?php
// The value one setting holds: hex, or F where PHP has no such setting.
$v = ini_get($argv[1]);
echo "R\t", $v === false ? 'F' : bin2hex($v), "\n";

<?php
echo "limit ", ini_get('max_execution_time'), "\n";
$n = 0;
for ($i = 0; $i < 300000; $i++) {
    $n += $i;
}
echo "ran ", $n, "\n";

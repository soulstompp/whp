<?php
echo "limit ", ini_get('max_execution_time'), "\n";
echo "set ", var_export(ini_set('max_execution_time', '1'), true), " now ", ini_get('max_execution_time'), "\n";
for ($i = 0; ; $i++) {
    $j = $i;
}

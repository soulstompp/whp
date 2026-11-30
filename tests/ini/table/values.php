<?php
// What a file gave each base setting, as hex.
require __DIR__ . '/base.php';
foreach (base_settings() as [$e, $k, $d]) {
    $v = get_cfg_var($k);
    if (is_string($v)) {
        echo "V\t$k\t", bin2hex($v), "\n";
    }
}
echo "end\n";

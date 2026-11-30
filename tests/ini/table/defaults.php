<?php
// The base's settings with PHP's defaults and access: extension, name, value (hex, or N for
// none) and access bits, one a line.
require __DIR__ . '/base.php';
foreach (base_settings() as [$e, $k, $d]) {
    $v = $d['global_value'];
    echo "S\t$e\t$k\t", $v === null ? 'N' : bin2hex($v), "\t", $d['access'], "\n";
}
echo "end\n";

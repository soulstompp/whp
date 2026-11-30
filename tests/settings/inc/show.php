<?php
echo "loaded: ", var_export(php_ini_loaded_file(), true), "\n";
echo "scanned: ", var_export(php_ini_scanned_files(), true), "\n";
foreach (array_slice($argv, 1) as $k) {
    echo $k, ": ini_get=", var_export(ini_get($k), true), " cfg=", var_export(get_cfg_var($k), true), "\n";
}

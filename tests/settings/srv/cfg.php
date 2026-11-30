<?php
// The settings the server gives a page, by the names the query lists.
foreach (explode(',', $_GET['k'] ?? '') as $k) {
    echo $k, ": ini_get=", var_export(ini_get($k), true), " cfg=", var_export(get_cfg_var($k), true), "\n";
}
echo "loaded: ", var_export(php_ini_loaded_file() !== false, true), "\n";

<?php
foreach (array_slice($argv, 1) as $k) {
    echo $k, ": cfg=", var_export(get_cfg_var($k), true), " ini_get=", var_export(ini_get($k), true), "\n";
}

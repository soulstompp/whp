<?php
// A page with no settings given: PHP's own defaults, as PHP has them with no php.ini.
foreach (['precision', 'serialize_precision', 'memory_limit', 'display_errors', 'html_errors', 'error_reporting', 'short_open_tag', 'include_path', 'date.timezone', 'default_charset', 'output_buffering', 'max_execution_time', 'implicit_flush', 'zend.assertions', 'opcache.enable', 'opcache.enable_cli'] as $k) {
    echo $k, " = ", var_export(ini_get($k), true), "\n";
}
echo error_reporting(), " ", get_include_path(), "\n";
var_dump(php_ini_loaded_file(), php_ini_scanned_files(), get_cfg_var('cfg_file_path'));

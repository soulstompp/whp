<?php
// Every function of each of the base's extensions, in PHP's order, by get_extension_funcs: those
// PHP's command line and its server both have. (dl() is the command line's alone, and three of
// standard's are the server's: whp's tests hold those.)
$either = ['dl', 'apache_request_headers', 'apache_response_headers', 'getallheaders'];
foreach (['Core', 'date', 'pcre', 'json', 'hash', 'SPL', 'Zend OPcache', 'standard', 'random', 'JSON', 'zend opcache'] as $n) {
    $both = [];
    foreach (get_extension_funcs($n) as $f) {
        if (!in_array($f, $either, true)) {
            $both[] = $f;
        }
    }
    echo $n, ': ', count($both), "\n", implode(',', $both), "\n";
}
echo var_export(function_exists('cli_set_process_title'), true), ' ', var_export(function_exists('strlen'), true), "\n";

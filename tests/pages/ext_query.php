<?php
// extension_loaded, phpversion and get_extension_funcs by name, in any case, for the names whp
// has and names no extension has.
foreach (['Core', 'core', 'CORE', 'cOrE', 'date', 'DATE', 'lexbor', 'Lexbor', 'pcre', 'PCRE', 'uri', 'URI',
          'json', 'Json', 'hash', 'HASH', 'SPL', 'spl', 'Spl', 'Zend OPcache', 'zend opcache', 'ZEND OPCACHE',
          'standard', 'Standard', 'random', 'RANDOM', 'Reflection', 'reflection', 'opcache', 'Zend', 'OPcache',
          'zend_opcache', 'Zend  OPcache', ' Core', 'Core ', 'nope', '', '0'] as $n) {
    echo str_pad(var_export($n, true), 16), ' loaded=', var_export(extension_loaded($n), true),
         ' version=', var_export(phpversion($n), true), "\n";
}
foreach (['lexbor', 'uri', 'Reflection', 'reflection', 'nope', '', 'cli_server', 'opcache'] as $n) {
    echo var_export($n, true), ' funcs: ', var_export(get_extension_funcs($n), true), "\n";
}
